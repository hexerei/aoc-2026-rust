use std::collections::{BTreeSet, VecDeque};

use itertools::{Itertools, repeat_n};
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::space0,
    multi::separated_list1,
    sequence::{delimited, preceded, separated_pair},
};

advent_of_code::solution!(5);

// Fancy microwave operations
#[derive(Debug, Clone, PartialEq, Eq)]
enum Op {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace { target: u64, value: u64 },
    Octalize,
    Backspace,
}

// fancy microwave screen
#[derive(Default, Clone, PartialEq, Eq)]
struct Screen {
    value: u64,
}
impl Screen {
    fn press(&mut self, op: &Op) {
        let new_value: u64 = match op {
            Op::Append(value) => self.value * 10 + value,
            Op::Multiply(value) => self.value * value,
            Op::Divide(value) => self.value / value,
            Op::Replace { target, value } => self
                .value
                .to_string()
                .replace(&target.to_string(), &value.to_string())
                .parse::<u64>()
                .unwrap(),
            Op::Octalize => format!("{:o}", self.value).parse::<u64>().unwrap(),
            Op::Backspace => self.value / 10,
        };
        if new_value as i32 <= 9999 {
            self.value = new_value;
        }
    }
}

fn parse_ops(input: &str) -> IResult<&str, Vec<Op>> {
    separated_list1(space0, operation).parse(input)
}
fn operation(input: &str) -> IResult<&str, Op> {
    delimited(
        tag("["),
        alt((
            separated_pair(
                nom::character::complete::u64,
                tag("->"),
                nom::character::complete::u64,
            )
            .map(|(target, value)| Op::Replace { target, value }),
            nom::character::complete::u64.map(Op::Append),
            preceded(tag("*"), nom::character::complete::u64).map(Op::Multiply),
            preceded(tag("/"), nom::character::complete::u64).map(Op::Divide),
            tag("oct").map(|_| Op::Octalize),
            tag("bksp").map(|_| Op::Backspace),
        )),
        tag("]"),
    )
    .parse(input)
}

pub fn part_one(input: &str) -> Option<u64> {
    let (_, operations) = parse_ops(input).unwrap();
    let mut results = BTreeSet::default();
    for ops in operations
        .iter()
        .permutations(1)
        .chain(repeat_n(operations.iter(), 2).multi_cartesian_product())
        .chain(repeat_n(operations.iter(), 3).multi_cartesian_product())
    {
        let mut screen = Screen::default();
        for op in ops {
            screen.press(op);
        }
        results.insert(screen.value);
    }
    Some(results.iter().sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    let (_, operations) = parse_ops(input).unwrap();
    let mut results = BTreeSet::default();

    let mut next_result = VecDeque::from([Screen::default()]);
    while let Some(display) = next_result.pop_front() {
        for op in operations.iter() {
            let mut screen = display.clone();
            screen.press(op);
            if !results.contains(&screen.value) {
                results.insert(screen.value);
                next_result.push_back(screen);
            }
        }
    }
    Some(results.iter().sum::<u64>())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
