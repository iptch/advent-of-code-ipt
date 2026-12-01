use std::collections::HashMap;

use std::str::FromStr;

type Result<T> = ::std::result::Result<T, Box<dyn ::std::error::Error>>;

#[derive(Debug, Clone)]
struct Input {
    lines: Vec<u32>,
}

impl FromStr for Input {
    type Err = Box<dyn ::std::error::Error>;

    fn from_str(s: &str) -> Result<Input> {
        Ok(Input {
            lines: s.lines().map(|v| v.parse().unwrap()).collect(),
        })
    }
}

fn solve<F>(input: &Input, mut fun: F) -> u32
where
    F: FnMut(&isize, &isize) -> std::cmp::Ordering,
{
    let mut counts = HashMap::new();
    for val in input.lines.iter() {
        *counts.entry(val).or_insert(0) += 1;
    }
    let mut sorted: Vec<(&u32, isize)> = counts.into_iter().collect();
    sorted.sort_unstable_by(|(_, v1), (_, v2)| fun(v1, v2));
    sorted.iter().take(3).map(|(k, _)| *k).product()
}

fn part_1(input: &Input) -> u32 {
    solve(input, |v1, v2| v2.cmp(v1))
}

fn part_2(input: &Input) -> u32 {
    solve(input, |v1, v2| v1.cmp(v2))
}

fn main() -> Result<()> {
    static INPUT: &str = include_str!("../input.txt");
    let parsed = INPUT.parse()?;
    let res_1 = part_1(&parsed);
    let res_2 = part_2(&parsed);
    println!("Part 1: {}", res_1);
    println!("Part 2: {}", res_2);
    Ok(())
}

#[cfg(test)]
mod test {
    use crate::*;

    static INPUT: &str = include_str!("../example.txt");

    #[test]
    fn test_example_part_1() -> Result<()> {
        let res = part_1(&INPUT.parse()?);
        assert_eq!(186276, res);
        Ok(())
    }

    #[test]
    fn test_example_part_2() -> Result<()> {
        let res = part_2(&INPUT.parse()?);
        assert_eq!(193050, res);
        Ok(())
    }
}
