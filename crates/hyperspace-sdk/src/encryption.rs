//! Client-side encryption of vectors, payloads and metadata.

use crate::{math, Client};
use hyperspace_proto::hyperspace::{
    CollectionSchema, Filter, FilterAnd, FilterNot, FilterOr, Match, Prefix,
};

pub(crate) struct EncryptionContext {
    pub(crate) aes_key: Vec<u8>,
    pub(crate) hmac_key: Vec<u8>,
    pub(crate) projection_matrices:
        parking_lot::RwLock<std::collections::HashMap<String, Vec<Vec<f64>>>>,
}

impl Client {
    pub fn register_collection_key(
        &self,
        collection_name: String,
        key: String,
        metric: String,
        noise_sigma: f64,
        schema: Option<CollectionSchema>,
    ) {
        self.collection_keys
            .write()
            .insert(collection_name.clone(), key);
        self.collection_metrics
            .write()
            .insert(collection_name.clone(), metric);
        self.collection_noise_sigmas
            .write()
            .insert(collection_name.clone(), noise_sigma);
        if let Some(s) = schema {
            self.collection_schemas
                .write()
                .insert(collection_name.clone(), s);
        }
        self.encryption_contexts.write().remove(&collection_name);
    }

    pub(crate) fn derive_keys(&self, password: &str, collection_name: &str) -> (Vec<u8>, Vec<u8>) {
        use pbkdf2::pbkdf2;
        use sha2::{Digest, Sha256};

        let salt_hash = Sha256::digest(collection_name.as_bytes());
        let salt = salt_hash.as_slice();

        let mut aes_key = vec![0u8; 32];
        pbkdf2::<hmac::Hmac<Sha256>>(password.as_bytes(), salt, 100000, &mut aes_key).unwrap();

        let mut hmac_key = vec![0u8; 32];
        pbkdf2::<hmac::Hmac<Sha256>>(password.as_bytes(), salt, 100000, &mut hmac_key).unwrap();

        (aes_key, hmac_key)
    }

    pub(crate) fn encrypt_payload(
        &self,
        plaintext: &[u8],
        aes_key: &[u8],
    ) -> Result<Vec<u8>, String> {
        use aes_gcm::aead::Aead;
        use aes_gcm::{Aes256Gcm, KeyInit};
        use pbkdf2::pbkdf2;
        use rand::RngExt;
        use sha2::Sha256;

        let mut pbkdf2_salt = vec![0u8; 16];
        rand::rng().fill(&mut pbkdf2_salt);

        let mut derived_key = vec![0u8; 32];
        pbkdf2::<hmac::Hmac<Sha256>>(aes_key, &pbkdf2_salt, 100000, &mut derived_key).unwrap();

        let cipher = Aes256Gcm::new_from_slice(&derived_key).map_err(|e| e.to_string())?;

        let mut iv = vec![0u8; 12];
        rand::rng().fill(&mut iv);

        let ciphertext_and_tag = cipher
            .encrypt(aes_gcm::Nonce::from_slice(&iv), plaintext)
            .map_err(|e| e.to_string())?;

        let mut result = Vec::with_capacity(16 + 12 + ciphertext_and_tag.len());
        result.extend_from_slice(&pbkdf2_salt);
        result.extend_from_slice(&iv);
        result.extend_from_slice(&ciphertext_and_tag);
        Ok(result)
    }

    pub(crate) fn decrypt_payload(&self, data: &[u8], aes_key: &[u8]) -> Result<Vec<u8>, String> {
        use aes_gcm::aead::Aead;
        use aes_gcm::{Aes256Gcm, KeyInit};
        use pbkdf2::pbkdf2;
        use sha2::Sha256;

        if data.len() < 16 + 12 + 16 {
            return Err("Invalid encrypted payload size".to_string());
        }

        let pbkdf2_salt = &data[0..16];
        let iv = &data[16..28];
        let ciphertext_and_tag = &data[28..];

        let mut derived_key = vec![0u8; 32];
        pbkdf2::<hmac::Hmac<Sha256>>(aes_key, pbkdf2_salt, 100000, &mut derived_key).unwrap();

        let cipher = Aes256Gcm::new_from_slice(&derived_key).map_err(|e| e.to_string())?;

        cipher
            .decrypt(aes_gcm::Nonce::from_slice(iv), ciphertext_and_tag)
            .map_err(|e| e.to_string())
    }

    pub(crate) fn hash_metadata_key(&self, key: &str, hmac_key: &[u8]) -> String {
        use hmac::{Hmac, Mac};
        use sha2::Sha256;

        let mut mac = Hmac::<Sha256>::new_from_slice(hmac_key).unwrap();
        mac.update(key.as_bytes());
        let hash = hex::encode(mac.finalize().into_bytes());
        format!("tag_{}", &hash[0..16])
    }

    pub(crate) fn hash_metadata_value(&self, value: &str, hmac_key: &[u8]) -> String {
        use hmac::{Hmac, Mac};
        use sha2::Sha256;

        let mut mac = Hmac::<Sha256>::new_from_slice(hmac_key).unwrap();
        mac.update(value.as_bytes());
        let hash = hex::encode(mac.finalize().into_bytes());
        format!("val_{}", hash)
    }

    pub(crate) async fn get_encryption_context(
        &mut self,
        collection: &str,
        vector_dim: usize,
        metric: &str,
    ) -> Option<std::sync::Arc<EncryptionContext>> {
        if collection.is_empty() {
            return None;
        }

        let key = {
            let keys = self.collection_keys.read();
            keys.get(collection).cloned()?
        };

        let schema_needed = {
            let schemas = self.collection_schemas.read();
            !schemas.contains_key(collection)
        };
        if schema_needed {
            if let Ok(stats) = self.get_collection_stats(collection.to_string()).await {
                if let Some(s) = stats.schema {
                    self.collection_schemas
                        .write()
                        .insert(collection.to_string(), s);
                }
            }
        }

        let context = {
            let mut contexts = self.encryption_contexts.write();
            if !contexts.contains_key(collection) {
                let (aes, hmac) = self.derive_keys(&key, collection);
                contexts.insert(
                    collection.to_string(),
                    std::sync::Arc::new(EncryptionContext {
                        aes_key: aes,
                        hmac_key: hmac,
                        projection_matrices: parking_lot::RwLock::new(
                            std::collections::HashMap::new(),
                        ),
                    }),
                );
            }
            contexts.get(collection).cloned().unwrap()
        };

        if vector_dim > 0 {
            let cache_key = vector_dim.to_string();
            let matrix_needed = {
                let matrices = context.projection_matrices.read();
                !matrices.contains_key(&cache_key)
            };
            if matrix_needed {
                let is_lorentz = metric.eq_ignore_ascii_case("lorentz")
                    || metric.eq_ignore_ascii_case("poincare");
                let matrix_dim = if metric.eq_ignore_ascii_case("poincare") {
                    vector_dim + 1
                } else {
                    vector_dim
                };
                let matrix = if is_lorentz {
                    math::generate_lorentz_matrix(matrix_dim, &context.hmac_key)
                } else {
                    math::generate_orthogonal_matrix(matrix_dim, &context.hmac_key)
                };
                context
                    .projection_matrices
                    .write()
                    .insert(cache_key, matrix);
            }
        }

        Some(context)
    }

    pub(crate) fn project_single_block(
        &self,
        sub_vec: &[f64],
        metric: &str,
        context: &EncryptionContext,
        block_id: Option<&str>,
    ) -> Vec<f64> {
        let dim = sub_vec.len();
        if dim == 0 {
            return Vec::new();
        }

        let cache_key = match block_id {
            Some(bid) => format!("{}_{}", dim, bid),
            None => dim.to_string(),
        };

        let matrix_needed = {
            let matrices = context.projection_matrices.read();
            !matrices.contains_key(&cache_key)
        };
        if matrix_needed {
            let is_lorentz =
                metric.eq_ignore_ascii_case("lorentz") || metric.eq_ignore_ascii_case("poincare");
            let matrix_dim = if metric.eq_ignore_ascii_case("poincare") {
                dim + 1
            } else {
                dim
            };

            let seed = match block_id {
                Some(bid) => {
                    use sha2::{Digest, Sha256};
                    let mut hasher = Sha256::new();
                    hasher.update(&context.hmac_key);
                    hasher.update(bid.as_bytes());
                    hasher.finalize().to_vec()
                }
                None => context.hmac_key.clone(),
            };

            let matrix = if is_lorentz {
                math::generate_lorentz_matrix(matrix_dim, &seed)
            } else {
                math::generate_orthogonal_matrix(matrix_dim, &seed)
            };
            context
                .projection_matrices
                .write()
                .insert(cache_key.clone(), matrix);
        }

        let matrices = context.projection_matrices.read();
        let matrix = matrices.get(&cache_key).unwrap();

        if metric.eq_ignore_ascii_case("poincare") {
            let lorentz = math::poincare_to_lorentz_f64(sub_vec);
            let proj_lorentz = math::project_vector(&lorentz, matrix);
            math::lorentz_to_poincare_f64(&proj_lorentz)
        } else {
            math::project_vector(sub_vec, matrix)
        }
    }

    pub(crate) fn project_collection_vector(
        &self,
        collection: &str,
        vector: &[f64],
        context: &EncryptionContext,
        metric: &str,
    ) -> Vec<f64> {
        let schemas = self.collection_schemas.read();
        let schema = match schemas.get(collection) {
            Some(s) => s,
            None => return self.project_single_block(vector, metric, context, None),
        };

        if schema.components.is_empty() {
            return self.project_single_block(vector, metric, context, None);
        }

        let mut component_cutoffs = std::collections::HashMap::<String, Vec<usize>>::new();
        for layer in &schema.cascade_pipeline {
            if !layer.component_name.is_empty() && layer.cutoff_dimension > 0 {
                component_cutoffs
                    .entry(layer.component_name.clone())
                    .or_default()
                    .push(layer.cutoff_dimension as usize);
            }
        }

        for cutoffs in component_cutoffs.values_mut() {
            cutoffs.sort_unstable();
            cutoffs.dedup();
        }

        let mut projected_parts = Vec::new();
        let mut current_offset = 0;

        for comp in &schema.components {
            let comp_name = &comp.name;
            let comp_metric = &comp.metric;
            let comp_dim = comp.full_dimension as usize;

            if current_offset >= vector.len() {
                break;
            }

            let mut end = current_offset + comp_dim;
            if end > vector.len() {
                end = vector.len();
            }
            let mut sub_vec = vector[current_offset..end].to_vec();
            if sub_vec.len() < comp_dim {
                sub_vec.resize(comp_dim, 0.0);
            }

            let cutoffs = component_cutoffs.get(comp_name);
            let valid_cutoffs: Vec<usize> = match cutoffs {
                Some(c) => c.iter().copied().filter(|&x| x < comp_dim).collect(),
                None => Vec::new(),
            };

            let proj_sub = if valid_cutoffs.is_empty() {
                self.project_single_block(&sub_vec, comp_metric, context, None)
            } else {
                let mut p_sub = Vec::new();
                let mut block_start = 0;
                for &cutoff in &valid_cutoffs {
                    let block_data = &sub_vec[block_start..cutoff];
                    let bid = format!("{}_block_{}_{}", comp_name, block_start, cutoff);
                    p_sub.extend(self.project_single_block(
                        block_data,
                        comp_metric,
                        context,
                        Some(&bid),
                    ));
                    block_start = cutoff;
                }
                if block_start < comp_dim {
                    let block_data = &sub_vec[block_start..comp_dim];
                    let bid = format!("{}_block_{}_{}", comp_name, block_start, comp_dim);
                    p_sub.extend(self.project_single_block(
                        block_data,
                        comp_metric,
                        context,
                        Some(&bid),
                    ));
                }
                p_sub
            };

            projected_parts.extend(proj_sub);
            current_offset += comp_dim;
        }

        if current_offset < vector.len() {
            projected_parts.extend_from_slice(&vector[current_offset..]);
        }

        projected_parts
    }

    pub(crate) fn encrypt_filters(
        &self,
        filters: Vec<Filter>,
        context: &EncryptionContext,
    ) -> Vec<Filter> {
        use hyperspace_proto::hyperspace::filter::Condition;

        filters
            .into_iter()
            .map(|f| {
                let mut nf = Filter::default();
                if let Some(cond) = f.condition {
                    match cond {
                        Condition::Match(m) => {
                            nf.condition = Some(Condition::Match(Match {
                                key: self.hash_metadata_key(&m.key, &context.hmac_key),
                                value: self.hash_metadata_value(&m.value, &context.hmac_key),
                            }));
                        }
                        Condition::Prefix(p) => {
                            nf.condition = Some(Condition::Prefix(Prefix {
                                key: self.hash_metadata_key(&p.key, &context.hmac_key),
                                prefix: self.hash_metadata_value(&p.prefix, &context.hmac_key),
                            }));
                        }
                        Condition::AndOp(a) => {
                            nf.condition = Some(Condition::AndOp(FilterAnd {
                                conditions: self.encrypt_filters(a.conditions, context),
                            }));
                        }
                        Condition::OrOp(o) => {
                            nf.condition = Some(Condition::OrOp(FilterOr {
                                conditions: self.encrypt_filters(o.conditions, context),
                            }));
                        }
                        Condition::NotOp(n) => {
                            let inner_filter = if let Some(cond_inner) = n.condition {
                                self.encrypt_filters(vec![*cond_inner], context).remove(0)
                            } else {
                                Filter::default()
                            };
                            nf.condition = Some(Condition::NotOp(Box::new(FilterNot {
                                condition: Some(Box::new(inner_filter)),
                            })));
                        }
                        _ => {
                            nf.condition = Some(cond);
                        }
                    }
                }
                nf
            })
            .collect()
    }
}
