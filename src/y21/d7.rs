//! Auto-translated from the original Python solution by an LLM (Claude Code).
//! Not yet hand-reviewed or rewritten for idiomatic Rust / performance.
//! Original: https://github.com/xiaoxiae/Advent-of-Code-2021/tree/master/07
use crate::util::Day;

pub struct D7;
crate::register!(D7);

fn parse(input: &str) -> Vec<i64> {
    input
        .trim()
        .split(',')
        .map(|x| x.trim().parse().unwrap())
        .collect()
}

impl Day for D7 {
    fn solve_part1(&self, input: &str) -> Option<String> {
        let nums = parse(input);
        let lo = *nums.iter().min().unwrap();
        let hi = *nums.iter().max().unwrap();

        let mut min_total = i64::MAX;
        for level in lo..hi {
            let mut total = 0;
            for &n in &nums {
                total += (n - level).abs();
            }
            if total < min_total {
                min_total = total;
            }
        }

        Some(min_total.to_string())
    }

    fn solve_part2(&self, input: &str) -> Option<String> {
        let nums = parse(input);
        let lo = *nums.iter().min().unwrap();
        let hi = *nums.iter().max().unwrap();

        let mut min_total = i64::MAX;
        for level in lo..hi {
            let mut total = 0;
            for &n in &nums {
                let x = (n - level).abs();
                total += x * (x + 1) / 2;
            }
            if total < min_total {
                min_total = total;
            }
        }

        Some(min_total.to_string())
    }
}
