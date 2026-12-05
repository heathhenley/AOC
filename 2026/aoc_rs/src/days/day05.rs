use std::collections::HashSet;

#[derive(Debug, Clone)]
enum Button {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace { a: String, b: String },
    Octal,
    BackSpace,
}

fn parse(s: &str) -> Button {
    // strip brackets
    let n = s.len();
    let s = &s[1..n - 1];
    if s.contains("->") {
        let pos = s.find("->").unwrap();
        let (a, b) = (&s[..pos], &s[pos + 2..]);
        return Button::Replace {
            a: a.to_string(),
            b: b.to_string(),
        };
    }
    let (first, rest) = s.split_at(1);
    match first {
        "*" => return Button::Multiply(rest.parse().expect("parse fail {rest:?}")),
        "/" => return Button::Divide(rest.parse().expect("parse fail {rest:?}")),
        _ => return Button::Append(s.parse().expect("parse fail {s:?}")),
    }
}

fn to_button(s: &str) -> Button {
    match s {
        "[bksp]" => Button::BackSpace,
        "[oct]" => Button::Octal,
        s => parse(s),
    }
}

fn apply(button: &Button, current: i32) -> i32 {
    match button {
        Button::Append(n) => current * 10 + n,
        Button::Multiply(f) => current * f,
        Button::Divide(d) => current / d,
        Button::Replace { a, b } => {
            let s = format!("{current}");
            s.replace(a.as_str(), b.as_str()).parse().unwrap()
        }
        Button::Octal => format!("{current:o}").parse().unwrap(),
        Button::BackSpace => {
            let s = format!("{current}");
            let n = s.len();
            if n == 1 {
                return 0;
            }
            s[..n - 1].parse().unwrap()
        }
    }
}

fn check_digits(n: i32) -> bool {
    // todo switch to math verison
    format!("{n}").as_str().len() <= 4
}

fn dfs(current: i32, n: i32, buttons: &[Button], seen: &mut HashSet<i32>) {
    if n == 0 {
        seen.insert(current);
        return;
    }
    for b in buttons {
        let new = apply(b, current);
        dfs(new, n - 1, buttons, seen);
    }
}

fn dfs2(current: i32, buttons: &[Button], seen: &mut HashSet<i32>) {
    if !seen.insert(current) {
        return;
    }
    for b in buttons {
        let new = apply(b, current);
        if check_digits(new) {
            dfs2(new, buttons, seen);
        }
    }
}

pub fn part1(s: &str) -> String {
    let buttons: Vec<Button> = s.trim().split_whitespace().map(|b| to_button(b)).collect();
    let mut seen = HashSet::new();
    dfs(0, 3, &buttons, &mut seen);
    let res: i32 = seen.into_iter().sum();
    return format!("Part 1: {}", res);
}

pub fn part2(s: &str) -> String {
    let buttons: Vec<Button> = s.trim().split_whitespace().map(|b| to_button(b)).collect();
    let mut seen = HashSet::new();
    dfs2(0, &buttons, &mut seen);
    let res: i32 = seen.into_iter().sum();
    return format!("Part 2: {}", res);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_buttons() {
        assert_eq!(apply(&Button::Append(3), 0), 3);
        assert_eq!(apply(&Button::Append(3), 3), 33);
        assert_eq!(
            apply(
                &Button::Replace {
                    a: "1".to_string(),
                    b: "2".to_string()
                },
                111
            ),
            222
        );
        assert_eq!(apply(&Button::Octal, 123), 173);
        assert_eq!(apply(&Button::Octal, 173), 255);
        assert_eq!(apply(&Button::BackSpace, 26), 2);
        assert_eq!(apply(&Button::BackSpace, 2), 0);
        assert_eq!(apply(&Button::BackSpace, 0), 0);
        assert_eq!(apply(&Button::Divide(7), 118), 16);
        assert_eq!(apply(&Button::Divide(7), 16), 2);
        assert_eq!(apply(&Button::Multiply(11), 0), 0);
        assert_eq!(apply(&Button::Multiply(11), 123), 1353);
    }

    #[test]
    fn p1_ex1() {
        assert_eq!(part1("[9] [*9] [/2] [1->9] [oct] [bksp]"), "Part 1: 4268");
    }

    #[test]
    fn p2_ex1() {
        assert_eq!(part2("[9] [*9] [/2] [1->9] [oct] [bksp]"), "Part 2: 35332647");
    }
}
