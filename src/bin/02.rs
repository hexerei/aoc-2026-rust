use std::collections::HashMap;

advent_of_code::solution!(2);

fn get_distance(waypoints: &mut std::iter::Cycle<std::str::Chars<'_>>, next_waypoint: char) -> u64 {
    let index = waypoints
        .position(|waypoint| waypoint == next_waypoint)
        .unwrap();
    index as u64 + 1
}

fn run_prog(input: &str) -> Option<u64> {
    let mut waypoints = "roygbv".chars().cycle();
    let _current_waypoint = waypoints.next().unwrap();
    //waypoints.next().unwrap();
    let mut total = 0;
    for next_waypoint in input.chars() {
        total += get_distance(&mut waypoints, next_waypoint);
    }
    Some(total)
}

pub fn part_one(input: &str) -> Option<u64> {
    let input = input.trim_suffix("\n");
    run_prog(input)
}

pub fn part_two(input: &str) -> Option<u64> {
    let input = input.trim_suffix("\n");
    // rewrite program
    let mut old_program: HashMap<char, usize> = HashMap::new();
    for c in input.chars() {
        *old_program.entry(c).or_default() += 1;
    }
    dbg!(&old_program);

    let mut waypoints = "roygbv".chars().cycle();
    let mut waypoints_rev = "roygbv".chars().rev().cycle();
    let mut current_waypoint = waypoints.next().unwrap();
    let mut new_program: Vec<char> = Vec::new();
    while !old_program.is_empty() {
        let mut it = (&mut waypoints_rev).skip_while(|c| c != &current_waypoint);
        let next_waypoint = loop {
            let next = it.next().unwrap();
            let cmd = old_program.get_mut(&next);
            if let Some(value) = cmd
                && *value > 0
            {
                *value -= 1;
                let return_value = *value;
                if return_value == 0 {
                    old_program.remove(&next);
                }
                break next;
            }
        };
        new_program.push(next_waypoint);
        current_waypoint = next_waypoint;
    }
    dbg!(&new_program);

    // now run it
    let program: String = new_program.into_iter().collect();
    run_prog(&program)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("obbvb", Some(16))]
    #[case("roygbv", Some(11))]
    #[case("vbgyor", Some(30))]
    #[case("vvvvvv", Some(35))]
    fn test_part_one(#[case] input: &str, #[case] expected: Option<u64>) {
        assert_eq!(part_one(input), expected);
    }

    #[rstest]
    #[case("rybryb", Some(32))]
    #[case("vrvbvg", Some(33))]
    #[case("groovyyoyo", Some(55))]
    #[case("roygbvroygbvroygbv", Some(103))]
    fn test_part_two(#[case] input: &str, #[case] expected: Option<u64>) {
        assert_eq!(part_two(input), expected);
    }
}
