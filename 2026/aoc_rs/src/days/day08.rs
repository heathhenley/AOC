fn parse(s: &str) -> (String, i32, i32) {
    let res: Vec<&str> = s
        .trim()
        .lines()
        .map(|l| l.split_once(": ").unwrap().1)
        .collect();
    (
        res[0].to_string(),
        res[1].parse().unwrap(),
        res[2].parse().unwrap(),
    )
}
pub fn part1(s: &str) -> String {
    let (seed, start, length) = parse(s);
    println!("seed: {seed}");
    println!("start: {start}");
    println!("length: {length}");
    let mut current = seed;
    let mut n = 1;
    while current.len() < (start + length) as usize {
        let substr: String = current[n - 1..(2 * n - 1)].chars().rev().collect();
        current.push_str(substr.as_str());
        n += 1;
    }
    println!("{current}");
    let password = &current[(start - 1) as usize..(start - 1 + length) as usize];
    return format!("Part 1: {}", password);
}

pub fn part2(_: &str) -> String {
    return format!("Part 2: {}", 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p1_ex1() {
        assert_eq!(
            part1(
                "
            Seed: abcde
            Password start: 60
            Password length: 8"
            ),
            "Part 1: dceacbed"
        );
    }

    #[test]
    fn p2_ex1() {
        assert_eq!(part2(""), "Part 2: 0");
    }
}
