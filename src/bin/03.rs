use std::collections::HashSet;

use glam::IVec2;
use itertools::Itertools;
use nom::IResult;
use nom::Parser;
use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::line_ending;
use nom::multi::{many0, many1};
use nom::sequence::preceded;
use nom_locate::LocatedSpan;
use nom_locate::position;

advent_of_code::solution!(3);
type Span<'a> = LocatedSpan<&'a str>;

fn parse_input(input: Span) -> IResult<Span, Vec<IVec2>> {
    let (input, points) = many1(parse_grid_point).parse(input)?;
    Ok((input, points))
}
fn parse_grid_point(input: Span) -> IResult<Span, IVec2> {
    let (input, grid_point) =
        preceded(many0(alt((line_ending, tag(".")))), tag("#")).parse(input)?;
    let (_, pos) = position(grid_point)?;
    Ok((
        input,
        IVec2 {
            x: pos.get_column() as i32 - 1,
            y: pos.location_line() as i32 - 1,
        },
    ))
}

pub fn part_one(input: &str) -> Option<u64> {
    let (_, output) = parse_input.parse(input.into()).unwrap();
    let points = output.iter().collect::<HashSet<&IVec2>>();
    let mut count = 0;
    for (y_index, chunk) in &output.iter().chunk_by(|element| element.y) {
        for [a, b] in chunk.array_combinations() {
            let diff = b.x - a.x;
            if points.contains(&IVec2 {
                x: a.x,
                y: y_index + diff,
            }) && points.contains(&IVec2 {
                x: b.x,
                y: y_index + diff,
            }) {
                count += 1;
            }
        }
    }
    Some(count)
}

pub fn part_two(input: &str) -> Option<u64> {
    let (_, output) = parse_input.parse(input.into()).unwrap();
    let points = output.iter().collect::<HashSet<&IVec2>>();
    let mut count = 0;
    for [a, b] in output.iter().array_combinations() {
        if !(a.x < b.x && a.y <= b.y) {
            continue;
        }
        let diff = b - a;
        let diff_rotated = IVec2::new(-diff.y, diff.x);
        if points.contains(&(a + diff_rotated)) && points.contains(&(b + diff_rotated)) {
            count += 1;
        }
    }
    Some(count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(
        "#...#
.....
.....
.....
#...#",
        Some(1)
    )]
    #[case(
        ".#..#
.....
.....
.#..#
.....",
        Some(1)
    )]
    #[case(
        ".....
.....
.##..
.##..
.....",
        Some(1)
    )]
    #[case(
        "#.###
.##.#
##.##
.#.#.
.##.#",
        Some(1)
    )]
    #[case(
        "#..#
.##.
.##.
#..#",
        Some(2)
    )]
    #[case(
        "#...#
.....
..#.#
.....
#.#.#",
        Some(2)
    )]
    #[case(
        "#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
        Some(2)
    )]
    #[case(
        ".##..
.##.#
.....
#.##.
..##.",
        Some(2)
    )]
    #[case(
        "#.#.#
.....
#.#.#
.....
#.#.#",
        Some(5)
    )]
    #[case(
        "#####
#####
#####
#####
#####",
        Some(30)
    )]
    fn test_part_one(#[case] input: &str, #[case] expected: Option<u64>) {
        assert_eq!(part_one(input), expected);
    }

    #[rstest]
    #[case(
        "#...#
.....
.....
.....
#...#",
        Some(1)
    )]
    #[case(
        ".#...
....#
.....
#....
...#.",
        Some(1)
    )]
    #[case(
        "..#..
.....
#...#
.....
..#..",
        Some(1)
    )]
    #[case(
        "....#..
.......
#......
.......
......#
.......
..#....",
        Some(1)
    )]
    #[case(
        "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
        Some(6)
    )]
    #[case(
        "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
        Some(6)
    )]
    #[case(
        "#.###
.##.#
##.##
.#.#.
.##.#",
        Some(5)
    )]
    #[case(
        "#######
#######
#######
#######
#######
#######
#######",
        Some(196)
    )]
    fn test_part_two(#[case] input: &str, #[case] expected: Option<u64>) {
        assert_eq!(part_two(input), expected);
    }
}
