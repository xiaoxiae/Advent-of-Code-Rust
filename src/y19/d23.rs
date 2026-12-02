//! Day 23: Category Six
//! 50 networked Intcode computers (NICs) exchanging (X, Y) packets.
use crate::util::Day;
use crate::y19_intcode::Intcode;

pub struct D23;
crate::register!(D23);

/// Boot 50 NICs, each fed its network address (0..50) as the first input.
fn parse(input: &str) -> Vec<Intcode> {
    let prog = Intcode::parse(input);
    (0..50)
        .map(|addr| {
            let mut nic = Intcode::new(&prog);
            nic.input(addr);
            nic
        })
        .collect()
}

impl Day for D23 {
    fn solve_part1(&self, input: &str) -> Option<String> {
        let _network = parse(input);
        None
    }

    fn solve_part2(&self, input: &str) -> Option<String> {
        let _network = parse(input);
        None
    }
}
