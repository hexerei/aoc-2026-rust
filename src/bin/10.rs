advent_of_code::solution!(10);

use advent_of_code::search::astar;
use glam::IVec2;
use nom::{
    IResult, Parser,
    branch::alt,
    character::complete::{self, line_ending},
    combinator::{self, iterator, opt},
    multi::separated_list1,
    sequence::preceded,
};
use nom_locate::{LocatedSpan, position};
use std::collections::{HashMap, VecDeque};

#[derive(Debug)]
enum Item {
    Path,
    Crystal,
    Robot,
    Shelter,
}
impl std::fmt::Display for Item {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let c = match self {
            Item::Path => '.',
            Item::Crystal => '#',
            Item::Robot => '@',
            Item::Shelter => 'S',
        };
        use std::fmt::Write;
        f.write_char(c)
    }
}
type Span<'a> = LocatedSpan<&'a str>;

fn boards(input: Span) -> IResult<Span, Vec<HashMap<IVec2, Item>>> {
    separated_list1((line_ending, line_ending), board).parse(input)
}
fn board(input: Span) -> IResult<Span, HashMap<IVec2, Item>> {
    let mut it = iterator(
        // reset the line index/y-index
        Span::new(*input.fragment()),
        preceded(
            opt(line_ending),
            (
                position.map(|span: Span| IVec2 {
                    x: span.get_column() as i32 - 1,
                    y: span.location_line() as i32 - 1,
                }),
                item,
            ),
        ),
    );

    let traces = it.by_ref().collect::<HashMap<IVec2, Item>>();
    let res: IResult<_, _> = it.finish();

    Ok((res?.0, traces))
}

fn item(input: Span) -> IResult<Span, Item> {
    alt((
        complete::char('.').map(|_| Item::Path),
        complete::char('#').map(|_| Item::Crystal),
        complete::char('@').map(|_| Item::Robot),
        complete::char('S').map(|_| Item::Shelter),
    ))
    .parse(input)
}

fn distances(
    grid: &HashMap<IVec2, Item>,
    sources: impl IntoIterator<Item = IVec2>,
    walkable: impl Fn(&Item) -> bool,
) -> HashMap<IVec2, usize> {
    let mut dist = HashMap::new();
    let mut queue = VecDeque::new();
    for s in sources {
        dist.insert(s, 0);
        queue.push_back(s);
    }
    while let Some(pos) = queue.pop_front() {
        let d = dist[&pos];
        for offset in [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y] {
            let next = pos + offset;
            if grid.get(&next).is_some_and(&walkable) && !dist.contains_key(&next) {
                dist.insert(next, d + 1);
                queue.push_back(next);
            }
        }
    }
    dist
}

fn positions(grid: &HashMap<IVec2, Item>, kind: fn(&Item) -> bool) -> Vec<IVec2> {
    grid.iter()
        .filter_map(|(pos, item)| kind(item).then_some(*pos))
        .collect()
}

fn shelter_distances(grid: &HashMap<IVec2, Item>) -> HashMap<IVec2, usize> {
    let shelters = positions(grid, |item| matches!(item, Item::Shelter));
    distances(grid, shelters, |item| !matches!(item, Item::Crystal))
}

pub fn part_one(input: &str) -> Option<u64> {
    let (_input, grids) = combinator::complete(boards).parse(input.into()).unwrap();
    let total_cost = grids
        .iter()
        .map(|grid| {
            let to_shelter = shelter_distances(grid);
            positions(grid, |item| matches!(item, Item::Robot))
                .iter()
                .map(|robot| to_shelter[robot])
                .sum::<usize>()
        })
        .product::<usize>();
    Some(total_cost as u64)
}

fn broadcast(grid: &HashMap<IVec2, Item>) -> Option<usize> {
    let to_shelter = shelter_distances(grid);
    let h = |state: &Vec<IVec2>| state.iter().map(|p| to_shelter[p]).max().unwrap_or(0);
    let successors = |state: &Vec<IVec2>| {
        [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y].map(|offset| {
            state
                .iter()
                .map(|&p| match grid.get(&(p + offset)) {
                    Some(Item::Crystal) | None => p,
                    _ => p + offset,
                })
                .collect::<Vec<_>>()
        })
        .map(|next| (next, 1))
    };
    let robots = positions(grid, |item| matches!(item, Item::Robot));
    astar(&robots, successors, h, |state| h(state) == 0).map(|(_, steps)| steps)
}

pub fn part_two(input: &str) -> Option<u64> {
    let (_input, grids) = combinator::complete(boards).parse(input.into()).unwrap();
    let total = grids
        .iter()
        .map(|grid| broadcast(grid).unwrap())
        .product::<usize>();
    Some(total as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(48384));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(11424));
    }
}
