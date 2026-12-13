#![allow(dead_code)]

use hashbrown::HashMap;
use std::{
    collections::VecDeque,
    fmt::Display,
    marker::PhantomData,
    sync::{Arc, Mutex},
};

use crate::vector2::{Numerical, Vector2};

pub type NodeRef<T> = Arc<Mutex<Node<T>>>;

pub trait NodeValue: Display {
    fn node_key(&self) -> String;
}

#[derive(Debug)]
pub struct Node<T: NodeValue> {
    name: String,
    pub value: T,
}

impl<T: NodeValue> Node<T> {
    pub fn new_ref(value: T) -> NodeRef<T> {
        let name = value.node_key();

        Arc::new(Mutex::new(Self { name, value }))
    }

    pub fn get_name(value: &NodeRef<T>) -> String {
        let value = value.lock().unwrap();
        value.name.clone()
    }
}

#[derive(Clone)]
pub struct Edge<T: NodeValue> {
    origin_name: String,
    destination_name: String,

    origin: NodeRef<T>,
    destination: NodeRef<T>,
}

impl<T: NodeValue> Edge<T> {
    pub fn new(from: &NodeRef<T>, to: &NodeRef<T>) -> Edge<T> {
        Edge {
            origin_name: Node::get_name(from),
            origin: Arc::clone(from),
            destination_name: Node::get_name(to),
            destination: Arc::clone(to),
        }
    }

    pub fn get_origin(&self) -> std::sync::MutexGuard<'_, Node<T>> {
        self.origin.lock().unwrap()
    }

    pub fn get_destination(&self) -> std::sync::MutexGuard<'_, Node<T>> {
        self.destination.lock().unwrap()
    }
}

pub struct Graph<T: NodeValue> {
    pub nodes: HashMap<String, NodeRef<T>>,
    pub edges: HashMap<String, Vec<Edge<T>>>,
}

impl<T: NodeValue> Graph<T> {
    pub fn new() -> Self {
        Self {
            nodes: HashMap::new(),
            edges: HashMap::new(),
        }
    }

    pub fn add_node(&mut self, node_value: T) {
        let node_key = node_value.node_key();
        let node_ref = Node::new_ref(node_value);

        self.nodes.insert(node_key, node_ref);
    }

    pub fn add_edge(&mut self, from: &T, to: &T) -> Result<(), ()> {
        let Some(from_node) = self.nodes.get(&from.node_key()) else {
            return Err(());
        };
        let Some(to_node) = self.nodes.get(&to.node_key()) else {
            return Err(());
        };

        let edge = Edge::new(from_node, to_node);
        self.edges
            .entry(edge.origin_name.clone())
            .or_insert(Vec::new())
            .push(edge);
        Ok(())
    }

    fn get_neighbor_names<F>(&self, node: &String, mut is_edge_walkable: F) -> Vec<String>
    where
        F: FnMut(&Edge<T>) -> bool,
    {
        if let Some(edge) = self.edges.get(node) {
            edge.iter()
                .filter_map(|edge| {
                    if !is_edge_walkable(edge) {
                        None
                    } else {
                        Some(edge.destination_name.clone())
                    }
                })
                .collect()
        } else {
            Vec::default()
        }
    }
}

/// A graph that the search algorithms in this module can traverse.
///
/// Implementors expose a node's neighbours as [`NodeRef`]s and may override
/// [`SearchGraph::get_cost`] for weighted graphs (it defaults to 1). [`Graph`]
/// implements this directly, while [`ClosureSearch`] and [`GraphSearch`] adapt
/// closure-based and customised views.
pub trait SearchGraph<T: NodeValue> {
    /// The neighbours reachable from `node`.
    fn get_neighbors(&mut self, node: &NodeRef<T>) -> Vec<NodeRef<T>>;

    /// Cost of moving from `from` to `to`. Defaults to 1.
    fn get_cost(&mut self, _from: &NodeRef<T>, _to: &NodeRef<T>) -> usize {
        1
    }
}

impl<T: NodeValue> SearchGraph<T> for Graph<T> {
    fn get_neighbors(&mut self, node: &NodeRef<T>) -> Vec<NodeRef<T>> {
        let node_name = Node::get_name(node);

        self.get_neighbor_names(&node_name, |_| true)
            .into_iter()
            .filter_map(|neighbor_name| self.nodes.get(&neighbor_name).cloned())
            .collect()
    }
}

/// Adapter that lets plain closures implement [`SearchGraph`], for state spaces
/// generated on the fly.
pub struct ClosureSearch<T, N, C> {
    get_neighbors: N,
    get_cost: C,
    _marker: PhantomData<T>,
}

impl<T, N, C> ClosureSearch<T, N, C> {
    pub fn new(get_neighbors: N, get_cost: C) -> Self {
        Self {
            get_neighbors,
            get_cost,
            _marker: PhantomData,
        }
    }
}

impl<T, N, C> SearchGraph<T> for ClosureSearch<T, N, C>
where
    T: NodeValue + Clone,
    N: FnMut(&T) -> Vec<T>,
    C: FnMut(&NodeRef<T>, &NodeRef<T>) -> usize,
{
    fn get_neighbors(&mut self, node: &NodeRef<T>) -> Vec<NodeRef<T>> {
        let value = node.lock().unwrap().value.clone();

        (self.get_neighbors)(&value)
            .into_iter()
            .map(|neighbor| Node::new_ref(neighbor))
            .collect()
    }

    fn get_cost(&mut self, from: &NodeRef<T>, to: &NodeRef<T>) -> usize {
        (self.get_cost)(from, to)
    }
}

/// Adapter that runs a search over a prebuilt [`Graph`] while letting the
/// caller filter edges and weigh them with closures.
pub struct GraphSearch<'a, T: NodeValue, F, C> {
    graph: &'a Graph<T>,
    is_edge_walkable: F,
    get_cost: C,
}

impl<'a, T: NodeValue, F, C> GraphSearch<'a, T, F, C>
where
    F: FnMut(&Edge<T>) -> bool,
    C: FnMut(&NodeRef<T>, &NodeRef<T>) -> usize,
{
    pub fn new(graph: &'a Graph<T>, is_edge_walkable: F, get_cost: C) -> Self {
        Self {
            graph,
            is_edge_walkable,
            get_cost,
        }
    }
}

impl<'a, T: NodeValue, F, C> SearchGraph<T> for GraphSearch<'a, T, F, C>
where
    F: FnMut(&Edge<T>) -> bool,
    C: FnMut(&NodeRef<T>, &NodeRef<T>) -> usize,
{
    fn get_neighbors(&mut self, node: &NodeRef<T>) -> Vec<NodeRef<T>> {
        let node_name = Node::get_name(node);

        self.graph
            .get_neighbor_names(&node_name, &mut self.is_edge_walkable)
            .into_iter()
            .filter_map(|neighbor_name| self.graph.nodes.get(&neighbor_name).cloned())
            .collect()
    }

    fn get_cost(&mut self, from: &NodeRef<T>, to: &NodeRef<T>) -> usize {
        (self.get_cost)(from, to)
    }
}

pub fn count_paths<T: NodeValue>(graph: &Graph<T>, start: &T, goal: &T) -> u128 {
    let start_name = &start.node_key();
    let goal_name = &goal.node_key();

    if !graph.nodes.contains_key(start_name) || !graph.nodes.contains_key(goal_name) {
        return 0;
    }

    // Build indegree map for all nodes present in graph.nodes
    let mut indegree: HashMap<String, usize> = HashMap::new();
    for key in graph.nodes.keys() {
        indegree.insert(key.clone(), 0);
    }

    // For every edge, increment indegree of destination
    for (_origin, edges) in graph.edges.iter() {
        for edge in edges {
            let dest = edge.destination_name.clone();
            // if the dest isn't already in nodes, we still count it (defensive)
            indegree.entry(dest).or_insert(0);
            *indegree.get_mut(&edge.destination_name).unwrap() += 1;
        }
    }

    // Kahn's algorithm: collect nodes with indegree 0
    let mut q: VecDeque<String> = VecDeque::new();
    for (node, &deg) in indegree.iter() {
        if deg == 0 {
            q.push_back(node.clone());
        }
    }

    // topo order
    let mut topo: Vec<String> = Vec::new();
    let mut indeg = indegree.clone();
    while let Some(u) = q.pop_front() {
        topo.push(u.clone());
        if let Some(edges) = graph.edges.get(&u) {
            for edge in edges {
                let v = &edge.destination_name;
                if let Some(d) = indeg.get_mut(v) {
                    *d -= 1;
                    if *d == 0 {
                        q.push_back(v.clone());
                    }
                }
            }
        }
    }

    // If topo doesn't include all nodes, the graph is not a DAG (cycle or missing nodes).
    // For safety, we continue but only process nodes present in topo.
    // If there are cycles, the DP semantic here is undefined for counting all simple paths;
    if topo.is_empty() {
        return 0;
    }

    // DP: ways[u] = number of paths start -> u
    let mut ways: HashMap<String, u128> = HashMap::new();
    ways.insert(start_name.to_string(), 1);

    // Iterate through topo order
    for u in topo.into_iter() {
        let count_u = *ways.get(&u).unwrap_or(&0);
        if count_u == 0 {
            continue;
        }
        // iterate neighbors
        let neighbors = graph.get_neighbor_names(&u, |_edge| true);
        for v in neighbors {
            *ways.entry(v).or_insert(0) += count_u;
        }
    }

    *ways.get(goal_name).unwrap_or(&0)
}

pub fn count_paths_through_a_then_b<T: NodeValue>(
    graph: &Graph<T>,
    start: &T,
    goal: &T,
    a: &T,
    b: &T,
) -> u128 {
    let s_b = count_paths(graph, start, a);
    if s_b == 0 {
        return 0;
    }
    let b_a = count_paths(graph, a, b);
    if b_a == 0 {
        return 0;
    }
    let a_t = count_paths(graph, b, goal);
    if a_t == 0 {
        return 0;
    }
    s_b.saturating_mul(b_a).saturating_mul(a_t)
}

pub mod bfs {
    use std::collections::VecDeque;

    use super::{Node, NodeRef, NodeValue, SearchGraph};

    pub fn get_paths<T, S>(
        start: &T,
        goal: &T,
        max_cost: usize,
        graph: &mut S,
    ) -> Vec<Vec<NodeRef<T>>>
    where
        T: NodeValue + Clone,
        S: SearchGraph<T>,
    {
        let goal_name = goal.node_key();
        let start_ref = Node::new_ref(start.clone());

        let mut paths = Vec::new();
        // Paths are tracked excluding the start node, mirroring dijkstra.
        let mut visit = VecDeque::from([(start_ref, Vec::new())]);

        while let Some((node, visited)) = visit.pop_back() {
            let node_name = Node::get_name(&node);

            if node_name == goal_name {
                paths.push(visited);
                continue;
            }

            if visited.len() >= max_cost {
                continue;
            }

            for neighbor in graph.get_neighbors(&node) {
                let neighbor_name = Node::get_name(&neighbor);
                if neighbor_name == node_name
                    || visited
                        .iter()
                        .any(|node| Node::get_name(node) == neighbor_name)
                {
                    continue;
                }

                let mut next_visited = visited.clone();
                next_visited.push(neighbor.clone());
                visit.push_back((neighbor, next_visited));
            }
        }

        paths
    }
}

pub mod dijkstra {
    use hashbrown::HashMap;
    use std::{cmp::Ordering, collections::BTreeSet};

    use super::{Node, NodeRef, NodeValue, SearchGraph};

    #[derive(Debug)]
    struct DistanceNode(String, usize);

    impl Ord for DistanceNode {
        fn cmp(&self, other: &Self) -> std::cmp::Ordering {
            let distance_cmp = self.1.cmp(&other.1);
            match distance_cmp {
                Ordering::Equal => self.0.cmp(&other.0),
                _ => distance_cmp,
            }
        }
    }

    impl PartialOrd for DistanceNode {
        fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
            Some(self.cmp(other))
        }
    }

    impl PartialEq for DistanceNode {
        fn eq(&self, other: &Self) -> bool {
            self.0 == other.0
        }
    }

    impl Eq for DistanceNode {}

    pub fn get_path<T, S>(start: &T, goal: &T, graph: &mut S) -> Option<Vec<(NodeRef<T>, usize)>>
    where
        T: NodeValue + Clone,
        S: SearchGraph<T>,
    {
        let goal_name = goal.node_key();
        let start_ref = Node::new_ref(start.clone());
        let start_name = Node::get_name(&start_ref);

        let mut distances: HashMap<String, usize> = HashMap::from([(start_name.clone(), 0)]);
        let mut previous: HashMap<String, Option<String>> =
            HashMap::from([(start_name.clone(), None)]);
        let mut values: HashMap<String, NodeRef<T>> =
            HashMap::from([(start_name.clone(), start_ref)]);

        let mut visit = BTreeSet::from([DistanceNode(start_name, 0)]);

        while let Some(DistanceNode(current_node, current_distance)) = visit.pop_first() {
            // Lazily drop stale entries left behind by a cheaper relaxation.
            if current_distance > *distances.get(&current_node).unwrap() {
                continue;
            }

            if current_node == goal_name {
                let mut current_node = goal_name;
                let mut path: Vec<(NodeRef<T>, usize)> =
                    vec![(values.get(&current_node).unwrap().clone(), current_distance)];
                while let Some(previous_node) = previous.get(&current_node).unwrap() {
                    path.push((
                        values.get(previous_node).unwrap().clone(),
                        *distances.get(previous_node).unwrap(),
                    ));
                    current_node = previous_node.clone();
                }

                path.reverse();

                return Some(path[1..].to_vec());
            }

            let current_ref = values.get(&current_node).unwrap().clone();
            for neighbor in graph.get_neighbors(&current_ref) {
                let neighbor_name = Node::get_name(&neighbor);
                let new_distance = current_distance + graph.get_cost(&current_ref, &neighbor);
                let neighbors_distance =
                    distances.entry(neighbor_name.clone()).or_insert(usize::MAX);

                if new_distance < *neighbors_distance {
                    *neighbors_distance = new_distance;
                    *previous.entry(neighbor_name.clone()).or_insert(None) =
                        Some(current_node.clone());
                    values
                        .entry(neighbor_name.clone())
                        .or_insert(neighbor.clone());

                    let node = DistanceNode(neighbor_name, *neighbors_distance);
                    visit.insert(node);
                }
            }
        }
        None
    }

    pub fn get_path_lengths<T, S>(start: &T, goal: &T, max_cost: usize, graph: &mut S) -> Vec<usize>
    where
        T: NodeValue + Clone,
        S: SearchGraph<T>,
    {
        let goal_name = goal.node_key();
        let start_ref = Node::new_ref(start.clone());
        let start_name = Node::get_name(&start_ref);

        let mut distances: HashMap<String, usize> = HashMap::from([(start_name.clone(), 0)]);
        let mut values: HashMap<String, NodeRef<T>> =
            HashMap::from([(start_name.clone(), start_ref)]);

        let mut visit = BTreeSet::from([DistanceNode(start_name, 0)]);
        let mut lengths = Vec::new();

        while let Some(DistanceNode(current_node, current_distance)) = visit.pop_first() {
            if current_distance > *distances.get(&current_node).unwrap() {
                continue;
            }

            if current_node == goal_name {
                lengths.push(current_distance);
                continue;
            }
            if current_distance > max_cost {
                continue;
            }

            let current_ref = values.get(&current_node).unwrap().clone();
            for neighbor in graph.get_neighbors(&current_ref) {
                let neighbor_name = Node::get_name(&neighbor);
                let new_distance = current_distance + graph.get_cost(&current_ref, &neighbor);
                let neighbors_distance =
                    distances.entry(neighbor_name.clone()).or_insert(usize::MAX);

                if new_distance < *neighbors_distance {
                    *neighbors_distance = new_distance;
                    values
                        .entry(neighbor_name.clone())
                        .or_insert(neighbor.clone());

                    let node = DistanceNode(neighbor_name, *neighbors_distance);
                    visit.insert(node);
                }
            }
        }
        lengths
    }
}

pub mod astar {
    use hashbrown::HashMap;
    use std::{cmp::Ordering, collections::BTreeSet};

    use super::{Node, NodeRef, NodeValue, SearchGraph};

    /// Open-set entry ordered by the estimated total cost `f` (lower first),
    /// then by the larger `g` (further from the start / closer to the goal)
    /// and finally by key so that the ordering is total.
    #[derive(Debug)]
    struct OpenNode(String, usize, usize);

    impl Ord for OpenNode {
        fn cmp(&self, other: &Self) -> Ordering {
            match self.1.cmp(&other.1) {
                Ordering::Equal => match other.2.cmp(&self.2) {
                    Ordering::Equal => self.0.cmp(&other.0),
                    ordering => ordering,
                },
                ordering => ordering,
            }
        }
    }

    impl PartialOrd for OpenNode {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            Some(self.cmp(other))
        }
    }

    impl PartialEq for OpenNode {
        fn eq(&self, other: &Self) -> bool {
            self.cmp(other) == Ordering::Equal
        }
    }

    impl Eq for OpenNode {}

    /// Generic A* search over any [`SearchGraph`].
    ///
    /// `heuristic` must be admissible (never overestimate the remaining cost)
    /// for the returned path to be the cheapest one. The returned path excludes
    /// the start node, matching [`super::dijkstra::get_path`].
    pub fn get_path<T, S, H>(
        start: &T,
        goal: &T,
        search: &mut S,
        mut heuristic: H,
    ) -> Option<Vec<(NodeRef<T>, usize)>>
    where
        T: NodeValue + Clone,
        S: SearchGraph<T>,
        H: FnMut(&T) -> usize,
    {
        let goal_name = goal.node_key();
        let start_ref = Node::new_ref(start.clone());
        let start_name = Node::get_name(&start_ref);

        let mut values: HashMap<String, NodeRef<T>> =
            HashMap::from([(start_name.clone(), start_ref)]);
        let mut distances: HashMap<String, usize> = HashMap::from([(start_name.clone(), 0)]);
        let mut previous: HashMap<String, Option<String>> =
            HashMap::from([(start_name.clone(), None)]);

        let mut visit = BTreeSet::from([OpenNode(start_name.clone(), heuristic(start), 0)]);

        while let Some(OpenNode(current_node, _estimate, current_distance)) = visit.pop_first() {
            // Lazily drop stale entries left behind by a cheaper relaxation.
            if current_distance > *distances.get(&current_node).unwrap() {
                continue;
            }

            if current_node == goal_name {
                let mut path: Vec<(NodeRef<T>, usize)> = Vec::new();
                let mut cursor = Some(current_node);
                let mut distance = current_distance;
                while let Some(node) = cursor {
                    path.push((values.get(&node).unwrap().clone(), distance));
                    cursor = previous.get(&node).cloned().flatten();
                    if let Some(previous_node) = &cursor {
                        distance = *distances.get(previous_node).unwrap();
                    }
                }

                path.reverse();
                // Drop the start node to match dijkstra::get_path.
                path.remove(0);
                return Some(path);
            }

            let current_ref = values.get(&current_node).unwrap().clone();
            for neighbor in search.get_neighbors(&current_ref) {
                let neighbor_name = Node::get_name(&neighbor);
                let new_distance = current_distance + search.get_cost(&current_ref, &neighbor);
                let known_distance = distances.entry(neighbor_name.clone()).or_insert(usize::MAX);

                if new_distance < *known_distance {
                    *known_distance = new_distance;
                    previous.insert(neighbor_name.clone(), Some(current_node.clone()));
                    values
                        .entry(neighbor_name.clone())
                        .or_insert(neighbor.clone());

                    let estimate = new_distance + {
                        let neighbor = neighbor.lock().unwrap();
                        heuristic(&neighbor.value)
                    };
                    visit.insert(OpenNode(neighbor_name, estimate, new_distance));
                }
            }
        }

        None
    }
}

impl<T> NodeValue for Vector2<T>
where
    T: Numerical,
{
    fn node_key(&self) -> String {
        self.to_string()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use crate::vector2::Vector2;

    use super::{astar::get_path, ClosureSearch, Graph, GraphSearch, Node, NodeRef, NodeValue};

    const DIRECTIONS: [(isize, isize); 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];

    // Two routes from (0, 0) to (3, 0): straight along y = 0 (length 3) or via
    // y = 1 (length 5). A* must return the straight one.
    fn detour_grid() -> (HashSet<Vector2<isize>>, Vector2<isize>, Vector2<isize>) {
        let walkable = [(0, 0), (1, 0), (2, 0), (3, 0), (1, 1), (2, 1)]
            .into_iter()
            .map(|(x, y)| Vector2(x, y))
            .collect();

        (walkable, (0, 0).into(), (3, 0).into())
    }

    fn heuristic(goal: Vector2<isize>) -> impl FnMut(&Vector2<isize>) -> usize {
        move |node| node.distance_manhattan(&goal) as usize
    }

    fn unit_cost() -> impl FnMut(&NodeRef<Vector2<isize>>, &NodeRef<Vector2<isize>>) -> usize {
        |_, _| 1
    }

    #[test]
    fn dijkstra_returns_none_when_no_path_exists() {
        // start cluster {(0,0),(1,0)} and goal cluster {(3,0),(4,0)} disconnected.
        let walkable = [(0, 0), (1, 0), (3, 0), (4, 0)]
            .into_iter()
            .map(|(x, y)| Vector2(x, y))
            .collect::<HashSet<_>>();
        let start: Vector2<isize> = (0, 0).into();
        let goal: Vector2<isize> = (4, 0).into();

        let mut search = ClosureSearch::new(
            |node: &Vector2<isize>| {
                DIRECTIONS
                    .iter()
                    .map(|direction| Vector2(node.0 + direction.0, node.1 + direction.1))
                    .filter(|candidate| walkable.contains(candidate))
                    .collect::<Vec<_>>()
            },
            unit_cost(),
        );

        let result = super::dijkstra::get_path(&start, &goal, &mut search);
        assert!(result.is_none(), "expected no path, got {:?}", result);
    }

    #[test]
    fn astar_over_closures_finds_the_shortest_path() {
        let (walkable, start, goal) = detour_grid();

        let mut search = ClosureSearch::new(
            |node: &Vector2<isize>| {
                DIRECTIONS
                    .iter()
                    .map(|direction| Vector2(node.0 + direction.0, node.1 + direction.1))
                    .filter(|candidate| walkable.contains(candidate))
                    .collect()
            },
            unit_cost(),
        );

        let path = get_path(&start, &goal, &mut search, heuristic(goal)).expect("a path exists");

        assert_eq!(path.len(), 3);
        assert_eq!(Node::get_name(&path.last().unwrap().0), goal.node_key());
        assert_eq!(path.last().unwrap().1, 3);
    }

    #[test]
    fn astar_over_a_prebuilt_graph_finds_the_shortest_path() {
        let (walkable, start, goal) = detour_grid();

        let mut graph: Graph<Vector2<isize>> = Graph::new();
        for cell in walkable.iter() {
            graph.add_node(*cell);
        }
        for cell in walkable.iter() {
            for direction in DIRECTIONS.iter() {
                let neighbor = Vector2(cell.0 + direction.0, cell.1 + direction.1);
                if walkable.contains(&neighbor) {
                    graph.add_edge(cell, &neighbor).unwrap();
                }
            }
        }

        let mut search = GraphSearch::new(&graph, |_| true, unit_cost());

        let path = get_path(&start, &goal, &mut search, heuristic(goal)).expect("a path exists");

        assert_eq!(path.len(), 3);
        assert_eq!(Node::get_name(&path.last().unwrap().0), goal.node_key());
    }
}
