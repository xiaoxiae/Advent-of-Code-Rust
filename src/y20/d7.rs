//! Auto-translated from the original Python solution by an LLM (Claude Code).
//! Not yet hand-reviewed or rewritten for idiomatic Rust / performance.
//! Original: https://github.com/xiaoxiae/Advent-of-Code-2020/tree/master/07
use crate::util::Day;
use rustc_hash::FxHashMap;

pub struct D7;
crate::register!(D7);

/// Replicates Python's `str.strip(chars)` semantics: removes any leading and
/// trailing characters that are contained in `chars`.
fn strip_chars<'a>(s: &'a str, chars: &str) -> &'a str {
    s.trim_matches(|c: char| chars.contains(c))
}

/// Parse the input into a map: bag -> {contained_bag -> count}.
fn parse(input: &str) -> FxHashMap<String, FxHashMap<String, i64>> {
    let mut bags: FxHashMap<String, FxHashMap<String, i64>> = FxHashMap::default();

    for line in input.lines() {
        let line = line.trim_end_matches(['\r']);
        if line.is_empty() {
            continue;
        }

        let parts: Vec<&str> = line.splitn(2, " bags contain ").collect();
        let bag = parts[0];
        let spec = parts[1];

        for other in spec.split(", ") {
            // .strip(".").strip("bag").strip("bags").strip()
            let other = strip_chars(other, ".");
            let other = strip_chars(other, "bag");
            let other = strip_chars(other, "bags");
            let other = other.trim();

            if other == "no other" {
                bags.entry(bag.to_string()).or_default();
            } else {
                bags.entry(bag.to_string()).or_default();

                // count, o = other.split(" ", 1)
                let mut it = other.splitn(2, ' ');
                let count = it.next().unwrap();
                let o = it.next().unwrap();

                bags.get_mut(bag)
                    .unwrap()
                    .insert(o.to_string(), count.parse::<i64>().unwrap());
            }
        }
    }

    bags
}

fn contains_target(
    bags: &FxHashMap<String, FxHashMap<String, i64>>,
    bag: &str,
    target: &str,
) -> bool {
    let inner = match bags.get(bag) {
        Some(m) => m,
        None => return false,
    };

    if inner.contains_key(target) {
        return true;
    }

    inner.keys().any(|b| contains_target(bags, b, target))
}

fn recursive_sum(bags: &FxHashMap<String, FxHashMap<String, i64>>, bag: &str) -> i64 {
    let inner = match bags.get(bag) {
        Some(m) => m,
        None => return 0,
    };

    if inner.is_empty() {
        return 0;
    }

    let mut total = 0i64;
    for (b, i) in inner.iter() {
        total += recursive_sum(bags, b) * i + i;
    }
    total
}

impl Day for D7 {
    fn solve_part1(&self, input: &str) -> Option<String> {
        let bags = parse(input);
        let target = "shiny gold";

        let mut count = 0i64;
        for bag in bags.keys() {
            if contains_target(&bags, bag, target) {
                count += 1;
            }
        }

        Some(count.to_string())
    }

    fn solve_part2(&self, input: &str) -> Option<String> {
        let bags = parse(input);
        Some(recursive_sum(&bags, "shiny gold").to_string())
    }
}
