use std::{
    fmt,
    ops::ControlFlow::{Break, Continue},
};

use crate::util;

#[derive(Debug, Clone, PartialEq)]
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

fn print_grid(g: &Grid) {
    for row in g {
        for col in row {
            print!("{col}");
        }
        println!("");
    }
}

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

fn find(grid: &Grid, node: Node) -> Vec<Pos> {
    let mut pos = Vec::new();
    for i in 0..grid.len() {
        for j in 0..grid[0].len() {
            if grid[i][j] == node {
                pos.push((i, j));
            }
        }
    }
    pos
}

pub fn part1(s: &str) -> String {
    let grids: Vec<Grid> = parse_to_grids(s);

    let mut prod = 1;

    for g in grids.iter() {
        // run a bfs for each robot?
        let neighbors = |&(r, c): &Pos| {
            [(0, 1), (0, -1), (1, 0), (-1, 0)].iter().filter_map(
                move |&(dr, dc): &(isize, isize)| {
                    let r = r.checked_add_signed(dr)?;
                    let c = c.checked_add_signed(dc)?;
                    (r < g.len()
                        && c < g[0].len()
                        && (g[r][c] == Node::Path || g[r][c] == Node::Shelter))
                        .then_some((r, c))
                },
            )
        };

        let visit = |&(r, c): &Pos, dist| match g[r][c] {
            Node::Shelter => Break(dist),
            _ => Continue(()),
        };

        let robots = find(&g, Node::Robot);
        let mut sum = 0;
        for &robot in robots.iter() {
            let steps = util::search::bfs(robot, neighbors, visit).unwrap();
            //println!("robot: {robot:?}, result: {steps}");
            sum += steps;
        }
        prod *= sum;
    }

    return format!("Part 1: {}", prod);
}

pub fn part2(_: &str) -> String {
    return format!("Part 2: {}", 0);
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
        assert_eq!(part2(""), "Part 2: 0");
    }
}
