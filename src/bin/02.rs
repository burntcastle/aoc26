use std::collections::HashMap;

advent_of_code::solution!(2);

const PATTERN: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn distance(a: char, b: char) -> usize {
    let a = PATTERN.iter().position(|x| *x == a).unwrap();
    let b = PATTERN.iter().position(|x| *x == b).unwrap();

    if a < b {
        b - a
    } else if a == b {
        PATTERN.len()
    } else {
        b + PATTERN.len() - a
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let (total, _) = input
        .chars()
        .fold((0, 'r'), |(total, p), n| (total + distance(p, n), n));
    Some(total as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut map = HashMap::new();
    for c in PATTERN {
        let num = input.chars().filter(|p| *p == c).count();
        if num > 0 {
            map.insert(c, num);
        }
    }

    // We reverse the pattern to make sure we take the longest route. However, we need to move the first direction from the front to the back; as that is where we start.
    let mut pattern = PATTERN.to_vec();
    // Add it to the back.
    pattern.push(*pattern.first().unwrap());
    pattern.reverse();
    // And remove the original.
    pattern.pop();
    let mut total = 0;
    let mut last_char = 'r';
    for c in pattern {
        if let Some(num) = map.get(&c) {
            total += (num - 1) * PATTERN.len();
            total += distance(last_char, c);
            last_char = c;
        }
    }
    Some(total as u64)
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
        let input = "vrvbvg";
        let result = part_two(input);
        assert_eq!(result, Some(33));

        let input = "groovyyoyo";
        let result = part_two(input);
        assert_eq!(result, Some(55));

        let input = "roygbvroygbvroygbv";
        let result = part_two(input);
        assert_eq!(result, Some(103));
    }
}
