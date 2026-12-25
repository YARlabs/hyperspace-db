//! BM25 statistics and hybrid (vector + text) search.

use crate::{HnswIndex, NodeId};
use hyperspace_core::{FilterExpr, GlobalConfig, Metric};
use rayon::prelude::*;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};

impl<M: Metric> HnswIndex<M> {
    pub(crate) fn get_tokenizer(
        language: &str,
    ) -> dashmap::mapref::one::Ref<'static, String, crate::tokenizer::Tokenizer> {
        static TOKENIZERS: std::sync::OnceLock<
            dashmap::DashMap<String, crate::tokenizer::Tokenizer>,
        > = std::sync::OnceLock::new();

        let map = TOKENIZERS.get_or_init(dashmap::DashMap::new);
        if !map.contains_key(language) {
            let tok = crate::tokenizer::Tokenizer::builder()
                .language(language)
                .build()
                .unwrap_or_else(|_| crate::tokenizer::Tokenizer::default());
            map.insert(language.to_string(), tok);
        }
        map.get(language).unwrap()
    }

    pub(crate) fn tokenize(text: &str, config: &GlobalConfig) -> Vec<String> {
        let params = config.get_bm25_params();
        let mut tokens = Self::get_tokenizer(&params.language).tokenize(text);

        if params.ngrams > 1 {
            let limit = params.ngrams as usize;
            let unigrams = tokens.clone();
            for n in 2..=limit {
                for window in unigrams.windows(n) {
                    tokens.push(window.join("_"));
                }
            }
        }
        tokens
    }

    pub(crate) fn build_doc_term_stats<'a, I>(
        meta: I,
        config: &GlobalConfig,
    ) -> (HashMap<String, u16>, u32)
    where
        I: IntoIterator<Item = (&'a str, &'a str)>,
    {
        let mut term_freq = HashMap::new();
        let mut doc_len: u32 = 0;

        for (key, value) in meta {
            if key.starts_with("__hs_") {
                continue;
            }
            for token in Self::tokenize(value, config) {
                doc_len = doc_len.saturating_add(1);
                let entry = term_freq.entry(token).or_insert(0_u16);
                *entry = (*entry).saturating_add(1_u16);
            }
        }
        (term_freq, doc_len)
    }

    #[inline]
    pub(crate) fn make_token_key(token: &str) -> String {
        let mut s = String::with_capacity(5 + token.len());
        s.push_str("_txt:");
        s.push_str(token);
        s
    }

    pub(crate) fn remove_doc_lexical_stats(&self, id: NodeId) {
        let old_len = if let Some(entry) = self.metadata.doc_token_len.get(id as usize) {
            entry.swap(0, Ordering::Relaxed)
        } else {
            0
        };
        if old_len > 0 {
            self.metadata
                .total_token_len
                .fetch_sub(u64::from(old_len), Ordering::Relaxed);
        }
        if old_len == 0 && !self.metadata.forward.contains_key(&id) {
            return;
        }
        if let Some(old_meta) = self.metadata.forward.get(&id) {
            let (term_freq, _) = Self::build_doc_term_stats(
                old_meta.value().iter().filter_map(|(kid, v)| {
                    self.metadata
                        .key_interner
                        .resolve(*kid)
                        .map(|k| (k, v.as_str()))
                }),
                &self.config,
            );
            for token in term_freq.keys() {
                let token_key = Self::make_token_key(token);
                if let Some(mut bitmap) = self.metadata.inverted.get_mut(&token_key) {
                    bitmap.remove(id);
                }
                if let Some(mut df_ref) = self.metadata.token_df.get_mut(token) {
                    if *df_ref > 1 {
                        *df_ref -= 1;
                    } else {
                        drop(df_ref);
                        self.metadata.token_df.remove(token);
                    }
                }
                if let Some(mut tdf_ref) = self.metadata.term_doc_freq.get_mut(token) {
                    if let Some(pos) = tdf_ref.iter().position(|(doc_id, _)| *doc_id == id) {
                        tdf_ref.swap_remove(pos);
                    }
                }
            }
        }
    }

    pub(crate) fn upsert_doc_lexical_stats(&self, id: NodeId, meta: &HashMap<String, String>) {
        self.remove_doc_lexical_stats(id);
        let (term_freq, doc_len) = Self::build_doc_term_stats(
            meta.iter().map(|(k, v)| (k.as_str(), v.as_str())),
            &self.config,
        );
        while id >= self.metadata.doc_token_len.count() as u32 {
            self.metadata.doc_token_len.push(AtomicU32::new(0));
        }
        if let Some(entry) = self.metadata.doc_token_len.get(id as usize) {
            entry.store(doc_len, Ordering::Relaxed);
        }
        self.metadata
            .total_token_len
            .fetch_add(u64::from(doc_len), Ordering::Relaxed);
        for (token, tf) in term_freq {
            let token_key = Self::make_token_key(&token);
            self.metadata
                .inverted
                .entry(token_key)
                .or_default()
                .insert(id);
            *self.metadata.token_df.entry(token.clone()).or_insert(0) += 1;
            self.metadata
                .term_doc_freq
                .entry(token)
                .or_default()
                .push((id, tf));
        }
    }

    pub(crate) fn rebuild_lexical_stats(&self) {
        self.metadata
            .has_lexical_index
            .store(true, Ordering::SeqCst);
        self.metadata.token_df.clear();
        for i in 0..self.metadata.doc_token_len.count() {
            if let Some(entry) = self.metadata.doc_token_len.get(i) {
                entry.store(0, Ordering::Relaxed);
            }
        }
        self.metadata.term_doc_freq.clear();
        self.metadata.total_token_len.store(0, Ordering::Relaxed);
        for item in &self.metadata.forward {
            if let Some(meta) = self.metadata.get_forward_hashmap(*item.key()) {
                self.upsert_doc_lexical_stats(*item.key(), &meta);
            }
        }
    }

    // RRF Fusion Logic
    pub(crate) fn search_hybrid(
        &self,
        query: &[f64],
        filter: &std::collections::HashMap<String, String>,
        complex_filters: &[FilterExpr],
        text: &str,
        params: &hyperspace_core::SearchParams,
    ) -> Vec<(NodeId, f64)> {
        #[derive(PartialEq)]
        struct MinHeapEntry {
            score: f64,
            id: u32,
        }
        impl Eq for MinHeapEntry {}
        impl PartialOrd for MinHeapEntry {
            fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
                Some(self.cmp(other))
            }
        }
        impl Ord for MinHeapEntry {
            fn cmp(&self, other: &Self) -> std::cmp::Ordering {
                other.score.total_cmp(&self.score)
            }
        }

        if !self.metadata.has_lexical_index.swap(true, Ordering::SeqCst) {
            self.rebuild_lexical_stats();
        }

        // Precompute allowed_bitmap ONCE for both semantic and lexical passes
        let allowed_bitmap = self.build_allowed_bitmap(filter, complex_filters);
        if allowed_bitmap
            .as_ref()
            .is_some_and(roaring::RoaringBitmap::is_empty)
        {
            return Vec::new();
        }

        // 1. Get Vector Search Results (Semantic) -> Top K*10 (min 100) for recall
        // We reuse search_with_allowed with the precomputed bitmap to avoid duplicate work and recursion
        let vec_k = (params.top_k * 10).max(100);
        let mut inner_params = params.clone();
        inner_params.hybrid_query = None;
        inner_params.top_k = vec_k;
        inner_params.ef_search = inner_params.ef_search.max(vec_k);

        let vector_results =
            self.search_with_allowed(query, allowed_bitmap.as_ref(), &inner_params);

        // 2. BM25 lexical ranking over the same filtered space.
        let tokens = Self::tokenize(text, &self.config);
        if tokens.is_empty() {
            return vector_results.into_iter().take(params.top_k).collect();
        }
        let mut uniq_tokens = std::collections::HashSet::new();
        for token in tokens {
            uniq_tokens.insert(token);
        }
        let deleted = self.metadata.deleted.read();
        let is_allowed = |id: u32| -> bool {
            if deleted.contains(id) {
                return false;
            }
            if let Some(bm) = &allowed_bitmap {
                bm.contains(id)
            } else {
                true
            }
        };

        let global_docs = self.nodes.count().saturating_sub(deleted.len() as usize);
        let total_docs = global_docs.max(1) as f64;
        let avgdl = if global_docs == 0 {
            1.0
        } else {
            self.metadata.total_token_len.load(Ordering::Relaxed) as f64 / total_docs
        }
        .max(1.0);
        let bm25_params = params
            .bm25_options
            .clone()
            .unwrap_or_else(|| self.config.get_bm25_params());

        let keyword_scores = if uniq_tokens.len() <= 8 {
            let mut acc = HashMap::with_capacity(1024);
            for token in uniq_tokens {
                if let Some(doc_freqs) = self.metadata.term_doc_freq.get(&token) {
                    let df = (doc_freqs.value().len() as u32).max(1);
                    let idf_val =
                        hyperspace_core::bm25::idf(bm25_params.method, global_docs as u32, df);

                    for &(id, tf) in doc_freqs.value() {
                        if !is_allowed(id) {
                            continue;
                        }
                        let tf_f32 = f32::from(tf);
                        let dl = self
                            .metadata
                            .doc_token_len
                            .get(id as usize)
                            .map_or(0.0, |v| v.load(Ordering::Relaxed) as f32)
                            .max(1.0);

                        let score = f64::from(hyperspace_core::bm25::score_with_idf(
                            idf_val,
                            bm25_params.method,
                            tf_f32,
                            dl,
                            avgdl as f32,
                            bm25_params.k1,
                            bm25_params.b,
                            bm25_params.delta,
                        ));

                        *acc.entry(id).or_insert(0.0) += score;
                    }
                }
            }
            acc
        } else {
            uniq_tokens
                .into_par_iter()
                .fold(HashMap::new, |mut acc, token| {
                    if let Some(doc_freqs) = self.metadata.term_doc_freq.get(&token) {
                        let df = (doc_freqs.value().len() as u32).max(1);
                        let idf_val =
                            hyperspace_core::bm25::idf(bm25_params.method, global_docs as u32, df);

                        for &(id, tf) in doc_freqs.value() {
                            if !is_allowed(id) {
                                continue;
                            }
                            let tf_f32 = f32::from(tf);
                            let dl = self
                                .metadata
                                .doc_token_len
                                .get(id as usize)
                                .map_or(0.0, |v| v.load(Ordering::Relaxed) as f32)
                                .max(1.0);

                            let score = f64::from(hyperspace_core::bm25::score_with_idf(
                                idf_val,
                                bm25_params.method,
                                tf_f32,
                                dl,
                                avgdl as f32,
                                bm25_params.k1,
                                bm25_params.b,
                                bm25_params.delta,
                            ));

                            *acc.entry(id).or_insert(0.0) += score;
                        }
                    }
                    acc
                })
                .reduce(HashMap::new, |mut a, b| {
                    for (k, v) in b {
                        *a.entry(k).or_insert(0.0) += v;
                    }
                    a
                })
        };

        let max_k = (params.top_k * 3).max(200);
        let mut heap = std::collections::BinaryHeap::with_capacity(max_k + 1);
        for (id, score) in keyword_scores {
            if heap.len() < max_k {
                heap.push(MinHeapEntry { score, id });
            } else if score > heap.peek().unwrap().score {
                heap.pop();
                heap.push(MinHeapEntry { score, id });
            }
        }
        let mut keyword_results: Vec<(u32, f64)> = heap
            .into_iter()
            .map(|entry| (entry.id, entry.score))
            .collect();
        keyword_results.sort_by(|a, b| b.1.total_cmp(&a.1));

        // 3. Fusion
        let mut final_scores: std::collections::HashMap<u32, f32> =
            std::collections::HashMap::new();

        let fusion_method = params
            .fusion_method
            .clone()
            .unwrap_or_else(|| self.config.get_fusion_method());
        // `weighted`: share of the vector score, 0..=1. RRF: its rank constant k.
        let weighted = fusion_method == "weighted";
        let alpha = params
            .hybrid_alpha
            .unwrap_or(if weighted { 0.5 } else { 60.0 });

        if weighted {
            let v_min = vector_results
                .iter()
                .map(|&(_, d)| d)
                .fold(f64::INFINITY, f64::min);
            let v_max = vector_results
                .iter()
                .map(|&(_, d)| d)
                .fold(f64::NEG_INFINITY, f64::max);
            let v_range = (v_max - v_min).max(1e-9);

            let k_min = keyword_results
                .iter()
                .map(|&(_, s)| s)
                .fold(f64::INFINITY, f64::min);
            let k_max = keyword_results
                .iter()
                .map(|&(_, s)| s)
                .fold(f64::NEG_INFINITY, f64::max);
            let k_range = (k_max - k_min).max(1e-9);

            let vec_alpha = alpha.clamp(0.0, 1.0);
            let key_alpha = 1.0 - vec_alpha;

            // Distance: smaller is better -> inverted normalized score [0, 1]
            for (id, dist) in &vector_results {
                let norm_score = 1.0 - ((dist - v_min) / v_range);
                *final_scores.entry(*id).or_default() += (norm_score as f32) * vec_alpha;
            }

            // BM25: larger is better -> normalized score [0, 1]
            for (id, score) in &keyword_results {
                let norm_score = (score - k_min) / k_range;
                *final_scores.entry(*id).or_default() += (norm_score as f32) * key_alpha;
            }
        } else {
            // RRF Fusion (Default)
            // Process Vector Ranks (1-based)
            for (rank, (id, _dist)) in vector_results.iter().enumerate() {
                let rrf = 1.0 / (alpha + (rank as f32 + 1.0));
                *final_scores.entry(*id).or_default() += rrf;
            }

            // Process Keyword Ranks
            for (rank, (id, _score)) in keyword_results.iter().enumerate() {
                let rrf = 1.0 / (alpha + (rank as f32 + 1.0));
                *final_scores.entry(*id).or_default() += rrf;
            }
        }

        // Sort Final
        let mut final_ranking: Vec<(NodeId, f32)> = final_scores.into_iter().collect();
        // Sort DESCENDING by score (Higher is better)
        final_ranking.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        // Results carry a distance (smaller is better), so the fused score is turned around.
        final_ranking
            .into_iter()
            .take(params.top_k)
            .map(|(id, score)| (id, f64::from(10.0 - score)))
            .collect()
    }
}
