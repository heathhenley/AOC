use std::{
    collections::HashMap,
    ops::ControlFlow::{Break, Continue},
};

use crate::util;

type Grid = Vec<Vec<char>>;
type Pos = (usize, usize);

#[derive(Debug, Clone, Copy, Eq, Hash, PartialEq, PartialOrd, Ord)]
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

fn to_grids<'a>(s: &'a str) -> HashMap<&str, Room<'a>> {
    let mut state = ReadState::Unknown;
    let mut name = "";
    let mut recursive = Vec::new();
    let mut mundane = Vec::new();
    let mut rooms = HashMap::new();

    for line in s.trim().lines().chain(std::iter::once("")) {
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
            rooms.insert(
                name,
                Room {
                    name,
                    recursive: recursive.clone(),
                    mundane: mundane.clone(),
                    dists: HashMap::new(),
                },
            );
            continue;
        };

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

fn to_offset(e: &Exit) -> (isize, isize) {
    match e {
        Exit::Top => (-1, 0),
        Exit::Left => (0, -1),
        Exit::Bottom => (1, 0),
        Exit::Right => (0, 1),
    }
}

fn flip(e: &Exit) -> Exit {
    match e {
        Exit::Top => Exit::Bottom,
        Exit::Left => Exit::Right,
        Exit::Bottom => Exit::Top,
        Exit::Right => Exit::Left,
    }
}

fn r_dist(rooms: &HashMap<&str, Room>, room: &Room, start: Exit, stop: Exit) -> Option<usize> {
    type State = (Pos, Exit); // where we are
    // we know the cost to get to any neighbor from the bfs dist...
    // need a dijkstra impl though..
    let n = room.recursive.len();
    let m = room.recursive[0].len();

    let start_pos = exit_coords(&room.recursive, &start);
    let stop_pos = exit_coords(&room.recursive, &stop);
    let start_state = (start_pos, start);
    let stop_state = (stop_pos, stop);
    
    // neighbors
    let neighbors = |&((r, c), from): &State| -> Vec<(State, usize)> {
        let mut results = Vec::new();
        let room = &rooms[room.recursive[r][c].to_string().as_str()];
        for to in DIRS {
            if to == from {
                continue;
            }
            // stay in the same room, but change doors
            if let Some(&cost) = room.dists.get(&(from, to)) {
                results.push((((r, c), to), cost));
            }
        }
        // move room to adjacent door only
        let to = flip(&from); // eg we are on right, opposite is left
        let (dr, dc) = to_offset(&from);
        let nr = r.checked_add_signed(dr);
        let nc = c.checked_add_signed(dc);
        match (nr, nc) {
            (Some(nr), Some(nc)) => {
                if nr < n && nc < m {
                    results.push((((nr, nc), to), 1usize))
                }
            }
            _ => (),
        }
        results
    };

    let visit = |s: &State, d| {
        if *s == stop_state {
            return Break(d);
        }
        Continue(())
    };
    //
    // dijkstra
    util::search::astar_weighted(start_state, neighbors, visit, |_| 0)
}

fn init_rooms(s: &str) -> HashMap<&str, Room> {
    let mut rooms = to_grids(s);
    for room in rooms.values_mut() {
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
    
    }
    rooms
}

pub fn part1(s: &str) -> String {
    // So this is quite not a softball last problem...
    // So far thinking:
    // - Try to solve the simple 1 recursive mode case, then expand
    // - Compute the costs to cross from left to all the other exits for each
    //   template and save it
    // - Then that becomes the cost on the edge between those two in recursive mode
    // - Still need to figure out how to go back again, but I think same idea? Don't see
    //   the actual way to impl it yet but maybe the depth=1 version will help
    let mut rooms = init_rooms(s);
    for room in rooms.values_mut() {
        println!("{room:?}");
    }

    for _ in 0..8 {
        let mut next = HashMap::new();
        for (name, room) in &rooms {
            let mut dists = HashMap::new();
            for start in DIRS {
                for stop in DIRS {
                    if start == stop {
                        continue;
                    }

                    if let Some(d) = r_dist(&rooms, room, start, stop) {
                        dists.insert( (start, stop), d);
                    }
                }
            }
            next.insert(*name, dists);
        }
        for (name, dists) in next {
            rooms.get_mut(name).unwrap().dists = dists;
        }
    }
    return format!("Part 1: {}", r_dist(&rooms, &rooms["T"], Exit::Right, Exit::Left).unwrap());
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
        assert_eq!(to_grids(EX).len(), 4);
        assert_eq!(to_grids(EX)["2"].mundane.len(), 5);
        let rooms = init_rooms(EX);
        assert_eq!(r_dist(&rooms, &rooms["T"], Exit::Left, Exit::Right), Some(40));
        assert_eq!(r_dist(&rooms, &rooms["t"], Exit::Left, Exit::Bottom), Some(24));
        assert_eq!(r_dist(&rooms, &rooms["9"], Exit::Left, Exit::Right), None);
        assert_eq!(part1(EX), "Part 1: 19472200");
    }

    #[test]
    fn p2_ex1() {
        assert_eq!(part2(""), "Part 2: 0");
    }
}
