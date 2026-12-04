advent_of_code::solution!(4);

// We check to see if the pattern matches the chunk and if there are any question marks in the pattern that could be resolved, we do so.
// If some characters in the pattern have been resolved and do not match the chunk, then we throw an error as this pattern is not suitable.
fn resolve_pattern(chunk: &str, pattern: &str) -> Result<String, ()> {
    let mut res = String::new();
    // We rely on the fact that zip will just iterate to the shortest of the pair.
    for (c, p) in chunk.chars().zip(pattern.chars()) {
        if c == '?' || c == p {
            res.push(p);
        } else if p == '?' {
            res.push(c);
        } else {
            return Err(());
        }
    }

    // But we now need to fill in the rest of the pattern.
    let mut pattern = pattern.to_string();
    pattern.replace_range(0..res.len(), &res);

    Ok(pattern)
}

// The key trick here is realizing we don't need to find the pattern, we just need to find the pattern length.
// Thus we can use question marks in the pattern initially and resolve the detail every time we come across a concrete character in the barcode.
// If we get conflict, then that's an invalid pattern length.
pub fn part_one(input: &str) -> Option<u64> {
    let mut total = 0;

    // Iterate over each line.
    for barcode in input.lines() {
        let barcode = barcode.to_string();

        // Start with the smallest possible pattern size
        'line: for n in 1..input.len() {
            let mut pattern = "?".repeat(n);
            let mut start = 0;
            let mut finish = n;
            // Step through the barcode one pattern length at a time.
            loop {
                // We've got to the end of the barcode without hitting an error.
                if start >= finish {
                    total += n;
                    break 'line;
                }
                let chunk = &barcode[start..finish];
                // Try and resolve the pattern; if it's unresolvable, then this pattern length is invalid.
                match resolve_pattern(chunk, &pattern) {
                    Ok(res) => {
                        pattern = res;
                        start = finish;
                        finish = barcode.len().min(finish + n);
                    }
                    Err(()) => break,
                }
            }
        }
    }
    Some(total as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let input = input.lines().fold(String::new(), |mut acc, n| {
        acc.push_str(n);
        acc
    });
    part_one(&input)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_part_one() {
        let input = "o??v???y";
        let result = part_one(input);
        assert_eq!(result, Some(5));

        let input = "??bg?v??";
        let result = part_one(input);
        assert_eq!(result, Some(4));

        let input = "??b?????";
        let result = part_one(input);
        assert_eq!(result, Some(1));

        let input = "???";
        let result = part_one(input);
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two() {
        let input = "rro???g?g??
???r???????g?
??yy?v?o???vb
?g???y??v?or????r?o?????
???r??v?r";
        let result = part_two(input);
        assert_eq!(result, Some(16));
    }
}
