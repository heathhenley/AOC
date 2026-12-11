use std::fmt;

use crate::days::day09::Node::*;

const DIRS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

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

fn fits(g: &Grid, (r, c): (usize, usize), trace: Node) -> bool {
    let get_neighbor = |dr, dc| {
        let nr = r.checked_add_signed(dr)?;
        let nc = c.checked_add_signed(dc)?;
        g.get(nr)?.get(nc).copied()
    };
    DIRS.iter().all(|&(dr, dc)| {
        let open = trace.offsets().contains(&(dr, dc));
        match get_neighbor(dr, dc) {
            Some(BrokenTrace) => true,
            Some(Obstruction) | None => !open,
            Some(other) => open == other.offsets().contains(&(-dr, -dc)),
        }
    })
}

fn get_cost(g: &Grid) -> usize {
    g.into_iter()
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
        .sum()
}

pub fn part1(s: &str) -> String {
    let mut grid = to_grid(s);

    let traces = vec![LTrace, FTrace, STrace, JTrace, HTrace, VTrace];

    //print_grid(&grid);
    //println!("");
    loop {
        let mut placements = Vec::new();
        for (i, row) in grid.iter().enumerate() {
            for (j, _) in row.iter().enumerate() {
                if grid[i][j] != BrokenTrace {
                    continue;
                }
                let mut possible = traces.iter().filter(|&t| fits(&grid, (i, j), *t));
                if let (Some(t), None) = (possible.next(), possible.next()) {
                    placements.push(((i, j), t));
                }
            }
        }

        if placements.len() == 0 {
            break;
        }

        for ((i, j), t) in placements {
            grid[i][j] = *t;
        }
        //print_grid(&grid);
        //println!("");
    }
    return format!("Part 1: {}", get_cost(&grid));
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
    fn p2_ex1() {
        assert_eq!(part2(""), "Part 2: 0");
    }
}
