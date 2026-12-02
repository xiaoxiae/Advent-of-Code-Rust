use crate::util::Day;

pub struct D21;
crate::register!(D21);

#[derive(Debug)]
enum Instruction {
    AddR(usize, usize, usize),
    AddI(usize, usize, usize),
    MulR(usize, usize, usize),
    MulI(usize, usize, usize),
    BanR(usize, usize, usize),
    BanI(usize, usize, usize),
    BorR(usize, usize, usize),
    BorI(usize, usize, usize),
    SetR(usize, usize),
    SetI(usize, usize),
    GtIR(usize, usize, usize),
    GtRI(usize, usize, usize),
    GtRR(usize, usize, usize),
    EqIR(usize, usize, usize),
    EqRI(usize, usize, usize),
    EqRR(usize, usize, usize),
}

fn parse(input: &str) -> (usize, Vec<Instruction>) {
    let mut lines = input.lines();

    let ip_register = lines
        .next()
        .unwrap()
        .split_whitespace()
        .last()
        .unwrap()
        .parse::<usize>()
        .unwrap();

    let mut instructions = vec![];

    for line in lines {
        let parts = line.split_whitespace().collect::<Vec<_>>();
        let a = parts[1].parse::<usize>().unwrap();
        let b = parts[2].parse::<usize>().unwrap();
        let c = parts[3].parse::<usize>().unwrap();

        let instruction = match parts[0].as_ref() {
            "addr" => Instruction::AddR(a, b, c),
            "addi" => Instruction::AddI(a, b, c),
            "mulr" => Instruction::MulR(a, b, c),
            "muli" => Instruction::MulI(a, b, c),
            "banr" => Instruction::BanR(a, b, c),
            "bani" => Instruction::BanI(a, b, c),
            "borr" => Instruction::BorR(a, b, c),
            "bori" => Instruction::BorI(a, b, c),
            "setr" => Instruction::SetR(a, c),
            "seti" => Instruction::SetI(a, c),
            "gtir" => Instruction::GtIR(a, b, c),
            "gtri" => Instruction::GtRI(a, b, c),
            "gtrr" => Instruction::GtRR(a, b, c),
            "eqir" => Instruction::EqIR(a, b, c),
            "eqri" => Instruction::EqRI(a, b, c),
            "eqrr" => Instruction::EqRR(a, b, c),
            _ => unreachable!(),
        };

        instructions.push(instruction);
    }

    (ip_register, instructions)
}

/// Execute a single instruction against the register file.
fn step(instruction: &Instruction, r: &mut [usize]) {
    match instruction {
        Instruction::AddR(a, b, c) => r[*c] = r[*a] + r[*b],
        Instruction::AddI(a, b, c) => r[*c] = r[*a] + *b,
        Instruction::MulR(a, b, c) => r[*c] = r[*a] * r[*b],
        Instruction::MulI(a, b, c) => r[*c] = r[*a] * *b,
        Instruction::BanR(a, b, c) => r[*c] = r[*a] & r[*b],
        Instruction::BanI(a, b, c) => r[*c] = r[*a] & *b,
        Instruction::BorR(a, b, c) => r[*c] = r[*a] | r[*b],
        Instruction::BorI(a, b, c) => r[*c] = r[*a] | *b,
        Instruction::SetR(a, c) => r[*c] = r[*a],
        Instruction::SetI(a, c) => r[*c] = *a,
        Instruction::GtIR(a, b, c) => r[*c] = (*a > r[*b]) as usize,
        Instruction::GtRI(a, b, c) => r[*c] = (r[*a] > *b) as usize,
        Instruction::GtRR(a, b, c) => r[*c] = (r[*a] > r[*b]) as usize,
        Instruction::EqIR(a, b, c) => r[*c] = (*a == r[*b]) as usize,
        Instruction::EqRI(a, b, c) => r[*c] = (r[*a] == *b) as usize,
        Instruction::EqRR(a, b, c) => r[*c] = (r[*a] == r[*b]) as usize,
    }
}

impl Day for D21 {
    fn solve_part1(&self, input: &str) -> Option<String> {
        let (_ip_register, _instructions) = parse(input);

        // TODO: the program compares r0 against some register exactly once (the
        // `eqrr ... 0` line). The lowest r0 that halts fastest is the value that
        // register holds the first time that comparison is reached.
        None
    }

    fn solve_part2(&self, input: &str) -> Option<String> {
        let (_ip_register, _instructions) = parse(input);

        // TODO: run until the comparison value repeats; the answer is the last
        // distinct value seen (most instructions before halting).
        None
    }
}
