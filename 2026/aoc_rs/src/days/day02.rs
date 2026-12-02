use std::cmp::Reverse;

const ROYGBV: &[char] = &['r', 'o', 'y', 'g', 'b', 'v'];

fn dist(at: char, to: char) -> i32 {
    let i_at = ROYGBV
        .iter()
        .position(|&c| c == at)
        .expect("unexpected instr") as i32;
    let i_to = ROYGBV
        .iter()
        .position(|&c| c == to)
        .expect("unexpected instr") as i32;
    (i_to - i_at - 1).rem_euclid(6) + 1
}

fn total_distance(inst: impl IntoIterator<Item = char>) -> i32 {
    inst.into_iter()
        .scan('r', |prev, next| {
            let d = dist(*prev, next);
            *prev = next;
            Some(d)
        })
        .sum()
}

pub fn part1(s: &str) -> String {
    return format!("Part 1: {}", total_distance(s.trim().chars()));
}

pub fn part2(s: &str) -> String {
    let mut instr: Vec<char> = s.trim().chars().collect();
    instr.sort_by_key(|&a| Reverse(dist('r', a)));
    return format!("Part 2: {}", total_distance(instr));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p1_ex1() {
        assert_eq!(part1("roygbv"), "Part 1: 11");
        assert_eq!(part1("vbgyor"), "Part 1: 30");
    }

    #[test]
    fn p2_ex1() {
        assert_eq!(part2("rybryb"), "Part 2: 32");
        assert_eq!(part2("vrvbvg"), "Part 2: 33");
        assert_eq!(part2("groovyyoyo"), "Part 2: 55");
    }
}
