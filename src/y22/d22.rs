use crate::util::Day;

pub struct D22;
crate::register!(D22);

enum Instruction {
    Move(usize),
    Turn(usize),
}

const DELTAS: [(i64, i64); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

const SIDE: i64 = 50;

/// (face, orientation leaving it) -> (face, orientation entering it, whether the edge is flipped),
type Edge = ((usize, usize), usize, (usize, usize), usize, bool);

/// part 1 -- no cube
const FLAT_EDGES: [Edge; 14] = [
    ((1, 0), 3, (1, 2), 3, false), // A up -> E
    ((1, 0), 2, (2, 0), 2, false), // A left -> B
    ((2, 0), 3, (2, 0), 3, false), // B up -> B
    ((2, 0), 0, (1, 0), 0, false), // B right -> A
    ((2, 0), 1, (2, 0), 1, false), // B down -> B
    ((1, 1), 2, (1, 1), 2, false), // C left -> C
    ((1, 1), 0, (1, 1), 0, false), // C right -> C
    ((0, 2), 3, (0, 3), 3, false), // D up -> F
    ((0, 2), 2, (1, 2), 2, false), // D left -> E
    ((1, 2), 0, (0, 2), 0, false), // E right -> D
    ((1, 2), 1, (1, 0), 1, false), // E down -> A
    ((0, 3), 0, (0, 3), 0, false), // F right -> F
    ((0, 3), 1, (0, 2), 1, false), // F down -> D
    ((0, 3), 2, (0, 3), 2, false), // F left -> F
];

/// part 2 -- hard-coded for my input, TODO generic here
///
///   .AB
///   .C.
///   DE.
///   F..
const CUBE_EDGES: [Edge; 14] = [
    ((1, 0), 3, (0, 3), 0, false), // A up -> F from the left
    ((1, 0), 2, (0, 2), 0, true),  // A left -> D from the left
    ((2, 0), 3, (0, 3), 3, false), // B up -> F from the bottom
    ((2, 0), 0, (1, 2), 2, true),  // B right -> E from the right
    ((2, 0), 1, (1, 1), 2, false), // B down -> C from the right
    ((1, 1), 2, (0, 2), 1, false), // C left -> D from the top
    ((1, 1), 0, (2, 0), 3, false), // C right -> B from the bottom
    ((0, 2), 3, (1, 1), 0, false), // D up -> C from the left
    ((0, 2), 2, (1, 0), 0, true),  // D left -> A from the left
    ((1, 2), 0, (2, 0), 2, true),  // E right -> B from the right
    ((1, 2), 1, (0, 3), 2, false), // E down -> F from the right
    ((0, 3), 0, (1, 2), 3, false), // F right -> E from the bottom
    ((0, 3), 1, (2, 0), 1, false), // F down -> B from the top
    ((0, 3), 2, (1, 0), 1, false), // F left -> A from the top
];

fn parse(input: &str) -> (Vec<Vec<u8>>, Vec<Instruction>) {
    let (map, path) = input.split_once("\n\n").unwrap();

    let field = map.lines().map(|line| line.as_bytes().to_vec()).collect();

    let mut instructions = Vec::new();
    let mut distance = 0;
    for c in path.trim().bytes() {
        match c {
            b'R' | b'L' => {
                instructions.push(Instruction::Move(distance));
                instructions.push(Instruction::Turn(if c == b'R' { 1 } else { 3 }));
                distance = 0;
            }
            digit => distance = distance * 10 + (digit - b'0') as usize,
        }
    }
    instructions.push(Instruction::Move(distance));

    (field, instructions)
}

/// Follows the path, crossing `edges` when walking off the net; returns the password
fn walk(input: &str, edges: &[Edge; 14]) -> i64 {
    let (field, instructions) = parse(input);
    let tile = |x: i64, y: i64| {
        field
            .get(y as usize)
            .and_then(|row| row.get(x as usize))
            .copied()
            .unwrap_or(b' ')
    };

    let (mut x, mut y, mut orientation) = (
        field[0].iter().position(|&c| c == b'.').unwrap() as i64,
        0,
        0,
    );
    for instruction in instructions {
        match instruction {
            Instruction::Turn(turn) => orientation = (orientation + turn) % 4,
            Instruction::Move(distance) => {
                for _ in 0..distance {
                    let (dx, dy) = DELTAS[orientation];
                    let (mut nx, mut ny, mut norientation) = (x + dx, y + dy, orientation);

                    if tile(nx, ny) == b' ' {
                        let face = ((x / SIDE) as usize, (y / SIDE) as usize);
                        let &(_, _, (fx, fy), to, flip) = edges
                            .iter()
                            .find(|&&(from, o, ..)| from == face && o == orientation)
                            .unwrap();

                        // position along the edge we're leaving, along the one we're entering
                        let along = if orientation % 2 == 0 {
                            y % SIDE
                        } else {
                            x % SIDE
                        };
                        let along = if flip { SIDE - 1 - along } else { along };

                        let (lx, ly) = match to {
                            0 => (0, along),
                            1 => (along, 0),
                            2 => (SIDE - 1, along),
                            _ => (along, SIDE - 1),
                        };
                        (nx, ny, norientation) = (fx as i64 * SIDE + lx, fy as i64 * SIDE + ly, to);
                    }

                    if tile(nx, ny) == b'#' {
                        break;
                    }
                    (x, y, orientation) = (nx, ny, norientation);
                }
            }
        }
    }

    1000 * (y + 1) + 4 * (x + 1) + orientation as i64
}

impl Day for D22 {
    fn solve_part1(&self, input: &str) -> Option<String> {
        Some(walk(input, &FLAT_EDGES).to_string())
    }

    fn solve_part2(&self, input: &str) -> Option<String> {
        Some(walk(input, &CUBE_EDGES).to_string())
    }
}
