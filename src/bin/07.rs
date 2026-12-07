use std::collections::{HashMap, HashSet};

advent_of_code::solution!(7);

#[derive(Hash, PartialEq, Eq)]
enum Instr {
    At((i64, i64)),
    From((i64, i64), String),
    Between(String, String),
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

pub fn part_one(input: &str) -> Option<String> {
    let map = parse(input);
    let location = recurse("SHOVEL", &map);
    return Some(format!("{},{}", location.0, location.1));
}

fn recurse_with_gaps(label: &str, map: &HashMap<String, Instr>, unk: Vec<String>) -> Vec<String> {
    println!("{}", label);
    match map.get(label) {
        Some(node) => {
            let val = match node {
                Instr::At((x, y)) => return unk,
                Instr::Between(a, b) => {
                    let mut a = recurse_with_gaps(a, map, unk.clone());
                    let b = recurse_with_gaps(b, map, unk.clone());
                    a.extend(b);
                    return a;
                }
                Instr::From((x, y), a) => {
                    let a = recurse_with_gaps(a, map, unk.clone());

                    return a;
                }
            };
        }
        None => {
            let mut unk = unk.clone();
            unk.push(label.to_string());
            return unk;
        }
    }
}

// fn recurse2(label: &str, map: &HashMap<String, Instr>) -> (i64, i64) {
//     let node = map.get(label).expect(&format!("Could not find: {}", label));
//     match map.get(label) {
//         Some(node) => {
//             let val = match node {
//                 Instr::At((x, y)) => (*x, *y),
//                 Instr::Between(a, b) => {
//                     let a = recurse(a, map);
//                     let b = recurse(b, map);
//                     let c = (a.0 - (a.0 - b.0) / 2, a.1 - (a.1 - b.1) / 2);
//                     c
//                 }
//                 Instr::From((x, y), a) => {
//                     let a = recurse(a, map);
//                     let b = (a.0 + x, a.1 + y);
//                     b
//                 }
//             };
//         val
//         }
//         None => {
//             // can we infer it?

//         }
//     }
// }

pub fn part_two(input: &str) -> Option<String> {
    let map = parse(input);
    // let mut relies = HashMap::new();
    let mut keys = HashSet::new();
    for (k, v) in map.iter() {
        match v{
            Instr::At((x,y)) =>{},
            Instr::Between(a,b ) =>{
                keys.insert(a);
                keys.insert(b);
            }
            Instr::From((x,y),a ) =>{
                keys.insert(a);
            }
        }
    }
    for k in keys{
        if !map.contains_key(k){
            println!("{}",k);
        }
    }

    let location = recurse_with_gaps("X", &map, vec![]);
    println!("{:?}", location);
    let location = recurse("HSGQ", &map);

    return Some(format!("{},{}", location.0, location.1));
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
