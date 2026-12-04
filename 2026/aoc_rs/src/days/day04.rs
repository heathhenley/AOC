fn solve_barcode(barcode: &str) -> i32 {
    let n = barcode.len();
    for i in 1..=n {
        let (first, rest) = barcode.split_at(i);
        let mut sub: Vec<char> = first.chars().collect();
        let mut matches = true;
        for (j, ch) in rest.chars().enumerate() {
            let s_idx = j % i;
            if ch == '?' {
                continue;
            }
            if sub[s_idx] == ch {
                continue;
            }
            if sub[s_idx] == '?' {
                sub[s_idx] = ch;
                continue;
            }
            matches = false;
            break;
        }
        if matches {
            return i as i32;
        }
    }
    unreachable!("it was impossible to match input:\n{barcode}");
}

pub fn part1(s: &str) -> String {
    let total: i32 = s
        .trim()
        .lines()
        .map(|line| solve_barcode(line.trim()))
        .sum();
    return format!("Part 1: {}", total);
}

pub fn part2(s: &str) -> String {
    let barcode = s.split_whitespace().collect::<String>();
    return format!("Part 2: {}", solve_barcode(barcode.as_str()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_barcode_handling() {
        const CASES: &[(&str, i32)] = &[
            ("rgbrgbrgbr", 3),
            ("rrrr", 1),
            ("rrb", 3),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b???", 1),
        ];
        for &(val, expect) in CASES {
            assert_eq!(solve_barcode(val), expect);
        }
    }

    #[test]
    fn p1_ex1() {
        assert_eq!(
            part1(
                "
        rgbrgbrgbr
        ?rv
        o??v???y
        ??bg?v??
        ??b?????
        ???"
            ),
            "Part 1: 16"
        );
    }

    #[test]
    fn p2_ex1() {
        assert_eq!(
            part2(
                "
            rro??
            ?g
            ?g???
            ??r?????
            ??g?
            ??
            yy?v?o
            ???v
            b?g??
            ?y??v?or
            ????r?o
            ??
            ?????
            ?r??v?r"
            ),
            "Part 2: 16"
        );
    }
}
