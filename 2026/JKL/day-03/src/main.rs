use std::str::FromStr;

use itertools::Itertools;

#[derive(Debug, Clone)]
struct Input {
    map: Vec<Vec<bool>>,
}

impl FromStr for Input {
    type Err = std::num::ParseIntError;
    fn from_str(raw_input: &str) -> Result<Self, Self::Err> {
        Ok(Input {
            map: raw_input
                .lines()
                .map(|l| l.chars().map(|c| c == '#').collect())
                .collect(),
        })
    }
}

impl Input {
    /// counts the squares at position (i, j)
    fn count_squares(&self, (i, j): (usize, usize)) -> i64 {
        let n = self.map.len();

        let max_width = usize::min(n - i, n - j);

        (1..max_width)
            .filter(|&w| self.check_square((i, j), w))
            .count() as i64
    }

    /// check if thre is a quare at (i, j) with side length w
    fn check_square(&self, (i, j): (usize, usize), w: usize) -> bool {
        self.map[i][j] && self.map[i][j + w] && self.map[i + w][j] && self.map[i + w][j + w]
    }

    /// counts the squares at position (i, j)
    fn count_squares_tilt(&self, (i, j): (usize, usize)) -> i64 {
        let n = self.map.len();

        let max_width = n;
        let max_tilt = n; // exlusive

        (1..max_width)
            .cartesian_product(0..max_tilt)
            .filter(|(w, t)| t < w)
            .filter(|(w, t)| self.check_square_tilt((i, j), *w, *t))
            .count() as i64
    }

    /// check if thre is a quare at (i, j) with side length w
    fn check_square_tilt(&self, (i, j): (usize, usize), w: usize, t: usize) -> bool {
        let n = self.map.len();
        i + t < n
            && j + w >= t
            && j + w - t < n
            && i + w >= t
            && i + w - t < n
            && j >= t
            && i + w < n
            && j + w >= 2 * t
            && j + w - 2 * t < n
            && self.map[i][j]
            && self.map[i + t][j + w - t]
            && self.map[i + w - t][j - t]
            && self.map[i + w][j + w - 2 * t]
    }
}

fn main() {
    let input: Input = include_str!("../input.txt").parse().unwrap();
    let answer = puzzle_1(input.clone());
    println!("The solution to part 1 is '{}'", answer);
    let answer = puzzle_2(input);
    println!("The solution to part 2 is '{}'", answer);
}

fn puzzle_1(input: Input) -> i64 {
    let n = input.map.len();
    let map = &input.map;

    (0..n)
        .cartesian_product(0..n)
        .filter(|(i, j)| map[*i][*j])
        .map(|p| input.count_squares(p))
        .sum()
}

fn puzzle_2(input: Input) -> i64 {
    let n = input.map.len();
    let map = &input.map;

    (0..n)
        .cartesian_product(0..n)
        .filter(|(i, j)| map[*i][*j])
        .map(|p| input.count_squares_tilt(p))
        .sum()
}

#[cfg(test)]
mod test {
    use crate::{puzzle_1, puzzle_2};
    use rstest::rstest;

    static INPUT_01: &str = include_str!("../example-01.txt");
    static INPUT_02: &str = include_str!("../example-02.txt");
    static INPUT_03: &str = include_str!("../example-03.txt");
    static INPUT_04: &str = include_str!("../example-04.txt");
    static INPUT_05: &str = include_str!("../example-05.txt");
    static INPUT_06: &str = include_str!("../example-06.txt");
    static INPUT_07: &str = include_str!("../example-07.txt");
    static INPUT_08: &str = include_str!("../example-08.txt");
    static INPUT_09: &str = include_str!("../example-09.txt");
    static INPUT_10: &str = include_str!("../example-10.txt");
    static INPUT_11: &str = include_str!("../example-11.txt");
    static INPUT_12: &str = include_str!("../example-12.txt");
    static INPUT_13: &str = include_str!("../example-13.txt");
    static INPUT_14: &str = include_str!("../example-14.txt");
    static INPUT_15: &str = include_str!("../example-15.txt");
    static INPUT_16: &str = include_str!("../example-16.txt");
    static INPUT_17: &str = include_str!("../example-17.txt");

    #[rstest]
    #[case(INPUT_01, 1)]
    #[case(INPUT_02, 1)]
    #[case(INPUT_03, 1)]
    #[case(INPUT_04, 1)]
    #[case(INPUT_05, 2)]
    #[case(INPUT_06, 2)]
    #[case(INPUT_07, 2)]
    #[case(INPUT_08, 2)]
    #[case(INPUT_09, 5)]
    #[case(INPUT_10, 30)]
    fn test_puzzle_1(#[case] input: &str, #[case] expected: i64) {
        let answer = puzzle_1(input.parse().unwrap());
        assert_eq!(answer, expected);
    }

    #[rstest]
    #[case(INPUT_01, 1)]
    #[case(INPUT_11, 1)]
    #[case(INPUT_12, 1)]
    #[case(INPUT_13, 1)]
    #[case(INPUT_14, 6)]
    #[case(INPUT_15, 6)]
    #[case(INPUT_16, 5)]
    #[case(INPUT_17, 196)]
    fn test_puzzle_2(#[case] input: &str, #[case] expected: i64) {
        let answer = puzzle_2(input.parse().unwrap());
        assert_eq!(answer, expected);
    }
}
