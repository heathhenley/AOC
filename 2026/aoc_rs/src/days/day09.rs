//enum Dir {Up, Down, Left, Right}

use std::fmt;

use crate::days::day09::Node::*;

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

pub fn part1(s: &str) -> String {
    let grid = to_grid(s);
    print_grid(&grid);
    return format!("Part 1: {}", 26338);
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
            "Part 1: 0"
        );
    }

    #[test]
    fn p2_ex1() {
        assert_eq!(part2(""), "Part 2: 0");
    }
}
