use std::fmt::Display;

enum Operator {
    Acc,
    Value(i64),
}

impl TryFrom<&str> for Operator {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        if let Ok(number) = value.parse() {
            Ok(Operator::Value(number))
        } else if value == "acc" {
            Ok(Operator::Acc)
        } else {
            Err(())
        }
    }
}

impl Display for Operator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Acc => write!(f, "acc"),
            Self::Value(value) => write!(f, "{value}"),
        }
    }
}

enum Operation {
    Add(Operator, Operator),
    Sub(Operator, Operator),
}

impl TryFrom<&str> for Operation {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        if let Some((lhs, rhs)) = value.split_once(" + ") {
            Ok(Operation::Add(
                lhs.try_into().unwrap(),
                rhs.try_into().unwrap(),
            ))
        } else if let Some((lhs, rhs)) = value.split_once(" - ") {
            Ok(Operation::Sub(
                lhs.try_into().unwrap(),
                rhs.try_into().unwrap(),
            ))
        } else {
            Err(())
        }
    }
}

impl Display for Operation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Add(lhs, rhs) => write!(f, "{lhs} + {rhs}"),
            Self::Sub(lhs, rhs) => write!(f, "{lhs} - {rhs}"),
        }
    }
}

impl Operation {
    fn get_value(&self, acc_value: i64) -> i64 {
        match self {
            Self::Add(Operator::Acc, Operator::Value(value))
            | Self::Add(Operator::Value(value), Operator::Acc) => acc_value + *value,

            Self::Sub(Operator::Acc, Operator::Value(value)) => acc_value - *value,
            Self::Sub(Operator::Value(value), Operator::Acc) => *value - acc_value,

            _ => panic!("Unresolvable operation"),
        }
    }

    fn inverse(&self, value: i64) -> i64 {
        match self {
            Self::Add(Operator::Acc, Operator::Value(offset))
            | Self::Add(Operator::Value(offset), Operator::Acc) => value - *offset,

            Self::Sub(Operator::Acc, Operator::Value(offset)) => value + *offset,
            Self::Sub(Operator::Value(offset), Operator::Acc) => *offset - value,

            _ => panic!("Unresolvable operation"),
        }
    }
}

enum Condition {
    Le(Operator, Operator),
    Ge(Operator, Operator),
}

impl TryFrom<&str> for Condition {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        if let Some((lhs, rhs)) = value.split_once(" < ") {
            Ok(Condition::Le(
                lhs.try_into().unwrap(),
                rhs.try_into().unwrap(),
            ))
        } else if let Some((lhs, rhs)) = value.split_once(" > ") {
            Ok(Condition::Ge(
                lhs.try_into().unwrap(),
                rhs.try_into().unwrap(),
            ))
        } else {
            Err(())
        }
    }
}

impl Display for Condition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Ge(lhs, rhs) => write!(f, "{lhs} > {rhs}"),
            Self::Le(lhs, rhs) => write!(f, "{lhs} < {rhs}"),
        }
    }
}

impl Condition {
    fn is_true(&self, acc_value: i64) -> bool {
        match self {
            Self::Ge(Operator::Acc, Operator::Value(value)) => acc_value > *value,
            Self::Ge(Operator::Value(value), Operator::Acc) => *value > acc_value,

            Self::Le(Operator::Acc, Operator::Value(value)) => acc_value < *value,
            Self::Le(Operator::Value(value), Operator::Acc) => *value < acc_value,

            _ => panic!("Unresolvable condition"),
        }
    }

    fn bounds(&self, when_true: bool) -> (Option<i64>, Option<i64>) {
        match self {
            Self::Le(Operator::Acc, Operator::Value(value)) => {
                if when_true {
                    (None, Some(*value - 1))
                } else {
                    (Some(*value), None)
                }
            }
            Self::Le(Operator::Value(value), Operator::Acc) => {
                if when_true {
                    (Some(*value + 1), None)
                } else {
                    (None, Some(*value))
                }
            }
            Self::Ge(Operator::Acc, Operator::Value(value)) => {
                if when_true {
                    (Some(*value + 1), None)
                } else {
                    (None, Some(*value))
                }
            }
            Self::Ge(Operator::Value(value), Operator::Acc) => {
                if when_true {
                    (None, Some(*value - 1))
                } else {
                    (Some(*value), None)
                }
            }
            _ => panic!("Unresolvable condition"),
        }
    }
}

enum Instruction {
    Static(Operation),
    Conditional(Condition, Operation),
}

impl TryFrom<String> for Instruction {
    type Error = ();

    fn try_from(value: String) -> Result<Instruction, Self::Error> {
        let (_, instruction) = value.split_once(" = ").expect("should have an assignment");
        if let Some((operation_str, condition_str)) = instruction.split_once(" if ") {
            Ok(Instruction::Conditional(
                condition_str.try_into().unwrap(),
                operation_str.try_into().unwrap(),
            ))
        } else {
            Ok(Instruction::Static(instruction.try_into().unwrap()))
        }
    }
}

impl Display for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Static(operation) => write!(f, "acc = {operation}"),
            Self::Conditional(condition, operation) => {
                write!(f, "acc = {operation} if {condition}")
            }
        }
    }
}

impl Instruction {
    fn get_value(&self, acc_value: i64) -> i64 {
        match self {
            Instruction::Static(operation) => operation.get_value(acc_value),
            Instruction::Conditional(condition, operation) if condition.is_true(acc_value) => {
                operation.get_value(acc_value)
            }
            Instruction::Conditional(_, _) => acc_value,
        }
    }
}

fn read_input() -> Vec<Instruction> {
    std::io::stdin()
        .lines()
        .filter_map(|line| line.ok())
        .filter_map(|line| line.trim().to_string().try_into().ok())
        .collect()
}

fn run_program(acc_value: i64, instructions: &Vec<Instruction>) -> i64 {
    instructions
        .iter()
        .fold(acc_value, |acc, instruction| instruction.get_value(acc))
}

fn part1() -> Option<i64> {
    let instructions = read_input();
    Some(run_program(2026, &instructions))
}

fn cut(lo: i64, hi: i64, bounds: (Option<i64>, Option<i64>)) -> Option<(i64, i64)> {
    let lo = bounds.0.map_or(lo, |min| lo.max(min));
    let hi = bounds.1.map_or(hi, |max| hi.min(max));
    (lo <= hi).then_some((lo, hi))
}

fn invert_interval(operation: &Operation, lo: i64, hi: i64) -> (i64, i64) {
    let a = operation.inverse(lo);
    let b = operation.inverse(hi);
    (a.min(b), a.max(b))
}

fn merge(mut intervals: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    intervals.sort_unstable();
    let mut merged: Vec<(i64, i64)> = Vec::new();
    for (lo, hi) in intervals {
        if let Some(last) = merged.last_mut() {
            if lo <= last.1.saturating_add(1) {
                last.1 = last.1.max(hi);
                continue;
            }
        }
        merged.push((lo, hi));
    }
    merged
}

fn part2() -> Option<i64> {
    let instructions = read_input();

    let mut intervals = vec![(2026, 2026)];
    for instruction in instructions.iter().rev() {
        let mut previous = Vec::new();
        for (lo, hi) in intervals {
            match instruction {
                Instruction::Static(operation) => {
                    previous.push(invert_interval(operation, lo, hi));
                }
                Instruction::Conditional(condition, operation) => {
                    let (true_lo, true_hi) = invert_interval(operation, lo, hi);
                    if let Some((lo, hi)) = cut(true_lo, true_hi, condition.bounds(true)) {
                        previous.push((lo, hi));
                    }
                    if let Some((lo, hi)) = cut(lo, hi, condition.bounds(false)) {
                        previous.push((lo, hi));
                    }
                }
            }
        }
        intervals = merge(previous);
    }

    let count: i128 = intervals
        .iter()
        .map(|(lo, hi)| (*hi as i128) - (*lo as i128) + 1)
        .sum();

    i64::try_from(count).ok()
}

fn main() {
    println!("--- Day 11: Sprawling Warehouse ---");
    if let Some(part) = std::env::args().skip(1).next() {
        if let Some(result) = match part.as_str() {
            "1" => part1(),
            "2" => part2(),
            _ => panic!("💥 Invalid part number: {part}"),
        } {
            println!("🎁 Result part {part}: {result}");
        }
    } else {
        if let Some(result_1) = part1() {
            println!("🎁 Result part 1: {result_1}");
        }
        if let Some(result_2) = part2() {
            println!("🎁 Result part 2: {result_2}");
        }
    }
}
