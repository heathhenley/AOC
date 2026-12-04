fn to_grid(s: &str) -> Vec<Vec<char>> {
    s.trim()
        .lines()
        .map(|line| line.trim().chars().collect())
        .collect()
}

fn print_grid(grid: &Vec<Vec<char>>) {
    grid.iter().for_each(|row| {
        row.iter().for_each(|&col| {
            print!("{col}");
        });
        println!();
    });
}

fn square_bors(
    (r, c): (usize, usize),
    sz: usize,
    nr: usize,
    nc: usize,
) -> impl Iterator<Item = (usize, usize)> {
    // return the coords for square with i, j as top left, if valid
    // (only three remaining assumes we checked (r, c)
    [(0, sz), (sz, 0), (sz, sz)]
        .into_iter()
        .filter_map(move |(dr, dc)| {
            let r = r.checked_add(dr)?;
            let c = c.checked_add(dc)?;
            (r < nr && c < nc).then_some((r, c))
        })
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
            for sz in 1..=nc {
                let is_square = square_bors((r, c), sz, nr, nc)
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
    // Part 2
    // worked on paper a bit - the offsets are related walking around the square,
    // so treat each # as top left, find any # right of it and try to walk as below:
    // square walk repeats offsets in a pattern
    // - top left to top right --> dr, dc (row change, col change)
    // - top right to bottom right --> dr, -dc
    // - bottom right to bottom left --> -dr, -dc
    // - bottom left to top left --> -dr, dc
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
