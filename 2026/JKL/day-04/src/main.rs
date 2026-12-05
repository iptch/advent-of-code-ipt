use std::{
    collections::{HashMap, hash_map::Entry},
    str::FromStr,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i64)]
enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
    Unknown,
}

#[derive(Debug, Clone)]
struct Input {
    barcodes: Vec<Vec<Color>>,
}

impl TryFrom<char> for Color {
    type Error = char;
    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => Ok(Self::Unknown),
        }
    }
}

impl FromStr for Input {
    type Err = std::num::ParseIntError;
    fn from_str(raw_input: &str) -> Result<Self, Self::Err> {
        Ok(Input {
            barcodes: raw_input
                .lines()
                .map(|l| {
                    l.chars()
                        .map(Color::try_from)
                        .collect::<Result<Vec<_>, _>>()
                        .unwrap()
                })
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

fn compute_barcode_length(barcode: Vec<Color>) -> i64 {
    let n = barcode.len();

    let pos: Vec<_> = barcode
        .into_iter()
        .zip(0..)
        .filter(|(c, _)| *c != Color::Unknown)
        .collect();

    for i in 1..n + 1 {
        let Ok(_) =
            pos.iter()
                .map(|(c, j)| (j % i, c))
                .try_fold(HashMap::new(), |mut m, (k, v)| match m.entry(k) {
                    Entry::Vacant(e) => {
                        e.insert(v);
                        Ok(m)
                    }
                    Entry::Occupied(e) if *e.get() == v => Ok(m),
                    Entry::Occupied(_) => Err(()),
                })
        else {
            continue;
        };
        return i as i64;
    }

    unreachable!("the loop should never exit")
}

fn puzzle_1(input: Input) -> i64 {
    input.barcodes.into_iter().map(compute_barcode_length).sum()
}

fn puzzle_2(input: Input) -> i64 {
    compute_barcode_length(input.barcodes.into_iter().flatten().collect())
}

#[cfg(test)]
mod test {
    use crate::{puzzle_1, puzzle_2};

    static INPUT_1: &str = include_str!("../example-1.txt");
    static INPUT_2: &str = include_str!("../example-2.txt");

    #[test]
    fn test_puzzle_1() {
        let answer = puzzle_1(INPUT_1.parse().unwrap());
        assert_eq!(answer, 16);
    }

    #[test]
    fn test_puzzle_2() {
        let answer = puzzle_2(INPUT_2.parse().unwrap());
        assert_eq!(answer, 16);
    }
}
