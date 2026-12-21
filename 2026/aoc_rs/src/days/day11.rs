fn get(a: &str, acc: i64) -> i64 {
    if a == "acc" {
        return acc;
    }
    a.parse().expect("expected int")
}

#[derive(Debug, Clone, Copy)]
enum Op {Gt, Lt, Plus, Minus}

#[derive(Debug, Clone, Copy)]
enum Value {
    Number(i64),
    Acc
}

#[derive(Debug, Clone, Copy)]
enum Expr {
    Binary {
        left: Value, op: Op, right: Value
    },
}

pub fn part1(s: &str) -> String {
    let init: i64 = 2026;
    let res = s.trim().lines().fold(init, |acc, line| {
        let line: Vec<_> = line.trim().split_whitespace().collect();
        match line.as_slice() {
            &[_, _, a, "+", b] => get(a, acc) + get(b, acc),
            &[_, _, a, "-", b] => get(a, acc) - get(b, acc),
            &[_, _, a, "+", b, "if", x, "<", y] => {
                if get(x, acc) < get(y, acc) {
                    return get(a, acc) + get(b, acc);
                }
                acc
            }
            &[_, _, a, "-", b, "if", x, "<", y] => {
                if get(x, acc) < get(y, acc) {
                    return get(a, acc) - get(b, acc);
                }
                acc
            }
            &[_, _, a, "+", b, "if", x, ">", y] => {
                if get(x, acc) > get(y, acc) {
                    return get(a, acc) + get(b, acc);
                }
                acc
            }
            &[_, _, a, "-", b, "if", x, ">", y] => {
                if get(x, acc) > get(y, acc) {
                    return get(a, acc) - get(b, acc);
                }
                acc
            }
            _ => panic!("unexpected input"),
        }
    });
    return format!("Part 1: {}", res);
}

pub fn part2(_: &str) -> String {
    return format!("Part 2: {}", 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX: &str = "
    acc = acc + 48 if acc < 460
    acc = 1538 - acc
    acc = 2109 - acc if acc > 1055
    acc = acc + 513
    acc = acc + -8 if acc > 1554
    acc = 3937 - acc
    acc = 4773 - acc if acc > 2385
    acc = acc + 1 if acc > 2380
    acc = 4765 - acc if acc < 2382
    acc = acc + -1 if acc < 2384
    acc = 4769 - acc if acc < 2385
    acc = acc + -359";

    #[test]
    fn p1_ex1() {
        assert_eq!(part1(EX), "Part 1: 3545");
    }

    #[test]
    fn p2_ex1() {
        assert_eq!(part2(""), "Part 2: 0");
    }
}
