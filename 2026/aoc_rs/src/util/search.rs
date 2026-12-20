use std::collections::{HashSet, VecDeque};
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
