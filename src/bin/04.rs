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
    use rstest::rstest;

    #[rstest]
    #[case("rgbrgbrgbr", Some(3))]
    #[case("?rv", Some(2))]
    #[case("o??v???y", Some(5))]
    #[case("??bg?v??", Some(4))]
    #[case("??b?????", Some(1))]
    #[case("???", Some(1))]
    #[case(
        "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???",
        Some(16)
    )]
    fn test_part_one(#[case] input: &str, #[case] expected: Option<u64>) {
        assert_eq!(part_one(input), expected);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }
}
