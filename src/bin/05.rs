use std::collections::HashSet;

use crate::Action::{Divide, Multiply, Num, Replace};

advent_of_code::solution!(5);

#[derive(PartialEq, Eq, Hash, Clone, Copy, Debug)]
pub enum Action {
    Num(u64),
    Multiply(u64),
    Divide(u64),
    Replace((u64, u64)),
    Oct,
    Back,
}
impl Action {
    fn from_str(input: &str) -> Action {
        let input = input[1..(input.len() - 1)].to_string();
        if input == "bksp" {
            return Action::Back;
        }
        if input == "oct" {
            return Action::Oct;
        }
        if let Some(input) = input.strip_prefix("*") {
            let num: u64 = input.parse().unwrap();
            return Multiply(num);
        }
        if let Some(input) = input.strip_prefix("/") {
            let num: u64 = input.parse().unwrap();
            return Divide(num);
        }
        if input.contains("->") {
            let nums: Vec<u64> = input
                .split("->")
                .map(|i| i.parse::<u64>().unwrap())
                .collect();
            return Replace((*nums.first().unwrap(), *nums.last().unwrap()));
        }
        Num(input.parse().unwrap())
    }

    // this is the application of the action to a value
    fn action(&self, input: u64) -> u64 {
        match self {
            Action::Num(n) => format!("{}{}", input, n).parse().unwrap(),
            Action::Multiply(n) => input * n,
            Action::Divide(n) => input.div_euclid(*n),
            Action::Back => input.div_euclid(10),
            Action::Oct => format!("{:o}", input).parse().unwrap(),
            Action::Replace((from, to)) => input
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .unwrap(),
        }
    }
}

fn parse(input: &str) -> Vec<Action> {
    input.split(" ").map(Action::from_str).collect()
}

// horrible brute force
pub fn part_one(input: &str) -> Option<u64> {
    let inputs = parse(input);
    let actions: Vec<Action> = inputs;
    let mut one_paths = HashSet::new();
    let mut two_paths = HashSet::new();
    let mut three_paths = HashSet::new();
    let mut values = HashSet::new();

    for start in &actions {
        if !one_paths.contains(&start) {
            let val = start.action(0);
            values.insert(val);
            one_paths.insert(start);
        }
        for one in &actions {
            if !two_paths.contains(&(start, one)) {
                let val = one.action(start.action(0));
                values.insert(val);
                two_paths.insert((start, one));
            }
            for two in &actions {
                if !three_paths.contains(&(start, one, two)) {
                    let val = two.action(one.action(start.action(0)));
                    values.insert(val);
                    three_paths.insert((start, one, two));
                }
            }
        }
    }
    let mut vals: Vec<&u64> = values.iter().collect();
    vals.sort();
    let total = values.iter().sum();

    Some(total)
}

// now we do a BFS - the key is to remember it's path independent.
pub fn part_two(input: &str) -> Option<u64> {
    let inputs = parse(input);
    let actions: Vec<Action> = inputs;
    let mut visted: HashSet<u64> = HashSet::new();
    let mut to_visit: Vec<(&Action, u64)> = actions.iter().map(|f| (f, 0)).collect();
    let mut totals = HashSet::new();

    while let Some((next, val)) = to_visit.pop() {
        let val = next.action(val);
        if val <= 9999 && !visted.contains(&val) {
            totals.insert(val);

            for next_action in &actions {
                to_visit.push((next_action, val));
            }
        }
        visted.insert(val);
    }

    let total = totals.iter().sum();
    Some(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
