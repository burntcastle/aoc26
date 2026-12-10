use std::{
    collections::{HashMap, HashSet, VecDeque, vec_deque},
    iter,
    path::is_separator,
};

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
            Self::Unk => false,
            _ => false,
        }
    }
    fn is_possible(&self, dir: Direction) -> bool {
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

enum Connected {
    Yes,
    No,
    Unk,
}

fn infer_shape(x: i64, y: i64, map: &HashMap<(i64, i64), Spot>) -> Option<Spot> {
    // let shape = map.get(&(x, y)).unwrap();
    let wall = '#';
    let left = *map.get(&(x - 1, y)).unwrap_or(&Spot::from_char(&wall));
    let right = *map.get(&(x + 1, y)).unwrap_or(&Spot::from_char(&wall));
    let top = *map.get(&(x, y - 1)).unwrap_or(&Spot::from_char(&wall));
    let bottom = *map.get(&(x, y + 1)).unwrap_or(&Spot::from_char(&wall));

    let connected = Trace::new(
        left.is_connected(Direction::Right),
        right.is_connected(Direction::Left),
        top.is_connected(Direction::Bottom),
        bottom.is_connected(Direction::Top),
    );
    let possible = Trace::new(
        left.is_possible(Direction::Right),
        right.is_possible(Direction::Left),
        top.is_possible(Direction::Bottom),
        bottom.is_possible(Direction::Top),
    );

    if connected.is_valid() {
        Some(Spot::Trace(connected))
    } else if possible.is_valid() {
        Some(Spot::Trace(possible))
    } else {
        None
    }
}

fn infer_candidate_shape(x: i64, y: i64, map: &HashMap<(i64, i64), Spot>) -> Vec<Trace> {
    if let Some(spot) = infer_shape(x, y, map) {
    } else {
    }
    let wall = '#';
    let left = *map.get(&(x - 1, y)).unwrap_or(&Spot::from_char(&wall));
    let right = *map.get(&(x + 1, y)).unwrap_or(&Spot::from_char(&wall));
    let top = *map.get(&(x, y - 1)).unwrap_or(&Spot::from_char(&wall));
    let bottom = *map.get(&(x, y + 1)).unwrap_or(&Spot::from_char(&wall));

    let mut option = HashSet::from(['-', '|', 'L', 'F', '7', 'J']);

    if !left.is_possible(Direction::Right) {
        option.remove(&'7');
        option.remove(&'-');
        option.remove(&'J');
    }
    if left.is_connected(Direction::Right) {
        option.remove(&'|');
        option.remove(&'L');
        option.remove(&'F');
    }

    if !right.is_possible(Direction::Left) {
        option.remove(&'L');
        option.remove(&'-');
        option.remove(&'F');
    }
    if right.is_connected(Direction::Left) {
        option.remove(&'|');
        option.remove(&'7');
        option.remove(&'J');
    }

    if !top.is_possible(Direction::Bottom) {
        option.remove(&'|');
        option.remove(&'L');
        option.remove(&'J');
    }
    if top.is_connected(Direction::Bottom) {
        option.remove(&'-');
        option.remove(&'7');
        option.remove(&'F');
    }

    if !bottom.is_possible(Direction::Top) {
        option.remove(&'|');
        option.remove(&'7');
        option.remove(&'F');
    }
    if bottom.is_connected(Direction::Top) {
        option.remove(&'-');
        option.remove(&'L');
        option.remove(&'J');
    }

    option.iter().map(|c| Trace::from_char(c)).collect()
}

/// Walks the trace starting at (x, y). Returns the number of tiles in the
/// loop if the walk gets back to the start, or None if it hits an unknown
/// tile, an obstruction, the edge, or a tile that doesn't connect back.
fn is_loop(x: i64, y: i64, map: &HashMap<(i64, i64), Spot>) -> Option<usize> {
    let start = (x, y);
    let mut pos = start;
    let mut came_from: Option<Direction> = None;
    let mut len = 0;

    loop {
        let Some(Spot::Trace(t)) = map.get(&pos) else {
            return None;
        };

        // Leave by an open side that isn't the one we came in through.
        let dir = [
            (Direction::Right, t.right),
            (Direction::Bottom, t.bottom),
            (Direction::Left, t.left),
            (Direction::Top, t.top),
        ]
        .into_iter()
        .find(|(d, open)| *open && Some(*d) != came_from)
        .map(|(d, _)| d)?;

        // Where that takes us, and which side of the next tile we enter by.
        let (next, entered) = match dir {
            Direction::Right => ((pos.0 + 1, pos.1), Direction::Left),
            Direction::Left => ((pos.0 - 1, pos.1), Direction::Right),
            Direction::Top => ((pos.0, pos.1 - 1), Direction::Bottom),
            Direction::Bottom => ((pos.0, pos.1 + 1), Direction::Top),
        };

        // The next tile must actually connect back to us.
        if !map.get(&next).is_some_and(|s| s.is_connected(entered)) {
            return None;
        }

        pos = next;
        came_from = Some(entered);
        len += 1;

        if pos == start {
            return Some(len);
        }
    }
}

struct Loc {
    left: bool,
    right: bool,
    top: bool,
    bottom: bool,
}

fn update(map: &mut HashMap<(i64, i64), Spot>) -> Vec<(i64, i64)> {
    let max_x = *map.iter().map(|((x, y), v)| x).max().unwrap();
    let max_y = *map.iter().map(|((x, y), v)| y).max().unwrap();
    let mut changes = vec![];
    loop {
        let mut changed = 0;
        for y in 0..max_y + 1 {
            for x in 0..max_x + 1 {
                if let Some(Spot::Unk) = map.get(&(x, y)) {
                    if let Some(spot) = infer_shape(x, y, &map) {
                        map.insert((x, y), spot);
                        changed += 1;
                        changes.push((x, y));
                    }
                }
            }
        }
        if changed == 0 {
            return changes;
        }
    }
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
    max_y -= 1;

    // first do corners
    map.insert((0, 0), Spot::from_char(&'F'));
    map.insert((max_x, 0), Spot::from_char(&'7'));
    map.insert((0, max_y), Spot::from_char(&'L'));
    map.insert((max_x, max_y), Spot::from_char(&'J'));

    update(&mut map);

    let mut total = 0;
    for ((x, y), v) in map {
        let f = (v.value() * (1 + y as u64 + 1000 * x as u64));
        total = total + f;
    }

    Some(total)
}

pub fn part_two(input: &str) -> Option<u64> {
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

    // first do corners
    map.insert((0, 0), Spot::from_char(&'F'));
    map.insert((max_x, 0), Spot::from_char(&'7'));
    map.insert((0, max_y), Spot::from_char(&'L'));
    map.insert((max_x, max_y), Spot::from_char(&'J'));

    loop {
        let mut changes = 0;
        for y in 0..max_y + 1 {
            for x in 0..max_x + 1 {
                if let Some(Spot::Unk) = map.get(&(x, y)) {
                    if let Some(spot) = infer_shape(x, y, &map) {
                        map.insert((x, y), spot);
                        changes += 1;
                    }
                }
            }
        }
        if changes == 0 {
            break;
        }
    }

    let (x, y) = find_next_unknown(&map).unwrap();
    if !update_board(x, y, &mut map) {
        println!("NO SOLUTIONS?");
        return None;
    }

    let total = score_map(map);
    println!("{total}");
    Some(total)
}

fn score_map(map: HashMap<(i64, i64), Spot>) -> u64 {
    let mut total = 0;
    for ((x, y), v) in map {
        let f = (v.value() * (1 + y as u64 + 1000 * x as u64));
        total = total + f;
        if let Spot::Unk = v {}
    }
    total
}

fn print_map(map: &HashMap<(i64, i64), Spot>) {
    let max_x = *map.iter().map(|((x, y), v)| x).max().unwrap();
    let max_y = *map.iter().map(|((x, y), v)| y).max().unwrap();
    for y in 0..max_y + 1 {
        for x in 0..max_x + 1 {
            if let Some(v) = map.get(&(x, y)) {
                print!("{}", v.to_char());
            }
        }
        println!("");
    }
}

fn find_next_unknown(map: &HashMap<(i64, i64), Spot>) -> Option<(i64, i64)> {
    map.iter()
        .filter(|(_, v)| **v == Spot::Unk)
        .map(|(&(x, y), _)| {
            let n = infer_candidate_shape(x, y, map).len();
            // Dead tiles (n == 0) sort first; otherwise top-to-bottom, left-to-right.
            ((n != 0, y, x), (x, y))
        })
        .min_by_key(|(key, _)| *key)
        .map(|(_, pos)| pos)
}
fn update_board(x: i64, y: i64, map: &mut HashMap<(i64, i64), Spot>) -> bool {
    let vals = infer_candidate_shape(x, y, &map);
    if vals.len() == 0 {
        return false;
    }
    // We try each possible value.
    let trace_count = map.values().filter(|v| **v != Spot::Obs).count();

    for val in vals {
        map.insert((x, y), Spot::Trace(val));
        let changes = update(map);

        // Did this step close a loop, and if so, is it the whole board?
        let mut complete = false;
        let mut closed_early = false;
        for &(cx, cy) in std::iter::once(&(x, y)).chain(changes.iter()) {
            match is_loop(cx, cy, map) {
                Some(n) if n == trace_count => complete = true,
                Some(_) => closed_early = true,
                None => {}
            }
        }

        if complete {
            return true;
        }
        if !closed_early {
            if let Some(next) = find_next_unknown(map) {
                if update_board(next.0, next.1, map) {
                    return true;
                }
            }
        }

        // Undo this candidate.
        map.insert((x, y), Spot::Unk);
        for (cx, cy) in &changes {
            map.insert((*cx, *cy), Spot::Unk);
        }
    }
    false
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
        //         let input = "F7F-7F7F-7
        // |||FJ||L7|
        // ||||FJL-J|
        // |LJLJF---J
        // L--7#L---7
        // F--JF-7F7|
        // .F7#L7||||
        // ..|F7|LJLJ
        // .||||L---7
        // LJLJL----J";

        //         let result = part_two(&input);
        //         assert_eq!(result, Some(2663193));

        let input = "F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J";

        let result = part_two(&input);
        assert_eq!(result, Some(2663193));
    }
}
