advent_of_code::solution!(6);

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use nom::{
    IResult, Parser,
    bytes::complete::tag,
    character::complete::{digit1, line_ending},
    combinator::opt,
    multi::{fold_many0, separated_list1},
    sequence::{separated_pair, terminated},
};

fn light(input: &str) -> IResult<&str, (&str, Vec<&str>)> {
    separated_pair(digit1, tag("-"), separated_list1(tag(","), digit1)).parse(input)
}
fn lights(input: &str) -> IResult<&str, BTreeMap<&str, BTreeSet<&str>>> {
    fold_many0(
        terminated(light, opt(line_ending)),
        BTreeMap::default,
        |mut acc: BTreeMap<&str, BTreeSet<&str>>, (id, connections)| {
            for conn in connections {
                acc.entry(id)
                    .and_modify(|set| {
                        set.insert(conn);
                    })
                    .or_insert(BTreeSet::from([conn]));
                acc.entry(conn)
                    .and_modify(|set| {
                        set.insert(id);
                    })
                    .or_insert(BTreeSet::from([id]));
            }
            acc
        },
    )
    .parse(input)
}

pub fn part_one(input: &str) -> Option<u64> {
    let (_, tangled) = lights(input).unwrap();

    // count every node in the edges, excluding the corners
    let edge_count = tangled
        .iter()
        .filter(|(_id, conns)| {
            // doesn't include corners
            conns.len() == 3
        })
        .count();

    // edge_count / 4 edges + 2 corner nodes == edge length
    let edge_length = edge_count / 4 + 2;
    println!("edge_count {edge_length}");

    let corners = tangled
        .iter()
        .filter_map(|(id, conns)| if conns.len() == 2 { Some(id) } else { None })
        .collect::<Vec<_>>();
    println!("corners: {:?}", corners);

    let center = corners
        .iter()
        .map(|corner| {
            let mut map = BTreeMap::<&str, usize>::default();
            let mut next = VecDeque::from([(**corner, 0)]);
            while let Some((next_id, distance)) = next.pop_front() {
                let next_distance = distance + 1;
                if next_distance >= edge_length {
                    continue;
                }
                let conns = tangled.get(next_id).unwrap();
                for conn in conns {
                    if map.get(conn).is_none() {
                        map.insert(conn, distance + 1);
                        next.push_back((conn, distance + 1));
                    }
                }
            }

            map.iter()
                .filter(|v| v.1 == &(edge_length - 1) && !corners.contains(&v.0))
                .map(|(id, _)| *id)
                .collect::<BTreeSet<_>>()
        })
        .reduce(|possible_centers, next_centers| {
            possible_centers
                .intersection(&next_centers)
                .copied()
                .collect()
        })
        .unwrap();
    println!("center: {center:?}");

    Some(center.iter().next().unwrap().parse().unwrap())
}

/// BFS distance from `start` to every node in the graph
fn distances<'a>(
    graph: &BTreeMap<&'a str, BTreeSet<&'a str>>,
    start: &'a str,
) -> BTreeMap<&'a str, i32> {
    let mut dist = BTreeMap::from([(start, 0)]);
    let mut next = VecDeque::from([start]);
    while let Some(id) = next.pop_front() {
        let d = dist[id];
        for &conn in &graph[id] {
            dist.entry(conn).or_insert_with(|| {
                next.push_back(conn);
                d + 1
            });
        }
    }
    dist
}

fn det((ux, uy): (i32, i32), (vx, vy): (i32, i32)) -> i32 {
    ux * vy - uy * vx
}

pub fn part_two(input: &str) -> Option<String> {
    let anchors = [("1", 47, 30), ("2", 29, 59), ("3", 56, 35)];
    let (x, y) = locate(input, "2026", anchors);
    Some(format!("{x},{y}"))
}

/// Position of `target`, derived from three anchors with known positions
fn locate(input: &str, target: &str, anchors: [(&str, i32, i32); 3]) -> (i32, i32) {
    let (_, tangled) = lights(input).unwrap();

    // nodes per side - 1 == hops along one edge
    let side_length = tangled.len().isqrt() as i32 - 1;

    let corners = tangled
        .iter()
        .filter_map(|(id, conns)| (conns.len() == 2).then_some(*id))
        .collect::<Vec<_>>();

    // two corners sharing an edge span a coordinate system
    let from_a = distances(&tangled, corners[0]);
    let corner_b = corners.iter().find(|c| from_a[**c] == side_length).unwrap();
    let from_b = distances(&tangled, corner_b);

    // anchor positions relative to the target node
    let rel = |id: &str| (from_a[id] - from_a[target], from_b[id] - from_b[target]);
    let [s1, s2, s3] = anchors.map(|(id, _, _)| rel(id));

    // barycentric weights; target sits at the origin
    let w = [det(s2, s3), det(s3, s1), det(s1, s2)];
    let w_sum: i32 = w.iter().sum();
    let x = w.iter().zip(&anchors).map(|(w, a)| w * a.1).sum::<i32>() / w_sum;
    let y = w.iter().zip(&anchors).map(|(w, a)| w * a.2).sum::<i32>() / w_sum;

    (x, y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    // Example grid, laid out with 5 units between lights, origin (10,20):
    // 4--9--2      (10,20) (15,20) (20,20)
    // 1--6--5      (10,25) (15,25) (20,25)
    // 3--8--7      (10,30) (15,30) (20,30)
    #[rstest]
    #[case("1", (10, 25))]
    #[case("6", (15, 25))]
    #[case("7", (20, 30))]
    #[case("9", (15, 20))]
    fn test_part_two(#[case] target: &str, #[case] expected: (i32, i32)) {
        let input = advent_of_code::template::read_file("examples", DAY);
        let anchors = [("1", 10, 25), ("2", 20, 20), ("3", 10, 30)];
        assert_eq!(locate(&input, target, anchors), expected);
    }
}
