use std::io::{self, Read};

fn min_period(s: &[u8]) -> usize {
    let n = s.len();

    for p in 1..=n {
        let mut seen = vec![None; p];
        let mut valid = true;

        for (i, &c) in s.iter().enumerate() {
            if c == b'?' {
                continue;
            }

            let r = i % p;

            match seen[r] {
                None => seen[r] = Some(c),
                Some(prev) if prev != c => {
                    valid = false;
                    break;
                }
                _ => {}
            }
        }

        if valid {
            return p;
        }
    }

    n
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut part1 = 0usize;
    let mut giant = Vec::new();

    for line in input.lines() {
        let barcode: Vec<u8> = line
            .bytes()
            .filter(|c| !c.is_ascii_whitespace())
            .collect();

        if barcode.is_empty() {
            continue;
        }

        part1 += min_period(&barcode);
        giant.extend_from_slice(&barcode);
    }

    let part2 = min_period(&giant);

    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
}
