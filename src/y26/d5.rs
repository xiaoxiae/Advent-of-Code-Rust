use crate::util::Day;
use rustc_hash::FxHashSet as HashSet;

pub struct D5;
crate::register!(D5);

#[derive(Debug)]
enum Operation {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Map(usize, usize),
    Oct,
    Bksp,
}

impl Operation {
    fn parse(input: &str) -> Vec<Operation> {
        let d = |b: &u8| (b - b'0') as usize;

        input
            .split_whitespace()
            .map(|s| match s.as_bytes() {
                b"[oct]" => Operation::Oct,
                b"[bksp]" => Operation::Bksp,
                [b'[', b'*', v, b']'] => Operation::Multiply(d(v)),
                [b'[', b'/', v, b']'] => Operation::Divide(d(v)),
                [b'[', a, b'-', b'>', b, b']'] => Operation::Map(d(a), d(b)),
                [b'[', v, b']'] => Operation::Append(d(v)),
                _ => unreachable!(),
            })
            .collect()
    }

    fn apply(&self, mut value: usize) -> usize {
        match &self {
            Operation::Append(v) => value * 10 + v,
            Operation::Multiply(v) => value * v,
            Operation::Divide(v) => value / v,
            Operation::Map(a, b) => {
                let mut mapped_value = value;
                let mut place = 1;

                // replace in-place
                while place <= value {
                    if value / place % 10 == *a {
                        mapped_value = mapped_value + *b * place - *a * place;
                    }
                    place *= 10;
                }

                mapped_value
            }
            Operation::Oct => {
                let (mut oct_value, mut place) = (0, 1);

                while value != 0 {
                    oct_value += value % 8 * place;
                    place *= 10;
                    value /= 8;
                }

                oct_value
            }
            Operation::Bksp => value / 10,
        }
    }
}

enum LimitType {
    Count, // max 3 buttons
    Value, // max 4 digits
}

fn recurse(
    value: usize,
    operation_count: usize,
    operations: &Vec<Operation>,
    unique_values: &mut HashSet<usize>,
    limit_type: &LimitType,
) {
    match limit_type {
        LimitType::Count => {
            if operation_count >= 3 {
                return;
            }

            for i in 0..operations.len() {
                unique_values.insert(operations[i].apply(value));

                recurse(
                    operations[i].apply(value),
                    operation_count + 1,
                    operations,
                    unique_values,
                    limit_type,
                );
            }
        }
        LimitType::Value => {
            for i in 0..operations.len() {
                let new_value = operations[i].apply(value);

                if new_value >= 10000 {
                    continue;
                }

                if unique_values.contains(&new_value) {
                    continue;
                }

                unique_values.insert(new_value);

                recurse(
                    new_value,
                    operation_count + 1,
                    operations,
                    unique_values,
                    limit_type,
                );
            }
        }
    }
}

impl Day for D5 {
    fn solve_part1(&self, input: &str) -> Option<String> {
        let mut unique_values = HashSet::default();
        let operations = Operation::parse(input);

        recurse(0, 0, &operations, &mut unique_values, &LimitType::Count);

        Some(unique_values.iter().sum::<usize>().to_string())
    }

    fn solve_part2(&self, input: &str) -> Option<String> {
        let mut unique_values = HashSet::default();
        let operations = Operation::parse(input);

        unique_values.insert(0);
        recurse(0, 0, &operations, &mut unique_values, &LimitType::Value);

        Some(unique_values.iter().sum::<usize>().to_string())
    }
}
