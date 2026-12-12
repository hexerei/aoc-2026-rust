advent_of_code::solution!(12, 1);

use std::{collections::HashMap, fmt};

use advent_of_code::search::distances;

use nom::{
    IResult, Parser,
    bytes::complete::tag,
    character::complete::{anychar, line_ending, multispace0, multispace1, one_of, satisfy},
    multi::{many1, separated_list1},
    sequence::{delimited, preceded, terminated},
};

#[derive(Debug, Clone, PartialEq, Eq)]
struct Room {
    name: char,
    template: Vec<Vec<char>>,
    floor: Vec<Vec<bool>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Schematic {
    rooms: Vec<Room>,
    index: HashMap<char, usize>,
    size: usize,
}

impl Schematic {
    fn new(rooms: Vec<Room>) -> Self {
        let size = rooms[0].template.len();
        let square = |g: usize, rows: &[usize]| g == size && rows.iter().all(|&r| r == size);
        for r in &rooms {
            let t: Vec<_> = r.template.iter().map(Vec::len).collect();
            let f: Vec<_> = r.floor.iter().map(Vec::len).collect();
            assert!(
                square(t.len(), &t),
                "room {:?}: template not {size}x{size}",
                r.name
            );
            assert!(
                square(f.len(), &f),
                "room {:?}: floor not {size}x{size}",
                r.name
            );
        }
        let index = rooms.iter().enumerate().map(|(i, r)| (r.name, i)).collect();
        Schematic { rooms, index, size }
    }

    #[allow(dead_code)]
    fn room(&self, name: char) -> &Room {
        &self.rooms[self.index[&name]]
    }
}

/// Same format as the puzzle input.
impl fmt::Display for Room {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "Room \"{}\":\n", self.name)?;
        for row in &self.template {
            writeln!(f, "{}", row.iter().collect::<String>())?;
        }
        writeln!(f)?;
        for row in &self.floor {
            let line: String = row
                .iter()
                .map(|&open| if open { '.' } else { '#' })
                .collect();
            writeln!(f, "{line}")?;
        }
        Ok(())
    }
}

impl fmt::Display for Schematic {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for (i, room) in self.rooms.iter().enumerate() {
            if i > 0 {
                write!(f, "\n\n")?;
            }
            write!(f, "{room}")?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Side {
    L,
    T,
    R,
    B,
}

impl Side {
    const ALL: [Side; 4] = [Side::L, Side::T, Side::R, Side::B];
}

// live door per side (offset along the side, in rooms) and distances between sides.
// relies on at most one live door per side; `link` asserts it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Summary {
    door: [Option<u64>; 4],
    dist: [[Option<u64>; 4]; 4],
}

impl Summary {
    fn link(&mut self, (a, oa): (Side, u64), (b, ob): (Side, u64), d: u64) {
        for (side, offset) in [(a, oa), (b, ob)] {
            let door = &mut self.door[side as usize];
            assert!(
                door.is_none_or(|o| o == offset),
                "two live doors on side {side:?}"
            );
            *door = Some(offset);
        }
        self.dist[a as usize][b as usize] = Some(d);
    }
}

impl fmt::Display for Summary {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut lines = Vec::new();
        for (i, a) in Side::ALL.into_iter().enumerate() {
            for b in Side::ALL.into_iter().skip(i + 1) {
                if let Some(d) = self.dist[a as usize][b as usize] {
                    let (oa, ob) = (
                        self.door[a as usize].unwrap(),
                        self.door[b as usize].unwrap(),
                    );
                    lines.push(format!("  {a:?}{oa} - {b:?}{ob}: {d}"));
                }
            }
        }
        if lines.is_empty() {
            return write!(f, "  (no links)");
        }
        write!(f, "{}", lines.join("\n"))
    }
}

impl Room {
    fn door(&self, side: Side) -> (usize, usize) {
        let (m, e) = (self.floor.len() / 2, self.floor.len() - 1);
        match side {
            Side::L => (m, 0),
            Side::T => (0, m),
            Side::R => (m, e),
            Side::B => (e, m),
        }
    }

    // depth 0
    fn summary(&self) -> Summary {
        let n = self.floor.len();
        let neighbours = |&(r, c): &(usize, usize)| {
            [
                (r.wrapping_sub(1), c),
                (r + 1, c),
                (r, c.wrapping_sub(1)),
                (r, c + 1),
            ]
            .into_iter()
            .filter(|&(r, c)| r < n && c < n && self.floor[r][c])
            .map(|p| (p, 1u64))
        };
        let mut s = Summary::default();
        for a in Side::ALL {
            let dist = distances(&self.door(a), neighbours);
            for b in Side::ALL.into_iter().filter(|&b| b != a) {
                if let Some(&d) = dist.get(&self.door(b)) {
                    s.link((a, 0), (b, 0), d);
                }
            }
        }
        s
    }
}

// sub-block (row, col) and one of its sides
type Node = (usize, usize, Side);

// neighbour of (i, j) along `side`, and the side facing back
fn neighbour(n: usize, i: usize, j: usize, side: Side) -> Option<Node> {
    match side {
        Side::L if j > 0 => Some((i, j - 1, Side::R)),
        Side::R if j + 1 < n => Some((i, j + 1, Side::L)),
        Side::T if i > 0 => Some((i - 1, j, Side::B)),
        Side::B if i + 1 < n => Some((i + 1, j, Side::T)),
        _ => None,
    }
}

// position along the outer edge, if `side` of (i, j) lies on it
fn edge(n: usize, i: usize, j: usize, side: Side) -> Option<usize> {
    match side {
        Side::L if j == 0 => Some(i),
        Side::R if j == n - 1 => Some(i),
        Side::T if i == 0 => Some(j),
        Side::B if i == n - 1 => Some(j),
        _ => None,
    }
}

// summary of a block one level up; `width` = sub-block width in rooms
fn expand(template: &[Vec<char>], below: &HashMap<char, Summary>, width: u64) -> Summary {
    let n = template.len();
    let sub = |i: usize, j: usize| &below[&template[i][j]];
    let successors = |&(i, j, a): &Node| {
        let here = sub(i, j);
        let inner = Side::ALL
            .into_iter()
            .filter_map(move |b| here.dist[a as usize][b as usize].map(|d| ((i, j, b), d)));
        let facing = neighbour(n, i, j, a)
            .filter(|&(ni, nj, b)| sub(ni, nj).door[b as usize] == here.door[a as usize])
            .map(|node| (node, 1));
        inner.chain(facing)
    };

    let mut outer: Vec<(Node, u64)> = Vec::new();
    for i in 0..n {
        for j in 0..n {
            for a in Side::ALL {
                if let (Some(o), Some(along)) = (sub(i, j).door[a as usize], edge(n, i, j, a)) {
                    outer.push(((i, j, a), along as u64 * width + o));
                }
            }
        }
    }

    let mut s = Summary::default();
    for &(start, oa) in &outer {
        let dist = distances(&start, &successors);
        for &(node, ob) in &outer {
            if node == start {
                continue;
            }
            if let Some(&d) = dist.get(&node) {
                s.link((start.2, oa), (node.2, ob), d);
            }
        }
    }
    s
}

// summaries of every room type at `depth` (0 = mundane room)
fn summaries(s: &Schematic, depth: u32) -> HashMap<char, Summary> {
    let mut level: HashMap<char, Summary> = s.rooms.iter().map(|r| (r.name, r.summary())).collect();
    let mut width = 1;
    for _ in 0..depth {
        level = s
            .rooms
            .iter()
            .map(|r| (r.name, expand(&r.template, &level, width)))
            .collect();
        width *= s.size as u64;
    }
    level
}

fn schematic(input: &str) -> IResult<&str, Schematic> {
    terminated(separated_list1(multispace1, room), multispace0)
        .map(Schematic::new)
        .parse(input)
}

fn room(input: &str) -> IResult<&str, Room> {
    (
        delimited(tag("Room \""), anychar, tag("\":")),
        preceded(multispace1, grid(satisfy(|c| c.is_ascii_alphanumeric()))),
        preceded(multispace1, grid(one_of("#.").map(|c| c == '.'))),
    )
        .map(|(name, template, floor)| Room {
            name,
            template,
            floor,
        })
        .parse(input)
}

fn grid<'a, T, P>(
    cell: P,
) -> impl Parser<&'a str, Output = Vec<Vec<T>>, Error = nom::error::Error<&'a str>>
where
    P: Parser<&'a str, Output = T, Error = nom::error::Error<&'a str>>,
{
    separated_list1(line_ending, many1(cell))
}

fn parse(input: &str) -> Schematic {
    let (rest, s) = schematic(input).unwrap();
    assert!(rest.is_empty(), "unparsed input: {rest:?}");
    // println!("{}", s.room('T'));
    s
}

pub fn part_one(input: &str) -> Option<u64> {
    // T template deployed directly is depth 1; each expansion adds one
    let t = summaries(&parse(input), 1 + 8)[&'T'];
    t.dist[Side::L as usize][Side::R as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(19472200));
    }
}
