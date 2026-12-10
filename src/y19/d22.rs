use crate::util::Day;

pub struct D22;
crate::register!(D22);

enum Technique {
    Reverse,
    Cut(i64),
    Increment(i64),
}

fn parse(input: &str) -> Vec<Technique> {
    input
        .trim()
        .lines()
        .map(|line| {
            if line == "deal into new stack" {
                Technique::Reverse
            } else if let Some(value) = line.strip_prefix("cut ") {
                Technique::Cut(value.parse().unwrap())
            } else {
                Technique::Increment(
                    line.strip_prefix("deal with increment ")
                        .unwrap()
                        .parse()
                        .unwrap(),
                )
            }
        })
        .collect()
}

/// All of the operations correspond to some permutation
/// that we can express as a linear congruence (rev, mul, add...)
fn simplify(techniques: &Vec<Technique>, n: u64) -> (u64, u64) {
    let n = n as i128;
    let (a, b) = techniques
        .iter()
        .fold((1i128, 0i128), |(a, b), technique| match technique {
            Technique::Reverse => ((-a).rem_euclid(n), (n - 1 - b).rem_euclid(n)),
            Technique::Cut(value) => (a, (b - *value as i128).rem_euclid(n)),
            Technique::Increment(value) => (
                (a * *value as i128).rem_euclid(n),
                (b * *value as i128).rem_euclid(n),
            ),
        });
    (a as u64, b as u64)
}

/// We need to exponentiate, which is multiplicative and thus we just binary search on it
fn power((a, b): (u64, u64), mut k: u64, n: u64) -> (u64, u64) {
    let n = n as u128;
    let (mut a, mut b) = (a as u128, b as u128);
    let (mut result_a, mut result_b) = (1u128, 0u128);

    while k > 0 {
        if k & 1 == 1 {
            (result_a, result_b) = (result_a * a % n, (result_b * a + b) % n);
        }
        (a, b) = (a * a % n, (a * b + b) % n);
        k /= 2;
    }

    (result_a as u64, result_b as u64)
}

impl Day for D22 {
    fn solve_part1(&self, input: &str) -> Option<String> {
        let n = 10_007u64;
        let (a, b) = simplify(&parse(input), n);

        Some(((a * 2019 + b) % n).to_string())
    }

    fn solve_part2(&self, input: &str) -> Option<String> {
        let techniques = parse(input);

        let n = 119_315_717_514_047u64;
        let k = 101_741_582_076_661u64;

        // shuffling n - 1 times is identity, so undoing k shuffles is the same as n - 1 - k
        let (a, b) = power(simplify(&techniques, n), n - 1 - k, n);

        Some(((a as u128 * 2020 + b as u128) % n as u128).to_string())
    }
}
