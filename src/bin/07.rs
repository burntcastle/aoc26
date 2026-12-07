use std::{collections::{HashMap, HashSet}, thread, time::{self, Duration}};

advent_of_code::solution!(7);

#[derive(Hash, PartialEq, Eq)]
enum Instr {
    At((i64, i64)),
    From((i64, i64), String),
    Between(String, String),
}
// impl Instr{
//     fn do_instr(&self,x:usize,y:usize) -> (usize, usize){
//          match self {
//             Instr::At(c) => InstrTwo::At(*c),
//             Instr::Between(a, b) => InstrTwo::Between(a.clone(), b.clone()),
//             Instr::From(c, a) => InstrTwo::From(*c, a.clone()),
//         }
//     }
// }

#[derive(Hash, PartialEq, Eq, Debug)]
enum InstrTwo {
    At((i64, i64)),
    From((i64, i64), String),
    Between(String, String),
    Extends(String, String),
}
impl InstrTwo {
    fn from_instr(instr: &Instr) -> InstrTwo {
        match instr {
            Instr::At(c) => InstrTwo::At(*c),
            Instr::Between(a, b) => InstrTwo::Between(a.clone(), b.clone()),
            Instr::From(c, a) => InstrTwo::From(*c, a.clone()),
        }
    }
}

// fn

fn to_coords(input: &str) -> (i64, i64) {
    let mut v = input.split(",");
    let x = v.next().unwrap();
    let y = v.next().unwrap();
    (x.parse().unwrap(), y.parse().unwrap())
}
fn parse_line(line: &str) -> (String, Instr) {
    let mut line = line.split(" is ");
    let label = line.next().unwrap().to_string();
    let instr = line.next().unwrap();
    if instr.starts_with("at ") {
        let instr = instr.replace("at ", "");
        (label, Instr::At(to_coords(&instr)))
    } else if instr.starts_with("between ") {
        let instr = instr.replace("between ", "");
        let mut v = instr.split(" and ");
        let a = v.next().unwrap();
        let b = v.next().unwrap();
        (label, Instr::Between(a.to_string(), b.to_string()))
    } else {
        let mut v = instr.split((" from "));
        let coords = to_coords(v.next().unwrap());
        let from = v.next().unwrap();
        (label, Instr::From(coords, from.to_string()))
    }
}

fn parse(input: &str) -> HashMap<String, Instr> {
    let mut map = HashMap::new();
    for line in input.lines() {
        let (label, instr) = parse_line(line);
        map.insert(label, instr);
    }
    map
}

fn recurse(label: &str, map: &HashMap<String, Instr>) -> (i64, i64) {
    let node = map.get(label).expect(&format!("Could not find: {}", label));
    let val = match node {
        Instr::At((x, y)) => (*x, *y),
        Instr::Between(a, b) => {
            let a = recurse(a, map);
            let b = recurse(b, map);
            let c = (a.0 - (a.0 - b.0) / 2, a.1 - (a.1 - b.1) / 2);
            c
        }
        Instr::From((x, y), a) => {
            let a = recurse(a, map);
            let b = (a.0 + x, a.1 + y);
            b
        }
    };
    val
}

fn recurse2(label: &str, map: &HashMap<String, Instr>,locations: &mut HashMap<String, (i64, i64)>) -> (i64, i64) {
    let node = map.get(label).expect(&format!("Could not find: {}", label));
    let val = match node {
        Instr::At((x, y)) => (*x, *y),
        Instr::Between(a, b) => {
            let a = recurse(a, map);
            let b = recurse(b, map);
            let c = (a.0 - (a.0 - b.0) / 2, a.1 - (a.1 - b.1) / 2);
            c
        }
        Instr::From((x, y), a) => {
            let a = recurse(a, map);
            let b = (a.0 + x, a.1 + y);
            b
        }
    };
    locations.insert(label.to_string(), val.clone());
    val
}

pub fn part_one(input: &str) -> Option<String> {
    let map = parse(input);
    let location = recurse("SHOVEL", &map);
    return Some(format!("{},{}", location.0, location.1));
}

pub fn part_two(input: &str) -> Option<String> {
    let target = "X".to_string();
    let mut total = HashSet::new();

    let map = parse(input);

    let mut locations: HashMap<String, (i64, i64)> = HashMap::new();
    recurse2("SHOVEL", &map, &mut locations);
    for (k, v) in map.iter() {
        // add to new one
        total.insert(k.clone());
        match v {
            Instr::At((x, y)) => {
                locations.insert(k.clone(), (*x, *y));
            }
            Instr::Between(a, b) => {
                total.insert(a.clone());
                total.insert(b.clone());
            }
            Instr::From(_, a) => {
                total.insert(a.clone());
            }
        }
    }

    loop {
        // let mut relies = HashMap::new();
        for (key, v) in map.iter() {
            // add to new one
            match v {
                Instr::At((_x, _y)) => {
                    // unreachable!("Should not get here");
                }
                Instr::Between(a, b) => {
                    let k_loc = locations.get(key).cloned();
                    let a_loc = locations.get(a).cloned();
                    let b_loc = locations.get(b).cloned();

                    // solve simple
                    if let Some(a) = a_loc
                        && let Some(b) = b_loc
                        && let None = k_loc
                    {
                        let c = (a.0 - (a.0 - b.0) / 2, a.1 - (a.1 - b.1) / 2);
                        locations.insert(key.clone(), c);
                    }

                    if let Some(k) = k_loc
                        && let Some(b) = b_loc
                        && let None = a_loc
                    {
                        let a_loc = (2 * k.0 - b.0, 2 * k.1 - b.1);
                        locations.insert(a.clone(), a_loc);
                    }

                    if let Some(k) = k_loc
                        && let Some(a) = a_loc
                        && let None = b_loc
                    {
                        let b_loc = (2 * k.0 - a.0, 2 * k.1 - a.1);
                        locations.insert(b.clone(), b_loc);
                    }
                }
                Instr::From((x, y), a) => {
                    if let Some((x1, y1)) = locations.get(a) {
                        locations.insert(key.clone(), (x + x1, y + y1));
                    }
                    if let Some((x1, y1)) = locations.get(key) {
                        locations.insert(key.clone(), (x1 - x, y1 - y));
                    }
                }
            }
            if let Some((x, y)) = locations.get(&target) {
                return Some(format!("{},{}", x, y));
            }
            // thread::sleep(Duration::from_millis(10));
            println!("Found:{}", total.len()-locations.len());
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("10185,13797".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
