use std::collections::HashMap;
use std::ops::Add;

use faer::Mat;

use crate::util::Day;

pub struct D7;
crate::register!(D7);

type Vertex = usize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Position(isize, isize);

impl Add for Position {
    type Output = Position;

    fn add(self, other: Position) -> Position {
        Position(self.0 + other.0, self.1 + other.1)
    }
}

impl Position {
    fn midpoint(self, other: Position) -> Position {
        Position((self.0 + other.0) / 2, (self.1 + other.1) / 2)
    }
}

type Positions = Vec<Option<Position>>;

#[derive(Debug, Clone, Copy)]
enum Operation {
    At(Position),
    Offset(Vertex, Position),
    Between(Vertex, Vertex),
}

#[derive(Debug)]
struct Graph {
    constraints: Vec<(Vertex, Operation)>,
    names: Vec<String>,
}

impl Graph {
    fn parse(input: &str) -> (Graph, Vertex, Vertex) {
        let vec = |pos: &str| {
            let (x, y) = pos.split_once(',').unwrap();
            Position(x.parse().unwrap(), y.parse().unwrap())
        };

        let mut count = 0;
        let mut vertices: HashMap<String, Vertex> = HashMap::new();
        let mut v = |name: &str| {
            *vertices.entry(name.to_string()).or_insert_with(|| {
                count += 1;
                count - 1
            })
        };

        let constraints: Vec<(Vertex, Operation)> = input
            .lines()
            .map(
                |row| match row.split_whitespace().collect::<Vec<&str>>().as_slice() {
                    [a, "is", "at", pos] => (v(a), Operation::At(vec(pos))),
                    [a, "is", pos, "from", b] => (v(a), Operation::Offset(v(b), vec(pos))),
                    [a, "is", "between", b, "and", c] => (v(a), Operation::Between(v(b), v(c))),
                    _ => unreachable!(),
                },
            )
            .collect();

        let shovel = vertices["SHOVEL"];
        let x = vertices["X"];

        let mut names = vec![String::new(); count];
        for (name, id) in vertices {
            names[id] = name;
        }

        (Graph { constraints, names }, shovel, x)
    }
}

/// The first part is well-behaved and we don't have to solve any equations
fn recurse(vertex: Vertex, graph: &Graph, positions: &mut Positions) -> Position {
    if let Some(position) = positions[vertex] {
        return position;
    }

    let operation = graph
        .constraints
        .iter()
        .rev()
        .find(|(a, _)| *a == vertex)
        .map(|&(_, op)| op);

    let pos = match operation {
        Some(Operation::At(pos)) => pos,
        Some(Operation::Offset(a, offset)) => recurse(a, graph, positions).add(offset),
        Some(Operation::Between(a, b)) => {
            recurse(a, graph, positions).midpoint(recurse(b, graph, positions))
        }
        None => unreachable!("vertex {:?} has no operation", graph.names[vertex]),
    };

    positions[vertex] = Some(pos);

    pos
}

impl Day for D7 {
    fn solve_part1(&self, input: &str) -> Option<String> {
        let (graph, shovel, _) = Graph::parse(input);

        let shovel_position = recurse(shovel, &graph, &mut vec![None; graph.names.len()]);

        Some(format!("{},{}", shovel_position.0, shovel_position.1))
    }

    fn solve_part2(&self, input: &str) -> Option<String> {
        let (graph, _, x) = Graph::parse(input);

        // we doin' linear algebra
        //
        // a is at p             ->  a = p
        // a is d from b         ->  a - b = d
        // a is between b and c  ->  2a - b - c = 0
        let mut a = Mat::<f64>::zeros(graph.constraints.len(), graph.names.len());
        let mut b = Mat::<f64>::zeros(graph.constraints.len(), 2);

        for (i, &(v, op)) in graph.constraints.iter().enumerate() {
            match op {
                Operation::At(p) => {
                    a[(i, v)] = 1.0;
                    b[(i, 0)] = p.0 as f64;
                    b[(i, 1)] = p.1 as f64;
                }
                Operation::Offset(u, d) => {
                    a[(i, v)] += 1.0;
                    a[(i, u)] -= 1.0;
                    b[(i, 0)] = d.0 as f64;
                    b[(i, 1)] = d.1 as f64;
                }
                Operation::Between(u, w) => {
                    a[(i, v)] += 2.0;
                    a[(i, u)] -= 1.0;
                    a[(i, w)] -= 1.0;
                }
            }
        }

        // we're underdetermined, but things cancel out so that X can still be calculated
        // pseudoinverse gives one solution, which is good enough since X is the same in all
        let solution = a.svd().unwrap().pseudoinverse() * &b;

        Some(format!(
            "{},{}",
            solution[(x, 0)].round(),
            solution[(x, 1)].round()
        ))
    }
}
