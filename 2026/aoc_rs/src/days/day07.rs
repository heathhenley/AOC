use std::collections::HashMap;

use sscanf::{FromScanf, sscanf};

use crate::days::day07::Instruction::{Assign, Offset};

#[derive(Debug, Clone, Copy, FromScanf)]
#[sscanf("{x},{y}")]
struct Pos {
    x: i32,
    y: i32,
}

#[derive(Debug, Clone, FromScanf)]
enum Instruction {
    #[sscanf("at {pos}")]
    Assign { pos: Pos },

    #[sscanf("{offset} from {from}")]
    Offset { offset: Pos, from: String },

    #[sscanf("between {a} and {b}")]
    Between { a: String, b: String },
}

type Instructions = HashMap<String, Instruction>;

fn parse(s: &str) -> Instructions {
    let mut instructions = HashMap::new();
    for line in s.trim().lines() {
        let Some((name, instr)) = sscanf!(line.trim(), "{String} is {Instruction}") else {
            panic!("unexpected instruction (or I messed up): {line}");
        };
        instructions.insert(name, instr);
    }
    instructions
}

fn add(a: Pos, b: Pos) -> Pos {
    Pos {
        x: a.x + b.x,
        y: a.y + b.y,
    }
}

fn between(a: Pos, b: Pos) -> Pos {
    Pos {
        x: a.x + (b.x - a.x) / 2,
        y: a.y + (b.y - a.y) / 2,
    }
}

fn neg(a: Pos) -> Pos {
    Pos { x: -a.x, y: -a.y }
}

fn evaluate(val: &str, inst: &Instructions) -> Pos {
    //println!("{val:?}");
    match &inst[val] {
        Instruction::Assign { pos } => *pos,
        Instruction::Offset { offset, from } => add(evaluate(from.as_str(), inst), *offset),
        Instruction::Between { a, b } => {
            between(evaluate(a.as_str(), inst), evaluate(b.as_str(), inst))
        }
    }
}

pub fn part1(s: &str) -> String {
    let instrs = parse(s);
    let loc = evaluate("SHOVEL", &instrs);
    return format!("Part 1: {},{}", loc.x, loc.y);
}

pub fn part2(s: &str) -> String {
    let instrs = parse(s);
    let loc = evaluate("X", &instrs);
    return format!("Part 2: {},{}", loc.x, loc.y);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p1_ex1() {
        assert_eq!(
            part1(
                "
            A is at 10606,13707
            B is +17,-161 from A
            C is -91,+60 from D
            E is at 10379,13888
            G is +0,-0 from H
            SHOVEL is between F and C
            F is at 9960,13817
            D is between E and B"
            ),
            "Part 1: 10185,13797"
        );
    }

    #[test]
    fn p2_ex1() {
        assert_eq!(part2(""), "Part 2: 0");
    }
}
