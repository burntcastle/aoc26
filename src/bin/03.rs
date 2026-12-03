use std::collections::HashSet;

advent_of_code::solution!(3);

fn parse(input: &str) -> (HashSet<(usize, usize)>, (usize, usize)) {
    let mut map = HashSet::new();

    let mut max = (0, 0);

    for (idy, line) in input.lines().enumerate() {
        for (idx, c) in line.char_indices() {
            if c == '#' {
                map.insert((idx, idy));
            }

            max = (idx + 1, idy + 1);
        }
    }
    (map, max)
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut total = 0;

    let (map_set, _) = parse(input);
    let mut map = map_set.clone().into_iter().collect::<Vec<(usize, usize)>>();

    // sort back to front so pop works
    map.sort_by_key(|a| std::cmp::Reverse(a.0));
    map.sort_by_key(|a| std::cmp::Reverse(a.1));

    loop {
        if map.is_empty() {
            break;
        }
        let (x, y) = map.pop().unwrap();
        // Iterate over possible opposite corners.
        for (x1, y1) in map.iter().filter(|(x1, y1)| *x1 > x && *y1 >= y) {
            // Check if the two remaining corners exist.
            if is_square((x, y), (*x1, *y1), &map_set) {
                total += 1;
            }
        }
    }

    Some(total)
}

fn is_square(tl: (usize, usize), br: (usize, usize), map: &HashSet<(usize, usize)>) -> bool {
    if br.0 - tl.0 != br.1 - tl.1 {
        return false;
    }
    if map.contains(&tl)
        && map.contains(&br)
        && map.contains(&(tl.0, br.1))
        && map.contains(&(br.0, tl.1))
    {
        return true;
    }
    false
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut total = 0;
    let (map_set, (_, y_max)) = parse(input);
    let mut map = map_set.clone().into_iter().collect::<Vec<(usize, usize)>>();

    // sort back to front so pop works
    map.sort_by_key(|a| std::cmp::Reverse(a.0));
    map.sort_by_key(|a| std::cmp::Reverse(a.1));

    loop {
        if map.is_empty() {
            break;
        }
        // get a "top left" corner
        let (x, y) = map.pop().unwrap();

        // now look for the next, clockwise
        for (x1, y1) in map.iter().filter(|(x1, y1)| *x1 > x && *y1 >= y) {
            let dx = x1 - x;
            let dy = y1 - y;
            if dy > x || dx + dy >= y_max {
                continue;
            }
            // See if the next two corners exist, Noting that the transform from top left to top right is a vector,
            // and we just rotate it twice to get bottom right and bottom left.
            let br = (x1 - dy, y1 + dx);
            let bl = (br.0 - dx, br.1 - dy);

            if map_set.contains(&br) && map_set.contains(&bl) {
                total += 1;
            }
        }
    }

    Some(total)
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let input = "#...#
.....
.....
.....
#...#";
        let result = part_one(input);
        assert_eq!(result, Some(1));

        let input = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
        let result = part_one(input);
        assert_eq!(result, Some(2));

        let input = "#.#.#
.....
#.#.#
.....
#.#.#";
        let result = part_one(input);
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_two() {
        let input = "#######
#######
#######
#######
#######
#######
#######";
        let result = part_two(input);
        assert_eq!(result, Some(196));
    }
}
