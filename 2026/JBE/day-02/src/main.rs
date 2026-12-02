use std::collections::HashMap;

use std::str::FromStr;

type Result<T> = ::std::result::Result<T, Box<dyn ::std::error::Error>>;

#[derive(Debug, Clone)]
struct Input {
    waypoints: Vec<u8>,
}

impl FromStr for Input {
    type Err = Box<dyn ::std::error::Error>;

    fn from_str(s: &str) -> Result<Input> {
        let mapping: HashMap<char, u8> =
            HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);
        let mut start = vec![0];
        start.extend(s.trim().chars().map(|c| *mapping.get(&c).unwrap()));
        Ok(Input { waypoints: start })
    }
}

fn distance(a: u8, b: u8) -> isize {
    if a == b {
        return 6;
    }
    (b as isize - a as isize).rem_euclid(6)
}

fn sum_of_distances(waypoints: &[u8]) -> isize {
    waypoints.windows(2).map(|w| distance(w[0], w[1])).sum()
}

fn part_1(input: &Input) -> isize {
    sum_of_distances(&input.waypoints)
}

fn part_2(input: &Input) -> isize {
    let mut sorted = input.waypoints.clone();
    sorted.sort_unstable_by_key(|v| if *v == 0 { 99 } else { *v });
    sorted.reverse();
    sum_of_distances(&sorted)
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
        assert_eq!(21, res);
        Ok(())
    }

    #[test]
    fn test_example_part_2() -> Result<()> {
        let res = part_2(&INPUT.parse()?);
        assert_eq!(33, res);
        Ok(())
    }
}
