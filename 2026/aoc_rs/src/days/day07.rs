use nalgebra::DMatrix;
use sscanf::{FromScanf, sscanf};
use std::collections::{HashMap, HashSet};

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

type Instructions = Vec<(String, Instruction)>;

fn parse(s: &str) -> Instructions {
    let mut instructions = Vec::new();
    for line in s.trim().lines() {
        let Some((name, instr)) = sscanf!(line.trim(), "{String} is {Instruction}") else {
            panic!("unexpected instruction (or I messed up): {line}");
        };
        instructions.push((name, instr));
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

fn evaluate(val: &str, inst: &HashMap<String, Instruction>) -> Pos {
    //println!("{val:?}");
    match &inst[val] {
        Instruction::Assign { pos } => *pos,
        Instruction::Offset { offset, from } => add(evaluate(from.as_str(), inst), *offset),
        Instruction::Between { a, b } => {
            between(evaluate(a.as_str(), inst), evaluate(b.as_str(), inst))
        }
    }
}

fn solve_exns(inst: &Instructions, target: &str) -> Pos {
    let mut names = HashSet::new();
    for (name, i) in inst {
        names.insert(name.clone());
        match i {
            Instruction::Between { a, b } => {
                names.insert(a.clone());
                names.insert(b.clone());
            }
            Instruction::Offset { from, .. } => {
                names.insert(from.clone());
            }
            _ => (),
        }
    }
    let n = inst.len();
    let m = names.len();
    println!("nvars={n}, neqxn={m}");
    //println!("names:\n{names:?}");

    // rows are eqs, cols are names
    /*let mut coeff = vec![vec![0; m]; n];
    let mut rhs = vec![vec![0; 2]; n];*/
    let mut coeff = DMatrix::<f64>::zeros(n, m);
    let mut rhs = DMatrix::<f64>::zeros(n, 2);

    let col_ids: HashMap<&str, usize> = names
        .iter()
        .enumerate()
        .map(|(idx, name)| (name.as_str(), idx))
        .collect();

    /*
     * try to map to equations?
     * assign: A = (x0, y0) --> [1 ... ] | [x0 y0]
     * offset: B = A + (dx, dy) --> B-A = (dx, dy) --> [-1 1 ... ] | [dx dy]
     * between: C = A + (B - A)/2 --> 2C = 2A + B - A --> A + B - 2C = 0 --> [1 1 -2... ] | [0 0]
     */
    for (row_idx, (name, i)) in inst.iter().enumerate() {
        let col_idx_name = *col_ids.get(name.as_str()).unwrap();
        match i {
            Instruction::Assign { pos } => {
                coeff[(row_idx, col_idx_name)] += 1.0;
                rhs[(row_idx, 0)] = pos.x as f64;
                rhs[(row_idx, 1)] = pos.y as f64;
            }
            Instruction::Offset { from, offset } => {
                let col_idx_from = *col_ids.get(from.as_str()).unwrap();
                coeff[(row_idx, col_idx_name)] += 1 as f64;
                coeff[(row_idx, col_idx_from)] += -1 as f64;
                rhs[(row_idx, 0)] = offset.x as f64;
                rhs[(row_idx, 1)] = offset.y as f64;
            }
            Instruction::Between { a, b } => {
                let col_idx_a = *col_ids.get(a.as_str()).unwrap();
                let col_idx_b = *col_ids.get(b.as_str()).unwrap();
                coeff[(row_idx, col_idx_a)] += 1 as f64;
                coeff[(row_idx, col_idx_b)] += 1 as f64;
                coeff[(row_idx, col_idx_name)] += -2 as f64;
            }
        }
    }

    /*println!("coeff");
    println!("{coeff:?}");
    println!("rhs");
    println!("{rhs:?}");*/
    let positions = coeff
        .svd(true, true)
        .solve(&rhs, 1.0e-10)
        .expect("expected a unique solution");
    //println!("positions:");
    //println!("{positions:?}");
    let t = col_ids[target];
    Pos {
        x: positions[(t, 0)].round() as i32,
        y: positions[(t, 1)].round() as i32,
    }
}

pub fn part1(s: &str) -> String {
    let instrs: HashMap<String, Instruction> = parse(s).into_iter().collect();
    let loc = evaluate("SHOVEL", &instrs);
    return format!("Part 1: {},{}", loc.x, loc.y);
}

fn part2_internal(s: &str, target: &str) -> String {
    let instrs = parse(s);
    let loc = solve_exns(&instrs, target);
    return format!("Part 2: {},{}", loc.x, loc.y);
}

pub fn part2(s: &str) -> String {
    return part2_internal(s, "X");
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
        assert_eq!(
            part2_internal(
                "
        A is at 10606,13707
        B is +17,-161 from A
        C is -91,+60 from D
        E is at 10379,13888
        G is +0,-0 from H
        SHOVEL is between F and C
        F is at 9960,13817
        D is between E and B",
                "H"
            ),
            "Part 2: 0"
        );
    }
}
