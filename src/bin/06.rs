use std::{
    collections::{HashMap, HashSet, vec_deque},
    vec,
};

advent_of_code::solution!(6);

fn parse(intput: &str) -> Vec<(usize, usize)> {
    let mut res = vec![];
    for line in intput.lines() {
        let mut line = line.split("-");
        let first: usize = line.next().unwrap().parse().unwrap();
        for second in line.next().unwrap().split(",") {
            res.push((first, second.parse().unwrap()));
        }
    }
    res
}
fn update_map(left: usize, right: usize, map: &mut HashMap<usize, HashSet<usize>>) {
    let mut set = map.get(&left).unwrap_or(&HashSet::new()).clone();
    set.insert(right);
    map.insert(left, set.clone());
}

fn parse_to_map(intput: &str) -> HashMap<usize, HashSet<usize>> {
    let mut map = HashMap::new();

    for line in intput.lines() {
        let mut line = line.split("-");
        let left: usize = line.next().unwrap().parse().unwrap();
        for right in line.next().unwrap().split(",") {
            let right: usize = right.parse().unwrap();
            update_map(left, right, &mut map);
            update_map(right, left, &mut map);
        }
    }
    map
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut edges = parse(input);

    // We just remove the outside of the grid by identifying those nodes with three or less edges.
    // Then repeat that until we're down to a single item, and that's our centre.
    loop {
        let all: Vec<_> = edges.iter().flat_map(|(a, b)| [*a, *b]).collect();
        let mut set: HashSet<usize> = HashSet::from_iter(all);

        let to_remove: Vec<usize> = set
            .iter()
            .filter(|&n| edges.iter().filter(|(a, b)| a == n || b == n).count() <= 3)
            .cloned()
            .collect();

        // check to see if we are down to out last item
        let _: Vec<_> = to_remove.iter().map(|item| set.remove(item)).collect();
        if set.len() == 1 {
            return Some(*set.iter().next().unwrap() as u64);
        }

        edges.retain(|(a, b)| !to_remove.contains(a) && !to_remove.contains(b));
    }
}

// Manhattan distance
fn mh_distance(start: (usize, usize), finish: (usize, usize)) -> usize {
    let res = (start.0 as i32 - finish.0 as i32).abs() + (start.1 as i32 - finish.1 as i32).abs();
    res as usize
}

// BFS distance
fn distance(start: usize, finish: usize, graph: &HashMap<usize, HashSet<usize>>) -> usize {
    if start == finish {
        return 0;
    }

    let mut queue = vec_deque::VecDeque::new();
    queue.push_back((start, 0));
    let mut visited = HashSet::new();
    visited.insert(start);

    while !queue.is_empty() {
        let (next, dist) = queue.pop_front().unwrap();
        for neighbour in graph.get(&next).unwrap().iter() {
            if neighbour == &finish {
                return dist + 1;
            }
            if !visited.contains(neighbour) {
                visited.insert(*neighbour);
                queue.push_back((*neighbour, dist + 1));
            }
        }
    }
    // Given it's a grid fully connected, this should never happen.
    unreachable!("failed to find a path!")
}

pub fn part_two(input: &str) -> Option<String> {
    let map = parse_to_map(input);

    // There is clearly a solution involving transformations, flipping, turning, and so forth.
    // However, have instead iterated over all coordinates and look which sets of values those coordinates
    // Correlate Manhattan distance with BFS distance, We have three coordinates in terms of one, two, and three.
    // We can derive additional coordinates such as centre and corners, although noting the value of centre is low
    // As we are trying to distinguish between rotations and flips, none of which will change the center point.

    const TARGET: usize = 2026;
    const ONE: (usize, usize) = (47, 30);
    const TWO: (usize, usize) = (29, 59);
    const THREE: (usize, usize) = (56, 35);

    // BFS distance from our three key points to our target.
    let one_dist_target = distance(1, TARGET, &map);
    let two_dist_target = distance(2, TARGET, &map);
    let three_dist_target = distance(3, TARGET, &map);

    // now we need to pick a corner to add as another reference point but, when we plot the points and distances
    // it looks like this (from desmos and ascii art):

    //   + +.                . .    :*#+*#:                : :       . :      .  .      . .       . .
    //   + +.      . .       : .  .+#-..:=#*.              : :       . :      .         : :       . .
    //  =@*#-::::::::::::::::----*@#.=-:==.*@*:::::::::::::-:-::=%%+:-:-::::::-:::-:::::-:-:::::::-:-::
    //  -#:#.                : -*+ +#=   -*+.=+-           : :.-=-:==. .      .         : :       . .
    //  =@*#--------:-:::---:==-.#@#----::-*@*:--:----------: :.=%%+.::--------:::--:----:-:::--------:
    //   + +.              -#%:+#+.          =*= =*=       =-:.=+:.=+-:*=.    .         : :       . .
    //   + +.            :%@--%#:              +*= +*-   -== +=:    :++:-#+   .         : :       . .
    //  *@##.. ........:%@+:#*::..  ............ =+::*#=*%=.-= . .....:++ *#+....     ..:.:.......:.:..
    //  **+%.          #@-%@=: .      =*=.        .+*=++::-:--       . :=#+ =+:         : :       . .
    //  *@##...........%#*=:.:.:......*.*...........=+=**#+-.+: .....:.:..+%+ :--.......:.:.......:.:..
    //   + +.      . ..+#-:*+. .      =*=.       .+#-.++: :+=.-+-    . :    =+- ==.     : :       . .
    //   + +.      . .  :**::*+-                +#=.*+-    :-+= -+-  . :     .=+:.==.   : :       . .
    //  .*:*.      . .    :**--#+.            =*+ *#=      : .=+- ==:. :      .:-=.:=-  : :       : :
    //  :*:*.      . .      -#*.=%*.        -*+ +#+        : :  =+:.=-.:      . ..==.:==. :       : :
    //  :*:*.      . .       :=** +@*     :++ =*=          : :   .==:.-=.     . .  :==.-+=:       : :
    //   + +.      . .       : .+%* *@* .=+.-*=.           : :     .-+.--:    . .    -==:-*=      : :
    //   + +.      . .       : :  +%*.%@#.:+=.             : :       --: -=-  . .      -+=.+*-    . :
    //   + +........ .....  .: :  . **-:*==.     ... ..    :.:    ....  :: -=-. .. ...  :-=::+*-... ...
    //  #@##-----------------=-=--=*%+-%+-=----------------=-=-------=-=-: :-*#+--------=--::.+%#+=-=--
    //  =*=*.      . .       : :.=+- -=. .                 : :       . :   :-..=+-    ..: : .-=.-*=..
    //  *@#*------------------- .:-*#+---------------------=-=---------------+#+::.:----------+##=..---
    //  .+.+.................-=*==*=.......................:.:...   ...:......:=+: -:...:.:.....=**:%..
    //   + +.              .+*.-+=-:     .           .     : :   . . . :      . .=+:.=- : :     .=*-%:
    //  *@%#.            .+#-:*#*- -=-                  -=:: :    .  . :      .   :==.-+: :   .=+::++.
    //  %%#%.      .     .*.==-. -+- ==.                = =: :       . :      . .   -=++- :  =+::+=:.
    //  *@%#.      . .   .*#----   -=:.==:              -=-: :       . :      . .  -+==@- .-=-.++-. .
    //   + +.      . .     -=-.+=:  .-=::+=.               : :       : :      .  -+= =*=:-=- =+-  : :
    //   + +.      . .      .+=.:+=.  .=+.-#+              : :       . :      .-== -*= :+-:-=-    : :
    //   + +       . .       :.-= -*=.  -++ =%*            : :       . :     :+= -+= :=-::+-      . .
    //  .* *       .         : .:+= -+=   =** *#=          . .       . :   .==.:== .-=.:=-:       . .
    //  .* +.      . .       : .  -+= =+-.  +%+ *+-        . .       . : .=+::=-. -=.:=-. :       . .
    //   + +.      . .       : :    =+- =+-   +#-.+=:      . .       . .=*-.+=..-=:.=-. . :       : :
    //   + +.      . .       : :      -+-.=+:  .+*::+-.    : :       :+#= ++- ++:.==:   : :       : :
    //   + +.      . .       : :       :==:.==.  .=+.:=-   : :      +%+:+*- =+= +=:     . :       . .
    //  :#-*.................:.:......... --.-++:...-- -+-.:.:....+%#:=#=.=*+.:=-.......:.:.......:.:..
    //  :*.*.      . .       : :           .== :+=.  --: :=: :  -+*:-#+::++.-+-         : :       . .
    //  .*:+.                : .             :==.:=-   -=- .-=.=+.-#*..-= -+=..         : :       . .
    //   + +       .         : :         .     :-- -+-   :-= =#=.+=..=+:.=-.  .         : :       . .
    //   + +       . .       : :                 -=- -=:   *  .-:- -=-.+=:    .         : :       . .
    //  =*=*============================-==========:.:+%%###=-- +%%+-. ================================
    //   *:*.      :=+:      =**:      =+=       =+-.==::.:=:*.-=::-:=*=      :-=:      +*#:      +**.
    //  +@+@+++++++****++++++#*#*++++++%+%+++++++#+#++*@@%@%*%++#@@**#*%++====++++======#+#*======#=#+=

    // Three of the perimeters overlap and are on a gradient of +1 (points 2 and 3), so if we pick a bottom left or top right corner
    // we can distinguish a point along there, but if we pick top left or bottom right then we cannot.
    // Did not spot this the first time around, only through trial and error, through picking different corners and seeing which ones gave me the result.

    // Select the corners based on those with only two edges.
    let corners: Vec<_> = map.iter().filter(|(_k, v)| v.len() == 2).collect();

    // Now find the corners which aren't in a line with points two and three.
    let corners: Vec<_> = corners
        .into_iter()
        .filter(|&(c, _)| {
            distance(*c, 2, &map).abs_diff(distance(*c, 3, &map)) != distance(2, 3, &map)
        })
        .collect();

    // Only need one of them.
    let corner_one = *corners.first().unwrap().0;

    // Now, BFS distance from each of our three points to that corner.
    let one_dist_corner_one = distance(1, corner_one, &map);
    let two_dist_corner_one = distance(2, corner_one, &map);
    let three_dist_corner_one = distance(3, corner_one, &map);

    let mut candidate_target = vec![];
    let mut candidate_corner_one = vec![];

    // Iterator over all possible x and y, the value of 1000 here is kind of arbitrary.
    // We are searching for X and Y coordinates that are either compatible with our corner or target locations based on the three BFS distances we know.
    for x in 0..1000 {
        for y in 0..1000 {
            if mh_distance(ONE, (x, y)) == one_dist_target
                && mh_distance(TWO, (x, y)) == two_dist_target
                && mh_distance(THREE, (x, y)) == three_dist_target
            {
                candidate_target.push((x, y))
            }

            if mh_distance(ONE, (x, y)) == one_dist_corner_one
                && mh_distance(TWO, (x, y)) == two_dist_corner_one
                && mh_distance(THREE, (x, y)) == three_dist_corner_one
            {
                candidate_corner_one.push((x, y))
            }
        }
    }
    let mut res = HashSet::new();
    // We now iterate over all of the candidate locations, seeing until we find one that is compatible with both.
    for c_target in &candidate_target {
        for c_corner_one in &candidate_corner_one {
            // Check compatibility.
            if mh_distance(*c_corner_one, *c_target) == distance(corner_one, TARGET, &map) {
                res.insert(*c_target);
            }
        }
    }

    // Just make sure we only got one answer; if we've picked the wrong corner, we will find we've got a whole collection of different answers.
    if res.len() == 1 {
        let (x, y) = res.iter().next().unwrap();
        return Some(format!("{},{}", x, y));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
