use std::collections::HashMap;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let mut collect = HashMap::new();
    for line in input.lines() {
        let num = line.parse::<u64>().ok();
        if let Some(num) = num {
            *collect.entry(num).or_insert(0) += 1;
        }
    }

    let mut values: Vec<_> = collect.into_iter().collect();
    values.sort_by_key(|&(_, count)| count);
    let top_three: Vec<_> = values.iter().rev().take(3).collect();
    let sum = top_three.iter().fold(1, |acc, x| acc * x.0);

    Some(sum)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut collect = HashMap::new();
    for line in input.lines() {
        let num = line.parse::<u64>().ok();
        if let Some(num) = num {
            *collect.entry(num).or_insert(0) += 1;
        }
    }

    let mut values: Vec<_> = collect.into_iter().collect();
    values.sort_by_key(|&(_, count)| count);
    let top_three: Vec<_> = values.iter().take(3).collect();
    let sum = top_three.iter().fold(1, |acc, x| acc * x.0);

    Some(sum)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
