//! Walks over the similarity graph.

use crate::{layer0, HnswIndex, NodeId};
use hyperspace_core::Metric;

impl<M: Metric> HnswIndex<M> {
    pub fn graph_neighbors(
        &self,
        node_id: NodeId,
        layer: usize,
        limit: usize,
    ) -> Result<Vec<NodeId>, String> {
        if self.nodes.get(node_id as usize).is_none() {
            return Err(format!("Node {node_id} not found"));
        }
        let mut links = layer0::Links::new();
        if !self.links_into(node_id, layer, &mut links) {
            return Err(format!("Layer {layer} is out of bounds for node {node_id}"));
        }
        let deleted = self.metadata.deleted.read();
        let out = links
            .iter()
            .copied()
            .filter(|id| *id != node_id && !deleted.contains(*id))
            .take(limit)
            .collect();
        Ok(out)
    }

    pub fn graph_traverse(
        &self,
        start_id: NodeId,
        layer: usize,
        max_depth: usize,
        max_nodes: usize,
        breadth_limit: usize,
    ) -> Result<Vec<NodeId>, String> {
        if max_nodes == 0 {
            return Ok(Vec::new());
        }
        let Some(start) = self.nodes.get(start_id as usize) else {
            return Err(format!("Start node {start_id} not found"));
        };
        if start.level() < layer {
            return Err(format!(
                "Layer {layer} is out of bounds for node {start_id}"
            ));
        }
        let deleted = self.metadata.deleted.read();
        if deleted.contains(start_id) {
            return Ok(Vec::new());
        }

        let mut queue = std::collections::VecDeque::new();
        let mut visited = std::collections::HashSet::new();
        let mut out = Vec::new();
        queue.push_back((start_id, 0usize));
        visited.insert(start_id);

        while let Some((node_id, depth)) = queue.pop_front() {
            out.push(node_id);
            if out.len() >= max_nodes {
                break;
            }
            if depth >= max_depth {
                continue;
            }
            let mut neighbors = layer0::Links::new();
            if self.links_into(node_id, layer, &mut neighbors) {
                let limit = if breadth_limit == 0 {
                    usize::MAX
                } else {
                    breadth_limit
                };
                for &next in neighbors.iter().take(limit) {
                    if deleted.contains(next) {
                        continue;
                    }
                    if visited.insert(next) {
                        queue.push_back((next, depth + 1));
                    }
                }
            }
        }
        Ok(out)
    }

    pub fn graph_connected_components(
        &self,
        layer: usize,
        min_cluster_size: usize,
        max_clusters: usize,
        max_nodes: usize,
    ) -> Vec<Vec<NodeId>> {
        if max_nodes == 0 || max_clusters == 0 {
            return Vec::new();
        }
        let nodes_count = self.nodes.count();
        let deleted = self.metadata.deleted.read();
        let scan_limit = std::cmp::min(nodes_count, max_nodes);
        let mut visited = std::collections::HashSet::new();
        let mut clusters = Vec::new();

        for node_id in 0..scan_limit as u32 {
            if deleted.contains(node_id) || !visited.insert(node_id) {
                continue;
            }
            let Some(node) = self.nodes.get(node_id as usize) else {
                continue;
            };
            if node.level() < layer {
                continue;
            }

            let mut queue = std::collections::VecDeque::from([(node_id, 0usize)]);
            let mut next_links = layer0::Links::new();
            let mut component = Vec::new();

            while let Some((curr, _)) = queue.pop_front() {
                component.push(curr);
                if component.len() >= max_nodes {
                    break;
                }
                if !self.links_into(curr, layer, &mut next_links) {
                    continue;
                }
                for &next in &next_links {
                    if deleted.contains(next) {
                        continue;
                    }
                    if visited.insert(next) {
                        queue.push_back((next, 0));
                    }
                }
            }

            if component.len() >= min_cluster_size {
                clusters.push(component);
                if clusters.len() >= max_clusters {
                    break;
                }
            }
        }

        clusters
    }
}
