use std::str::FromStr;

type Result<T> = ::std::result::Result<T, Box<dyn ::std::error::Error>>;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Type {
    Tree,
    Ground,
}

impl From<char> for Type {
    fn from(c: char) -> Self {
        if c == '#' {
            return Type::Tree;
        } else if c == '.' {
            return Type::Ground;
        }
        panic!("This should not be reachable");
    }
}

impl Type {}

#[derive(Debug, Clone)]
struct Input {
    grid: Vec<Vec<Type>>,
}

impl FromStr for Input {
    type Err = Box<dyn ::std::error::Error>;

    fn from_str(s: &str) -> Result<Input> {
        Ok(Input {
            grid: s
                .lines()
                .map(|l| l.trim().chars().map(|c| Type::from(c)).collect())
                .collect(),
        })
    }
}

impl Input {
    fn is_tree(&self, x: usize, y: usize) -> bool {
        self.grid
            .get(x)
            .map(|r| r.get(y))
            .flatten()
            .unwrap_or(&Type::Ground)
            == &Type::Tree
    }

    fn for_all_trees<F>(&self, mut fun: F) -> isize
    where
        F: FnMut(usize, usize) -> isize,
    {
        let mut count = 0;
        for x in 0..self.grid.len() - 1 {
            for y in 0..self.grid[x].len() - 1 {
                if self.is_tree(x, y) {
                    count += fun(x, y);
                }
            }
        }
        count
    }
}

fn part_1(input: &Input) -> isize {
    input.for_all_trees(|x, y| {
        let mut count = 0;
        for i in x + 1..input.grid.len() {
            if input.is_tree(i, y) {
                let j = y + i - x;
                if j >= input.grid[i].len() {
                    break;
                }
                if input.is_tree(i, j) && input.is_tree(x, j) {
                    count += 1;
                }
            }
        }
        count
    })
}

fn part_2(input: &Input) -> isize {
    input.for_all_trees(|x, y| {
        let mut count = 0;
        for i in x + 1..input.grid.len() {
            for j in y..input.grid[i].len() {
                if input.is_tree(i, j) {
                    let delta_x = i - x;
                    let delta_y = j - y;

                    if delta_y > x || delta_y > i {
                        break;
                    }

                    if input.is_tree(x - delta_y, y + delta_x)
                        && input.is_tree(i - delta_y, j + delta_x)
                    {
                        count += 1;
                    }
                }
            }
        }
        count
    })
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
        assert_eq!(1, res);
        Ok(())
    }

    #[test]
    fn test_example_part_2() -> Result<()> {
        let res = part_2(&INPUT.parse()?);
        assert_eq!(5, res);
        Ok(())
    }
}
