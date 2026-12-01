use std::collections::HashSet;

advent_of_code::solution!(1);

fn load_ids(input: &str) -> Vec<u64> {
    input
        .lines()
        .map(|l| l.parse().unwrap())
        .collect()
}

fn count_occurences(items: &[u64]) -> Vec<(usize, u64)> {
    let unique = items.iter().collect::<HashSet<_>>();
    unique
        .iter()
        .map(|&&i| (items.iter().filter(|&&id| id == i).count(), i))
        .collect()
}

pub fn part_one(input: &str) -> Option<u64> {
    let ids = load_ids(input);
    let mut counts = count_occurences(&ids);

    counts.sort();
    counts.reverse();

    let res = counts
        .iter()
        .take(3)
        .fold(1u64, |sum, (_, val)| sum * *val);
    Some(res)
}

pub fn part_two(input: &str) -> Option<u64> {
    let ids = load_ids(input);
   let mut counts = count_occurences(&ids);

    counts.sort();

    let res = counts
        .iter()
        .take(3)
        .fold(1u64, |sum, (_, val)| sum * *val);

    Some(res)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
