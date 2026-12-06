use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Default)]
struct Node {
    neighbors: HashSet<i32>,
}

#[derive(Default)]
pub struct Graph {
    nodes: HashMap<i32, Node>,
}

impl Graph {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_node(&mut self, name: i32) {
        self.nodes.entry(name).or_default();
    }

    pub fn add_edge(&mut self, first: i32, second: i32) {
        self.nodes
            .entry(first)
            .or_default()
            .neighbors
            .insert(second);
        self.nodes
            .entry(second)
            .or_default()
            .neighbors
            .insert(first);
    }

    pub fn neighbors(&self, name: i32) -> Option<&HashSet<i32>> {
        self.nodes.get(&name).map(|node| &node.neighbors)
    }

    pub fn print(&self) {
        for (node, neighbors) in &self.nodes {
            println!("Node {}: {:?}", node, neighbors.neighbors);
        }
    }

    // https://mathworld.wolfram.com/GraphCenter.html
    // https://www.megamindhub.blog/find-center-of-a-graph
    /// Returns the vertices with minimum eccentricity, or an empty vector for an empty or disconnected graph.
    pub fn center(&self) -> Vec<i32> {
        let eccentricities: Option<Vec<(i32, i32)>> = self
            .nodes
            .keys()
            .map(|&node| self.eccentricity(node).map(|ecc| (node, ecc)))
            .collect();
        let Some(eccentricities) = eccentricities else {
            return Vec::new();
        };
        let Some(min_ecc) = eccentricities.iter().map(|(_, ecc)| ecc).min().copied() else {
            return Vec::new();
        };
        eccentricities
            .into_iter()
            .filter(|(_, ecc)| *ecc == min_ecc)
            .map(|(node, _)| node)
            .collect()
    }

    fn eccentricity(&self, node: i32) -> Option<i32> {
        let mut visited: HashSet<i32> = HashSet::new();
        let mut queue: VecDeque<(i32, i32)> = VecDeque::from([(node, 0)]);
        visited.insert(node);
        let mut max_distance = 0;

        while let Some((current_node, distance)) = queue.pop_front() {
            max_distance = max_distance.max(distance);
            if let Some(neighbors) = self.neighbors(current_node) {
                for neighbor in neighbors {
                    if visited.insert(*neighbor) {
                        queue.push_back((*neighbor, distance + 1));
                    }
                }
            }
        }

        (visited.len() == self.nodes.len()).then_some(max_distance)
    }
}

#[cfg(test)]
mod tests {
    use super::Graph;
    use std::collections::HashSet;

    #[test]
    fn adding_an_edge_creates_both_nodes_and_reciprocal_neighbors() {
        let mut graph = Graph::new();
        graph.add_edge(1, 2);

        assert_eq!(graph.neighbors(1), Some(&HashSet::from([2])));
        assert_eq!(graph.neighbors(2), Some(&HashSet::from([1])));
    }

    #[test]
    fn isolated_nodes_and_missing_nodes_are_distinguished() {
        let mut graph = Graph::new();
        graph.add_node(7);

        assert_eq!(graph.neighbors(7), Some(&HashSet::new()));
        assert_eq!(graph.neighbors(8), None);
    }

    #[test]
    fn adding_a_cycle_keeps_each_neighbor_set_symmetric() {
        let mut graph = Graph::new();
        graph.add_edge(1, 2);
        graph.add_edge(2, 3);
        graph.add_edge(3, 1);

        assert_eq!(graph.neighbors(1), Some(&HashSet::from([2, 3])));
        assert_eq!(graph.neighbors(2), Some(&HashSet::from([1, 3])));
        assert_eq!(graph.neighbors(3), Some(&HashSet::from([1, 2])));
    }

    #[test]
    fn duplicate_edges_and_self_loops_are_stored_once() {
        let mut graph = Graph::new();
        graph.add_edge(1, 2);
        graph.add_edge(2, 1);
        graph.add_edge(1, 2);
        graph.add_edge(3, 3);

        assert_eq!(graph.neighbors(1), Some(&HashSet::from([2])));
        assert_eq!(graph.neighbors(2), Some(&HashSet::from([1])));
        assert_eq!(graph.neighbors(3), Some(&HashSet::from([3])));
    }

    fn graph_with_edges(edges: &[(i32, i32)]) -> Graph {
        let mut graph = Graph::new();
        for &(first, second) in edges {
            graph.add_edge(first, second);
        }
        graph
    }

    fn center_set(graph: &Graph) -> HashSet<i32> {
        graph.center().into_iter().collect()
    }

    #[test]
    fn path_graphs_have_one_or_two_centers() {
        let path_with_one_center = graph_with_edges(&[(1, 2), (2, 3), (3, 4), (4, 5)]);
        let path_with_two_centers = graph_with_edges(&[(1, 2), (2, 3), (3, 4)]);

        assert_eq!(center_set(&path_with_one_center), HashSet::from([3]));
        assert_eq!(center_set(&path_with_two_centers), HashSet::from([2, 3]));
    }

    #[test]
    fn cycle_with_a_shortcut_uses_shortest_path_distances() {
        let graph = graph_with_edges(&[(1, 2), (2, 3), (3, 4), (4, 5), (5, 1), (1, 3)]);

        assert_eq!(center_set(&graph), HashSet::from([1, 2, 3, 4, 5]));
    }

    #[test]
    fn sample_graph_has_center_six() {
        let graph = graph_with_edges(&[
            (7, 8),
            (6, 9),
            (6, 8),
            (1, 4),
            (1, 6),
            (5, 7),
            (5, 6),
            (5, 2),
            (9, 2),
            (9, 4),
            (3, 1),
            (8, 3),
        ]);

        assert_eq!(center_set(&graph), HashSet::from([6]));
    }

    #[test]
    fn isolated_node_is_its_own_center() {
        let mut graph = Graph::new();
        graph.add_node(7);

        assert_eq!(center_set(&graph), HashSet::from([7]));
    }

    #[test]
    fn empty_and_disconnected_graphs_have_no_center() {
        let empty_graph = Graph::new();
        let disconnected_graph = graph_with_edges(&[(1, 2), (3, 4)]);

        assert!(empty_graph.center().is_empty());
        assert!(disconnected_graph.center().is_empty());
    }
}
