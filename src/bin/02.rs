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
    let counts: Vec<(char, usize)> = PATTERN
        .iter()
        .map(|c| (*c, input.chars().filter(|p| p == c).count()))
        .collect();

    // count the number of times we move between two of the same direction
    let steps: usize = counts
        .iter()
        .filter(|(_, n)| *n > 0)
        .map(|(_, n)| (n - 1) * PATTERN.len())
        .sum::<usize>()
        + PATTERN.len();

    // now we find out how many unique numbers
    let unique: usize = counts.iter().filter(|(_, n)| *n > 0).count() - 1;

    // count how many are empty
    let interim: usize = counts.iter().filter(|(_, n)| *n == 0).count();

    // add up the steps, if all directions are used then the maximum path is a hop of length 5, if we're missing a direction then its a hop of 4 and so on...
    let total: usize = steps + unique * 5 - interim;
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
        let input = "rrbbyy";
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
