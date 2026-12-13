use std::collections::{HashMap, HashSet, VecDeque};

advent_of_code::solution!(12, 1);

type CoOrd = (i32, i32);
type MunMaze = HashSet<CoOrd>;
type RecMaze = HashMap<CoOrd, char>;


// Function for passing the mundane map.
fn parse_mundane_map(input: &str) -> MunMaze {
    let mut res = HashSet::new();
    for (y, line) in input.lines().enumerate() {
        for (x, c) in line.char_indices() {
            if c == '.' {
                res.insert((x as i32, y as i32));
            }
        }
    }
    res
}

// Function for passing the recursive map.
fn parse_recursive_map(input: &str) -> RecMaze {
    let mut res = HashMap::new();
    for (y, line) in input.lines().enumerate() {
        for (x, c) in line.char_indices() {
            res.insert((x as i32, y as i32), c);
        }
    }
    res
}

// Input parsing
fn parse(input: &str) -> Vec<(char, RecMaze, MunMaze)> {
    let mut mazes = vec![];
    for room in input.split("\n\n\n") {
        let mut room = room.split("\n\n");
        let key = room
            .next()
            .unwrap()
            .strip_prefix("Room \"")
            .unwrap()
            .chars()
            .next()
            .unwrap();
        let rec_map = parse_recursive_map(room.next().unwrap());
        let mun_map = parse_mundane_map(room.next().unwrap());
        mazes.push((key, rec_map, mun_map));
    }
    mazes
}

// Helper function to find neighbours In mundane mazes .
fn neighbours(loc: CoOrd, maze: &MunMaze) -> Vec<CoOrd> {
    let deltas = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    deltas
        .iter()
        .filter(|(dx, dy)| maze.contains(&(loc.0 + *dx, loc.1 + *dy)))
        .map(|(dx, dy)| (loc.0 + dx, loc.1 + dy))
        .collect()
}

// Helper function to find neighbours in recursive mazes
fn recursive_neighbours(loc: CoOrd, maze: &RecMaze) -> Vec<(CoOrd, Side)> {
    let deltas = [
        ((1, 0), Side::Right),
        ((-1, 0), Side::Left),
        ((0, -1), Side::Top),
        ((0, 1), Side::Bottom),
    ];
    deltas
        .iter()
        .filter(|((dx, dy), _)| maze.contains_key(&(loc.0 + *dx, loc.1 + *dy)))
        .map(|((dx, dy), side)| ((loc.0 + dx, loc.1 + dy), *side))
        .collect()
}


// djistra search for mundane mazes.  Nothing special.
fn solve_mundane_maze(maze: &MunMaze, start: CoOrd, finish: CoOrd) -> Option<u64> {
    // The usual costs visited and to explore collections.
    let mut distances = HashMap::new();
    let mut visited = HashSet::new();
    let mut explore = VecDeque::new();

    // Start at the start point.
    explore.push_back(start);
    distances.insert(start, 0);

    // I'm going to be straight over those to explore.
    while let Some(loc) = explore.pop_front() {
        let dist = *distances.get(&loc).unwrap_or(&u64::MAX);
        let neighbours = neighbours(loc, &maze);

        for nloc in neighbours {
            // confirm we haven't visited it
            if !visited.contains(&nloc) {
                // And if we've got closer distance, update the distances.
                if *distances.get(&nloc).unwrap_or(&u64::MAX) > dist + 1 {
                    distances.insert(nloc, dist + 1);
                }
                explore.push_back(nloc);
            }
        }
        visited.insert(loc);
    }
    distances.get(&finish).copied()
}



// djistra Search for recursive mazes, the start and finish are both a coordinate and a side to which you enter the coordinate from.
// As each node in the graph is uniquely identified by the coordinate and side.
// The costs hash map describes the cost of crossing a node, so going from left to right within a single node, for example.
fn solve_recursive_maze(
    maze: &RecMaze,
    costs: &HashMap<(char, Side, Side), u64>,
    start: (CoOrd, Side),
    finish: (CoOrd, Side),
) -> Option<u64> {
    // stores the distance to get to a tile on a side
    let mut distances = HashMap::new();
    distances.insert(start, 0);

    let mut explore = VecDeque::new();
    explore.push_back(start);

    let mut visited = HashSet::new();

    while let Some((loc, side)) = explore.pop_front() {
        let node = maze.get(&loc).unwrap();
        let dist = *distances.get(&(loc, side)).unwrap();
        if loc == finish.0 {
            match costs.get(&(*node, side, finish.1)) {
                Some(val) => return Some(dist + *val),
                None => return None,
            }
        }

        // this returns the next locations and the side of the current location that faces it
        let neighbours = recursive_neighbours(loc, &maze);

        // look at each visitor
        for (nloc, nside) in neighbours {
            // confirm we haven't visited it
            if !visited.contains(&(nloc, nside.opposite())) {
                // And confirm that we're not going back on ourselves.
                if side == nside {
                    // back on ourselvses
                    continue;
                }
                if let Some(cost) = costs.get(&(*node, side, nside)) {
                    if *distances
                        .get(&(nloc, nside.opposite()))
                        .unwrap_or(&u64::MAX)
                        > dist + cost + 1
                    {
                        distances.insert((nloc, nside.opposite()), dist + cost + 1);
                    }
                    explore.push_back((nloc, nside.opposite()));
                }
            }
        }
        visited.insert((loc, side));
    }
    distances.get(&finish).copied()
}

// A helper enum, such that we don't have to faff around with coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Side {
    Left,
    Right,
    Top,
    Bottom,
}
impl Side {
    fn from_coord(coord: CoOrd, sides: i32) -> Self {
        let (x, y) = coord;
        if x == 0 {
            Side::Left
        } else if x == sides - 1 {
            Side::Right
        } else if y == 0 {
            Side::Top
        } else if y == sides - 1 {
            Side::Bottom
        } else {
            panic!("Coordinate is not on any side");
        }
    }
    fn opposite(&self) -> Self {
        match &self {
            Self::Bottom => Self::Top,
            Self::Top => Self::Bottom,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let key = 'T';
    let recursions = 8;

    // First thing we need to calculate the cost of crossing each maze and which routes are available.
    let mazes = parse(input);

    // Inside the maze.
    let (_, mmaze, _) = mazes.first().unwrap().clone();
    let sides = (mmaze.len() as f64).sqrt().floor() as i32;

    // Do our searches.
    let half = (sides - 1) / 2;
    let entry_coords = [(0, half), (half, 0), (sides - 1, half), (half, sides - 1)];
    let mut costs = HashMap::new();
    let mut rmazes: HashMap<char, RecMaze> = HashMap::new();

    // Iterate over each maze.
    for (name, rmaze, mmaze) in mazes {
        rmazes.insert(name, rmaze);

        for start in entry_coords {
            for finish in entry_coords.iter().filter(|finish| **finish != start) {
                let start_side = Side::from_coord(start, sides);
                let finish_side = Side::from_coord(*finish, sides);
                // If we can find a route from the start to the finish, then insert the cost of that.
                if let Some(solved) = solve_mundane_maze(&mmaze, start, *finish) {
                    costs.insert((name, start_side, finish_side), solved);
                }
            }
        }
    }

    // Now we have the costs of those initial mazes.
    // To solve it, all we need to do is iteratively update the cost of crossing each node,
    // given that each node is actually a recursive maze, and continue to do this eight times.
    // The result is a hash map where each node is defined by a character, and then the entry and exit sides have a cost for crossing it.
    // With that, we can then do Dijkstra's search for the cheapest route.

    for _ in 0..recursions {
        costs = get_costs_for_all_recursive_mazes(&rmazes, &costs, sides);
    }
    let rmaze = rmazes.get(&key).unwrap();

    // We don't need to do a ninth loop as we only need it for the key map.
    let costs = get_costs_for_recursive_maze(key, rmaze, &costs, sides);

    return costs.get(&(key, Side::Left,Side::Right)).copied()
}

// Iterate over each maze and update the costs.
fn get_costs_for_all_recursive_mazes(
    rmazes: &HashMap<char, RecMaze>,
    costs: &HashMap<(char, Side, Side), u64>,
    sides: i32,
) -> HashMap<(char, Side, Side), u64> {
    let mut recursive_results = HashMap::new();
    for (key, rmaze) in rmazes {
        let res = get_costs_for_recursive_maze(*key, rmaze, costs, sides);
        recursive_results.extend(res);
    }
    recursive_results
}

// Update the costs through djistra searching each entry to exit point.
fn get_costs_for_recursive_maze(
    key: char,
    rmaze: &RecMaze,
    costs: &HashMap<(char, Side, Side), u64>,
    sides: i32,
) -> HashMap<(char, Side, Side), u64> {
    let mut recursive_results = HashMap::new();

    // It's not clear to me why we can just use the halfway points, but empirically this seems to work.
    // Unsure if this is due to my input data or there's something purer than this.
    let half = (sides - 1) / 2;
    let entry_coords = [
        ((0, half), Side::Left),
        ((half, 0), Side::Top),
        ((sides - 1, half), Side::Right),
        ((half, sides - 1), Side::Bottom),
    ];

    for start in entry_coords {
        for finish in &entry_coords {
            if start == *finish {
                continue;
            }
            let res = solve_recursive_maze(&rmaze, &costs, start, finish.clone());
            if let Some(v) = res {
                recursive_results.insert((key, start.1, finish.1), v);
                recursive_results.insert((key, finish.1, start.1), v);
            }
        }
    }

    recursive_results
}




#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(19472200));
    }
}
