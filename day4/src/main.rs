use std::io::BufRead;

fn shortest_sequence(barcode: &str) -> usize {
    'nextlen: for length in 1..barcode.len() {
        let mut partial_code: Vec<char> = vec!['?'; length];
        for (i, c) in barcode.char_indices() {
            if c == '?' {
                continue; // doesn't matter if another value is already locked in
            }
            match partial_code[i % length] {
                '?' => partial_code[i % length] = c,
                x if x == c => {}       // no-op, already matches
                _ => continue 'nextlen, // doesn't match, fail, try next length
            }
        }
        // all matched
        return length;
    }
    // No way to repeat a pattern and have it match, so just issue every instruction
    barcode.len()
}

fn main() {
    let mut joined_barcode = String::new();
    let sum: usize = std::io::stdin()
        .lock()
        .lines()
        .map_while(Result::ok)
        .filter(|line| !line.is_empty())
        .map(|barcode| {
            joined_barcode.push_str(&barcode);
            shortest_sequence(&barcode)
        })
        .sum();
    println!("total instructions: {}", sum);
    println!(
        "total of joined barcode: {}",
        shortest_sequence(&joined_barcode)
    );
}

#[cfg(test)]
mod tests {
    use crate::shortest_sequence;

    #[test]
    fn test_shortest_sequence() {
        assert_eq!(shortest_sequence("rgbrgbrgbr"), 3);
        assert_eq!(shortest_sequence("?rv"), 2);
        assert_eq!(shortest_sequence("o??v???y"), 5);
        assert_eq!(shortest_sequence("??bg?v??"), 4);
        assert_eq!(shortest_sequence("??b?????"), 1);
        assert_eq!(shortest_sequence("???"), 1);
    }
}
