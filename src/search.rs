//! Shortest-path search over implicit graphs.
//!
//! Nodes are described by closures, so any `Eq + Hash + Clone` type works as a node:
//! grid positions, tuples, whole multi-robot states, ...

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::hash::Hash;
use std::ops::Add;

/// A* search. Returns the path from `start` to the first node satisfying `success`
/// (both ends included) and its total cost, or `None` if no such node is reachable.
///
/// - `successors(node)` yields `(next, step_cost)` pairs. Costs must be non-negative.
/// - `heuristic(node)` estimates the remaining cost. It must never overestimate,
///   or the result may not be optimal. `|_| 0` gives Dijkstra (see [`dijkstra`]).
pub fn astar<N, C, I>(
    start: &N,
    mut successors: impl FnMut(&N) -> I,
    mut heuristic: impl FnMut(&N) -> C,
    mut success: impl FnMut(&N) -> bool,
) -> Option<(Vec<N>, C)>
where
    N: Eq + Hash + Clone,
    C: Copy + Ord + Default + Add<Output = C>,
    I: IntoIterator<Item = (N, C)>,
{
    // Nodes are interned into `nodes`, so the heap holds only indices (N needs no `Ord`).
    let mut nodes = vec![start.clone()];
    let mut index = HashMap::from([(start.clone(), 0usize)]);
    let mut best = vec![(usize::MAX, C::default())]; // (parent index, cost so far)
    let mut heap = BinaryHeap::from([(Reverse(heuristic(start)), C::default(), 0usize)]);

    while let Some((_, cost, i)) = heap.pop() {
        if cost > best[i].1 {
            continue; // stale: a cheaper route to this node was found after queuing
        }
        if success(&nodes[i]) {
            let mut path = Vec::new();
            let mut j = i;
            while j != usize::MAX {
                path.push(nodes[j].clone());
                j = best[j].0;
            }
            path.reverse();
            return Some((path, cost));
        }
        for (next, step) in successors(&nodes[i]) {
            let new_cost = cost + step;
            let j = match index.get(&next) {
                Some(&j) if best[j].1 <= new_cost => continue,
                Some(&j) => {
                    best[j] = (i, new_cost);
                    j
                }
                None => {
                    let j = nodes.len();
                    index.insert(next.clone(), j);
                    nodes.push(next);
                    best.push((i, new_cost));
                    j
                }
            };
            heap.push((Reverse(new_cost + heuristic(&nodes[j])), new_cost, j));
        }
    }
    None
}

/// Dijkstra: [`astar`] without a heuristic.
pub fn dijkstra<N, C, I>(
    start: &N,
    successors: impl FnMut(&N) -> I,
    success: impl FnMut(&N) -> bool,
) -> Option<(Vec<N>, C)>
where
    N: Eq + Hash + Clone,
    C: Copy + Ord + Default + Add<Output = C>,
    I: IntoIterator<Item = (N, C)>,
{
    astar(start, successors, |_| C::default(), success)
}

/// Dijkstra from `start` to every reachable node. Returns the lowest cost of each,
/// `start` included at cost zero. Use when many goals share one start.
pub fn distances<N, C, I>(start: &N, mut successors: impl FnMut(&N) -> I) -> HashMap<N, C>
where
    N: Eq + Hash + Clone,
    C: Copy + Ord + Default + Add<Output = C>,
    I: IntoIterator<Item = (N, C)>,
{
    let mut nodes = vec![start.clone()];
    let mut index = HashMap::from([(start.clone(), 0usize)]);
    let mut best = vec![C::default()];
    let mut heap = BinaryHeap::from([(Reverse(C::default()), 0usize)]);

    while let Some((Reverse(cost), i)) = heap.pop() {
        if cost > best[i] {
            continue;
        }
        for (next, step) in successors(&nodes[i]) {
            let new_cost = cost + step;
            let j = match index.get(&next) {
                Some(&j) if best[j] <= new_cost => continue,
                Some(&j) => {
                    best[j] = new_cost;
                    j
                }
                None => {
                    let j = nodes.len();
                    index.insert(next.clone(), j);
                    nodes.push(next);
                    best.push(new_cost);
                    j
                }
            };
            heap.push((Reverse(new_cost), j));
        }
    }
    nodes.into_iter().zip(best).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // 0 -1-> 1 -1-> 3, and 0 -5-> 3 directly; 2 is a dead end.
    fn edges(n: &u32) -> Vec<(u32, u32)> {
        match n {
            0 => vec![(1, 1), (3, 5), (2, 1)],
            1 => vec![(3, 1)],
            _ => vec![],
        }
    }

    #[test]
    fn dijkstra_prefers_cheaper_longer_path() {
        assert_eq!(dijkstra(&0, edges, |&n| n == 3), Some((vec![0, 1, 3], 2)));
    }

    #[test]
    fn unreachable_goal_is_none() {
        assert_eq!(dijkstra(&0, edges, |&n| n == 9), None);
    }

    #[test]
    fn distances_to_all_reachable() {
        let d = distances(&0, edges);
        assert_eq!(d, HashMap::from([(0, 0), (1, 1), (2, 1), (3, 2)]));
    }

    #[test]
    fn start_can_be_goal() {
        assert_eq!(dijkstra(&0, edges, |&n| n == 0), Some((vec![0], 0)));
    }

    #[test]
    fn astar_on_grid_with_manhattan_heuristic() {
        // 5x5 open grid, (0,0) to (4,4).
        let goal = (4i32, 4i32);
        let (path, cost) = astar(
            &(0i32, 0i32),
            |&(x, y)| {
                [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .into_iter()
                    .map(move |(dx, dy)| ((x + dx, y + dy), 1))
                    .filter(|&((x, y), _)| (0..5).contains(&x) && (0..5).contains(&y))
            },
            |&(x, y)| (goal.0 - x).abs() + (goal.1 - y).abs(),
            |&n| n == goal,
        )
        .unwrap();
        assert_eq!(cost, 8);
        assert_eq!(path.len(), 9);
    }
}
