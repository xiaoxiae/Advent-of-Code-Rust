use crate::util::Day;

pub struct D8;
crate::register!(D8);

fn parse(input: &str) -> (&str, usize, usize) {
    let (mut seed, mut start, mut length) = ("", 0, 0);

    for line in input.lines() {
        match line.split_once(": ").unwrap() {
            ("Seed", v) => seed = v,
            ("Password start", v) => start = v.parse().unwrap(),
            ("Password length", v) => length = v.parse().unwrap(),
            _ => unreachable!(),
        }
    }

    (seed, start, length)
}

fn password_char_at(index: usize, seed: &str) -> char {
    // base case (at the start of the string)
    if index < seed.len() {
        return seed.as_bytes()[index] as char;
    }

    // looking at which interval of 1 + 2 + 3 + ... we're at
    // the prefix sums add to n * (n + 1) / 2
    let sum = index - seed.len();

    // largest n with n * (n + 1) / 2 <= sum:
    //   n^2 + n <= 2 * sum
    //   4n^2 + 4n + 1 <= 8 * sum + 1
    //   (2n + 1)^2 <= 8 * sum + 1
    //   2n + 1 <= sqrt(8 * sum + 1)
    let n = ((8 * sum + 1).isqrt() - 1) / 2;

    let residue = sum - n * (n + 1) / 2;

    // each odd number we flip the residue class
    password_char_at(n + (n - residue), seed)
}

impl Day for D8 {
    fn solve_part1(&self, input: &str) -> Option<String> {
        let (seed, start, length) = parse(input);

        Some(
            (0..length)
                .map(|i| password_char_at(i + start - 1, seed))
                .collect(),
        )
    }

    fn solve_part2(&self, input: &str) -> Option<String> {
        let (seed, start, length) = parse(input);

        Some(
            (0..length)
                .map(|i| password_char_at(i + start - 1 + 100000000000000, seed))
                .collect(),
        )
    }
}
