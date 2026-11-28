use std::collections::HashMap;

use std::str::FromStr;

type Result<T> = ::std::result::Result<T, Box<dyn ::std::error::Error>>;

#[derive(Debug, Clone)]
struct Input {
    lines: Vec<(u32, u32)>,
}

impl FromStr for Input {
    type Err = Box<dyn ::std::error::Error>;

    fn from_str(s: &str) -> Result<Input> {
        Ok(Input {
            lines: s
                .lines()
                .map(|l| l.split("   "))
                .map(|mut v| {
                    (
                        v.next()
                            .expect("should have first element")
                            .parse()
                            .expect("should be a u32"),
                        v.next()
                            .expect("should have second element")
                            .parse()
                            .expect("should be a u32"),
                    )
                })
                .collect(),
        })
    }
}

fn part_1(input: &Input) -> u32 {
    let mut first = Vec::new();
    let mut second = Vec::new();
    for line in input.lines.iter() {
        first.push(line.0);
        second.push(line.1);
    }
    first.sort();
    second.sort();
    let distance = first
        .iter()
        .zip(second.iter())
        .fold(0, |acc, (f, s)| acc + f.abs_diff(*s));
    distance
}

fn part_2(input: &Input) -> u32 {
    let mut first = Vec::new();
    let mut second = HashMap::new();
    for line in input.lines.iter() {
        first.push(line.0);
        if let Some(x) = second.get_mut(&line.1) {
            *x += 1;
        } else {
            second.insert(&line.1, 1);
        }
    }
    first
        .iter()
        .fold(0, |acc, e| acc + e * second.get(&e).unwrap_or(&0))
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
        assert_eq!(11, res);
        Ok(())
    }

    #[test]
    fn test_example_part_2() -> Result<()> {
        let res = part_2(&INPUT.parse()?);
        assert_eq!(31, res);
        Ok(())
    }
}
