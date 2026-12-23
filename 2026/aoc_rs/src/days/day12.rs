use crate::days::day12::ReadState::Mundane;

type Grid = Vec<Vec<char>>;

#[derive(Debug, Clone)]
struct Room<'a> {
    name: &'a str,
    recursive: Grid,
    mundane: Grid,
}

#[derive(Debug, Copy, Clone, PartialEq)]
enum ReadState {
    Name,
    Recursive,
    Mundane,
    Unknown,
}

fn to_grids(s: &str) -> Vec<Room> {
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

pub fn part1(s: &str) -> String {
    // So this is quite not a softball last problem...
    // So far thinking:
    // - Try to solve the simple 1 recursive mode case, then expand
    // - Compute the costs to cross from left to all the other exits for each
    //   template and save it
    // - Then that becomes the cost on the edge between those two in recursive mode
    // - Still need to figure out how to go back again, but I think same idea? Don't see
    //   the actual way to impl it yet but maybe the depth=1 version will help

    let rooms = to_grids(s);
    for room in rooms {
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
