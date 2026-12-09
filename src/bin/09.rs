advent_of_code::solution!(9);

use std::collections::HashMap;

use glam::IVec2;
use nom::{
    IResult, Parser,
    branch::alt,
    character::complete::{self, line_ending},
    combinator::{iterator, opt},
    sequence::preceded,
};
use nom_locate::{LocatedSpan, position};

#[derive(Debug)]
enum Trace {
    Obstructed,
    Damaged,
    Vertical,
    Horizontal,
    BottomRight,
    BottomLeft,
    TopRight,
    TopLeft,
}
impl std::fmt::Display for Trace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let c = match self {
            Trace::Obstructed => '#',
            Trace::Damaged => '.',
            Trace::Vertical => '|',
            Trace::Horizontal => '-',
            Trace::BottomRight => 'F',
            Trace::BottomLeft => '7',
            Trace::TopRight => 'L',
            Trace::TopLeft => 'J',
        };
        use std::fmt::Write;
        f.write_char(c)
    }
}
type Span<'a> = LocatedSpan<&'a str>;

fn board(input: Span) -> IResult<Span, HashMap<IVec2, Trace>> {
    let mut it = iterator(
        input,
        preceded(
            opt(line_ending),
            (
                position.map(|span: Span| IVec2 {
                    x: span.get_column() as i32 - 1,
                    y: span.location_line() as i32 - 1,
                }),
                trace,
            ),
        ),
    );

    let traces = it.by_ref().collect::<HashMap<IVec2, Trace>>();
    let res: IResult<_, _> = it.finish();

    Ok((res?.0, traces))
}

fn trace(input: Span) -> IResult<Span, Trace> {
    alt((
        complete::char('#').map(|_| Trace::Obstructed),
        complete::char('.').map(|_| Trace::Damaged),
        complete::char('|').map(|_| Trace::Vertical),
        complete::char('-').map(|_| Trace::Horizontal),
        complete::char('F').map(|_| Trace::BottomRight),
        complete::char('7').map(|_| Trace::BottomLeft),
        complete::char('L').map(|_| Trace::TopRight),
        complete::char('J').map(|_| Trace::TopLeft),
    ))
    .parse(input)
}

fn score((pos, trace): (&IVec2, &Trace)) -> u64 {
    let base_print_time = match trace {
        Trace::Obstructed => 0,
        Trace::Damaged => 0,
        Trace::Vertical => 2,
        Trace::Horizontal => 3,
        Trace::BottomRight => 5,
        Trace::BottomLeft => 7,
        Trace::TopRight => 11,
        Trace::TopLeft => 13,
    };
    let total = base_print_time * (1 + pos.y as u64 + pos.x as u64 * 1000);
    total
}

fn print_traces(traces: &HashMap<IVec2, Trace>) {
    println!("");
    let max_x = traces.keys().map(|IVec2 { x, y: _ }| x).max().unwrap() + 1;
    let max_y = traces.keys().map(|IVec2 { x: _, y }| y).max().unwrap() + 1;
    for y in 0..max_y {
        for x in 0..max_x {
            print!("{}", traces.get(&IVec2::new(x, y)).unwrap());
        }
        print!("\n");
    }
    println!("");
}

fn connect(use_right: bool, use_left: bool, use_down: bool, use_up: bool) -> Trace {
    let mut connection = IVec2::ZERO;
    if use_right {
        connection += IVec2::X;
    };
    if use_left {
        connection += IVec2::NEG_X;
    };
    if use_down {
        connection += IVec2::Y;
    };
    if use_up {
        connection += IVec2::NEG_Y;
    };
    let new_connection = match connection {
        IVec2::ZERO if use_right => Trace::Horizontal,
        IVec2::ZERO if use_down => Trace::Vertical,
        IVec2 { x: 1, y: 1 } => Trace::BottomRight,
        IVec2 { x: -1, y: 1 } => Trace::BottomLeft,
        IVec2 { x: 1, y: -1 } => Trace::TopRight,
        IVec2 { x: -1, y: -1 } => Trace::TopLeft,
        _ => unreachable!(""),
    };
    new_connection
}

fn fix_connections(traces: &mut HashMap<IVec2, Trace>, pos: IVec2, include_damaged: bool) -> bool {
    let damaged = |v: &Trace| include_damaged && matches!(v, Trace::Damaged);
    let right = traces.get(&(pos + IVec2::X)).is_some_and(|v| {
        matches!(v, Trace::Horizontal | Trace::BottomLeft | Trace::TopLeft) || damaged(v)
    });
    let left = traces.get(&(pos + IVec2::NEG_X)).is_some_and(|v| {
        matches!(v, Trace::Horizontal | Trace::BottomRight | Trace::TopRight) || damaged(v)
    });

    let down = traces.get(&(pos + IVec2::Y)).is_some_and(|v| {
        matches!(v, Trace::Vertical | Trace::TopLeft | Trace::TopRight) || damaged(v)
    });

    let up = traces.get(&(pos + IVec2::NEG_Y)).is_some_and(|v| {
        matches!(v, Trace::Vertical | Trace::BottomLeft | Trace::BottomRight) || damaged(v)
    });

    let count = [right, left, down, up]
        .iter()
        .filter(|valid| **valid)
        .count();

    if count == 2 {
        *traces.get_mut(&pos).unwrap() = connect(right, left, down, up);
        return true;
    }

    false
}

pub fn part_one(input: &str) -> Option<u64> {
    let (_input, mut traces) = board(input.into()).unwrap();
    repair_forced(&mut traces);
    print_traces(&traces);
    let sum = traces.iter().map(score).sum::<u64>();
    Some(sum)
}

fn repair_forced(traces: &mut HashMap<IVec2, Trace>) {
    let mut modified = true;
    while modified {
        modified = false;
        let next_traces: Vec<_> = traces
            .iter()
            .filter(|(_, trace)| matches!(trace, Trace::Damaged))
            .map(|(pos, _)| pos)
            .copied()
            .collect();
        for pos in next_traces {
            if fix_connections(traces, pos, false) {
                modified = true;
                continue;
            }
            if fix_connections(traces, pos, true) {
                modified = true;
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Edge {
    Unknown,
    Yes,
    No,
}

const DIRS: [IVec2; 4] = [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y];
fn trace_dirs(trace: &Trace) -> Option<[bool; 4]> {
    match trace {
        Trace::Obstructed | Trace::Damaged => None,
        Trace::Horizontal => Some([true, true, false, false]),
        Trace::Vertical => Some([false, false, true, true]),
        Trace::BottomRight => Some([true, false, true, false]),
        Trace::BottomLeft => Some([false, true, true, false]),
        Trace::TopRight => Some([true, false, false, true]),
        Trace::TopLeft => Some([false, true, false, true]),
    }
}

#[derive(Clone)]
struct Circuit {
    width: i32,
    open: Vec<bool>,
    edges: Vec<[Edge; 4]>,
    partner: Vec<usize>,
    cells: usize,
    linked: usize,
    queue: Vec<usize>,
}

impl Circuit {
    fn new(traces: &HashMap<IVec2, Trace>) -> Option<Circuit> {
        let width = traces.keys().map(|p| p.x).max()? + 1;
        let height = traces.keys().map(|p| p.y).max()? + 1;
        let n = (width * height) as usize;
        let is_open = |pos: IVec2| {
            traces
                .get(&pos)
                .is_some_and(|t| !matches!(t, Trace::Obstructed))
        };

        let mut circuit = Circuit {
            width,
            open: vec![false; n],
            edges: vec![[Edge::Unknown; 4]; n],
            partner: (0..n).collect(),
            cells: 0,
            linked: 0,
            queue: (0..n).collect(),
        };
        for (i, open) in circuit.open.iter_mut().enumerate() {
            let pos = IVec2::new(i as i32 % width, i as i32 / width);
            *open = is_open(pos);
            if *open {
                circuit.cells += 1;
            }
            for d in 0..4 {
                if !*open || !is_open(pos + DIRS[d]) {
                    circuit.edges[i][d] = Edge::No;
                }
            }
        }
        for (pos, trace) in traces {
            let Some(dirs) = trace_dirs(trace) else {
                continue;
            };
            let i = (pos.y * width + pos.x) as usize;
            for d in 0..4 {
                let edge = if dirs[d] { Edge::Yes } else { Edge::No };
                if !circuit.set(i, d, edge) {
                    return None;
                }
            }
        }
        Some(circuit)
    }

    fn neighbor(&self, i: usize, d: usize) -> usize {
        let pos = IVec2::new(i as i32 % self.width, i as i32 / self.width) + DIRS[d];
        (pos.y * self.width + pos.x) as usize
    }

    fn count(&self, i: usize, edge: Edge) -> usize {
        self.edges[i].iter().filter(|e| **e == edge).count()
    }

    /// Set edge `d` of cell `i` (and the matching edge of its neighbor).
    /// Returns false on contradiction.
    fn set(&mut self, i: usize, d: usize, edge: Edge) -> bool {
        let current = self.edges[i][d];
        if current == edge {
            return true;
        }
        if current != Edge::Unknown {
            return false;
        }
        let j = self.neighbor(i, d);
        if edge == Edge::Yes && (self.count(i, Edge::Yes) == 2 || self.count(j, Edge::Yes) == 2) {
            return false;
        }
        self.edges[i][d] = edge;
        self.edges[j][d ^ 1] = edge;
        self.queue.extend([i, j]);
        if edge == Edge::Yes {
            self.linked += 1;
            let (pi, pj) = (self.partner[i], self.partner[j]);
            if pi == j {
                // closes a loop: only allowed as the very last edge
                return self.linked == self.cells;
            }
            self.partner[pi] = pj;
            self.partner[pj] = pi;
            self.queue.extend([pi, pj]);
        }
        true
    }

    fn check(&mut self, i: usize) -> bool {
        if !self.open[i] {
            return true;
        }
        let yes = self.count(i, Edge::Yes);
        let unknown = self.count(i, Edge::Unknown);
        if yes > 2 || yes + unknown < 2 {
            return false;
        }
        for d in 0..4 {
            if self.edges[i][d] != Edge::Unknown {
                continue;
            }
            let edge = if yes == 2 {
                Edge::No
            } else if yes + unknown == 2 {
                Edge::Yes
            } else if yes == 1
                && self.neighbor(i, d) == self.partner[i]
                && self.linked + 1 < self.cells
            {
                Edge::No
            } else {
                continue;
            };
            if !self.set(i, d, edge) {
                return false;
            }
        }
        true
    }

    fn propagate(&mut self) -> bool {
        while let Some(i) = self.queue.pop() {
            if !self.check(i) {
                return false;
            }
        }
        true
    }

    /// pick path with the fewest choices
    fn pick(&self) -> Option<(usize, usize)> {
        (0..self.open.len())
            .filter(|&i| self.open[i] && self.count(i, Edge::Unknown) > 0)
            .min_by_key(|&i| (self.count(i, Edge::Yes) != 1, self.count(i, Edge::Unknown)))
            .map(|i| {
                let d = (0..4).find(|&d| self.edges[i][d] == Edge::Unknown).unwrap();
                (i, d)
            })
    }

    fn solve(mut self) -> Option<Circuit> {
        loop {
            if !self.propagate() {
                return None;
            }
            let Some((i, d)) = self.pick() else {
                return (self.linked == self.cells).then_some(self);
            };
            let mut guess = self.clone();
            if guess.set(i, d, Edge::Yes)
                && let Some(solved) = guess.solve()
            {
                return Some(solved);
            }
            if !self.set(i, d, Edge::No) {
                return None;
            }
        }
    }

    fn traces(&self) -> HashMap<IVec2, Trace> {
        (0..self.open.len())
            .map(|i| {
                let pos = IVec2::new(i as i32 % self.width, i as i32 / self.width);
                let trace = if self.open[i] {
                    let [r, l, d, u] = self.edges[i].map(|e| e == Edge::Yes);
                    connect(r, l, d, u)
                } else {
                    Trace::Obstructed
                };
                (pos, trace)
            })
            .collect()
    }
}

pub fn part_two(input: &str) -> Option<u64> {
    let (_input, mut traces) = board(input.into()).unwrap();
    repair_forced(&mut traces);
    let traces = Circuit::new(&traces)?.solve()?.traces();
    print_traces(&traces);
    Some(traces.iter().map(score).sum::<u64>())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(290521));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(662985));
    }
}
