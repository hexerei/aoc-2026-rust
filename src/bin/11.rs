advent_of_code::solution!(11);

use std::collections::BTreeMap;

use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{self, line_ending},
    combinator::opt,
    multi::separated_list1,
    sequence::{preceded, terminated},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    /// acc = acc + X
    Add(i64),
    /// acc = X - acc
    SubFrom(i64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cond {
    Lt(i64),
    Gt(i64),
}

impl Cond {
    fn matches(&self, acc: i64) -> bool {
        match *self {
            Cond::Lt(x) => acc < x,
            Cond::Gt(x) => acc > x,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Instruction {
    op: Op,
    cond: Option<Cond>,
}

impl Instruction {
    fn apply(&self, acc: i64) -> i64 {
        if self.cond.is_some_and(|c| !c.matches(acc)) {
            return acc;
        }
        match self.op {
            Op::Add(x) => acc + x,
            Op::SubFrom(x) => x - acc,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Accumulator {
    instructions: Vec<Instruction>,
}

/// inclusive ranges (lo, hi, n)
type Counts = Vec<(i128, i128, i128)>;

/// Stands in for -inf/+inf; far enough out that shifts and reflections cannot reach real values.
const INF: i128 = 1 << 100;

impl Accumulator {
    fn run(&self, acc: i64) -> i64 {
        self.instructions.iter().fold(acc, |acc, i| i.apply(acc))
    }

    /// number of start values run to target
    fn preimages(&self, target: i64) -> u64 {
        let mut counts: Counts = vec![(-INF, INF, 1)];
        for ins in &self.instructions {
            let (lo, hi) = match ins.cond {
                None => (-INF, INF),
                Some(Cond::Lt(x)) => (-INF, x as i128 - 1),
                Some(Cond::Gt(x)) => (x as i128 + 1, INF),
            };
            let mut next = Counts::new();
            for &(a, b, n) in &counts {
                if a < lo {
                    next.push((a, b.min(lo - 1), n));
                }
                if b > hi {
                    next.push((a.max(hi + 1), b, n));
                }
                let (a, b) = (a.max(lo), b.min(hi));
                if a <= b {
                    next.push(match ins.op {
                        Op::Add(x) => (a + x as i128, b + x as i128, n),
                        Op::SubFrom(x) => (x as i128 - b, x as i128 - a, n),
                    });
                }
            }
            counts = merge(next);
        }
        let t = target as i128;
        counts
            .iter()
            .filter(|&&(a, b, _)| a <= t && t <= b)
            .map(|&(_, _, n)| n as u64)
            .sum()
    }
}

/// sum overlapping ranges, drop zero counts.
fn merge(ranges: Counts) -> Counts {
    let mut deltas = BTreeMap::new();
    for (lo, hi, n) in ranges {
        *deltas.entry(lo).or_insert(0) += n;
        *deltas.entry(hi + 1).or_insert(0) -= n;
    }
    let mut out = Counts::new();
    let mut n = 0;
    for ((&lo, &delta), &next) in deltas.iter().zip(deltas.keys().skip(1)) {
        n += delta;
        if n != 0 {
            out.push((lo, next - 1, n));
        }
    }
    out
}

fn accumulator(input: &str) -> IResult<&str, Accumulator> {
    terminated(separated_list1(line_ending, instruction), opt(line_ending))
        .map(|instructions| Accumulator { instructions })
        .parse(input)
}

fn instruction(input: &str) -> IResult<&str, Instruction> {
    (preceded(tag("acc = "), op), opt(cond))
        .map(|(op, cond)| Instruction { op, cond })
        .parse(input)
}

fn op(input: &str) -> IResult<&str, Op> {
    alt((
        preceded(tag("acc + "), complete::i64).map(Op::Add),
        terminated(complete::i64, tag(" - acc")).map(Op::SubFrom),
    ))
    .parse(input)
}

fn cond(input: &str) -> IResult<&str, Cond> {
    preceded(
        tag(" if acc "),
        alt((
            preceded(tag("< "), complete::i64).map(Cond::Lt),
            preceded(tag("> "), complete::i64).map(Cond::Gt),
        )),
    )
    .parse(input)
}

fn parse(input: &str) -> Accumulator {
    let (rest, acc) = accumulator(input).unwrap();
    assert!(rest.is_empty(), "unparsed input: {rest:?}");
    acc
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(parse(input).run(2026) as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(parse(input).preimages(2026))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(3545));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(40));
    }
}
