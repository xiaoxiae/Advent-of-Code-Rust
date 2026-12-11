use crate::util::Day;

pub struct D11;
crate::register!(D11);

enum Operation {
    Add(i64),          // acc = acc + X
    SubtractFrom(i64), // acc = X - acc
}

impl Operation {
    fn apply(&self, acc: i64) -> i64 {
        match self {
            Operation::Add(value) => acc + value,
            Operation::SubtractFrom(value) => value - acc,
        }
    }

    fn invert(&self, (start, end): (i64, i64)) -> (i64, i64) {
        match self {
            Operation::Add(value) => (start - value, end - value),
            Operation::SubtractFrom(value) => (value - end, value - start),
        }
    }
}

enum Instruction {
    Always(Operation),
    IfLess(i64, Operation),
    IfGreater(i64, Operation),
}

fn parse(input: &str) -> Vec<Instruction> {
    input
        .lines()
        .map(|line| {
            let tokens: Vec<&str> = line.split_whitespace().collect();
            let operation = match tokens[..5] {
                ["acc", "=", "acc", "+", value] => Operation::Add(value.parse().unwrap()),
                ["acc", "=", value, "-", "acc"] => Operation::SubtractFrom(value.parse().unwrap()),
                _ => unreachable!(),
            };
            match tokens[5..] {
                [] => Instruction::Always(operation),
                ["if", "acc", "<", value] => Instruction::IfLess(value.parse().unwrap(), operation),
                ["if", "acc", ">", value] => {
                    Instruction::IfGreater(value.parse().unwrap(), operation)
                }
                _ => unreachable!(),
            }
        })
        .collect()
}

fn run(instructions: &Vec<Instruction>, mut acc: i64) -> i64 {
    for instruction in instructions {
        match instruction {
            Instruction::Always(operation) => acc = operation.apply(acc),
            Instruction::IfLess(value, operation) if acc < *value => acc = operation.apply(acc),
            Instruction::IfGreater(value, operation) if acc > *value => acc = operation.apply(acc),
            _ => {}
        }
    }
    acc
}

impl Day for D11 {
    fn solve_part1(&self, input: &str) -> Option<String> {
        Some(run(&parse(input), 2026).to_string())
    }

    fn solve_part2(&self, input: &str) -> Option<String> {
        // go backwards from 2026
        let mut intervals = vec![(2026, 2026)];

        for instruction in parse(input).iter().rev() {
            let mut previous = vec![];

            // keep the part of the interval within [min, max]
            let mut keep = |(start, end): (i64, i64), min: i64, max: i64| {
                if start.max(min) <= end.min(max) {
                    previous.push((start.max(min), end.min(max)));
                }
            };

            for &interval in &intervals {
                match instruction {
                    Instruction::Always(operation) => {
                        keep(operation.invert(interval), i64::MIN, i64::MAX)
                    }
                    // branch the intervals on conditionals
                    Instruction::IfLess(limit, operation) => {
                        keep(interval, *limit, i64::MAX);
                        keep(operation.invert(interval), i64::MIN, limit - 1);
                    }
                    Instruction::IfGreater(limit, operation) => {
                        keep(interval, i64::MIN, *limit);
                        keep(operation.invert(interval), limit + 1, i64::MAX);
                    }
                }
            }

            // merge overlapping/adjacent
            previous.sort();
            let mut merged: Vec<(i64, i64)> = vec![];
            for (start, end) in previous {
                // can only ever merge with last since the intervals are sorted by start
                match merged.last_mut() {
                    Some(last) if start <= last.1 + 1 => last.1 = last.1.max(end),
                    _ => merged.push((start, end)),
                }
            }
            intervals = merged;
        }

        Some(
            intervals
                .iter()
                .map(|(start, end)| end - start + 1)
                .sum::<i64>()
                .to_string(),
        )
    }
}
