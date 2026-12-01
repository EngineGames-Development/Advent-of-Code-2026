use std::collections::HashMap;
use std::fs;

fn solve(input: &str) -> (u64, u64) {
    let mut counts: HashMap<u64, usize> = HashMap::new();

    for line in input.lines() {
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            let id: u64 = trimmed.parse().expect("Invalid number in input");
            *counts.entry(id).or_insert(0) += 1;
        }
    }

    let mut freq_vec: Vec<(u64, usize)> = counts.into_iter().collect();
    freq_vec.sort_by(|a, b| b.1.cmp(&a.1));

    let part_1: u64 = freq_vec
        .iter()
        .take(3)
        .map(|(id, _)| id)
        .product();

    let part_2: u64 = freq_vec
        .iter()
        .rev()
        .take(3)
        .map(|(id, _)| id)
        .product();

    (part_1, part_2)
}

fn main() {
    let input = fs::read_to_string("input.txt")
        .expect("Failed to read input.txt");

    let (part_1, part_2) = solve(&input);
    
    println!("Part 1: {}", part_1);
    println!("Part 2: {}", part_2);
}
