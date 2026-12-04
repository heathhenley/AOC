fn to_grid(s: &str) -> Vec<Vec<char>> {
    s.trim()
        .lines()
        .map(|line| line.trim().chars().collect())
        .collect()
}

fn squarewalk(
    start: (usize, usize),
    (dr, dc): (isize, isize), // delta from tl to tr
    nr: usize,
    nc: usize,
) -> impl Iterator<Item = (usize, usize)> {
    [(dr, dc), (dc, -dr), (-dr, -dc)]
        .into_iter()
        .scan(start, move |pos, (step_r, step_c)| {
            let r = pos.0.checked_add_signed(step_r)?;
            let c = pos.1.checked_add_signed(step_c)?;
            if r >= nr || c >= nc {
                return None;
            }
            *pos = (r, c);
            Some(*pos)
        })
}

pub fn part1(s: &str) -> String {
    let mut squares = 0;
    let grid = to_grid(s);
    let (nr, nc) = (grid.len(), grid[0].len());
    for r in 0..nr {
        for c in 0..nc {
            if grid[r][c] != '#' {
                continue;
            }
            for cc in c + 1..nc {
                if grid[r][cc] != '#' {
                    continue;
                }
                let (dr, dc) = (r as isize - r as isize, cc as isize - c as isize);
                let is_square = squarewalk((r, c), (dr, dc), nr, nc)
                    .filter(|&(sqr_r, sqr_c)| grid[sqr_r][sqr_c] == '#')
                    .count()
                    == 3;
                if is_square {
                    squares += 1;
                }
            }
        }
    }
    return format!("Part 1: {}", squares);
}

pub fn part2(s: &str) -> String {
    let mut squares = 0;
    let grid = to_grid(s);

    let (nr, nc) = (grid.len(), grid[0].len());
    for r in 0..nr {
        for c in 0..nc {
            if grid[r][c] != '#' {
                continue;
            }
            // find all right of it, can be in the same row or below
            for rr in r..nr {
                for cc in c + 1..nc {
                    if grid[rr][cc] != '#' {
                        continue;
                    }
                    let (dr, dc) = (rr as isize - r as isize, cc as isize - c as isize);
                    let is_square = squarewalk((r, c), (dr, dc), nr, nc)
                        .filter(|&(sqr_r, sqr_c)| grid[sqr_r][sqr_c] == '#')
                        .count()
                        == 3;
                    if is_square {
                        squares += 1;
                    }
                }
            }
        }
    }
    return format!("Part 2: {}", squares);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p1_ex1() {
        assert_eq!(
            part1(
                "
            #...#
            .....
            .....
            .....
            #...#"
            ),
            "Part 1: 1"
        );

        assert_eq!(
            part1(
                "
            #.###
            .##.#
            ##.##
            .#.#.
            .##.#"
            ),
            "Part 1: 1"
        );

        assert_eq!(
            part1(
                "#####
                #####
                #####
                #####
                #####"
            ),
            "Part 1: 30"
        );
    }

    #[test]
    fn p2_ex1() {
        assert_eq!(
            part2(
                "
            #...#
            .....
            .....
            .....
            #...#"
            ),
            "Part 2: 1"
        );

        assert_eq!(
            part2(
                "
                .#...
                ....#
                .....
                #....
                ...#."
            ),
            "Part 2: 1"
        );

        assert_eq!(
            part2(
                "
            ..#..
            .....
            #...#
            .....
            ..#.."
            ),
            "Part 2: 1"
        );

        assert_eq!(
            part2(
                "..#....
                ....#..
                .#....#
                ...#...
                #....#.
                ..#....
                ....#.."
            ),
            "Part 2: 6"
        );
        assert_eq!(
            part2(
                "#######
                #######
                #######
                #######
                #######
                #######
                #######"
            ),
            "Part 2: 196"
        );
    }
}
