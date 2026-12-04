use crate::util::Day;

pub struct D4;
crate::register!(D4);

fn printer_length(barcore: &str) -> usize {
    'outer: for length in 1..=barcore.len() {
        let mut pattern: Vec<Option<char>> = vec![None; length];

        for (i, char) in barcore.chars().enumerate() {
            if char == '?' {
                continue;
            }

            let idx = i % pattern.len();

            match pattern[idx] {
                None => pattern[idx] = Some(char),
                Some(c) => {
                    // pattern can't fill the barcode since another is in its place
                    if c != char {
                        continue 'outer;
                    }
                }
            }
        }

        return length;
    }

    unreachable!();
}

impl Day for D4 {
    fn solve_part1(&self, input: &str) -> Option<String> {
        let mut instructions = 0;

        for barcode in input.trim().split_whitespace() {
            instructions += printer_length(barcode);
        }

        Some(instructions.to_string())
    }

    fn solve_part2(&self, input: &str) -> Option<String> {
        let instructions = printer_length(&input.lines().collect::<String>());

        Some(instructions.to_string())
    }
}
