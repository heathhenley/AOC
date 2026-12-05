use sscanf;
use std::collections::HashSet;

#[derive(Debug, Clone, sscanf::FromScanf)]
enum Button {
    #[sscanf("[{0}]")]
    Append(i32),

    #[sscanf("[*{0}]")]
    Multiply(i32),

    #[sscanf("[/{0}]")]
    Divide(i32),

    #[sscanf("[{a}->{b}]")]
    Replace { a: String, b: String },

    #[sscanf("[oct]")]
    Octal,

    #[sscanf("[bksp]")]
    BackSpace,
}

impl Button {
    pub fn apply(self: &Self, current: i32) -> i32 {
        match self {
            Button::Append(n) => current * 10 + n,
            Button::Multiply(f) => current * f,
            Button::Divide(d) => current / d,
            Button::Replace { a, b } => {
                let s = format!("{current}");
                s.replace(a.as_str(), b.as_str()).parse().unwrap()
            }
            Button::Octal => format!("{current:o}").parse().unwrap(),
            Button::BackSpace => current / 10,
        }
    }
}

fn check_digits(n: i32) -> bool {
    (0..10_000).contains(&n)
}

fn dfs(current: i32, n: i32, buttons: &[Button], seen: &mut HashSet<(i32, i32)>) {
    if !seen.insert((n, current)) || n == 0 {
        return;
    }
    for b in buttons {
        let new = b.apply(current);
        dfs(new, n - 1, buttons, seen);
    }
}

fn dfs2(current: i32, buttons: &[Button], seen: &mut HashSet<i32>) {
    if !seen.insert(current) {
        return;
    }
    for b in buttons {
        let new = b.apply(current);
        if check_digits(new) {
            dfs2(new, buttons, seen);
        }
    }
}

fn to_buttons(s: &str) -> Vec<Button> {
    let mut parser = sscanf::sscanf_parser!("{Button}");
    s.trim()
        .split_whitespace()
        .map(|b| parser.parse(b).unwrap())
        .collect()
}

pub fn part1(s: &str) -> String {
    let buttons = to_buttons(s);
    let mut seen = HashSet::new();
    dfs(0, 3, &buttons, &mut seen);
    let res: i32 = seen
        .into_iter()
        .filter_map(|(n, v)| (n == 0).then_some(v))
        .sum();
    return format!("Part 1: {}", res);
}

pub fn part2(s: &str) -> String {
    let buttons = to_buttons(s);
    let mut seen = HashSet::new();
    dfs2(0, &buttons, &mut seen);
    let res: i32 = seen.into_iter().sum();
    return format!("Part 2: {}", res);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p1_ex1() {
        assert_eq!(part1("[9] [*9] [/2] [1->9] [oct] [bksp]"), "Part 1: 4268");
    }

    #[test]
    fn p2_ex1() {
        assert_eq!(
            part2("[9] [*9] [/2] [1->9] [oct] [bksp]"),
            "Part 2: 35332647"
        );
    }
}
