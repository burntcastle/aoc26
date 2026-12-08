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

pub fn part_two(input: &str) -> Option<String> {
    let pwd = parse(input).ok()?;
    let delta:i128 = 100_000_000_000_000;
    let seed_len = pwd.seed.len();
    let shift = delta + pwd.start as i128 + pwd.length as i128 + seed_len as i128;
    println!("Shift: {}",shift);
    let size = (-1.0 + (1.0 + 8.0 * shift as f64).sqrt()) / 2.0;
    let size = size.ceil() as usize;

    let start = size*(size+1)/2;

    println!("size: {} - {}", size, start);
    let mut candidate = pwd.seed.clone();
    let mut n = 1;


    while candidate.len() < 2*size {
        candidate = step(&candidate, n);
        n += 1;
        // 
    }
    println!("LENGTH: {}", candidate.len());
    let chunk = candidate.get(seed_len-1+size..seed_len-1+size+size+1).unwrap();
    println!("Size of chunk: {}", chunk.len());
    return None;
    println!("{}", candidate);

    let res = candidate
        .get(pwd.start - 1..pwd.start + pwd.length - 1)
        .clone()?;
    Some(res.to_string())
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
