use std::collections::HashMap;

fn input_to_counts(s: &str) -> Vec<(i32, i32)> {
    let mut counts = HashMap::new();
    s.trim()
        .lines()
        .map(|line| line.trim().parse::<i32>().expect("should be int"))
        .for_each(|id| {
            counts.entry(id).and_modify(|c| *c += 1).or_insert(1);
        });
    counts.into_iter().collect()
}

pub fn part1(s: &str) -> String {
    let mut counts_v = input_to_counts(s);
    counts_v.sort_by_key(|&(_, b)| -b);
    let (a, b, c) = (counts_v[0].0, counts_v[1].0, counts_v[2].0);
    return format!("Part 1: {}", a * b * c);
}

pub fn part2(s: &str) -> String {
    let mut counts_v = input_to_counts(s);
    counts_v.sort_by_key(|&(_, b)| b);
    let (a, b, c) = (counts_v[0].0, counts_v[1].0, counts_v[2].0);
    return format!("Part 2: {}", a * b * c);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX: &str = "57
    57
    55
    57
    76
    78
    57
    45
    43
    78
    43
    76
    43
    78
    57
    45
    57
    76
    43
    43
    76";

    #[test]
    fn p1_ex1() {
        assert_eq!(part1(EX), "Part 1: 186276");
        assert_eq!(part2(EX), "Part 2: 193050");
    }
}
