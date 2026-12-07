advent_of_code::solution!(7);

use glam::IVec2;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::tag,
    character::complete::{self, alpha1, line_ending},
    combinator::opt,
    multi::{fold_many0, many0},
    sequence::{preceded, separated_pair, terminated},
};
use std::collections::BTreeMap;

#[derive(Debug, PartialEq)]
enum Location<'a> {
    At(IVec2),
    OffsetFrom(&'a str, IVec2),
    Between(&'a str, &'a str),
}
fn locations(input: &str) -> IResult<&str, BTreeMap<&str, Location<'_>>> {
    fold_many0(
        terminated(instruction, opt(line_ending)),
        BTreeMap::default,
        |mut acc: BTreeMap<&str, Location>, (name, location)| {
            acc.insert(name, location);
            acc
        },
    )
    .parse(input)
}
fn instruction(input: &str) -> IResult<&str, (&str, Location<'_>)> {
    let (input, name) = terminated(alpha1, tag(" is ")).parse(input)?;
    let (input, location) = alt((
        preceded(tag("at "), ivec2).map(|pos| Location::At(pos)),
        preceded(
            tag("between "),
            separated_pair(alpha1, tag(" and "), alpha1),
        )
        .map(|(a, b)| Location::Between(a, b)),
        separated_pair(ivec2, tag(" from "), alpha1)
            .map(|(pos, name)| Location::OffsetFrom(name, pos)),
    ))
    .parse(input)?;
    Ok((input, (name, location)))
}
fn ivec2(input: &str) -> IResult<&str, IVec2> {
    separated_pair(complete::i32, tag(","), complete::i32)
        .map(|(x, y)| IVec2::new(x, y))
        .parse(input)
}
fn locate(
    name: &str,
    locations: &BTreeMap<&str, Location<'_>>,
    last: Option<(&str, &Location)>,
) -> Option<IVec2> {
    let (name, location) = match locations.get_key_value(name) {
        Some((n, l)) => (*n, l),
        None => {
            let (parent, parent_loc) = last?;
            let (n, l) = locations
                .iter()
                .find(|(n, l)| *l == parent_loc && **n != parent)?;
            (*n, l)
        }
    };
    let last = Some((name, location));
    match location {
        Location::At(pos) => Some(*pos),
        Location::OffsetFrom(name, pos) => {
            let src_pos = locate(name, locations, last)?;
            Some(src_pos + pos)
        }
        Location::Between(a, b) => {
            let a_pos = locate(a, locations, last)?;
            let b_pos = locate(b, locations, last)?;
            let distance = (b_pos - a_pos) / 2;
            Some(a_pos + distance)
        }
    }
}

pub fn part_one(input: &str) -> Option<String> {
    let (_, locations) = locations(input).unwrap();
    let pos = locate("SHOVEL", &locations, None)?;
    //dbg!("LOCATIONS", &locations);

    Some(format!("{},{}", pos.x, pos.y))
}

/// Every instruction line, duplicates included: each line is one equation.
fn instructions(input: &str) -> IResult<&str, Vec<(&str, Location<'_>)>> {
    many0(terminated(instruction, opt(line_ending))).parse(input)
}

/// Solve all instructions as one linear system (per axis) and return `target`,
/// if the system pins it down uniquely.
///
/// - `N is at p`            ->  N         = p
/// - `N is off from S`      ->  N - S     = off
/// - `N is between A and B` ->  2N - A - B = 0
fn solve(instructions: &[(&str, Location<'_>)], target: &str) -> Option<IVec2> {
    const EPS: f64 = 1e-9;

    // Column per name, including names that are only ever referenced.
    let mut index: BTreeMap<&str, usize> = BTreeMap::new();
    for (name, location) in instructions {
        let refs = match location {
            Location::At(_) => vec![],
            Location::OffsetFrom(src, _) => vec![*src],
            Location::Between(a, b) => vec![*a, *b],
        };
        for n in std::iter::once(*name).chain(refs) {
            let next = index.len();
            index.entry(n).or_insert(next);
        }
    }
    let n = index.len();
    let target_col = *index.get(target)?;

    // Row layout: n coefficients, then rhs for x and rhs for y.
    let mut rows: Vec<Vec<f64>> = instructions
        .iter()
        .map(|(name, location)| {
            let mut row = vec![0.0; n + 2];
            match location {
                Location::At(pos) => {
                    row[index[name]] += 1.0;
                    row[n] = pos.x as f64;
                    row[n + 1] = pos.y as f64;
                }
                Location::OffsetFrom(src, off) => {
                    row[index[name]] += 1.0;
                    row[index[src]] -= 1.0;
                    row[n] = off.x as f64;
                    row[n + 1] = off.y as f64;
                }
                Location::Between(a, b) => {
                    row[index[name]] += 2.0;
                    row[index[a]] -= 1.0;
                    row[index[b]] -= 1.0;
                }
            }
            row
        })
        .collect();

    // Gauss-Jordan elimination to reduced row echelon form, partial pivoting.
    let mut pivot = 0;
    let mut target_row = None;
    for col in 0..n {
        let Some(best) = (pivot..rows.len())
            .max_by(|&i, &j| rows[i][col].abs().total_cmp(&rows[j][col].abs()))
        else {
            break;
        };
        if rows[best][col].abs() < EPS {
            continue;
        }
        rows.swap(pivot, best);
        let p = rows[pivot][col];
        rows[pivot].iter_mut().for_each(|v| *v /= p);
        let pivot_row = rows[pivot].clone();
        for (i, row) in rows.iter_mut().enumerate() {
            let f = row[col];
            if i != pivot && f.abs() > EPS {
                row.iter_mut().zip(&pivot_row).for_each(|(v, pv)| *v -= f * pv);
            }
        }
        if col == target_col {
            target_row = Some(pivot);
        }
        pivot += 1;
    }

    // Unique only if the target's row has no free unknowns left in it.
    let row = &rows[target_row?];
    if (0..n).any(|c| c != target_col && row[c].abs() > EPS) {
        return None;
    }
    Some(IVec2::new(row[n].round() as i32, row[n + 1].round() as i32))
}

pub fn part_two(input: &str) -> Option<String> {
    let (_, instructions) = instructions(input).unwrap();
    let pos = solve(&instructions, "X")?;
    Some(format!("{},{}", pos.x, pos.y))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("10185,13797".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
