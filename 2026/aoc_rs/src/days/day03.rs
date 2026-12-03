fn to_grid(s: &str) -> Vec<Vec<char>> {
    s.trim()
        .lines()
        .map(|line| line.trim().chars().collect())
        .collect()
}

/*fn print_grid(grid: &Vec<Vec<char>>) {
    grid.iter().for_each(|row| {
        row.iter().for_each(|&col| {
            print!("{col}");
        });
        println!();
    });
}*/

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
    // - figure out how to rotate then same check basically?
    // - so how many squares with 'top left' corner at this point (w/ any rotation)
    // - maybe need to store distances, try to walk loop from each with constant dist?
    let mut squares = 0;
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
    }
}
