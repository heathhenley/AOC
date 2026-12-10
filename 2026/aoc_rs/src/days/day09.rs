//enum Dir {Up, Down, Left, Right}

use std::{collections::HashMap, fmt};

use crate::days::day09::Node::*;

#[derive(PartialEq, Clone, Copy, Debug)]
enum Node {
    Obstruction,
    BrokenTrace,
    VTrace,
    HTrace,
    FTrace,
    STrace,
    LTrace,
    JTrace,
}

impl Node {
    const fn offsets(self) -> &'static [(isize, isize)] {
        match self {
            BrokenTrace => &[(0, 1), (1, 0), (-1, 0), (0, -1)],
            VTrace => &[(1, 0), (-1, 0)],
            HTrace => &[(0, 1), (0, -1)],
            FTrace => &[(1, 0), (0, 1)],
            STrace => &[(1, 0), (0, -1)],
            LTrace => &[(0, 1), (-1, 0)],
            JTrace => &[(-1, 0), (0, -1)],
            _ => &[],
        }
    }
}

impl fmt::Display for Node {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let c = match self {
            Obstruction => '#',
            BrokenTrace => '.',
            VTrace => '|',
            HTrace => '-',
            FTrace => 'F',
            STrace => '7',
            LTrace => 'L',
            JTrace => 'J',
        };
        write!(f, "{}", c)
    }
}

type Grid = Vec<Vec<Node>>;

fn to_grid(s: &str) -> Grid {
    s.trim()
        .lines()
        .map(|row| {
            row.trim()
                .chars()
                .map(|c| match c {
                    '.' => BrokenTrace,
                    '#' => Obstruction,
                    '|' => VTrace,
                    '-' => HTrace,
                    'F' => FTrace,
                    '7' => STrace,
                    'L' => LTrace,
                    'J' => JTrace,
                    _ => {
                        panic!("unexpected node: {c}");
                    }
                })
                .collect()
        })
        .collect()
}

fn print_grid(g: &Grid) {
    for row in g {
        for col in row {
            print!("{col}");
        }
        println!("");
    }
}

fn neighbors(
    g: &Grid,
    (r, c): (usize, usize),
    node: &Node,
) -> impl Iterator<Item = (usize, usize)> {
    let n = g.len();
    let m = g[0].len();
    let offsets = node.offsets();
    offsets.iter().filter_map(move |&(dr, dc)| {
        let r = r.checked_add_signed(dr)?;
        let c = c.checked_add_signed(dc)?;
        (r < n && c < m).then_some((r, c))
    })
}

fn occupied(g: &Grid) -> u32 {
    g.iter().fold(0, |total, row| {
        row.iter().filter(|&n| *n != BrokenTrace).count() as u32 + total
    })
}

// Does a node at (dr, dc) connect back to me?
fn connects(node: &Node, (dr, dc): (isize, isize)) -> bool {
    node.offsets().contains(&(dr, dc))
}

pub fn part1(s: &str) -> String {
    let mut grid = to_grid(s);
    print_grid(&grid);

    // each '.' connects to exactly 2 neighbors
    // 1 - look at '.' and it's neighbors
    // 2 - return candidates that connect it to 2 neighbors
    //     - this is if they are '.', or a trace that connects to this one
    //     - do we do this all in the grid or make a graph?
    // 3 - check for any spots that only have one candidate, put it there, got to 1
    let mut start_placed = occupied(&grid);
    let mut candidates: HashMap<_, Vec<Node>> = HashMap::new(); //<(usize, usize), Vec<Node>>;
    let traces = vec![LTrace, FTrace, STrace, JTrace, HTrace, VTrace];

    loop {
        for (i, row) in grid.iter().enumerate() {
            for (j, _) in row.iter().enumerate() {
                if grid[i][j] != BrokenTrace {
                    continue;
                }
                println!("({i},{j})");
                for t in &traces {
                    // check if t would fit, stick in candidates
                    println!("  try: {t:?}");
                    // how many neighbors t cares about connect/can connect to me
                    let cand: Vec<_> = neighbors(&grid, (i, j), t)
                        .filter_map(|(ni, nj)| {
                            let dr = i.checked_signed_diff(ni)?;
                            let dc = j.checked_signed_diff(nj)?;
                            if connects(&grid[ni][nj], (dr, dc)) {
                                return Some(t);
                            }
                            None
                        })
                        .collect();
                    println!("    {cand:?}");
                    if cand.len() == 2 {
                        candidates.entry((i, j)).or_default().push(*t);
                    }
                }
            }
        }
        // any ids with only one candidate get updated
        for (&(r, c), node) in &candidates {
            if node.len() == 1 {
                grid[r][c] = node[0];
            }
        }
        // stop if no progress
        if occupied(&grid) == start_placed {
            // progress stopped
            break;
        }
        start_placed = occupied(&grid);
        println!("occupided: {start_placed}");
        print_grid(&grid);
        println!("");
    }
    print_grid(&grid);

    let res: usize = grid
        .into_iter()
        .enumerate()
        .map(|(r, row)| {
            row.iter().enumerate().fold(0, |total, (c, n)| {
                let f = 1 + r + c * 1000;
                let cost = match n {
                    VTrace => 2,
                    HTrace => 3,
                    FTrace => 5,
                    STrace => 7,
                    LTrace => 11,
                    JTrace => 13,
                    _ => 0,
                };
                cost * f + total
            })
        })
        .sum();

    return format!("Part 1: {}", res);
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
            ...#..
            ......
            F...F.
            L..7..
            ......
            ...#.."
            ),
            "Part 1: 290521"
        );
    }

    #[test]
    fn test_connects() {
        assert!(connects(&Node::BrokenTrace, (-1, 0)));
        assert!(connects(&Node::VTrace, (-1, 0)));
        assert!(connects(&Node::VTrace, (1, 0)));
        assert!(!connects(&Node::VTrace, (0, 1)));
        assert!(!connects(&Node::VTrace, (0, -1)));
        assert!(connects(&Node::HTrace, (0, -1)));
        assert!(connects(&Node::HTrace, (0, 1)));
        assert!(!connects(&Node::HTrace, (-1, 0)));
        assert!(!connects(&Node::HTrace, (1, 0)));
    }

    #[test]
    fn p2_ex1() {
        assert_eq!(part2(""), "Part 2: 0");
    }
}
