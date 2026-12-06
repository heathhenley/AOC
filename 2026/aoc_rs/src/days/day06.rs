use std::{
    collections::{HashMap, HashSet, VecDeque},
};

fn to_graph(s: &str) -> HashMap<i32, HashSet<i32>> {
    let mut graph: HashMap<i32, HashSet<i32>> = HashMap::new();
    s.trim().lines().for_each(|line| {
        let (id, rest) = line.trim().split_once("-").expect("expected '-' in line");
        let id = id.parse().unwrap();
        let connected: HashSet<i32> = rest.split(",").map(|c| c.parse().unwrap()).collect();
        // make reverse connections
        for &cid in connected.iter() {
            graph.entry(cid).or_default().insert(id);
        }
        graph.insert(id, connected);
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

pub fn part1(s: &str) -> String {
    let graph = to_graph(s);
    // going to try based on this: https://mathworld.wolfram.com/GraphCenter.html
    // from old fashioned google search
    // - need to compute the distance between each pair of nodes - max distance
    //   for a given node to any other is the eccentricity
    // - center node should have min eccentricity
    // - actually can probably just bfs from each node and take longest distance found?
    let mut max_dists: Vec<(i32, i32)> = graph.keys().map(|&id| {
      (id, max_dist_bfs(&graph, id)) 
    }).collect();
    max_dists.sort_by_key(|&(_, d)| d );
    return format!("Part 1: {}", max_dists[0].0);
}

pub fn part2(_: &str) -> String {
    return format!("Part 2: {}", 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p1_ex1() {
        assert_eq!(
            part1(
                "
            7-8
            6-9,8
            1-4,6
            5-7,6,2
            9-2,4
            3-1
            8-3"
            ),
            "Part 1: 6"
        );
    }

    #[test]
    fn p2_ex1() {
        assert_eq!(part2(""), "Part 2: 0");
    }
}
