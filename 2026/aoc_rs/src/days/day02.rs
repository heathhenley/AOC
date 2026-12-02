use std::collections::HashMap;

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

fn to_counts(s: &str) -> HashMap<char, i32> {
    let mut counts = HashMap::new();
    s.trim().chars().for_each(|id| {
        counts.entry(id).and_modify(|c| *c += 1).or_insert(1);
    });
    counts
}

pub fn part1(s: &str) -> String {
    let res = s.trim().chars().fold(('r', 0), |(prev, total), next| {
        (next, total + dist(prev, next))
    });
    return format!("Part 1: {}", res.1);
}

pub fn part2(s: &str) -> String {
    // try greedy? look at what's left and always take biggest?
    let mut counts = to_counts(s);
    let n = counts.iter().fold(0, |acc, (_, &v)| acc + v);
    let mut total_len = 0;
    let mut prev = 'r';

    for i in 0..n {
        // check for furthest step in order?
        // if i'm at prev, what is furthest step:
        // (prev + 6) % 6
        // what is one closer?
        // (prev + 5) % 6 ...
        let prev_i = ROYGBV
            .iter()
            .position(|c| *c == prev)
            .expect("unexpected instr");
        for j in (1..=6).rev() {
            let best_i = (prev_i + j) % 6;
            let best = ROYGBV[best_i];
            if let Some(k) = counts.get(&best) {
                if *k > 0 {
                    counts.insert(best, k - 1);
                    total_len += dist(prev, best);
                    prev = best;
                    break;
                }
            }
        }
    }
    return format!("Part 2: {}", total_len);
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
