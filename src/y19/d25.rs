use std::fs::OpenOptions;
use std::io::{self, Write};

use crate::util::Day;
use crate::y19_intcode::{Intcode, Step};

pub struct D25;
crate::register!(D25);

fn parse(input: &str) -> Intcode {
    Intcode::from_input(input)
}

fn try_combinations(items: Vec<&str>, droid: &mut Intcode) {}

impl Day for D25 {
    fn solve_part1(&self, input: &str) -> Option<String> {
        let mut droid = parse(input);
        let mut input;

        match std::fs::read_to_string("/tmp/solution.txt") {
            Err(_) => input = String::new(),
            Ok(value) => input = value,
        }

        // let mut solution = Vec::new();

        // let mut file = OpenOptions::new()
        //     .create(true)
        //     .write(true)
        //     .truncate(true)
        //     .open("/tmp/solution.txt")
        //     .unwrap();

        // writeln!(file, "{}", input).unwrap();
        droid.input_ascii(input.as_str());

        loop {
            match droid.run() {
                Step::Output(v) => print!("{}", (v as u8) as char),
                Step::Halt => return None,
                Step::NeedInput => {
                    break;

                    // let mut line = String::new();
                    // _ = io::stdin().read_line(&mut line);
                    // droid.input_ascii(line.as_str());
                    // // write!(file, "{}", line).unwrap();

                    // solution.push(line);
                }
            }
        }

        try_combinations(
            Vec::from([
                "food ration",
                "fixed point",
                "weather machine",
                "semiconductor",
                "planetoid",
                "coin",
                "pointer",
                "klein bottle",
            ]),
            &mut droid,
        );

        None
    }

    // Day 25 has no part 2 (the final star is awarded for finishing the calendar).
}
