advent_of_code::solution!(4);

fn print_barcode(code: &str) -> usize {
    let max_len = code.len();
    'partial: for part in 1..=max_len {
        let mut pattern = code[..part].chars().collect::<Vec<_>>();
        let mut lookup = (0..pattern.len()).into_iter().cycle();
        for c in code.chars() {
            let idx = lookup.next().unwrap();
            if c == '?' {
                continue;
            }
            let pchar = pattern[idx];
            if pchar == '?' {
                pattern[idx] = c;
                continue;
            }
            if pchar != c {
                continue 'partial;
            }
        }
        // dbg!(code, pattern.len());
        return pattern.len();
    }
    0
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut counts = vec![];
    for line in input.lines() {
        counts.push(print_barcode(line));
    }
    Some(counts.iter().sum::<usize>() as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let long_code = input.lines().collect::<String>();
    Some(print_barcode(&long_code) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }
}
