use std::{
    collections::{HashMap, HashSet, btree_map::Values},
    range::Range,
    vec,
};

advent_of_code::solution!(11);

#[derive(Debug, Clone, Copy)]
enum Con {
    LT(i64),
    GT(i64),
}
// struct for each instruction
#[derive(Debug, Clone, Copy)]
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
        if !self.passes_condition(input) {
            return input;
        }
        if self.neg {
            self.shift - input
        } else {
            input + self.shift
        }
    }

    // Check if an input passes the condition.
    fn passes_condition(&self, input: i64) -> bool {
        if let Some(con) = &self.condition {
            match con {
                Con::GT(v) => input > *v,
                Con::LT(v) => input < *v,
            }
        } else {
            true
        }
    }

    // Do the reverse of the operation (useful for part 2).
    fn do_opposite(&self, output: i64) -> i64 {
        if self.neg {
            self.shift - output
        } else {
            output - self.shift
        }
    }
}

// Basic input passing
fn parse(input: &str) -> Vec<Inst> {
    input.lines().map(parse_line).collect()
}

// Extract the instruction from each line.
fn parse_line(line: &str) -> Inst {
    let mut line = line
        .strip_prefix("acc = ")
        .unwrap()
        .split_ascii_whitespace();
    let first = line.next().unwrap();
    let _op = line.next().unwrap();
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

// We just do a forward pass of each of the instructions.
pub fn part_one(input: &str) -> Option<u64> {
    let insts = parse(input);
    let input = 2026;
    // just pass the intial input through all the instructions
    let acc = insts.iter().fold(input, |acc, f| f.do_sum(acc));
    Some(acc as u64)
}

// Apply the condition to the interval and update the value accordingly.
fn clip_interval(inter: (i64, i64), con: Con, failed: bool) -> Option<(i64, i64)> {
    let inter = if failed {
        match con {
            Con::GT(v) => (inter.0, inter.1.min(v)),
            Con::LT(v) => (inter.0.max(v), inter.1),
        }
    } else {
        match con {
            Con::GT(v) => (inter.0.max(v + 1), inter.1),
            Con::LT(v) => (inter.0, inter.1.min(v - 1)),
        }
    };
    // If the interval has closed to nothing, then return none.
    if inter.0 > inter.1 { None } else { Some(inter) }
}

// For each Instruction, working back to front, we work out what's valid and invalid inputs
// then try and update the intervals that we've stored.
fn find_intervals(target: i64, insts: &[Inst]) -> i64 {
    let mut intervals = vec![(target, target)];
    for inst in insts {
        let mut next_intervals = vec![];
        for (low, high) in intervals {

            // Apply the operation.
            let (a, b) = (inst.do_opposite(low), inst.do_opposite(high));
            // Account for a swap of low and high.
            let next = (a.min(b), a.max(b));

            // Check to see if there is a condition on this instruction.
            if let Some(con) = inst.condition {
                // If our operation didn't run, then we can just push the value.
                if let Some(not_run) = clip_interval((low, high), con, true) {
                    next_intervals.push(not_run);
                }
                // If it did run, then push the updated value.
                if let Some(run) = clip_interval(next, con, false) {
                    next_intervals.push(run);
                }
            } else {
                // If there's no condition, then just update the
                next_intervals.push(next);
            }
        }
        // Now we merge all the intervals together, accounting for the fact that tuples merge first, then second.
        next_intervals.sort();
        intervals = combine_intervals(next_intervals);

    }
    // And finally, we add up all the numbers in between all the intervals.
    let total = intervals.iter().map(|(a,b)| b-a +1).sum();
    total
}

// Just to help a function to combine sequences of intervals into the minimum possible number.
// I think this could be a bit better.
fn combine_intervals(inter: Vec<(i64,i64)>) ->Vec<(i64,i64)>{
    if inter.len() < 2{
        return inter;
    }
    let mut res = vec![];
    let mut last = *inter.first().unwrap();
    for item in inter.iter().skip(1){
        if last.1 +1 >= item.0{
            last = (last.0, item.1);
        }else{
            res.push(last);
            last = *item;
        }
    }
    res.push(last);
    res
}

// Initial thoughts are just to work through backwards; however, this quickly explodes into far too many different routes.
// So instead, after each iteration, try and combine the different routes into intervals.
pub fn part_two(input: &str) -> Option<u64> {
    let mut insts = parse(input);

    insts.reverse();
    let target = 2026;

    let inter = find_intervals(target, &insts);
    Some(inter as u64)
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
