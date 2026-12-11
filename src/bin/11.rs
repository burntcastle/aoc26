use std::net::TcpListener;

advent_of_code::solution!(11);

enum Con {
    LT(i64),
    GT(i64),
}
// struct for each instruction
struct Inst {
    pub neg: bool,
    pub shift: i64,
    pub condition: Option<Con>,
}
impl Inst {
    // this is just a builder function
    fn simple(neg: bool, shift: i64) -> Self {
        Self {
            neg,
            shift,
            condition: None,
        }
    }
    // Take the input and apply the instruction
    fn do_sum(&self, input: i64) -> i64 {
        if let Some(con) = &self.condition {
            let do_sum = match con {
                Con::GT(v) => input > *v,
                Con::LT(v) => input < *v,
            };
            if !do_sum {
                return input;
            }
        }
        if self.neg {
            self.shift - input
        } else {
            input + self.shift
        }
    }
}

fn parse(input: &str) -> Vec<Inst> {
    input.lines().map(parse_line).collect()
}

fn parse_line(line: &str) -> Inst {
    let mut line = line
        .strip_prefix("acc = ")
        .unwrap()
        .split_ascii_whitespace();
    let first = line.next().unwrap();
    let op = line.next().unwrap();
    let second = line.next().unwrap();
    let mut inst = if first == "acc" {
        Inst::simple(false, second.parse().unwrap())
    } else {
        Inst::simple(true, first.parse().unwrap())
    };

    if let Some(_) = line.next() {
        let _ = line.next();

        let sign = match line.next().unwrap() {
            ">" => Con::GT(line.next().unwrap().parse().unwrap()),
            "<" => Con::LT(line.next().unwrap().parse().unwrap()),
            _ => unreachable!("Should not get here!"),
        };
        inst.condition = Some(sign);
    }
    inst
}
pub fn part_one(input: &str) -> Option<u64> {
    let insts = parse(input);
    let input = 2026;
    // just pass the intial input through all the instructions
    let acc = insts.iter().fold(input, |acc, f| f.do_sum(acc));
    Some(acc as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let insts = parse(input);
    let mut total = 0;
    let target = 2026;
    // need to build a graph of some variety?
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(3545));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(40));
    }
}
