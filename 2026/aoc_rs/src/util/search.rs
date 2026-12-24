use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::hash::Hash;
use std::ops::ControlFlow;

pub fn dfs<N, T, I>(
    start: N,
    mut neighbors: impl FnMut(&N) -> I,
    mut visit: impl FnMut(&N, usize) -> ControlFlow<T>,
) -> Option<T>
where
    N: Eq + Hash + Clone,
    I: IntoIterator<Item = N>,
{
    let mut stack = Vec::new();
    let mut visited = HashSet::new();
    stack.push((start.clone(), 0usize));
    visited.insert(start.clone());
    while let Some((node, depth)) = stack.pop() {
        match visit(&node, depth) {
            ControlFlow::Break(result) => return Some(result),
            ControlFlow::Continue(()) => {
                for neighbor in neighbors(&node) {
                    if visited.insert(neighbor.clone()) {
                        stack.push((neighbor, depth + 1));
                    }
                }
            }
        }
    }
    None
}

// todo merge with dfs and add order arg
pub fn bfs<N, T, I>(
    start: N,
    mut neighbors: impl FnMut(&N) -> I,
    mut visit: impl FnMut(&N, usize) -> ControlFlow<T>,
) -> Option<T>
where
    N: Eq + Hash + Clone,
    I: IntoIterator<Item = N>,
{
    let mut q = VecDeque::new();
    let mut visited = HashSet::new();
    q.push_front((start.clone(), 0usize));
    visited.insert(start.clone());
    while let Some((node, depth)) = q.pop_back() {
        match visit(&node, depth) {
            ControlFlow::Break(result) => return Some(result),
            ControlFlow::Continue(()) => {
                for neighbor in neighbors(&node) {
                    if visited.insert(neighbor.clone()) {
                        q.push_front((neighbor, depth + 1));
                    }
                }
            }
        }
    }
    None
}

pub fn astar<N, T, I>(
    start: N,
    mut neighbors: impl FnMut(&N) -> I,
    mut visit: impl FnMut(&N, usize) -> ControlFlow<T>,
    mut heuristic: impl FnMut(&N) -> usize,
) -> Option<T>
where
    N: Eq + Hash + Clone + Ord,
    I: IntoIterator<Item = N>,
{
    let mut q = BinaryHeap::new();
    let mut dist = HashMap::new();

    q.push(Reverse((heuristic(&start), Reverse(0usize), start.clone())));
    dist.insert(start, 0usize);

    while let Some(Reverse((_, Reverse(cost), node))) = q.pop() {
        if cost > dist[&node] {
            continue;
        }

        match visit(&node, cost) {
            ControlFlow::Break(result) => return Some(result),
            ControlFlow::Continue(()) => {
                for neighbor in neighbors(&node) {
                    let new_cost = cost + 1;

                    if new_cost < *dist.get(&neighbor).unwrap_or(&usize::MAX) {
                        dist.insert(neighbor.clone(), new_cost);
                        let priority = new_cost + heuristic(&neighbor);
                        q.push(Reverse((priority, Reverse(new_cost), neighbor)));
                    }
                }
            }
        }
    }
    None
}


// TODO: merge with above (that one should use this one iwth cost 1)
pub fn astar_weighted<N, T, I>(
    start: N,
    mut neighbors: impl FnMut(&N) -> I,
    mut visit: impl FnMut(&N, usize) -> ControlFlow<T>,
    mut heuristic: impl FnMut(&N) -> usize,
) -> Option<T>
where
    N: Eq + Hash + Clone + Ord,
    I: IntoIterator<Item = (N, usize)>,
{
    let mut q = BinaryHeap::new();
    let mut dist = HashMap::new();

    q.push(Reverse((heuristic(&start), Reverse(0usize), start.clone())));
    dist.insert(start, 0usize);

    while let Some(Reverse((_, Reverse(cost), node))) = q.pop() {
        if cost > dist[&node] {
            continue;
        }

        match visit(&node, cost) {
            ControlFlow::Break(result) => return Some(result),
            ControlFlow::Continue(()) => {
                for (neighbor, edge_cost) in neighbors(&node) {
                    let new_cost = cost + edge_cost;

                    if new_cost < *dist.get(&neighbor).unwrap_or(&usize::MAX) {
                        dist.insert(neighbor.clone(), new_cost);
                        let priority = new_cost + heuristic(&neighbor);
                        q.push(Reverse((priority, Reverse(new_cost), neighbor)));
                    }
                }
            }
        }
    }
    None
}