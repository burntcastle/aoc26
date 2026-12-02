use std::collections::HashMap;

advent_of_code::solution!(2);

const PATTERN: &str = "roygbv";
const PATTERN_LEN: usize = PATTERN.len();

fn char_location_map() -> HashMap<char, usize> {
    PATTERN
        .chars()
        .enumerate()
        .map(|(p, x)| (x, p))
        .collect()
}

pub fn part_one(input: &str) -> Option<u64> {
    let repeating = char_location_map();
    let instructions: Vec<_> = input.chars().collect();
    let num_instructions = PATTERN_LEN;
    let mut total: usize = 0;

    let mut this = 0;
    // Just steps through the instructions and handles sort of the wrapping math.
    for next in instructions.iter() {
        let next = repeating.get(next).unwrap();
        let step = if *next > this {
            next - this
        } else {
            next + (num_instructions - this)
        };
        total += step;
        this = *next;
    }

    Some(total as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let repeating = char_location_map();

    // Build up a HashMap of the number of each direction.
    let mut counts = HashMap::new();

    for c in input.chars() {
        let &idx = repeating.get(&c).unwrap();
        match counts.get(&idx) {
            Some(val) => {
                counts.insert(idx, val + 1);
            }
            None => {
                counts.insert(idx, 1);
            }
        }
    }

    // Keep track of total, previous, and current directions.
    let mut total = 0;
    let mut previous = 0;
    let mut current = 0;

    //Now we keep looping through the directions, picking the first direction each time.
    loop {
        let to_remove = current;
        if counts.is_empty() {
            break;
        }
        match counts.get(&current) {
            Some(v) => {
                // Find the gap from the last location to the current one.
                let mut gap = gap(previous, current);
                // This is just a hack to get around the very first instance.
                if gap == 0 {
                    gap = 6;
                }

                // Add up the number of full steps, so that is from same direction to same direction.
                let steps = (v - 1) * 6;

                total += gap + steps;
                previous = current;

                // And choose the next direction, which is always the furthest from the current, even if it has zero entries; the none arm below will count for that.
                current = next_char(current);
            }
            None => {
                current = next_char(current);
            }
        }
        // Remove where we visited.
        let _ = counts.remove(&to_remove);
    }

    Some(total as u64)
}

fn gap(one: usize, two: usize) -> usize {
    if two >= one {
        two - one
    } else {
        PATTERN_LEN - one + two
    }
}
fn next_char(current: usize) -> usize {
    if current == 0 {
        PATTERN_LEN - 1
    } else {
        current - 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let input = "rrbbyy";
        let result = part_two(input);
        assert_eq!(result, Some(32));

        let input = "groovyyoyo";
        let result = part_two(input);
        assert_eq!(result, Some(55));

        let input = "roygbvroygbvroygbv";
        let result = part_two(input);
        assert_eq!(result, Some(103));
    }
}
