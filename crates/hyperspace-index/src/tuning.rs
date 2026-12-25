//! Tuning of the search beam to a target recall.

use crate::scan::ScanMode;
use crate::{HnswIndex, NodeId};
use hyperspace_core::Metric;
use std::sync::atomic::Ordering;

/// One in `QUERY_SAMPLE_EVERY` searches is kept for beam tuning, up to `QUERY_SAMPLES`.
pub(crate) const QUERY_SAMPLE_EVERY: usize = 8;

pub(crate) const QUERY_SAMPLES: usize = 64;

/// Stored vectors averaged into one synthetic tuning query (a local centroid).
pub(crate) const TUNE_NEIGHBOURHOOD: usize = 5;

/// Real queries needed before tuning uses them instead of synthetic ones.
pub(crate) const MIN_REAL_QUERIES: usize = 16;

/// Milliseconds since the first call (monotonic, never 0).
pub(crate) fn process_millis() -> u64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    let start = *START.get_or_init(std::time::Instant::now);
    u64::try_from(start.elapsed().as_millis())
        .unwrap_or(u64::MAX)
        .max(1)
}

impl<M: Metric> HnswIndex<M> {
    /// Whether an unfiltered search should scan the whole index (see [`Self::flat_scan_limit`]).
    /// Keeps every `QUERY_SAMPLE_EVERY`-th query for beam tuning (never blocks a search).
    pub(crate) fn sample_query(&self, query: &[f64]) {
        let seen = self.queries_seen.fetch_add(1, Ordering::Relaxed);
        if !seen.is_multiple_of(QUERY_SAMPLE_EVERY) {
            return;
        }
        if let Some(mut q) = self.query_samples.try_lock() {
            if q.len() >= QUERY_SAMPLES {
                q.pop_front();
            }
            q.push_back(query.to_vec());
        }
    }

    /// Sampled real queries collected since the last tuning that used them (all sampled
    /// queries when none did), and whether enough exist to tune with.
    #[must_use]
    pub fn fresh_query_samples(&self) -> (usize, bool) {
        let seen = self.queries_seen.load(Ordering::Relaxed);
        let last = self.tuned_queries_seen.load(Ordering::Relaxed);
        let fresh = if last == usize::MAX {
            seen
        } else {
            seen.saturating_sub(last)
        };
        (
            fresh / QUERY_SAMPLE_EVERY,
            self.query_samples.lock().len() >= MIN_REAL_QUERIES,
        )
    }

    /// Milliseconds since the last [`Self::tune_ef_search`] (`u64::MAX` if never).
    #[must_use]
    pub fn millis_since_tuning(&self) -> u64 {
        match self.tuned_at_ms.load(Ordering::Relaxed) {
            0 => u64::MAX,
            t => process_millis().saturating_sub(t),
        }
    }

    /// Whether the last tuning used real (sampled) queries.
    #[must_use]
    pub fn tuned_with_real_queries(&self) -> bool {
        self.tuned_queries_seen.load(Ordering::Relaxed) != usize::MAX
    }

    /// Beam width found by the last [`Self::tune_ef_search`] (0 = never tuned).
    #[must_use]
    pub fn tuned_ef(&self) -> usize {
        self.tuned_ef.load(Ordering::Relaxed)
    }

    /// Records that the beam was evaluated at `live` nodes without a result (flat-scanned
    /// or too small), so the caller waits for growth before measuring again.
    pub fn mark_ef_tuned(&self, live: usize) {
        self.tuned_at.store(live.max(1), Ordering::Relaxed);
    }

    /// Live node count at the last [`Self::tune_ef_search`].
    #[must_use]
    pub fn tuned_at(&self) -> usize {
        self.tuned_at.load(Ordering::Relaxed)
    }

    pub(crate) fn live_count(&self) -> usize {
        let nodes = self.nodes.count().min(self.storage.count());
        let deleted = if self.metadata.has_deletions.load(Ordering::Relaxed) {
            self.metadata.deleted.read().len() as usize
        } else {
            0
        };
        nodes.saturating_sub(deleted)
    }

    /// Measures, on recent real queries (once `MIN_REAL_QUERIES` are sampled) or else on
    /// `samples` held-out-like queries (local centroids of stored vectors), which share of
    /// the exact top-`pool` (flat scan of the same codes) the graph search returns among
    /// its top-`pool` candidates, and stores the smallest beam from a fixed ladder that
    /// reaches `target`. `pool > k` models a reranked search: the true top `k` can sit
    /// anywhere in the code ranking's first `top_k × oversample`, so the graph must find
    /// that whole candidate list, not just its first `k`. A graph over more nodes
    /// needs a wider beam for the same recall, and how much depends on the data, so the
    /// beam is measured instead of guessed. Returns `None` when the index is small enough
    /// to be flat-scanned (no beam involved) or has too few nodes to sample.
    pub fn tune_ef_search(
        &self,
        k: usize,
        pool: usize,
        target: f64,
        samples: usize,
    ) -> Option<usize> {
        const LADDER: [usize; 14] = [
            16, 24, 32, 48, 64, 96, 128, 160, 192, 256, 384, 512, 768, 1024,
        ];
        let k = k.max(1);
        let pool = pool.max(k);
        let live = self.live_count();
        if live < (pool + 1) * 8 || samples == 0 {
            return None;
        }
        let probe = hyperspace_core::SearchParams {
            top_k: pool + 1,
            ef_search: LADDER[0].max(pool + 1),
            ..Default::default()
        };
        if self.flat_scan_applies(&probe) {
            return None;
        }
        let nodes = self.nodes.count().min(self.storage.count());
        let step = (nodes / samples).max(1);
        let ids: Vec<NodeId> = {
            let deleted = self.metadata.deleted.read();
            (0..nodes)
                .step_by(step)
                .map(|i| i as NodeId)
                .filter(|id| !deleted.contains(*id))
                .take(samples)
                .collect()
        };
        // Held-out-like queries: the centroid of a stored vector and its nearest stored
        // neighbours. A stored vector itself is a graph node linked to its neighbours (an
        // easy query that overstates recall); a local centroid is not a node and, on
        // diffuse clusters, approaches the cluster centre — where real queries often land
        // and where the graph is weakest.
        let nn_probe = hyperspace_core::SearchParams {
            top_k: TUNE_NEIGHBOURHOOD,
            ef_search: TUNE_NEIGHBOURHOOD,
            ..Default::default()
        };
        let real: Vec<Vec<f64>> = self.query_samples.lock().iter().cloned().collect();
        let seen_now = self.queries_seen.load(Ordering::Relaxed);
        let use_real = real.len() >= MIN_REAL_QUERIES;
        let mut queries: Vec<Vec<f64>> = if use_real {
            real
        } else {
            Vec::with_capacity(ids.len())
        };
        for id in ids.into_iter().filter(|_| !use_real) {
            let x = self.get_vector(id).coords;
            if M::validate(&x).is_err() {
                continue;
            }
            let near = self.search_impl(&x, None, &nn_probe, ScanMode::Flat);
            let mut q = x.clone();
            let mut members = 1.0;
            for r in near.iter().filter(|r| r.0 != id) {
                for (a, b) in q.iter_mut().zip(self.get_vector(r.0).coords) {
                    *a += b;
                }
                members += 1.0;
            }
            for v in &mut q {
                *v /= members;
            }
            if M::name() == "cosine" {
                let n = q.iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-12);
                for v in &mut q {
                    *v /= n;
                }
            }
            if M::validate(&q).is_ok() {
                queries.push(q);
            }
        }
        if queries.is_empty() {
            return None;
        }
        let top = |res: Vec<(NodeId, f64)>, n: usize| -> Vec<NodeId> {
            res.into_iter().map(|r| r.0).take(n).collect()
        };
        let truth: Vec<std::collections::HashSet<NodeId>> = queries
            .iter()
            .map(|q| {
                top(self.search_impl(q, None, &probe, ScanMode::Flat), pool)
                    .into_iter()
                    .collect()
            })
            .collect();
        let mut chosen = *LADDER.last().unwrap_or(&1024);
        for &ef in LADDER.iter().filter(|&&ef| ef > pool) {
            let p = hyperspace_core::SearchParams {
                ef_search: ef,
                ..probe.clone()
            };
            let (mut hit, mut total) = (0usize, 0usize);
            for (q, t) in queries.iter().zip(&truth) {
                let got = top(self.search_impl(q, None, &p, ScanMode::Graph), pool);
                hit += got.iter().filter(|x| t.contains(x)).count();
                total += t.len();
            }
            if total == 0 || hit as f64 >= target * total as f64 {
                chosen = ef;
                break;
            }
        }
        self.tuned_ef.store(chosen, Ordering::Relaxed);
        self.tuned_at.store(live, Ordering::Relaxed);
        self.tuned_at_ms.store(process_millis(), Ordering::Relaxed);
        if use_real {
            self.tuned_queries_seen.store(seen_now, Ordering::Relaxed);
        }
        Some(chosen)
    }
}
