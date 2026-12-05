use parse_display::{Display, FromStr};
use std::{
    collections::HashSet, str::FromStr,
};

#[derive(Display, FromStr, Debug, PartialEq, Clone)]
enum Button {
    #[display("[{0}]")]
    Add(u64),
    #[display("[*{0}]")]
    Multiply(u64),
    #[display("[/{0}]")]
    Divide(u64),
    #[display("[{0}->{1}]")]
    Replace(char, char),
    #[display("[oct]")]
    Oct,
    #[display("[bksp]")]
    Bksp,
}

impl Button {
    fn apply(&self, input: u64) -> u64 {
        match self {
            Button::Add(x) => input * 10 + x,
            Button::Multiply(x) => input * x,
            Button::Divide(x) => input / x,
            Button::Replace(a, b) => input
                .to_string()
                .replace(*a, &b.to_string())
                .parse()
                .unwrap(),
            Button::Oct => format!("{input:o}").parse().unwrap(),
            Button::Bksp => input / 10,
        }
    }
}

#[derive(Debug, Clone)]
struct Input {
    buttons: Vec<Button>,
}

impl FromStr for Input {
    type Err = std::num::ParseIntError;
    fn from_str(raw_input: &str) -> Result<Self, Self::Err> {
        Ok(Input {
            buttons: raw_input
                .trim()
                .split_whitespace()
                .map(|b| b.parse().unwrap())
                .collect(),
        })
    }
}

fn main() {
    let input: Input = include_str!("../input.txt").parse().unwrap();
    let answer = puzzle_1(input.clone());
    println!("The solution to part 1 is '{}'", answer);
    let answer = puzzle_2(input);
    println!("The solution to part 2 is '{}'", answer);
}

fn bfs_step(buttons: &Vec<Button>, frontier: HashSet<u64>) -> HashSet<u64> {
    frontier
        .clone()
        .into_iter()
        .chain(
            frontier
                .iter()
                .flat_map(|x| buttons.iter().map(|op| op.apply(*x)))
                .filter(|&x| x <= 9999),
        )
        .collect()
}

fn puzzle_1(input: Input) -> u64 {
    let mut frontier: HashSet<u64> = HashSet::new();
    frontier.insert(0);

    let frontier = bfs_step(&input.buttons, frontier);
    let frontier = bfs_step(&input.buttons, frontier);
    let frontier = bfs_step(&input.buttons, frontier);

    frontier.iter().sum()
}

fn puzzle_2(input: Input) -> u64 {
    let mut frontier: HashSet<u64> = HashSet::new();
    frontier.insert(0);

    loop {
        let new_frontier = bfs_step(&input.buttons, frontier.clone());

        if new_frontier == frontier {
            break;
        }

        frontier = new_frontier;
    }

    frontier.iter().sum()
}

#[cfg(test)]
mod test {
    use crate::{puzzle_1, puzzle_2};

    static INPUT: &str = include_str!("../example.txt");

    #[test]
    fn test_puzzle_1() {
        let answer = puzzle_1(INPUT.parse().unwrap());
        assert_eq!(answer, 4268);
    }

    #[test]
    fn test_puzzle_2() {
        let answer = puzzle_2(INPUT.parse().unwrap());
        assert_eq!(answer, 35332647);
    }
}
