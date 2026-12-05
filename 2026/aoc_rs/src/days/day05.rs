use sscanf;
use std::{collections::HashSet, ops::ControlFlow};

use crate::util;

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
    let _ = util::search::dfs(
        (0, 0),
        |&(num, presses)| {
            buttons
                .iter()
                .filter(move |_| presses < 3)
                .map(move |b| (b.apply(num), presses + 1))
        },
        |&(num, presses), _| {
            if presses == 3 {
                seen.insert(num);
            }
            ControlFlow::Continue::<()>(())
        },
    );
    return format!("Part 1: {}", seen.into_iter().sum::<i32>());
}

pub fn part2(s: &str) -> String {
    let buttons = to_buttons(s);
    let mut seen = HashSet::new();
    let _ = util::search::dfs(
        0,
        |&num| {
            buttons.iter().filter_map(move |b| {
                let new = b.apply(num);
                (new < 10_000).then_some(new)
            })
        },
        |&num, _| {
            seen.insert(num);
            ControlFlow::Continue::<()>(())
        },
    );
    return format!("Part 2: {}", seen.into_iter().sum::<i32>());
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
