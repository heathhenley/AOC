fn parse(s: &str) -> (String, i64, i64) {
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
    let mut current = seed;
    let mut n = 1;
    while current.len() < (start + length) as usize {
        let substr: String = current[n - 1..(2 * n - 1)].chars().rev().collect();
        current.push_str(substr.as_str());
        n += 1;
    }
    let password = &current[(start - 1) as usize..(start - 1 + length) as usize];
    return format!("Part 1: {}", password);
}

fn get_n(idx: i64, seed_len: i64) -> i64 {
    // guass: n(n+1)/2 = sum ni to n
    // use idx, find n, might need to add one?
    // length is seed_len + guass form for each iter
    // (idx - seed_len) * 2 = n(n+1) =>  n^2 + n - (idx - seed_len) * 2
    let b = -(idx - seed_len) * 2;
    let n = ((1 - 4 * b).isqrt() - 1) / 2;
    if idx > n * (n + 1) / 2 + seed_len {
        return n + 1;
    }
    n
}

fn get_char(i: i64, seed: &str) -> char {
    let seed_len = seed.len() as i64;
    let mut idx = i;
    while idx > seed_len {
        let n = get_n(idx, seed_len);
        // idx is in nth 'block' - so
        // was read from n...(2n) section of
        //let prev_start = n;
        let prev_end = 2 * n - 1;
        // original backwards
        let block_end = n * (n + 1) / 2 + seed_len;
        let block_start = block_end - n + 1;
        let offset = idx - block_start;
        // offset from first in this block is offset from end of prev (left)
        idx = prev_end - offset;
    }
    seed.chars()
        .nth(idx as usize - 1)
        .expect(format!("couldn't read {} from seed", idx).as_str())
}

pub fn part2(s: &str) -> String {
    let (seed, start, length) = parse(s);
    let start = start + 100_000_000_000_000;
    let res: String = (0..length)
        .map(|i| get_char(start + i, seed.as_str()))
        .collect();
    return format!("Part 2: {}", res);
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
        assert_eq!(
            part2(
                "
            Seed: abcde
            Password start: 60
            Password length: 8"
            ),
            "Part 2: edebcaac"
        );
    }
}
