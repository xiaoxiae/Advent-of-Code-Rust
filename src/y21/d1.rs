//! Auto-translated from the original Python solution by an LLM (Claude Code).
//! Not yet hand-reviewed or rewritten for idiomatic Rust / performance.
//! Original: https://github.com/xiaoxiae/Advent-of-Code-2021/tree/master/01
use crate::util::Day;

pub struct D1;
crate::register!(D1);

fn parse(input: &str) -> Vec<i64> {
    input
        .trim()
        .lines()
        .map(|l| l.trim().parse::<i64>().unwrap())
        .collect()
}

impl Day for D1 {
    fn solve_part1(&self, input: &str) -> Option<String> {
        let nums = parse(input);

        let mut total = 0;
        for i in 0..nums.len() - 1 {
            if nums[i] < nums[i + 1] {
                total += 1;
            }
        }

        Some(total.to_string())
    }

    fn solve_part2(&self, input: &str) -> Option<String> {
        let nums = parse(input);

        let mut total = 0;
        let n = 3;
        for i in 0..nums.len() - n {
            let a: i64 = nums[i..i + n].iter().sum();
            let b: i64 = nums[i + 1..i + n + 1].iter().sum();
            if a < b {
                total += 1;
            }
        }

        Some(total.to_string())
    }
}
