use std::{
    collections::HashMap,
    ops::ControlFlow::{Break, Continue},
};

use crate::util;

type Grid = Vec<Vec<char>>;
type Pos = (usize, usize);

#[derive(Debug, Clone, Eq, Hash, PartialEq, PartialOrd)]
enum Exit {
    Left,
    Top,
    Right,
    Bottom,
}

#[derive(Debug, Clone)]
struct Room<'a> {
    name: &'a str,
    recursive: Grid,
    mundane: Grid,
    // shortest dist between each mundane exit
    dists: HashMap<(Exit, Exit), usize>,
}

#[derive(Debug, Copy, Clone, PartialEq)]
enum ReadState {
    Name,
    Recursive,
    Mundane,
    Unknown,
}

fn to_grids<'a>(s: &'a str) -> Vec<Room<'a>> {
    let mut state = ReadState::Unknown;
    let mut name = "";
    let mut recursive = Vec::new();
    let mut mundane = Vec::new();
    let mut rooms = Vec::new();

    for line in s.trim().lines() {
        let line = line.trim();
        if line.contains("Room") {
            state = ReadState::Name;
            let p_idx = line.find("\"").expect("expected \" in room label");
            name = &line[p_idx + 1..p_idx + 2];
            recursive = Vec::new();
            mundane = Vec::new();
            continue;
        }

        if state == ReadState::Unknown {
            // go until we find another room...
            continue;
        }

        if line.is_empty() && state == ReadState::Name {
            state = ReadState::Recursive;
            continue;
        }

        if line.is_empty() && state == ReadState::Recursive {
            state = ReadState::Mundane;
            continue;
        }

        if line.is_empty() && state == ReadState::Mundane {
            state = ReadState::Unknown;
            rooms.push(Room {
                name,
                recursive: recursive.clone(),
                mundane: mundane.clone(),
                dists: HashMap::new(),
            });
            continue;
        }

        // non empty line
        if state == ReadState::Recursive {
            // add to recursive rep
            recursive.push(line.chars().collect());
        }

        // non empty line
        if state == ReadState::Mundane {
            // add to mundane rep
            mundane.push(line.chars().collect());
        }
    }
    rooms
}

fn exit_coords(g: &Grid, e: &Exit) -> Pos {
    let n = g.len();
    let m = g[0].len();
    let half_row = n / 2;
    let half_col = m / 2;
    match e {
        Exit::Top => (0, half_col),
        Exit::Left => (half_row, 0),
        Exit::Bottom => (n - 1, half_col),
        Exit::Right => (half_row, m - 1),
    }
}

const DIRS: [Exit; 4] = [Exit::Top, Exit::Right, Exit::Bottom, Exit::Left];
pub fn part1(s: &str) -> String {
    // So this is quite not a softball last problem...
    // So far thinking:
    // - Try to solve the simple 1 recursive mode case, then expand
    // - Compute the costs to cross from left to all the other exits for each
    //   template and save it
    // - Then that becomes the cost on the edge between those two in recursive mode
    // - Still need to figure out how to go back again, but I think same idea? Don't see
    //   the actual way to impl it yet but maybe the depth=1 version will help

    // bfs between all pairs in mundane mode for each template and store in dists map
    let mut rooms = to_grids(s);
    for room in rooms.as_mut_slice() {
        let (n, m) = (room.mundane.len(), room.mundane[0].len());

        let neighbors = |&(r, c): &Pos| -> Vec<Pos> {
            [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .filter_map(|&(dr, dc)| {
                    let nr = r.checked_add_signed(dr)?;
                    let nc = c.checked_add_signed(dc)?;
                    (nr < n && nc < m && room.mundane[nr][nc] == '.').then_some((nr, nc))
                })
                .collect()
        };

        for start in &DIRS {
            for stop in &DIRS {
                if start == stop {
                    continue;
                }
                let start_pos = exit_coords(&room.mundane, start);
                let stop_pos = exit_coords(&room.mundane, stop);
                if let Some(dist) = util::search::bfs(start_pos, neighbors, |pos, dist| {
                    if *pos == stop_pos {
                        return Break(dist);
                    }
                    Continue(())
                }) {
                    room.dists.insert((start.clone(), stop.clone()), dist);
                }
            }
        }

        println!("{room:?}");
    }

    return format!("Part 1: {}", 19472200);
}

pub fn part2(_: &str) -> String {
    return format!("Part 2: {}", 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX: &str = "
    Room \"T\":

    92tt9
    2929t
    TTt2T
    ttt29
    99t9t

    ##.##
    ##..#
    ..#..
    #...#
    ##.##


    Room \"t\":

    t9tt9
    9t2tt
    t9t9t
    tt22t
    9tt29

    ##.##
    ##..#
    ..#..
    #..##
    ##.##


    Room \"9\":

    92229
    ttt9t
    t2ttt
    t9t29
    9tt9t

    ##.##
    ###.#
    ..#..
    #.###
    ##.##


    Room \"2\":

    92299
    222t2
    222t2
    9t222
    29229

    ##.##
    #..##
    ..#..
    ##..#
    ##.##";

    #[test]
    fn p1_ex1() {
        assert_eq!(part1(EX), "Part 1: 0");
    }

    #[test]
    fn p2_ex1() {
        assert_eq!(part2(""), "Part 2: 0");
    }
}
