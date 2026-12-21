use std::thread::panicking;

fn get(a: &str, acc: i64) -> i64 {
    if a == "acc" {
        return acc;
    }
    a.parse().expect("expected int")
}

#[derive(Debug, Clone, Copy)]
enum Op {
    Gt,
    Lt,
    Plus,
    Minus,
}

#[derive(Debug, Clone, Copy)]
enum Value<'a> {
    Number(i64),
    Reg(&'a str),
}

#[derive(Debug, Clone, Copy)]
struct Expr<'a> {
    left: Value<'a>,
    op: Op,
    right: Value<'a>,
}

#[derive(Debug, Clone, Copy)]
struct Instruction<'a> {
    expr: Expr<'a>,
    condition: Option<Expr<'a>>,
}

impl Op {
    fn parse(op: &str) -> Self {
        match op {
            "+" => Op::Plus,
            "-" => Op::Minus,
            ">" => Op::Gt,
            "<" => Op::Lt,
            _ => panic!("unexpected op"),
        }
    }
}

impl<'a> Value<'a> {
    fn parse(id: &'a str) -> Self {
        if let Some(num) = id.parse().ok() {
            return Value::Number(num);
        }
        Value::Reg(id)
    }

    fn eval(&self, acc: i64) -> i64 {
        match self {
            Self::Number(n) => *n,
            Self::Reg(_) => acc,
        }
    }
}

impl<'a> Instruction<'a> {
    fn parse(line: &'a str) -> Self {
        let line: Vec<_> = line.trim().split_whitespace().collect();
        match line.as_slice() {
            &[_, _, a, op, b] => Instruction {
                expr: Expr {
                    left: Value::parse(a),
                    op: Op::parse(op),
                    right: Value::parse(b),
                },
                condition: None,
            },
            &[_, _, a, op, b, "if", x, cmp, y] => Instruction {
                expr: Expr {
                    left: Value::parse(a),
                    op: Op::parse(op),
                    right: Value::parse(b),
                },
                condition: Some(Expr {
                    left: Value::parse(x),
                    op: Op::parse(cmp),
                    right: Value::parse(y),
                }),
            },
            _ => panic!("expected input"),
        }
    }
}

fn parse(s: &str) -> Vec<Instruction> {
    s.trim()
        .lines()
        .map(|line| Instruction::parse(line))
        .collect()
}

fn evaluate(instruction: &Instruction, acc: i64) -> i64 {
    if let Some(cond) = instruction.condition {
        let left = cond.left.eval(acc);
        let right = cond.right.eval(acc);
        let cmp = match cond.op {
            Op::Gt => left > right,
            Op::Lt => left < right,
            _ => panic!("invalid cond op"),
        };
        if !cmp {
            return acc;
        }
    }
    let left = instruction.expr.left.eval(acc);
    let right = instruction.expr.right.eval(acc);
    match instruction.expr.op {
        Op::Minus => left - right,
        Op::Plus => left + right,
        _ => panic!("invalid expr op"),
    }
}

pub fn part1(s: &str) -> String {
    const INIT: i64 = 2026;
    let res = parse(s)
        .iter()
        .fold(INIT, |acc, instr| evaluate(instr, acc));
    return format!("Part 1: {}", res);
}

pub fn part2(s: &str) -> String {
    // TODO: need to go backwards somehow, probably similar to the ranges problems of past
    // years that i'm terrible about, tbd
    for i in parse(s) {
        println!("{i:?}");
    }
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
        assert_eq!(part2(EX), "Part 2: 40");
    }
}
