use std::fs;

const OFFSET: u64 = 100_000_000_000_000;

fn isqrt(x: u64) -> u64 {
    let mut r = (x as f64).sqrt() as u64;
    while r * r > x {
        r -= 1;
    }
    while (r + 1) * (r + 1) <= x {
        r += 1;
    }
    r
}

// Length after step n is L + n(n+1)/2. A letter appended in step n at
// offset k was copied from index (n-1) + (n-1-k), so each position can be
// traced back into the seed without building the string.
fn letter_at(seed: &[u8], mut p: u64) -> char {
    let l = seed.len() as u64;

    while p >= l {
        let mut n = isqrt(2 * (p - l)).max(1);
        while l + n * (n + 1) / 2 <= p {
            n += 1;
        }
        while n > 1 && l + (n - 1) * n / 2 > p {
            n -= 1;
        }

        let k = p - (l + (n - 1) * n / 2);
        p = 2 * (n - 1) - k;
    }

    seed[p as usize] as char
}

fn password(seed: &[u8], start: u64, len: u64) -> String {
    (0..len).map(|i| letter_at(seed, start - 1 + i)).collect()
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("could not read input.txt");

    let mut seed = String::new();
    let mut start = 0u64;
    let mut len = 0u64;

    for line in input.lines() {
        if let Some(v) = line.strip_prefix("Seed:") {
            seed = v.trim().to_string();
        } else if let Some(v) = line.strip_prefix("Password start:") {
            start = v.trim().parse().expect("invalid start");
        } else if let Some(v) = line.strip_prefix("Password length:") {
            len = v.trim().parse().expect("invalid length");
        }
    }

    let s = seed.as_bytes();
    println!("Part 1: {}", password(s, start, len));
    println!("Part 2: {}", password(s, start + OFFSET, len));
}
