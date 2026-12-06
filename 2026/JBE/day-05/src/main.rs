use std::{collections::HashSet, str::FromStr};

type Result<T> = ::std::result::Result<T, Box<dyn ::std::error::Error>>;

#[derive(Debug, Clone, Hash, Eq, PartialEq)]
struct StateMachine {
    state: usize,
    overflow_check: bool,
}

impl StateMachine {
    fn new() -> Self {
        Self {
            state: 0,
            overflow_check: false,
        }
    }

    fn apply(&mut self, action: &Action) {
        match action {
            Action::Append(val) => {
                if !self.overflow_check || self.state < 1000 {
                    self.state = self.state * 10 + val;
                }
            }
            Action::Multiply(val) => {
                let res = self.state * val;
                if !self.overflow_check || res < 10000 {
                    self.state = res;
                }
            }
            Action::Divide(val) => {
                self.state = self.state / val;
            }
            Action::Octal => {
                let res = format!("{:o}", self.state).parse().unwrap();
                if !self.overflow_check || res < 10000 {
                    self.state = res;
                }
            }
            Action::Transform(from, to) => {
                self.state = self
                    .state
                    .to_string()
                    .replace(&from.to_string(), &to.to_string())
                    .parse()
                    .unwrap();
            }
            Action::Backspace => {
                self.state = self.state / 10;
            }
        }
    }
}

#[derive(Debug, Clone)]
enum Action {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Octal,
    Transform(usize, usize),
    Backspace,
}

impl FromStr for Action {
    type Err = Box<dyn ::std::error::Error>;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        let trimmed = s.strip_circumfix("[", "]").unwrap();
        if trimmed.starts_with("*") {
            return Ok(Action::Multiply(
                trimmed.strip_prefix("*").unwrap().parse()?,
            ));
        } else if trimmed.starts_with("/") {
            return Ok(Action::Divide(trimmed.strip_prefix("/").unwrap().parse()?));
        } else if trimmed == "bksp" {
            return Ok(Action::Backspace);
        } else if trimmed == "oct" {
            return Ok(Action::Octal);
        }
        if trimmed.len() > 1 {
            let from = trimmed[0..1].parse()?;
            let to = trimmed[3..4].parse()?;
            return Ok(Action::Transform(from, to));
        }
        Ok(Action::Append(trimmed.parse()?))
    }
}

#[derive(Debug, Clone)]
struct Input {
    actions: Vec<Action>,
}

impl FromStr for Input {
    type Err = Box<dyn ::std::error::Error>;

    fn from_str(s: &str) -> Result<Input> {
        Ok(Input {
            actions: s.trim().split(" ").map(|a| a.parse().unwrap()).collect(),
        })
    }
}

fn handle_press(sms: &HashSet<StateMachine>, actions: &[Action]) -> HashSet<StateMachine> {
    let mut res = HashSet::new();
    for sm in sms.iter() {
        for action in actions.iter() {
            let mut inner_sm = sm.clone();
            inner_sm.apply(action);
            res.insert(inner_sm);
        }
    }
    res
}

fn part_1(input: &Input) -> usize {
    let mut sms = HashSet::new();
    sms.insert(StateMachine::new());
    for _ in 0..3 {
        sms = handle_press(&sms, &input.actions);
    }
    sms.iter().fold(0, |acc, sm| acc + sm.state)
}

fn part_2(input: &Input) -> usize {
    let mut sms = HashSet::new();
    let mut res = HashSet::new();
    let mut init = StateMachine::new();
    init.overflow_check = true;
    sms.insert(init);
    loop {
        let before = res.len();
        sms = handle_press(&sms, &input.actions);
        res.extend(sms.clone());
        if res.len() == before {
            break;
        }
    }
    res.iter().fold(0, |acc, sm| acc + sm.state)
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
        assert_eq!(4268, res);
        Ok(())
    }

    #[test]
    fn test_example_part_2() -> Result<()> {
        let res = part_2(&INPUT.parse()?);
        assert_eq!(35332647, res);
        Ok(())
    }
}
