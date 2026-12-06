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

fn dist_bfs(graph: &HashMap<i32, HashSet<i32>>, start: i32, end: i32) -> Option<i32> {
    let mut seen = HashSet::new();
    let mut queue = VecDeque::new();
    queue.push_back((start, 0));
    seen.insert(start);
    while !queue.is_empty() {
        let (node, depth) = queue.pop_front().unwrap();
        if node == end {
            return Some(depth);
        }
        for &neighbor in &graph[&node] {
            if seen.insert(neighbor) {
                queue.push_back((neighbor, depth + 1));
            }
        }
    }
    None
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

fn search(start_g: (i32, i32), depth_target: i32) -> HashSet<(i32, i32)> {
    // we want to find all the coords that are exactly depth from start
    let mut seen = HashSet::new();
    let mut queue = VecDeque::new();
    let mut results = HashSet::new();
    queue.push_back((start_g, 0));
    seen.insert(start_g);
    while !queue.is_empty() {
        let (node, depth) = queue.pop_front().unwrap();
        if depth == depth_target {
            results.insert(node);
            continue;
        }
        for (dx, dy) in [(0, 1), (1, 0), (-1, 0), (0, -1)] {
            let (x, y) = (node.0 + dx, node.1 + dy);
            if seen.insert((x, y)) {
                queue.push_back(((x, y), depth + 1));
            }
        }
    }
    results
}

fn possible_spots(
    graph: &HashMap<i32, HashSet<i32>>,
    coords: &[(i32, i32)],
    target: i32,
) -> HashSet<(i32, i32)> {
    let d1 = dist_bfs(&graph, 1, target).unwrap();
    let d2 = dist_bfs(&graph, 2, target).unwrap();
    let d3 = dist_bfs(&graph, 3, target).unwrap();
    // all the possible grid coords that satifisy that distance
    let valid1 = search(coords[0], d1);
    let valid2 = search(coords[1], d2);
    let valid3 = search(coords[2], d3);
    let res: HashSet<_> = valid1.intersection(&valid2).copied().collect();
    res.intersection(&valid3).copied().collect()
}

fn part2_internal(s: &str, coords: &[(i32, i32)], target: i32) -> String {
    let graph = to_graph(s);

    let res = possible_spots(&graph, coords, target);
    println!("{res:?}");

    let mut result = HashSet::new();

    // gross but I solved first time around but just visually inspecting this output 🤷‍♂️
    // and...looking at it more i literally just got lucky as there are still multiple
    // that pass the neighbor checks (have a valid grid pos for all neighbors the right dist
    // from all anchors).. tbd going to fix
    for &(x, y) in res.iter() {
        let grid_neighbors =
            HashSet::from([(0, 1), (1, 0), (-1, 0), (0, -1)].map(|(dx, dy)| (x + dx, y + dy)));

        // get set for targets neighbors, and see if any grid neighbors fit
        let mut ok = true;
        println!("check: ({x},{y})");
        for &neighbor in &graph[&target] {
            let possible = possible_spots(&graph, coords, neighbor);
            if grid_neighbors.is_disjoint(&possible) {
                ok = false;
                break;
            }
            let g: HashSet<_> = possible.intersection(&grid_neighbors).collect();
            println!("  neighbor: {neighbor}, {g:?}");
        }
        if ok {
            result.insert((x, y));
        }
    }

    println!("{result:?}");

    if result.len() == 0 {
        panic!("No solution found");
    }
    if result.len() > 1 {
        panic!("Found multiple coords that meet the contraints");
    }
    let r = result.iter().next().unwrap();

    return format!("Part 2: {},{}", r.0, r.1);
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
