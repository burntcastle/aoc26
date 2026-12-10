use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
    vec,
};

advent_of_code::solution!(10);

fn parse(input: &str) -> Vec<Maze> {
    input.split("\n\n").map(parse_maze).collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Point {
    Path,
    // Crystal,
    Robot,
    Shelter,
}
type Maze = HashMap<(i64, i64), Point>;

fn parse_maze(input: &str) -> Maze {
    let mut maze = HashMap::new();
    for (y, line) in input.lines().enumerate() {
        for (x, c) in line.char_indices() {
            if let Some(s) = match c {
                '.' => Some(Point::Path),
                '@' => Some(Point::Robot),
                'S' => Some(Point::Shelter),
                _ => None,
            } {
                maze.insert((x as i64, y as i64), s);
            }
        }
    }
    maze
}

// djistra search, Nothing special.
fn solve_maze(maze: Maze) -> u64 {
    let mut total = 0;
    // get starts
    let starts: Vec<_> = maze.iter().filter(|(_, v)| **v == Point::Robot).collect();
    for (start, _) in starts {
        let mut distances: HashMap<_, _> = maze.keys().map(|k| (*k, u64::MAX)).collect();
        distances.insert(*start, 0);

        let mut explore = VecDeque::new();
        explore.push_back(*start);

        let mut visited = HashSet::new();

        while let Some((x, y)) = explore.pop_front() {
            let dist = *distances.get(&(x, y)).unwrap();
            let neighbours = neighbours(x, y, &maze);
            // look at each visitor
            for (nx, ny) in neighbours {
                // confirm we haven't visited it
                if !visited.contains(&(nx, ny)) {
                    if *distances.get(&(nx, ny)).unwrap() > dist + 1 {
                        distances.insert((nx, ny), dist + 1);
                    }
                    explore.push_back((nx, ny));
                }
            }
            visited.insert((x, y));
        }

        let finishes: Vec<_> = maze
            .iter()
            .filter(|(_, v)| **v == Point::Shelter)
            .map(|((x, y), _)| distances.get(&(*x, *y)).unwrap())
            .collect();

        let single_finish: Vec<_> = finishes.iter().filter(|n| ***n < u64::MAX).collect();
        assert!(single_finish.len() == 1);
        total += **single_finish.first().unwrap();
    }
    total
}

// Helper function to find neighbours.
fn neighbours(x: i64, y: i64, maze: &Maze) -> Vec<(i64, i64)> {
    let deltas = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    deltas
        .iter()
        .filter(|(dx, dy)| maze.contains_key(&(x + *dx, y + *dy)))
        .map(|(dx, dy)| (x + dx, y + dy))
        .collect()
}

pub fn part_one(input: &str) -> Option<u64> {
    let mazes = parse(input);
    let mut output = 1;
    for maze in mazes {
        output *= solve_maze(maze);
    }

    Some(output)
}

fn broadcast_neighbours(pos: &[(i64, i64)], maze: &Maze) -> Vec<Vec<(i64, i64)>> {
    let deltas = vec![(1, 0), (-1, 0), (0, 1), (0, -1)];
    let mut res = HashSet::new();
    for (dx, dy) in deltas {
        res.insert(
            pos.iter()
                .map(|&(x, y)| {
                    // we see if we can shift
                    if maze.contains_key(&(x + dx, y + dy)) {
                        (x + dx, y + dy)
                    } else {
                        // if not we stay still
                        (x, y)
                    }
                })
                .collect(),
        );
    }
    res.into_iter().collect()
}

fn dist(a: (i64, i64), b: (i64, i64)) -> i64 {
    (a.0 - b.0).abs() + (a.1 - b.1).abs()
}

// The heuristic needs to never overestimate the remaining cost.
// Initially, the error was to add up the distance from every robot to every shelter.
// Forgetting that we actually move three robots at a time, or can move three robots at a time.
// And thus we were overestimating the heuristic.
fn heuristic(locs: &[(i64, i64)], finishes: &[(i64, i64)]) -> i64 {
    assert!(locs.len() == finishes.len());
    locs.iter()
        .map(|l| finishes.iter().map(|f| dist(*l, *f)).min().unwrap_or(0))
        .max()
        .unwrap()
}

// We use A* Search with the location being a vector of the locations of each robot.

fn solve_broadcast_maze(maze: Maze) -> u64 {
    // get starts
    let locs: Vec<_> = maze
        .iter()
        .filter(|(_, v)| **v == Point::Robot)
        .map(|(p, _)| *p)
        .collect();
    // Get finishes.
    let finish: Vec<_> = maze
        .iter()
        .filter(|(_, v)| **v == Point::Shelter)
        .map(|(p, _)| *p)
        .collect();

    // We use the reverse binary heap as binary heap sorts in a descending manner so pops the highest value.
    let mut explore = BinaryHeap::new();
    explore.push(Reverse((heuristic(&locs, &finish), 0i64, locs)));

    let mut best_cost = HashMap::new();

    while let Some(Reverse((_, cost, loc))) = explore.pop() {
        // If we get to the endpoint, we've finished.
        if loc.iter().all(|l| finish.contains(l)) {
            return cost as u64;
        }
        // In a star search, we don't keep a visited deck; instead, we keep a best value thus far, as we're not guaranteed on the first visit to get the best score.
        if cost > *best_cost.get(&loc).unwrap_or(&i64::MAX) {
            continue;
        }
        let neighbours = broadcast_neighbours(&loc, &maze);

        for nloc in neighbours {
            let new_cost = cost + 1;
            // See how this cost compares to the best cost scored.
            if new_cost < *best_cost.get(&nloc).unwrap_or(&i64::MAX) {
                best_cost.insert(nloc.clone(), new_cost);
                explore.push(Reverse((new_cost + heuristic(&nloc, &finish), new_cost, nloc)));
            }
        }
    }
    0
}

pub fn part_two(input: &str) -> Option<u64> {
    let mazes = parse(input);
    let mut output = 1;
    for maze in mazes {
        output *= solve_broadcast_maze(maze);
    }

    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(48384));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(11424));
    }
}
