//! RAMG-CORE — Runtime Adaptive Memory Graph.
//!
//! Manages the in-memory knowledge graph for AUTARCH OS.
//! All data is RAM-resident — Zero-Trace compliant.

use std::collections::HashMap;

pub struct RamgCore {
    nodes: HashMap<String, RamgNode>,
    edges: Vec<RamgEdge>,
}

#[derive(Debug, Clone)]
pub struct RamgNode {
    pub id: String,
    pub label: String,
    pub data: serde_json::Value,
    pub namespace: String,
}

#[derive(Debug, Clone)]
pub struct RamgEdge {
    pub from: String,
    pub to: String,
    pub relation: String,
}

impl RamgCore {
    pub fn new() -> Self {
        Self { nodes: HashMap::new(), edges: Vec::new() }
    }

    pub fn add_node(&mut self, node: RamgNode) {
        self.nodes.insert(node.id.clone(), node);
    }

    pub fn add_edge(&mut self, from: &str, to: &str, relation: &str) {
        self.edges.push(RamgEdge {
            from: from.to_string(),
            to: to.to_string(),
            relation: relation.to_string(),
        });
    }

    pub fn get_node(&self, id: &str) -> Option<&RamgNode> {
        self.nodes.get(id)
    }

    pub fn neighbors(&self, id: &str) -> Vec<&RamgNode> {
        self.edges.iter()
            .filter(|e| e.from == id)
            .filter_map(|e| self.nodes.get(&e.to))
            .collect()
    }
}

impl Default for RamgCore {
    fn default() -> Self { Self::new() }
}
