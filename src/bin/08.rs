advent_of_code::solution!(8);
use nom::{
    IResult, Parser,
    bytes::tag,
    character::complete::{self, alpha1, line_ending},
    sequence::{delimited, preceded},
};

#[derive(Debug)]
struct Meta<'a> {
    seed: &'a str,
    start: usize,
    length: usize,
}

fn meta(input: &str) -> IResult<&str, Meta<'_>> {
    (
        delimited(tag("Seed: "), alpha1, line_ending),
        delimited(tag("Password start: "), complete::usize, line_ending),
        preceded(tag("Password length: "), complete::usize),
    )
        .map(|(seed, start, length)| Meta {
            seed,
            start,
            length,
        })
        .parse(input)
}

fn char_at(seed: &[char], mut p: usize) -> char {
    let l = seed.len();
    while p >= l {
        let r = p - l;
        let mut s = ((8 * r + 1).isqrt() + 1) / 2;
        while s * (s + 1) / 2 <= r {
            s += 1;
        }
        while s * (s - 1) / 2 > r {
            s -= 1;
        }
        let o = r - s * (s - 1) / 2;
        p = 2 * s - 2 - o;
    }
    seed[p]
}

fn password(input: &str, offset: usize) -> String {
    let (_, meta) = meta(input).unwrap();
    let seed: Vec<char> = meta.seed.chars().collect();
    let start = meta.start + offset - 1;
    (start..start + meta.length)
        .map(|p| char_at(&seed, p))
        .collect()
}

pub fn part_one(input: &str) -> Option<String> {
    Some(password(input, 0))
}

pub fn part_two(input: &str) -> Option<String> {
    Some(password(input, 100_000_000_000_000))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("dceacbed".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("edebcaac".to_string()));
    }
}
