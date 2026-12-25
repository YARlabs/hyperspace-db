//! Matroid Intersection Reranker for balanced multi-facet retrieval.
//!
//! Enforces simultaneous cardinality caps across two orthogonal partition
//! matroids (e.g., source/thread cap and scope/category cap) while maximizing
//! total relevance score using Edmonds' augmenting-path algorithm.

use std::collections::{HashMap, VecDeque};

/// Candidate item evaluated by [`weighted_matroid_partition_select`].
#[derive(Debug, Clone)]
pub struct MatroidCandidate {
    pub index: usize,
    pub score: f64,
    pub group_a: String,
    pub group_b: String,
}

/// Selects up to `limit` candidates maximizing total `score` subject to:
/// - at most `cap_a` items sharing the same `group_a`
/// - at most `cap_b` items sharing the same `group_b`
///
/// Returns the selected `MatroidCandidate::index` values sorted by descending `score`
/// (ties by ascending `index`). Candidates with a non-finite score are never selected.
pub fn weighted_matroid_partition_select(
    candidates: &[MatroidCandidate],
    cap_a: usize,
    cap_b: usize,
    limit: usize,
) -> Vec<usize> {
    let mut intern_a: HashMap<&str, u32> = HashMap::new();
    let mut intern_b: HashMap<&str, u32> = HashMap::new();
    let n = candidates.len();
    let (mut ga, mut gb, mut scores) = (
        Vec::with_capacity(n),
        Vec::with_capacity(n),
        Vec::with_capacity(n),
    );
    for c in candidates {
        let next_a = intern_a.len() as u32;
        ga.push(*intern_a.entry(c.group_a.as_str()).or_insert(next_a));
        let next_b = intern_b.len() as u32;
        gb.push(*intern_b.entry(c.group_b.as_str()).or_insert(next_b));
        scores.push(c.score);
    }
    let mut chosen = matroid_partition_select_ids(&scores, &ga, &gb, cap_a, cap_b, limit);
    chosen.sort_by(|&x, &y| {
        scores[y]
            .partial_cmp(&scores[x])
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| candidates[x].index.cmp(&candidates[y].index))
    });
    chosen.into_iter().map(|p| candidates[p].index).collect()
}

/// Allocation-light core of [`weighted_matroid_partition_select`] over pre-interned group ids.
///
/// `scores`, `group_a` and `group_b` are parallel slices; group ids should be dense (`0..k`).
/// Returns selected positions sorted by descending score (ties by ascending position).
///
/// Weighted matroid intersection of two partition matroids: each step augments along a
/// max-weight (then min-hop) path in the exchange graph, which is generated on the fly
/// instead of being materialised. Relaxations are bounded, so floating-point noise can
/// never make the path search loop forever.
#[allow(clippy::too_many_lines)] // one augmenting-path loop; splitting it would obscure the algorithm
pub fn matroid_partition_select_ids(
    scores: &[f64],
    group_a: &[u32],
    group_b: &[u32],
    cap_a: usize,
    cap_b: usize,
    limit: usize,
) -> Vec<usize> {
    let n = scores.len().min(group_a.len()).min(group_b.len());
    if n == 0 || limit == 0 || cap_a == 0 || cap_b == 0 {
        return Vec::new();
    }
    let na = group_a[..n]
        .iter()
        .copied()
        .max()
        .map_or(0, |m| m as usize + 1);
    let nb = group_b[..n]
        .iter()
        .copied()
        .max()
        .map_or(0, |m| m as usize + 1);
    let mut count_a = vec![0usize; na];
    let mut count_b = vec![0usize; nb];
    let mut in_set = vec![false; n];
    let eligible: Vec<usize> = (0..n).filter(|&i| scores[i].is_finite()).collect();

    // Node ids: candidates 0..n, src = n, sink = n + 1.
    let (src, sink) = (n, n + 1);
    let v = n + 2;
    let mut dist = vec![f64::NEG_INFINITY; v];
    let mut hops = vec![usize::MAX; v];
    let mut parent = vec![usize::MAX; v];
    let mut in_queue = vec![false; v];
    let mut queue: VecDeque<usize> = VecDeque::with_capacity(v);
    let mut members: Vec<usize> = Vec::with_capacity(limit.min(n));
    let mut outside: Vec<usize> = Vec::with_capacity(eligible.len());

    for _step in 0..limit.min(eligible.len()) {
        members.clear();
        outside.clear();
        for &i in &eligible {
            if in_set[i] {
                members.push(i);
            } else {
                outside.push(i);
            }
        }
        dist.fill(f64::NEG_INFINITY);
        hops.fill(usize::MAX);
        parent.fill(usize::MAX);
        in_queue.fill(false);
        queue.clear();
        dist[src] = 0.0;
        hops[src] = 0;
        queue.push_back(src);
        in_queue[src] = true;

        // Upper bound on relaxations: Bellman-Ford needs at most |V| rounds over |E| edges.
        let edge_bound = (members.len() + 1) * (outside.len() + 1) * 2 + outside.len();
        let mut budget = v.saturating_mul(edge_bound).max(64);

        let relax = |u: usize,
                     w: usize,
                     wt: f64,
                     dist: &mut Vec<f64>,
                     hops: &mut Vec<usize>,
                     parent: &mut Vec<usize>,
                     in_queue: &mut Vec<bool>,
                     queue: &mut VecDeque<usize>| {
            let nd = dist[u] + wt;
            let nh = hops[u] + 1;
            if nd > dist[w] + 1e-12 || ((nd - dist[w]).abs() <= 1e-12 && nh < hops[w]) {
                dist[w] = nd;
                hops[w] = nh;
                parent[w] = u;
                if !in_queue[w] {
                    queue.push_back(w);
                    in_queue[w] = true;
                }
            }
        };

        while let Some(u) = queue.pop_front() {
            in_queue[u] = false;
            if budget == 0 {
                break;
            }
            budget -= 1;
            if u == src {
                for &j in &outside {
                    if count_a[group_a[j] as usize] < cap_a {
                        relax(
                            u,
                            j,
                            scores[j],
                            &mut dist,
                            &mut hops,
                            &mut parent,
                            &mut in_queue,
                            &mut queue,
                        );
                    }
                }
            } else if u == sink {
                // The sink has no outgoing edges.
            } else if in_set[u] {
                // u in S -> j not in S when S - u + j is independent in matroid A.
                for &j in &outside {
                    if count_a[group_a[j] as usize] < cap_a || group_a[u] == group_a[j] {
                        relax(
                            u,
                            j,
                            scores[j],
                            &mut dist,
                            &mut hops,
                            &mut parent,
                            &mut in_queue,
                            &mut queue,
                        );
                    }
                }
            } else {
                // u not in S -> i in S when S - i + u is independent in matroid B.
                let free_b = count_b[group_b[u] as usize] < cap_b;
                for &i in &members {
                    if free_b || group_b[i] == group_b[u] {
                        relax(
                            u,
                            i,
                            -scores[i],
                            &mut dist,
                            &mut hops,
                            &mut parent,
                            &mut in_queue,
                            &mut queue,
                        );
                    }
                }
                if free_b {
                    relax(
                        u,
                        sink,
                        0.0,
                        &mut dist,
                        &mut hops,
                        &mut parent,
                        &mut in_queue,
                        &mut queue,
                    );
                }
            }
        }

        if parent[sink] == usize::MAX {
            break;
        }
        let mut cur = parent[sink];
        let mut guard = 0usize;
        while cur != src && cur != usize::MAX && guard <= v {
            let (a, b) = (group_a[cur] as usize, group_b[cur] as usize);
            if in_set[cur] {
                count_a[a] -= 1;
                count_b[b] -= 1;
            } else {
                count_a[a] += 1;
                count_b[b] += 1;
            }
            in_set[cur] = !in_set[cur];
            cur = parent[cur];
            guard += 1;
        }
    }

    let mut chosen: Vec<usize> = (0..n).filter(|&i| in_set[i]).collect();
    chosen.sort_by(|&x, &y| {
        scores[y]
            .partial_cmp(&scores[x])
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| x.cmp(&y))
    });
    chosen
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_and_zero_caps() {
        assert!(weighted_matroid_partition_select(&[], 2, 2, 5).is_empty());
        let c = vec![MatroidCandidate {
            index: 0,
            score: 1.0,
            group_a: "a".to_string(),
            group_b: "b".to_string(),
        }];
        assert!(weighted_matroid_partition_select(&c, 0, 2, 5).is_empty());
        assert!(weighted_matroid_partition_select(&c, 2, 2, 0).is_empty());
    }

    #[test]
    fn test_balanced_partition_intersection() {
        let mut cands = Vec::new();
        for i in 0..6 {
            cands.push(MatroidCandidate {
                index: i,
                score: 1.0 - (i as f64) * 0.01,
                group_a: "thread_1".to_string(),
                group_b: "thread".to_string(),
            });
        }
        cands.push(MatroidCandidate {
            index: 6,
            score: 0.70,
            group_a: "org_1".to_string(),
            group_b: "org".to_string(),
        });
        cands.push(MatroidCandidate {
            index: 7,
            score: 0.68,
            group_a: "org_2".to_string(),
            group_b: "org".to_string(),
        });
        cands.push(MatroidCandidate {
            index: 8,
            score: 0.65,
            group_a: "ent_1".to_string(),
            group_b: "entity".to_string(),
        });
        cands.push(MatroidCandidate {
            index: 9,
            score: 0.64,
            group_a: "ent_2".to_string(),
            group_b: "entity".to_string(),
        });

        let selected = weighted_matroid_partition_select(&cands, 2, 2, 6);
        assert_eq!(selected.len(), 6);
        let thread_cnt = selected.iter().filter(|&&idx| idx < 6).count();
        assert_eq!(thread_cnt, 2);
        assert!(selected.contains(&6));
        assert!(selected.contains(&7));
        assert!(selected.contains(&8));
        assert!(selected.contains(&9));
    }

    fn lcg(seed: &mut u64) -> u64 {
        *seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        *seed >> 33
    }

    fn brute_force_best(
        c: &[MatroidCandidate],
        cap_a: usize,
        cap_b: usize,
        limit: usize,
    ) -> (usize, f64) {
        let n = c.len();
        let mut best = (0usize, 0.0f64);
        for mask in 0u32..(1u32 << n) {
            let k = mask.count_ones() as usize;
            if k > limit {
                continue;
            }
            let mut ca = std::collections::HashMap::new();
            let mut cb = std::collections::HashMap::new();
            let mut ok = true;
            let mut w = 0.0;
            for i in 0..n {
                if mask & (1 << i) != 0 {
                    let a = ca.entry(&c[i].group_a).or_insert(0usize);
                    let b = cb.entry(&c[i].group_b).or_insert(0usize);
                    *a += 1;
                    *b += 1;
                    ok &= *a <= cap_a && *b <= cap_b;
                    w += c[i].score;
                }
            }
            if ok && (k > best.0 || (k == best.0 && w > best.1 + 1e-9)) {
                best = (k, w);
            }
        }
        best
    }

    /// Audit 2026-11-29 (A2): result equals the brute-force optimum (max size, then max weight).
    #[test]
    fn audit_matches_brute_force_on_random_instances() {
        let mut seed = 42u64;
        for case in 0..300 {
            let n = 4 + (lcg(&mut seed) % 9) as usize;
            let ga = 1 + (lcg(&mut seed) % 4) as usize;
            let gb = 1 + (lcg(&mut seed) % 3) as usize;
            let cands: Vec<MatroidCandidate> = (0..n)
                .map(|i| MatroidCandidate {
                    index: i,
                    score: (lcg(&mut seed) % 1000) as f64 / 1000.0,
                    group_a: format!("a{}", lcg(&mut seed) as usize % ga),
                    group_b: format!("b{}", lcg(&mut seed) as usize % gb),
                })
                .collect();
            let cap_a = 1 + (lcg(&mut seed) % 2) as usize;
            let cap_b = 1 + (lcg(&mut seed) % 3) as usize;
            let limit = 1 + (lcg(&mut seed) % n as u64) as usize;
            let got = weighted_matroid_partition_select(&cands, cap_a, cap_b, limit);
            let w: f64 = got.iter().map(|&i| cands[i].score).sum();
            let (bk, bw) = brute_force_best(&cands, cap_a, cap_b, limit);
            assert_eq!(got.len(), bk, "case {case}: size");
            assert!(
                (w - bw).abs() < 1e-9,
                "case {case}: weight {w} vs optimum {bw}"
            );
        }
    }

    /// Audit 2026-11-29 (A2): NaN scores must never be selected.
    #[test]
    fn audit_nan_scores_are_ignored() {
        let mk = |i: usize, s: f64| MatroidCandidate {
            index: i,
            score: s,
            group_a: format!("a{i}"),
            group_b: "b".into(),
        };
        let got =
            weighted_matroid_partition_select(&[mk(0, f64::NAN), mk(1, 0.5), mk(2, 0.4)], 3, 3, 3);
        assert_eq!(got, vec![1, 2]);
    }

    /// Perf probe: pool of 32 (production setting), limit 12.
    #[test]
    #[ignore = "perf probe: run with --release --ignored --nocapture"]
    fn perf_rerank_pool_32() {
        let mut seed = 7u64;
        let cands: Vec<MatroidCandidate> = (0..32)
            .map(|i| MatroidCandidate {
                index: i,
                score: (lcg(&mut seed) % 1000) as f64 / 1000.0,
                group_a: format!("thread_{}", lcg(&mut seed) % 6),
                group_b: format!("scope_{}", lcg(&mut seed) % 3),
            })
            .collect();
        let iters = 2000;
        let t = std::time::Instant::now();
        for _ in 0..iters {
            std::hint::black_box(weighted_matroid_partition_select(&cands, 4, 6, 12));
        }
        println!(
            "AUDIT_PERF rerank pool=32 limit=12 per_call_us={:.1}",
            t.elapsed().as_secs_f64() * 1e6 / iters as f64
        );
    }
}
