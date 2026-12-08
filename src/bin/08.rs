advent_of_code::solution!(8);

struct Password {
    seed: String,
    start: usize,
    length: usize,
}

fn parse(input: &str) -> Result<Password, ()> {
    let mut lines = input.lines();
    Ok(Password {
        seed: lines.next().ok_or(())?.replace("Seed: ", "").to_string(),
        start: lines
            .next()
            .ok_or(())?
            .replace("Password start: ", "")
            .to_string()
            .parse()
            .map_err(|_| ())?,
        length: lines
            .next()
            .ok_or(())?
            .replace("Password length: ", "")
            .to_string()
            .parse()
            .map_err(|_| ())?,
    })
}

fn step(pwd: &str, n: usize) -> String {
    let mut to_copy = pwd.chars().skip(n - 1).take(n).collect::<Vec<_>>();
    to_copy.reverse();
    format!("{}{}", pwd, to_copy.into_iter().collect::<String>())
}

pub fn part_one(input: &str) -> Option<String> {
    let pwd = parse(input).ok()?;
    let mut candidate = pwd.seed;
    let mut n = 1;
    while candidate.len() < pwd.length + pwd.start {
        candidate = step(&candidate, n);
        n += 1;
    }

    let res = candidate
        .get(pwd.start - 1..pwd.start + pwd.length - 1)
        .clone()?;
    Some(res.to_string())
}

// to calculate 1 + 2 + 3 + 4... up to n we use n(n+1)/2
fn sum_to_n(n: usize) -> usize {
    n * (n + 1) / 2
}
// Inverse of the above function.
// (-1 + (1+ 8*n)^0.5)/2 From the quadratic solution equation
fn inv_sum_to_n(n: usize) -> f64 {
    (-1.0 + (1.0 + 8.0 * n as f64).sqrt()) / 2.0
}




// This is a second version of my answer. Initially, I just stepped back one pop, which reduces it down to about 27 seconds.
// Clearly can keep hopping back until it's a trivially a small problem to solve.
// There is an even more efficient way of doing this by effectively going character to a time all the way back into the seed, have not tried this.
pub fn part_two(input: &str) -> Option<String> {
    let pwd = parse(input).ok()?;
    let delta: usize = 100_000_000_000_000;

    let seed_len = pwd.seed.len();

    // Find the left and right hand side of our password.
    let mut lhs = delta + pwd.start;
    let mut rhs = lhs + pwd.length;

    // Keep track of how many times it flips.
    let mut rev = false;

    // Now we walk backwards finding the source of each location of the password.
    // We do this until the password splits across two locations.
    loop {
        if lhs < seed_len {
            break;
        }
        let pivot = inv_sum_to_n(lhs - seed_len).ceil() as usize;
        let pivot2 = inv_sum_to_n(rhs - seed_len).ceil() as usize;
        if pivot != pivot2 {
            // the pivot splits across to fold, bail out
            break;
        }
        // We now calculate where within the last pivot's worth of characters the password sits and update the left and right-hand side markers accordingly.
        let start: usize = seed_len + sum_to_n(pivot) - rhs;
        lhs = pivot + start + 1;
        rhs = lhs + pwd.length;

        // Alternate, reversing
        rev = !rev;
    }

    // Now we build the full string out to the location of the password
    let mut candidate = pwd.seed.clone();
    let mut n = 0;
    while candidate.len() <= lhs.max(rhs) + pwd.length {
        n += 1;
        candidate = step(&candidate, n);
    }

    // Now select the password out of what we've built.
    let mut answer = candidate.get(lhs - 1..rhs - 1).unwrap().to_string();

    // Flip it if needs be.
    if rev {
        answer = answer.chars().rev().collect();
    }
    Some(answer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("dceacbed".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("edebcaac".to_string()));
    }
}
