use std::{collections::HashMap, iter, ops::Index, str::FromStr};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(usize)]
enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

#[derive(Debug)]
struct Input {
    program: Vec<Color>,
}

impl<T> Index<&Color> for [T] {
    type Output = T;
    fn index(&self, c: &Color) -> &T {
        &self[*c as usize]
    }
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
            other => Err(other),
        }
    }
}

impl FromStr for Input {
    type Err = std::num::ParseIntError;
    fn from_str(raw_input: &str) -> Result<Self, Self::Err> {
        let program: Result<Vec<Color>, _> = raw_input
            .lines()
            .next()
            .unwrap()
            .chars()
            .map(Color::try_from)
            .collect();
        Ok(Input {
            program: program.unwrap(),
        })
    }
}

fn dist(&from: &Color, &to: &Color) -> i64 {
    (to as i64 - from as i64 + 5) % 6 + 1
}

fn compute_counts(input: Input) -> HashMap<Color, i64> {
    input.program.iter().fold(HashMap::new(), |mut map, &i| {
        *map.entry(i).or_insert(0) += 1;
        map
    })
}

fn main() {
    let input = include_str!("../input.txt");
    let answer = puzzle_1(input.parse().unwrap());
    println!("The solution to part 1 is '{}'", answer);
    let answer = puzzle_2(input.parse().unwrap());
    println!("The solution to part 2 is '{}'", answer);
}

fn puzzle_1(input: Input) -> i64 {
    iter::once(&Color::Red)
        .chain(input.program.iter())
        .zip(input.program.iter())
        .map(|(from, to)| dist(from, to))
        .sum()
}

fn sort_based_on_pivot(pivot: &Color, slice: &mut [(Color, i64)]) {
    slice.sort_by(|a, b| dist(pivot, &b.0).cmp(&dist(pivot, &a.0)));
}

fn puzzle_2(input: Input) -> i64 {
    let mut counts: Vec<(Color, i64)> = compute_counts(input).into_iter().collect();

    sort_based_on_pivot(&Color::Red, &mut counts[..]);

    for i in 1..(counts.len() - 1) {
        let (left, mut right) = counts.split_at_mut(i + 1);
        sort_based_on_pivot(&left[i].0, &mut right);
    }

    let sum: i64 = iter::once(&Color::Red)
        .chain(counts.iter().map(|c| &c.0))
        .zip(counts.iter().map(|c| &c.0))
        .map(|(from, to)| dist(from, to))
        .sum();

    sum + counts.iter().map(|c| (c.1 - 1) * 6).sum::<i64>()
}

#[cfg(test)]
mod test {
    use crate::{puzzle_1, puzzle_2};

    static INPUT_1: &str = include_str!("../example-1.txt");
    static INPUT_2: &str = include_str!("../example-2.txt");
    static INPUT_3: &str = include_str!("../example-3.txt");
    static INPUT_4: &str = include_str!("../example-4.txt");

    static INPUT_5: &str = include_str!("../example-5.txt");
    static INPUT_6: &str = include_str!("../example-6.txt");
    static INPUT_7: &str = include_str!("../example-7.txt");
    static INPUT_8: &str = include_str!("../example-8.txt");

    #[test]
    fn test_puzzle_1_1() {
        let answer = puzzle_1(INPUT_1.parse().unwrap());
        assert_eq!(answer, 16);
    }

    #[test]
    fn test_puzzle_1_2() {
        let answer = puzzle_1(INPUT_2.parse().unwrap());
        assert_eq!(answer, 11);
    }

    #[test]
    fn test_puzzle_1_3() {
        let answer = puzzle_1(INPUT_3.parse().unwrap());
        assert_eq!(answer, 30);
    }

    #[test]
    fn test_puzzle_1_4() {
        let answer = puzzle_1(INPUT_4.parse().unwrap());
        assert_eq!(answer, 35);
    }

    #[test]
    fn test_puzzle_2_1() {
        let answer = puzzle_2(INPUT_5.parse().unwrap());
        assert_eq!(answer, 33);
    }

    #[test]
    fn test_puzzle_2_2() {
        let answer = puzzle_2(INPUT_6.parse().unwrap());
        assert_eq!(answer, 55);
    }

    #[test]
    fn test_puzzle_2_3() {
        let answer = puzzle_2(INPUT_7.parse().unwrap());
        assert_eq!(answer, 103);
    }

    #[test]
    fn test_puzzle_2_4() {
        let answer = puzzle_2(INPUT_8.parse().unwrap());
        assert_eq!(answer, 32);
    }
}
