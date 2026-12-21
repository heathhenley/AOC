use std::{
    fmt,
    ops::ControlFlow::{Break, Continue},
};

use crate::util;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Node {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl fmt::Display for Node {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let c = match self {
            Node::Crystal => "#",
            Node::Robot => "@",
            Node::Path => ".",
            Node::Shelter => "S",
        };
        write!(f, "{}", c)
    }
}

type Grid = Vec<Vec<Node>>;
type Pos = (usize, usize);

const DIRS: [(isize, isize); 4] = [(0, 1), (0, -1), (1, 0), (-1, 0)];

fn to_grid(lines: &Vec<&str>) -> Grid {
    lines
        .iter()
        .map(|row| {
            row.trim()
                .chars()
                .map(|c| match c {
                    '.' => Node::Path,
                    '#' => Node::Crystal,
                    '@' => Node::Robot,
                    'S' => Node::Shelter,
                    _ => {
                        panic!("unexpected node: {c}");
                    }
                })
                .collect()
        })
        .collect()
}

fn parse_to_grids(s: &str) -> Vec<Grid> {
    let mut grids = Vec::new();
    let mut str_g = Vec::new();
    for l in s.trim().lines() {
        let l = l.trim();
        if l.is_empty() {
            // parse and push
            grids.push(to_grid(&str_g));
            str_g = Vec::new();
            continue;
        }
        str_g.push(l);
    }
    grids.push(to_grid(&str_g));
    grids
}

fn find(grid: &Grid, node: Node) -> impl Iterator<Item = Pos> + '_ {
    grid.iter().enumerate().flat_map(move |(i, row)| {
        row.iter()
            .enumerate()
            .filter_map(move |(j, col)| (*col == node).then_some((i, j)))
    })
}

fn step(g: &Grid, (r, c): Pos, (dr, dc): (isize, isize)) -> Pos {
    match (r.checked_add_signed(dr), c.checked_add_signed(dc)) {
        (Some(nr), Some(nc)) => {
            if nr < g.len() && nc < g[0].len() && g[nr][nc] != Node::Crystal {
                return (nr, nc);
            };
            (r, c)
        }
        _ => (r, c),
    }
}

fn get_distances(g: &Grid) -> Vec<Vec<usize>> {
    let mut distances = vec![vec![usize::MAX; g[0].len()]; g.len()];
    for shelter in find(&g, Node::Shelter) {
        let visit = |&(r, c): &Pos, dist| {
            distances[r][c] = dist;
            Continue::<(), ()>(())
        };
        util::search::bfs(
            shelter,
            |&(r, c)| DIRS.map(|dir| step(g, (r, c), dir)),
            visit,
        );
    }
    distances
}

pub fn part1(s: &str) -> String {
    let grids: Vec<Grid> = parse_to_grids(s);

    let mut prod = 1;

    for g in grids.iter() {
        let distances = get_distances(&g);
        prod *= find(&g, Node::Robot)
            .map(|(r, c)| distances[r][c])
            .sum::<usize>();
    }
    return format!("Part 1: {}", prod);
}

pub fn part2(s: &str) -> String {
    let grids: Vec<Grid> = parse_to_grids(s);

    let mut prod = 1;

    for g in grids.iter() {
        // dist from s to all other points
        let distances = get_distances(&g);

        // astar metric
        let h = |robots: &Vec<Pos>| robots.iter().map(|&(r, c)| distances[r][c]).max().unwrap();

        let neighbors = |robots: &Vec<Pos>| {
            DIRS.map(|dir| {
                robots
                    .iter()
                    .map(|&pos| step(g, pos, dir))
                    .collect::<Vec<Pos>>()
            })
        };

        let visit = |robots: &Vec<Pos>, dist| {
            if robots.iter().all(|&(r, c)| g[r][c] == Node::Shelter) {
                return Break(dist);
            }
            Continue(())
        };

        let starts: Vec<Pos> = find(&g, Node::Robot).collect();
        prod *= util::search::astar(starts, neighbors, visit, h).unwrap();
    }
    return format!("Part 2: {}", prod);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX1: &str = "
    ###################
    #@#...#@....#@....#
    #.#.#.#.###.#.#####
    #...#.#.#.#.#.#...#
    #.#####.#.#.#.#.#.#
    #....S#...#S#...#S#
    ###################

    #########################
    #@..#.#@....#@..#.#@....#
    #.###.#.#####.#.#.#####.#
    #.....#.#...#.#.#.#.#...#
    #####.#.#.###.###.#.#.###
    #....S#....S#....S#....S#
    #########################

    #########################
    #@..#...#@....#.#@......#
    #.#.#.#.#.#####.#.#.#####
    #.#...#.#.#.....#.#.....#
    #.#######.#.###.#.#####.#
    #...#...#.#...#.#.#...#.#
    #.#.#.###.###.#.#.###.#.#
    #.#....S#.....#S#...#..S#
    #########################";

    #[test]
    fn p1_ex1() {
        assert_eq!(part1(EX1), "Part 1: 48384");
    }

    #[test]
    fn p2_ex1() {
        assert_eq!(part2(EX1), "Part 2: 11424");
    }
}
