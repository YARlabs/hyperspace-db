//! Filters over metadata and regions of space.

use crate::region;
use crate::vector::HyperVector;

#[derive(Debug, Clone)]
pub enum FilterExpr {
    Match {
        key: String,
        value: String,
    },
    Prefix {
        key: String,
        prefix: String,
    },
    Range {
        key: String,
        gte: Option<f64>,
        lte: Option<f64>,
    },
    InCone {
        axes: Vec<f64>,
        apertures: Vec<f64>,
        cen: f64, // tolerance factor
    },
    InBox {
        min_bounds: Vec<f64>,
        max_bounds: Vec<f64>,
    },
    InBall {
        center: Vec<f64>,
        radius: f64,
    },
    And(Vec<FilterExpr>),
    Or(Vec<FilterExpr>),
    Not(Box<FilterExpr>),
}

impl FilterExpr {
    pub fn check(
        &self,
        vector: &HyperVector,
        metadata: &std::collections::HashMap<String, String>,
    ) -> bool {
        self.check_coords(&vector.coords, metadata)
    }

    pub fn check_coords(
        &self,
        coords: &[f64],
        metadata: &std::collections::HashMap<String, String>,
    ) -> bool {
        match self {
            Self::Match { key, value } => {
                get_meta_string(metadata, key).as_deref() == Some(value.as_str())
            }
            Self::Prefix { key, prefix } => {
                get_meta_string(metadata, key).is_some_and(|s| s.starts_with(prefix))
            }
            Self::Range { key, gte, lte } => {
                if let Some(val) = get_meta_numeric(metadata, key) {
                    if let Some(g) = gte {
                        if val < *g {
                            return false;
                        }
                    }
                    if let Some(l) = lte {
                        if val > *l {
                            return false;
                        }
                    }
                    return true;
                }
                false
            }
            Self::InCone {
                axes,
                apertures,
                cen,
            } => region::ConeRegion::check_contains(axes, apertures, *cen, coords),
            Self::InBox {
                min_bounds,
                max_bounds,
            } => region::BoxRegion::check_contains(min_bounds, max_bounds, coords),
            Self::InBall { center, radius } => {
                region::BallRegion::check_contains(center, *radius, coords)
            }
            Self::And(conds) => conds.iter().all(|c| c.check_coords(coords, metadata)),
            Self::Or(conds) => conds.iter().any(|c| c.check_coords(coords, metadata)),
            Self::Not(cond) => !cond.check_coords(coords, metadata),
        }
    }

    /// Metadata-only check (no vector). Geometric filters (`InCone`, `InBall`, `InBox`)
    /// are skipped (return `true`) because vector data is unavailable in scroll context.
    pub fn check_meta(&self, metadata: &std::collections::HashMap<String, String>) -> bool {
        match self {
            Self::Match { key, value } => {
                get_meta_string(metadata, key).as_deref() == Some(value.as_str())
            }
            Self::Prefix { key, prefix } => {
                get_meta_string(metadata, key).is_some_and(|s| s.starts_with(prefix))
            }
            Self::Range { key, gte, lte } => {
                if let Some(val) = get_meta_numeric(metadata, key) {
                    if let Some(g) = gte {
                        if val < *g {
                            return false;
                        }
                    }
                    if let Some(l) = lte {
                        if val > *l {
                            return false;
                        }
                    }
                    return true;
                }
                false
            }
            // Geometric filters need vector data; pass-through in meta-only context.
            Self::InCone { .. } | Self::InBox { .. } | Self::InBall { .. } => true,
            Self::And(conds) => conds.iter().all(|c| c.check_meta(metadata)),
            Self::Or(conds) => conds.iter().any(|c| c.check_meta(metadata)),
            Self::Not(cond) => !cond.check_meta(metadata),
        }
    }
}

#[inline]
pub(crate) fn get_typed_key<'a>(key: &str, buf: &'a mut [u8; 256]) -> Option<&'a str> {
    const PREFIX: &[u8] = b"__hs_typed__";
    if PREFIX.len() + key.len() <= buf.len() {
        buf[..PREFIX.len()].copy_from_slice(PREFIX);
        buf[PREFIX.len()..PREFIX.len() + key.len()].copy_from_slice(key.as_bytes());
        std::str::from_utf8(&buf[..PREFIX.len() + key.len()]).ok()
    } else {
        None
    }
}

pub(crate) fn get_meta_string<'a>(
    metadata: &'a std::collections::HashMap<String, String>,
    key: &str,
) -> Option<std::borrow::Cow<'a, str>> {
    if let Some(v) = metadata.get(key) {
        return Some(std::borrow::Cow::Borrowed(v.as_str()));
    }
    let mut buf = [0u8; 256];
    let raw_typed = if let Some(k) = get_typed_key(key, &mut buf) {
        metadata.get(k)
    } else {
        metadata.get(&format!("__hs_typed__{key}"))
    }?;

    #[derive(serde::Deserialize)]
    #[serde(untagged)]
    enum ShadowPayload<'b> {
        Str(std::borrow::Cow<'b, str>),
        Int(i64),
        Float(f64),
        Bool(bool),
    }
    #[derive(serde::Deserialize)]
    struct ShadowObj<'b> {
        #[serde(borrow)]
        v: ShadowPayload<'b>,
    }

    if let Ok(shadow) = serde_json::from_str::<ShadowObj>(raw_typed) {
        return match shadow.v {
            ShadowPayload::Str(s) => Some(s),
            ShadowPayload::Int(i) => Some(std::borrow::Cow::Owned(i.to_string())),
            ShadowPayload::Float(f) => Some(std::borrow::Cow::Owned(f.to_string())),
            ShadowPayload::Bool(b) => Some(std::borrow::Cow::Owned(b.to_string())),
        };
    }
    None
}

pub(crate) fn get_meta_numeric(
    metadata: &std::collections::HashMap<String, String>,
    key: &str,
) -> Option<f64> {
    if let Some(v) = metadata.get(key) {
        if let Ok(num) = v.parse::<f64>() {
            return Some(num);
        }
    }
    let mut buf = [0u8; 256];
    let raw_typed = if let Some(k) = get_typed_key(key, &mut buf) {
        metadata.get(k)
    } else {
        metadata.get(&format!("__hs_typed__{key}"))
    }?;

    #[derive(serde::Deserialize)]
    struct ShadowNumeric {
        v: f64,
    }
    serde_json::from_str::<ShadowNumeric>(raw_typed)
        .ok()
        .map(|s| s.v)
}
