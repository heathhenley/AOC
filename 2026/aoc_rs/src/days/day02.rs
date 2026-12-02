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
    let diff = i_to - i_at;
    if diff <= 0 {
        return diff + 6;
    }
    diff
}

pub fn part1(s: &str) -> String {
    let res = s.trim().chars().fold(('r', 0), |(prev, total), next| {
        (next, total + dist(prev, next))
    });
    return format!("Part 1: {}", res.1);
}

pub fn part2(s: &str) -> String {
    let mut instr: Vec<char> = s.trim().chars().collect();
    instr.sort_by_key(|&a| -dist('r', a));
    let res = instr.into_iter().fold(('r', 0), |(prev, total), next| {
        (next, total + dist(prev, next))
    });
    return format!("Part 2: {}", res.1);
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
