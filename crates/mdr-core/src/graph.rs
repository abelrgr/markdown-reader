//! The graph of a folder's notes: which link to which, and where to draw each.

use crate::links::LinkIndex;
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    /// The file, or `None` for a note that is linked but does not exist.
    pub path: Option<PathBuf>,
    pub name: String,
    pub tags: Vec<String>,
    /// How many notes link to it.
    pub backlinks: usize,
    pub outgoing: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Graph {
    pub nodes: Vec<Node>,
    /// Pairs of node indexes, each once, smaller index first.
    pub edges: Vec<(usize, usize)>,
}

impl Graph {
    pub fn build(index: &LinkIndex, files: &[PathBuf]) -> Graph {
        let mut nodes: Vec<Node> = files
            .iter()
            .map(|f| Node {
                path: Some(f.clone()),
                name: index.titles.get(f).cloned().unwrap_or_else(|| stem(f)),
                tags: index.tags.get(f).cloned().unwrap_or_default(),
                backlinks: 0,
                outgoing: 0,
            })
            .collect();
        let at: HashMap<PathBuf, usize> = files
            .iter()
            .enumerate()
            .map(|(i, f)| (f.clone(), i))
            .collect();
        let mut missing: BTreeMap<String, usize> = BTreeMap::new();
        let mut edges: BTreeSet<(usize, usize)> = BTreeSet::new();
        let mut directed: BTreeSet<(usize, usize)> = BTreeSet::new();
        for (from, links) in &index.outgoing {
            let Some(&a) = at.get(from) else { continue };
            for l in links {
                let b = match &l.target {
                    Some(t) => match at.get(t) {
                        Some(&b) => b,
                        None => continue,
                    },
                    None => *missing
                        .entry(crate::links::key(&l.name))
                        .or_insert_with(|| {
                            nodes.push(Node {
                                path: None,
                                name: l.name.clone(),
                                tags: Vec::new(),
                                backlinks: 0,
                                outgoing: 0,
                            });
                            nodes.len() - 1
                        }),
                };
                if a == b || !directed.insert((a, b)) {
                    continue;
                }
                nodes[a].outgoing += 1;
                nodes[b].backlinks += 1;
                edges.insert((a.min(b), a.max(b)));
            }
        }
        Graph {
            nodes,
            edges: edges.into_iter().collect(),
        }
    }

    /// The nodes within `depth` links of `center`.
    pub fn around(&self, center: usize, depth: usize) -> BTreeSet<usize> {
        let mut seen = BTreeSet::from([center]);
        let mut queue = VecDeque::from([(center, 0)]);
        while let Some((n, d)) = queue.pop_front() {
            if d == depth {
                continue;
            }
            for &(a, b) in &self.edges {
                let other = if a == n {
                    b
                } else if b == n {
                    a
                } else {
                    continue;
                };
                if seen.insert(other) {
                    queue.push_back((other, d + 1));
                }
            }
        }
        seen
    }

    pub fn neighbours(&self, n: usize) -> Vec<usize> {
        self.edges
            .iter()
            .filter_map(|&(a, b)| {
                if a == n {
                    Some(b)
                } else if b == n {
                    Some(a)
                } else {
                    None
                }
            })
            .collect()
    }
}

fn stem(p: &std::path::Path) -> String {
    p.file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Positions in the unit square for `n` nodes joined by `edges` (a force-directed layout, the same
/// every time for the same input).
pub fn layout(n: usize, edges: &[(usize, usize)]) -> Vec<(f32, f32)> {
    if n == 0 {
        return Vec::new();
    }
    if n == 1 {
        return vec![(0.5, 0.5)];
    }
    let mut pos: Vec<(f32, f32)> = (0..n)
        .map(|i| {
            let a = i as f32 * 2.399_963; // golden angle: an even spread to start from
            let r = 0.45 * ((i as f32 + 0.5) / n as f32).sqrt();
            (0.5 + r * a.cos(), 0.5 + r * a.sin())
        })
        .collect();
    let k = (1.0 / n as f32).sqrt() * 0.75;
    let mut temp = 0.1f32;
    for _ in 0..300 {
        let mut disp = vec![(0.0f32, 0.0f32); n];
        for i in 0..n {
            for j in (i + 1)..n {
                let dx = pos[i].0 - pos[j].0;
                let dy = pos[i].1 - pos[j].1;
                let d = (dx * dx + dy * dy).sqrt().max(0.001);
                let f = k * k / d;
                disp[i].0 += dx / d * f;
                disp[i].1 += dy / d * f;
                disp[j].0 -= dx / d * f;
                disp[j].1 -= dy / d * f;
            }
        }
        for &(a, b) in edges {
            let dx = pos[a].0 - pos[b].0;
            let dy = pos[a].1 - pos[b].1;
            let d = (dx * dx + dy * dy).sqrt().max(0.001);
            let f = d * d / k;
            disp[a].0 -= dx / d * f;
            disp[a].1 -= dy / d * f;
            disp[b].0 += dx / d * f;
            disp[b].1 += dy / d * f;
        }
        for i in 0..n {
            // A gentle pull to the middle keeps unconnected notes on the page.
            disp[i].0 += (0.5 - pos[i].0) * 0.08;
            disp[i].1 += (0.5 - pos[i].1) * 0.08;
            let len = (disp[i].0 * disp[i].0 + disp[i].1 * disp[i].1)
                .sqrt()
                .max(0.0001);
            let step = len.min(temp);
            pos[i].0 += disp[i].0 / len * step;
            pos[i].1 += disp[i].1 / len * step;
        }
        temp *= 0.985;
    }
    // Fit into the square with a margin.
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for &(x, y) in &pos {
        x0 = x0.min(x);
        y0 = y0.min(y);
        x1 = x1.max(x);
        y1 = y1.max(y);
    }
    let w = (x1 - x0).max(0.001);
    let h = (y1 - y0).max(0.001);
    pos.iter()
        .map(|&(x, y)| (0.08 + 0.84 * (x - x0) / w, 0.08 + 0.84 * (y - y0) / h))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_nodes_edges_and_missing_notes() {
        let d = tempfile::tempdir().unwrap();
        let a = d.path().join("a.md");
        let b = d.path().join("b.md");
        let c = d.path().join("c.md");
        std::fs::write(
            &a,
            "---\ntags: [x, y]\n---\n# Alpha\n\n[[B]] [[Ghost]] [[B]]\n",
        )
        .unwrap();
        std::fs::write(&b, "[[A]]\n").unwrap();
        std::fs::write(&c, "alone\n").unwrap();
        let files = vec![a.clone(), b.clone(), c.clone()];
        let idx = LinkIndex::build(&files);
        let g = Graph::build(&idx, &files);
        assert_eq!(g.nodes.len(), 4);
        assert_eq!(g.nodes[0].name, "Alpha");
        assert_eq!(g.nodes[0].tags, ["x", "y"]);
        assert_eq!(g.nodes[1].backlinks, 1);
        assert!(g.nodes[3].path.is_none());
        assert_eq!(g.edges, vec![(0, 1), (0, 3)]);
        assert_eq!(g.around(1, 1), BTreeSet::from([0, 1]));
        assert_eq!(g.around(1, 2), BTreeSet::from([0, 1, 3]));
        let pos = layout(g.nodes.len(), &g.edges);
        assert!(
            pos.iter()
                .all(|&(x, y)| (0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y))
        );
        assert_eq!(pos, layout(g.nodes.len(), &g.edges), "the same every time");
    }
}
