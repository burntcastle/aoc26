use std::{collections::HashMap, path::is_separator};

advent_of_code::solution!(9);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Trace {
    left: bool,
    right: bool,
    top: bool,
    bottom: bool,
}
impl Trace {
    fn new(left: bool, right: bool, top: bool, bottom: bool) -> Self {
        Self {
            left,
            right,
            top,
            bottom,
        }
    }
    fn from_char(c: &char) -> Trace {
        match c {
            'F' => Trace::new(false, true, false, true),
            '7' => Trace::new(true, false, false, true),
            'L' => Trace::new(false, true, true, false),
            'J' => Trace::new(true, false, true, false),
            '|' => Trace::new(false, false, true, true),
            '-' => Trace::new(true, true, false, false),
            _ => unreachable!("Invalid Char"),
        }
    }
    fn is_valid(&self) -> bool {
        let mut cons = 0;
        if self.left {
            cons += 1;
        }
        if self.right {
            cons += 1;
        }
        if self.top {
            cons += 1;
        }
        if self.bottom {
            cons += 1;
        }

        cons == 2
    }
    fn value(&self) -> u64 {
        match self {
            Trace {
                left: false,
                right: true,
                top: false,
                bottom: true,
            } => 5,
            Trace {
                left: true,
                right: false,
                top: false,
                bottom: true,
            } => 7,
            Trace {
                left: false,
                right: true,
                top: true,
                bottom: false,
            } => 11,
            Trace {
                left: true,
                right: false,
                top: true,
                bottom: false,
            } => 13,
            Trace {
                left: false,
                right: false,
                top: true,
                bottom: true,
            } => 2,
            Trace {
                left: true,
                right: true,
                top: false,
                bottom: false,
            } => 3,
            _ => unreachable!("Invalid combo of routes"),
        }
    }

    fn to_char(&self) -> char {
        match self {
            Trace {
                left: false,
                right: true,
                top: false,
                bottom: true,
            } => 'F',
            Trace {
                left: true,
                right: false,
                top: false,
                bottom: true,
            } => '7',
            Trace {
                left: false,
                right: true,
                top: true,
                bottom: false,
            } => 'L',
            Trace {
                left: true,
                right: false,
                top: true,
                bottom: false,
            } => 'J',
            Trace {
                left: false,
                right: false,
                top: true,
                bottom: true,
            } => '|',
            Trace {
                left: true,
                right: true,
                top: false,
                bottom: false,
            } => '-',
            _ => unreachable!("Invalid combo of routes"),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Direction {
    Left,
    Right,
    Top,
    Bottom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Spot {
    Unk,
    Obs,
    Trace(Trace),
}
impl Spot {
    fn value(&self) -> u64 {
        match self {
            Spot::Obs => 0,
            Spot::Unk => 0,
            Spot::Trace(t) => t.value(),
        }
    }
    fn to_char(&self) -> char {
        match self {
            Spot::Obs => '#',
            Spot::Unk => '.',
            Spot::Trace(t) => t.to_char(),
        }
    }
    fn from_char(c: &char) -> Spot {
        match c {
            '#' => Spot::Obs,
            '.' => Spot::Unk,
            c => Spot::Trace(Trace::from_char(c)),
        }
    }
    fn is_connected(&self, dir: Direction) -> bool {
        match self {
            Spot::Trace(Trace {
                left: l,
                right: r,
                top: t,
                bottom: b,
            }) => match dir {
                Direction::Bottom => *b,
                Direction::Top => *t,
                Direction::Left => *l,
                Direction::Right => *r,
            },
            Self::Unk => true,
            _ => false,
        }
    }
}

fn infer_shape(x: i64, y: i64, map: &HashMap<(i64, i64), Spot>) -> Option<Spot> {
    // let shape = map.get(&(x, y)).unwrap();
    let wall = '#';
    let left = *map.get(&(x - 1, y)).unwrap_or(&Spot::from_char(&wall));
    let right = *map.get(&(x + 1, y)).unwrap_or(&Spot::from_char(&wall));
    let top = *map.get(&(x, y - 1)).unwrap_or(&Spot::from_char(&wall));
    let bottom = *map.get(&(x, y + 1)).unwrap_or(&Spot::from_char(&wall));

    let result = Trace::new(
        left.is_connected(Direction::Right),
        right.is_connected(Direction::Left),
        top.is_connected(Direction::Bottom),
        bottom.is_connected(Direction::Top),
    );

    if result.is_valid() {
        Some(Spot::Trace(result))
    } else {
        None
    }
}

struct Loc{
    left: bool,
    right: bool,
    top: bool,
    bottom: bool,
}


pub fn part_one(input: &str) -> Option<u64> {
    let mut max_x = 0;
    let mut max_y = 0;
    let mut map = HashMap::new();
    for (y, line) in input.lines().enumerate() {
        let cols: Vec<_> = line
            .char_indices()
            .map(|(x, c)| map.insert((x as i64, y as i64), Spot::from_char(&c)))
            .collect();
        max_x = cols.len() as i64 - 1;
        max_y += 1;
    }

    None
}

pub fn part_one_old(input: &str) -> Option<u64> {
    let mut max_x = 0;
    let mut max_y = 0;
    let mut map = HashMap::new();
    for (y, line) in input.lines().enumerate() {
        let cols: Vec<_> = line
            .char_indices()
            .map(|(x, c)| map.insert((x as i64, y as i64), Spot::from_char(&c)))
            .collect();
        max_x = cols.len() as i64 - 1;
        max_y += 1;
    }
    max_y -= 1;

    for y in 0..max_y +1{
        for x in 0..max_x + 1 {
            let s = map.get(&(x, y)).unwrap().to_char();
            print!("{}", s);
        }
        println!("");
    }

    // first do corners
    map.insert((0, 0), Spot::from_char(&'F'));
    map.insert((max_x, 0), Spot::from_char(&'7'));
    map.insert((0, max_y), Spot::from_char(&'L'));
    map.insert((max_x, max_y), Spot::from_char(&'J'));

    loop {
        let mut changes = 0;
        for y in 0..max_y+1 {
            for x in 0..max_x + 1 {
                if let Some(Spot::Unk) = map.get(&(x, y)) {
                    if let Some(spot) = infer_shape(x, y, &map) {
                        map.insert((x, y), spot);
                        changes += 1;
                    }
                }
            }
        }
        println!("Changes:{changes}");
        if changes == 0 {
            break;
        }
    }

    for y in 0..max_y+1 {
        for x in 0..max_x + 1 {
            let s = map.get(&(x, y)).unwrap().to_char();
            print!("{}", s);
        }
        println!("");
    }
    let mut total = 0;
    for ((x, y), v) in map {
        let f = (v.value() * (1 + y as u64 + 1000 * x as u64));

        total = total + f;
    }

    Some(total)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let input = "F-7
|#|
L-J";
        let result = part_one(&input);
        assert_eq!(result, Some(50104));
        let input = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

        let result = part_one(&input);
        assert_eq!(result, Some(1853455));
    }

    #[test]
    fn test_part_two() {
        // let input =
        // let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        // assert_eq!(result, None);
    }
}
