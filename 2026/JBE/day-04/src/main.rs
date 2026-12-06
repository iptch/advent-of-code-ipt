use std::str::FromStr;

type Result<T> = ::std::result::Result<T, Box<dyn ::std::error::Error>>;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Colour {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Wildcard,
}

impl From<char> for Colour {
    fn from(c: char) -> Self {
        return match c {
            'r' => Colour::Red,
            'o' => Colour::Orange,
            'y' => Colour::Yellow,
            'g' => Colour::Green,
            'b' => Colour::Blue,
            'v' => Colour::Violet,
            '?' => Colour::Wildcard,
            _ => panic!("Character cannot be turned into colour."),
        };
    }
}

#[derive(Debug, Clone)]
struct Input {
    barcodes: Vec<Vec<Colour>>,
}

impl FromStr for Input {
    type Err = Box<dyn ::std::error::Error>;

    fn from_str(s: &str) -> Result<Input> {
        Ok(Input {
            barcodes: s
                .lines()
                .map(|l| l.trim().chars().map(|c| Colour::from(c)).collect())
                .collect(),
        })
    }
}

fn get_instruction_len(barcode: &[Colour]) -> usize {
    'outer: for instr_seq in 1..=barcode.len() {
        let mut colours = Vec::from(&barcode[0..instr_seq]);
        for idx in instr_seq..barcode.len() {
            let col = colours.get_mut(idx % instr_seq).unwrap();
            if barcode[idx] == Colour::Wildcard {
                continue;
            } else if *col == Colour::Wildcard {
                *col = barcode[idx].clone();
            } else if col != &barcode[idx] {
                continue 'outer;
            }
        }
        return instr_seq;
    }
    unreachable!("Modulo barcode length should always work ...");
}

fn part_1(input: &Input) -> usize {
    input.barcodes.iter().map(|b| get_instruction_len(b)).sum()
}

fn part_2(input: &Input) -> usize {
    let flat: Vec<Colour> = input.barcodes.iter().flatten().cloned().collect();
    get_instruction_len(&flat)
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
        assert_eq!(31, res);
        Ok(())
    }

    #[test]
    fn test_example_part_2() -> Result<()> {
        let res = part_2(&INPUT.parse()?);
        assert_eq!(16, res);
        Ok(())
    }
}
