use std::collections::{HashMap, HashSet, VecDeque};

fn to_graph(s: &str) -> HashMap<i32, HashSet<i32>> {
    let mut graph: HashMap<i32, HashSet<i32>> = HashMap::new();
    s.trim().lines().for_each(|line| {
        let (id, rest) = line.trim().split_once("-").expect("expected '-' in line");
        let id = id.parse().unwrap();
        let connected: HashSet<i32> = rest.split(",").map(|c| c.parse().unwrap()).collect();
        for &cid in connected.iter() {
            graph.entry(id).or_default().insert(cid);
            // make reverse connections
            graph.entry(cid).or_default().insert(id);
        }
    });
    graph
}

fn max_dist_bfs(graph: &HashMap<i32, HashSet<i32>>, start: i32) -> i32 {
    let mut seen = HashSet::new();
    let mut queue = VecDeque::new();
    queue.push_back((start, 0));
    seen.insert(start);
    let mut max_depth = 0;

    while !queue.is_empty() {
        let (node, depth) = queue.pop_front().unwrap();
        max_depth = max_depth.max(depth);
        for &neighbor in &graph[&node] {
            if seen.insert(neighbor) {
                queue.push_back((neighbor, depth + 1));
            }
        }
    }
    max_depth
}

fn all_dists(graph: &HashMap<i32, HashSet<i32>>, start: i32) -> HashMap<i32, i32> {
    let mut seen = HashSet::new();
    let mut queue = VecDeque::new();
    queue.push_back((start, 0));
    seen.insert(start);
    let mut dists = HashMap::new();

    while !queue.is_empty() {
        let (node, depth) = queue.pop_front().unwrap();
        dists.insert(node, depth);
        for &neighbor in &graph[&node] {
            if seen.insert(neighbor) {
                queue.push_back((neighbor, depth + 1));
            }
        }
    }
    dists
}

pub fn part1(s: &str) -> String {
    let graph = to_graph(s);
    let id = graph
        .keys()
        .map(|&id| (id, max_dist_bfs(&graph, id)))
        .min_by_key(|&(_, d)| d)
        .unwrap()
        .0;
    return format!("Part 1: {}", id);
}

fn search((x, y): (i32, i32), depth_target: i32) -> HashSet<(i32, i32)> {
    let mut results = HashSet::new();
    for dx in -depth_target..=depth_target {
        let dy = depth_target - dx.abs();
        results.insert((x + dx, y + dy));
        results.insert((x + dx, y - dy));
    }
    results
}

fn manhattan((x1, y1): (i32, i32), (x2, y2): (i32, i32)) -> i32 {
    (x1 - x2).abs() + (y1 - y2).abs()
}

fn possible_spots(
    d1: &HashMap<i32, i32>,
    d2: &HashMap<i32, i32>,
    d3: &HashMap<i32, i32>,
    coords: &[(i32, i32)],
    target: i32,
) -> HashSet<(i32, i32)> {
    let d1 = d1[&target];
    let d2 = d2[&target];
    let d3 = d3[&target];
    // all the possible grid coords that satifisy that distance
    let valid1 = search(coords[0], d1);
    let valid2 = search(coords[1], d2);
    let valid3 = search(coords[2], d3);
    let res: HashSet<_> = valid1.intersection(&valid2).copied().collect();
    res.intersection(&valid3).copied().collect()
}

fn all_possible_spots(
    d1: &HashMap<i32, i32>,
    d2: &HashMap<i32, i32>,
    d3: &HashMap<i32, i32>,
    coords: &[(i32, i32)],
) -> HashMap<i32, HashSet<(i32, i32)>> {
    let mut results = HashMap::new();
    for &id in d1.keys() {
        results.insert(id, possible_spots(d1, d2, d3, coords, id));
    }
    results
}

fn valid_pos(
    id: i32,
    trial_pos: (i32, i32),
    graph: &HashMap<i32, HashSet<i32>>,
    candidates: &HashMap<i32, HashSet<(i32, i32)>>,
) -> bool {
    // all graph neighbors need to have an option in cand pos
    graph[&id].iter().all(|neighbor| {
        candidates[neighbor]
            .iter()
            .any(|&p| manhattan(trial_pos, p) == 1)
    })
}

fn part2_internal(s: &str, coords: &[(i32, i32)], target: i32) -> String {
    let graph = to_graph(s);
    // dists to all nodes from anchors
    let d1 = all_dists(&graph, 1);
    let d2 = all_dists(&graph, 2);
    let d3 = all_dists(&graph, 3);
    // all possible grid spotes for all grids
    let mut candidates = all_possible_spots(&d1, &d2, &d3, coords);

    loop {
        let before = candidates.values().filter(|ps| ps.len() == 1).count();
        // eliminate invalid positions
        for &id in graph.keys() {
            // trim
            let valid_pos: HashSet<_> = candidates[&id]
                .iter()
                .copied()
                .filter(|&p| valid_pos(id, p, &graph, &candidates))
                .collect();
            candidates.insert(id, valid_pos);
        }
        let after = candidates.values().filter(|ps| ps.len() == 1).count();

        if before == after {
            break;
        }
    }
    if candidates[&target].len() > 1 {
        let c = &candidates[&target];
        println!("target candidates: {c:?}");
        panic!("not enough info to target actual position");
    }
    let res = candidates[&target].iter().next().unwrap();
    return format!("Part 2: {},{}", res.0, res.1);
}

pub fn part2(s: &str) -> String {
    let coords = vec![(47, 30), (29, 59), (56, 35)];
    return part2_internal(s, &coords, 2026);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX: &str = "
    7-8
    6-9,8
    1-4,6
    5-7,6,2
    9-2,4
    3-1
    8-3";

    #[test]
    fn p1_ex1() {
        assert_eq!(part1(EX), "Part 1: 6");
    }

    #[test]
    fn p2_ex1() {
        let coords = vec![(11, 20), (10, 22), (12, 20)];
        assert_eq!(part2_internal(EX, &coords, 7), "Part 2: 12,22");
    }
}
