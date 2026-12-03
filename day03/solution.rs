use std::collections::HashSet;
use std::fs;

fn count_squares(trees: &HashSet<(i32, i32)>, rotated: bool) -> u64 {
    let points: Vec<_> = trees.iter().copied().collect();
    let mut count = 0u64;

    for i in 0..points.len() {
        for j in i + 1..points.len() {
            let (x1, y1) = points[i];
            let (x2, y2) = points[j];

            let dx = x2 - x1;
            let dy = y2 - y1;

            if !rotated && dx != 0 && dy != 0 {
                continue;
            }

            for sign in [-1, 1] {
                let px = -dy * sign;
                let py = dx * sign;

                if trees.contains(&(x1 + px, y1 + py))
                    && trees.contains(&(x2 + px, y2 + py))
                {
                    count += 1;
                }
            }
        }
    }

    count / 4
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("Cannot read input.txt");
    let mut trees = HashSet::new();

    for (y, line) in input.lines().enumerate() {
        for (x, ch) in line.chars().enumerate() {
            if ch == '#' {
                trees.insert((x as i32, y as i32));
            }
        }
    }

    println!("Part 1: {}", count_squares(&trees, false));
    println!("Part 2: {}", count_squares(&trees, true));
}
