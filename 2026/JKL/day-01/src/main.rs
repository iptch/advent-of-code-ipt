use std::{collections::HashMap, str::FromStr};

#[derive(Debug)]
struct Input {
    ids: Vec<i64>,
}

impl FromStr for Input {
    type Err = std::num::ParseIntError;
    fn from_str(raw_input: &str) -> Result<Self, Self::Err> {
        Ok(Input {
            ids: raw_input
                .lines()
                .map(|line| line.parse().unwrap())
                .collect(),
        })
    }
}

fn main() {
    let input = include_str!("../input.txt");
    let answer = puzzle_1(input.parse().unwrap());
    println!("The solution to part 1 is '{}'", answer);
    let answer = puzzle_2(input.parse().unwrap());
    println!("The solution to part 2 is '{}'", answer);
}

fn puzzle_1(input: Input) -> i64 {
    let counts = compute_counts(input);

    counts.iter().rev().take(3).fold(1, |acc, x| acc * x.0)
}

fn puzzle_2(input: Input) -> i64 {
    let counts = compute_counts(input);

    counts.iter().take(3).fold(1, |acc, x| acc * x.0)
}

fn compute_counts(input: Input) -> Vec<(i64, i64)> {
    let map = input.ids.iter().fold(HashMap::new(), |mut map, &i| {
        *map.entry(i).or_insert(0) += 1;
        map
    });

    let mut counts: Vec<(i64, i64)> = map.into_iter().collect();
    counts.sort_by_key(|pair| pair.1);
    counts
}

#[cfg(test)]
mod test {
    use crate::{puzzle_1, puzzle_2};

    static INPUT: &str = include_str!("../example.txt");

    #[test]
    fn test_puzzle_1() {
        let answer = puzzle_1(INPUT.parse().unwrap());
        assert_eq!(answer, 186276);
    }

    #[test]
    fn test_puzzle_2() {
        let answer = puzzle_2(INPUT.parse().unwrap());
        assert_eq!(answer, 193050);
    }
}
