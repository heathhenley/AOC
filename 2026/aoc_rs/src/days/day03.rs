fn to_grid(s: &str) -> Vec<Vec<char>> {
    s.trim()
        .lines()
        .map(|line| line.trim().chars().collect())
        .collect()
}

fn get_trees(grid: &Vec<Vec<char>>) -> impl Iterator<Item = (usize, usize)> {
    grid.iter().enumerate().flat_map(|(r, row)| {
        row.iter()
            .enumerate()
            .filter_map(move |(c, ch)| (*ch == '#').then_some((r, c)))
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

fn count_squares(grid: &Vec<Vec<char>>, allow_rotations: bool) -> i32 {
    let mut squares = 0;
    let (nr, nc) = (grid.len(), grid[0].len());
    let trees: Vec<(usize, usize)> = get_trees(grid).collect();

    for (i, &(r, c)) in trees.iter().enumerate() {
        for &(rr, cc) in &trees[i + 1..] {
            if rr < r || cc <= c {
                continue;
            }
            if !allow_rotations && rr != r {
                break;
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
    squares
}

pub fn part1(s: &str) -> String {
    let grid = to_grid(s);
    return format!("Part 1: {}", count_squares(&grid, false));
}

pub fn part2(s: &str) -> String {
    let grid = to_grid(s);
    return format!("Part 2: {}", count_squares(&grid, true));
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
