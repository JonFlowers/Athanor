use super::{Artefact, Diagnostic, Inventory};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use yaml_rust2::{Yaml, yaml::Hash};

// Declaration order matches the required byte ordering of the wire names.
#[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
enum Kind {
    DependsOn,
    Parent,
    RelatesTo,
}

pub(super) struct Link {
    kind: Kind,
    target: Option<String>,
    index: Option<usize>,
}

pub(super) fn links(fields: &Hash) -> Vec<Link> {
    let mut links = Vec::new();
    for (key, kind) in [
        ("depends_on", Kind::DependsOn),
        ("parent", Kind::Parent),
        ("relates_to", Kind::RelatesTo),
    ] {
        let Some(value) = fields.get(&Yaml::String(key.into())) else {
            continue;
        };
        let mut add = |value: &Yaml, index| {
            let target = value
                .as_str()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned);
            links.push(Link {
                kind,
                index: if target.is_none() { index } else { None },
                target,
            });
        };
        if kind == Kind::Parent {
            add(value, None);
        } else if let Some(items) = value.as_vec() {
            for (i, item) in items.iter().enumerate() {
                add(item, Some(i));
            }
        } else {
            links.push(Link {
                kind,
                target: None,
                index: None,
            });
        }
    }
    links
}

#[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Serialize)]
struct Edge<'a> {
    source: &'a str,
    kind: Kind,
    target: &'a str,
}

#[derive(Eq, PartialEq, Ord, PartialOrd, Serialize)]
struct Problem<'a> {
    source: &'a str,
    kind: Kind,
    target: Option<&'a str>,
    code: &'static str,
    index: Option<usize>,
}

#[derive(Serialize)]
pub(super) struct Model<'a> {
    artefacts: &'a [Artefact],
    relationships: BTreeSet<Edge<'a>>,
    diagnostics: &'a [Diagnostic],
    relationship_diagnostics: BTreeSet<Problem<'a>>,
}

impl Model<'_> {
    pub(super) fn is_complete(&self) -> bool {
        self.diagnostics.is_empty() && self.relationship_diagnostics.is_empty()
    }
}

pub(super) fn resolve(inventory: &Inventory) -> Model<'_> {
    let mut model = Model {
        artefacts: &inventory.artefacts,
        relationships: BTreeSet::new(),
        diagnostics: &inventory.diagnostics,
        relationship_diagnostics: BTreeSet::new(),
    };
    // Index only unique, valid documents. Every borrowed ID lives as long as the inventory.
    let positions: BTreeMap<_, _> = inventory
        .artefacts
        .iter()
        .enumerate()
        .map(|(i, entry)| (entry.id.as_str(), i))
        .collect();
    for entry in &inventory.artefacts {
        let source = entry.id.as_str();
        for link in &entry.links {
            let kind = link.kind;
            let target = link.target.as_deref();
            let code = match target {
                None => "invalid_relationship",
                Some(id) if id == source => "self_reference",
                Some(id) if !positions.contains_key(id) => "unresolved_reference",
                Some(id) => {
                    model.relationships.insert(Edge {
                        source,
                        kind,
                        target: id,
                    });
                    continue;
                }
            };
            model.relationship_diagnostics.insert(Problem {
                source,
                kind,
                target,
                code,
                index: link.index,
            });
        }
    }
    for (kind, code) in [
        (Kind::Parent, "parent_cycle"),
        (Kind::DependsOn, "dependency_cycle"),
    ] {
        let edges = model.relationships.iter().filter(|e| e.kind == kind);
        let groups = components(
            positions.len(),
            edges
                .clone()
                .map(|e| (positions[e.source], positions[e.target])),
        );
        // The return path exists exactly when the endpoints share a component.
        for edge in edges {
            if groups[positions[edge.source]] == groups[positions[edge.target]] {
                model.relationship_diagnostics.insert(Problem {
                    source: edge.source,
                    kind,
                    target: Some(edge.target),
                    code,
                    index: None,
                });
            }
        }
    }
    model
}

// Iterative Kosaraju traversal. A work item holds the vertex and its remaining
// neighbours, so a long chain uses heap storage instead of the call stack.
fn components(count: usize, edges: impl Iterator<Item = (usize, usize)>) -> Vec<usize> {
    let mut forward = vec![Vec::new(); count];
    let mut reverse = vec![Vec::new(); count];
    for (from, to) in edges {
        forward[from].push(to);
        reverse[to].push(from);
    }
    let mut visited = vec![false; count];
    let mut order = Vec::with_capacity(count);
    for root in 0..count {
        if visited[root] {
            continue;
        }
        visited[root] = true;
        let mut stack = vec![(root, forward[root].iter())];
        while let Some((node, children)) = stack.last_mut() {
            if let Some(&child) = children.next() {
                if !visited[child] {
                    visited[child] = true;
                    stack.push((child, forward[child].iter()));
                }
            } else {
                order.push(*node);
                stack.pop();
            }
        }
    }
    // Process the transpose in decreasing finish order, one component per root.
    let mut group = vec![count; count];
    for root in order.into_iter().rev() {
        if group[root] != count {
            continue;
        }
        group[root] = root;
        let mut stack = vec![root];
        while let Some(node) = stack.pop() {
            for &parent in &reverse[node] {
                if group[parent] == count {
                    group[parent] = root;
                    stack.push(parent);
                }
            }
        }
    }
    group
}

#[cfg(test)]
mod tests {
    use super::components;

    #[test]
    fn components_match_mutual_reachability_on_four_vertices() {
        // Compare against transitive closure, independent of DFS ordering.
        let pairs: Vec<_> = (0..4)
            .flat_map(|a| (0..4).map(move |b| (a, b)))
            .filter(|(a, b)| a != b)
            .collect();
        for mask in 0..(1 << pairs.len()) {
            let mut reach = [[false; 4]; 4];
            let edges = pairs.iter().enumerate().filter_map(|(i, &(a, b))| {
                reach[a][b] = mask & (1 << i) != 0;
                reach[a][b].then_some((a, b))
            });
            let groups = components(4, edges);
            for via in 0..4 {
                for a in 0..4 {
                    for b in 0..4 {
                        reach[a][b] |= reach[a][via] && reach[via][b];
                    }
                }
            }
            for &(a, b) in &pairs {
                assert_eq!(
                    groups[a] == groups[b],
                    reach[a][b] && reach[b][a],
                    "graph {mask}, pair {a} and {b}"
                );
            }
        }
    }
}
