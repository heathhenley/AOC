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

fn predecessors(instruction: &Instruction, after: &Range) -> Vec<Range> {
    let mut pred = Vec::new();

    // if it was skipped, adjust due to condition and add
    if let Some(cond) = instruction.condition {
        match cond {
            Expr {
                right: Value::Number(n),
                op: Op::Lt,
                ..
            } => {
                let lo = after.lo.max(n);
                if lo <= after.hi {
                    pred.push(Range { lo, hi: after.hi });
                }
            }
            Expr {
                right: Value::Number(n),
                op: Op::Gt,
                ..
            } => {
                let hi = after.hi.min(n);
                if after.lo <= hi {
                    pred.push(Range { lo: after.lo, hi });
                }
            }
            _ => panic!("invalid"),
        }
    }

    // wasn't skipped correct it
    let ran = match instruction.expr {
        Expr {
            left: Value::Number(n),
            op: Op::Plus,
            ..
        } => Range {
            lo: after.lo - n,
            hi: after.hi - n,
        },
        Expr {
            left: Value::Number(n),
            op: Op::Minus,
            ..
        } => {
            let lo = n - after.lo;
            let hi = n - after.hi;
            let r = if lo > hi {
                Range { lo: hi, hi: lo }
            } else {
                Range { lo, hi }
            };
            r
        }
        Expr {
            op: Op::Plus,
            right: Value::Number(n),
            ..
        } => Range {
            lo: after.lo - n,
            hi: after.hi - n,
        },
        Expr {
            op: Op::Minus,
            right: Value::Number(n),
            ..
        } => Range {
            lo: after.lo + n,
            hi: after.hi + n,
        },
        _ => panic!("invalid"),
    };

    if let Some(cond) = instruction.condition {
        match cond {
            Expr {
                right: Value::Number(n),
                op: Op::Gt,
                ..
            } => {
                let lo = ran.lo.max(n + 1);
                if lo <= ran.hi {
                    pred.push(Range { lo, hi: ran.hi });
                }
            }
            Expr {
                right: Value::Number(n),
                op: Op::Lt,
                ..
            } => {
                let hi = ran.hi.min(n - 1);
                if ran.lo <= hi {
                    pred.push(Range { lo: ran.lo, hi });
                }
            }
            _ => panic!("invalid"),
        }
    } else {
        pred.push(ran);
    }

    pred
}

#[derive(Debug, PartialEq)]
struct Range {
    lo: i64,
    hi: i64,
}

pub fn part2(s: &str) -> String {
    let mut possible = vec![Range { lo: 2026, hi: 2026 }];
    for instruction in parse(s).iter().rev() {
        let mut next_pos = Vec::new();
        for after in possible {
            next_pos.extend(predecessors(instruction, &after));
        }
        possible = next_pos;
        possible.sort_by_key(|r| r.lo);
        let mut merged: Vec<Range> = Vec::new();
        for p in possible {
            if let Some(last) = merged.last_mut() {
                if last.hi + 1 >= p.lo {
                    last.hi = last.hi.max(p.hi);
                    continue;
                }
            }
            merged.push(p);
        }
        possible = merged;
    }
    let res: i64 = possible.iter().map(|r| r.hi - r.lo + 1).sum();
    return format!("Part 2: {}", res);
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
    fn undo_arithmetic() {
        let add = Instruction::parse("acc = acc + -3");
        let subtract = Instruction::parse("acc = 12 - acc");
        let seven = Range { lo: 7, hi: 7 };
        let ten = Range { lo: 10, hi: 10 };
        let five = Range { lo: 5, hi: 5 };
        assert_eq!(predecessors(&add, &seven), vec![ten]);
        assert_eq!(predecessors(&subtract, &seven), vec![five]);
    }

    #[test]
    fn p2_ex1() {
        assert_eq!(part2(EX), "Part 2: 40");
    }
}
