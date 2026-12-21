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

fn predecessors(instruction: &Instruction, after: i64) -> Vec<i64> {
    let left = instruction.expr.left;
    let right = instruction.expr.right;
    let op = instruction.expr.op;

    let mut pred = Vec::new();

    let res = match (left, right, op) {
        (Value::Number(n), Value::Reg(_), Op::Plus) => after - n,
        (Value::Number(n), Value::Reg(_), Op::Minus) => n - after,
        (Value::Reg(_), Value::Number(n), Op::Plus) => after - n,
        (Value::Reg(_), Value::Number(n), Op::Minus) => after + n,
        _ => panic!("invalid expr"),
    };
    let skipped = evaluate(instruction, after);
    let ran = evaluate(instruction, res);

    if skipped == after {
        pred.push(after);
    }
    if ran == after && res != after {
        pred.push(res)
    }
    pred
}

pub fn part2(s: &str) -> String {
    // TODO: need to go backwards somehow, probably similar to the ranges problems of past
    // years that i'm terrible about, tbd
    // Just keep going back and answer "what could have produced acc?" - the non condition
    // ones are just reverse op... conditions have other options
    let mut possible = Vec::new();
    possible.push(2026i64);
    for instruction in parse(s).iter().rev() {
        println!("{instruction:?}");
        let mut next_pos = Vec::new();
        for after in possible {
            next_pos.extend(predecessors(instruction, after));
        }
        possible = next_pos;
        let n = possible.len();
        println!("len poss: {n}");
        println!("");
    }
    println!("{possible:?}");
    return format!("Part 2: {}", possible.len());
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
        assert_eq!(predecessors(&add, 7), vec![10]);
        assert_eq!(predecessors(&subtract, 7), vec![5]);
    }

    #[test]
    fn undo_conditional() {
        for line in ["acc = acc + 3 if acc < 5", "acc = 10 - acc if acc > 5"] {
            let instruction = Instruction::parse(line);
            for after in 0..=10 {
                let expected: Vec<_> = (-3..=10)
                    .filter(|&before| evaluate(&instruction, before) == after)
                    .collect();
                let mut actual = predecessors(&instruction, after);
                actual.sort_unstable();
                assert_eq!(actual, expected, "{line}, after = {after}");
            }
        }
    }

    #[test]
    fn p2_ex1() {
        assert_eq!(part2(EX), "Part 2: 40");
    }
}
