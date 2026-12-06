use std::collections::{HashSet, VecDeque};

#[derive(Clone, Copy)]
enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace,
}

fn apply(value: u32, button: Button) -> u32 {
    match button {
        Button::Append(n) => value * 10 + n,
        Button::Multiply(n) => value * n,
        Button::Divide(n) => value / n,
        Button::Replace(a, b) => value
            .to_string()
            .replace(&a.to_string(), &b.to_string())
            .parse()
            .unwrap(),
        Button::Octal => u32::from_str_radix(&format!("{:o}", value), 8).unwrap(),
        Button::Backspace => value / 10,
    }
}

fn main() {
    let buttons = [
        Button::Multiply(7),
        Button::Multiply(9),
        Button::Backspace,
        Button::Replace(0, 9),
        Button::Divide(3),
        Button::Replace(1, 9),
        Button::Octal,
        Button::Append(3),
        Button::Append(5),
    ];

    let mut reachable = HashSet::from([0u32]);
    let mut current = HashSet::from([0u32]);

    for _ in 0..3 {
        let mut next = HashSet::new();

        for &value in &current {
            for &button in &buttons {
                next.insert(apply(value, button));
            }
        }

        reachable.extend(&next);
        current = next;
    }

    let part1: u64 = reachable.iter().map(|&n| n as u64).sum();

    println!("Part One:");
    println!("Numbers: {}", reachable.len());
    println!("Sum: {}", part1);

    let mut reachable = HashSet::from([0u32]);
    let mut queue = VecDeque::from([0u32]);

    while let Some(value) = queue.pop_front() {
        for &button in &buttons {
            let mut result = apply(value, button);

            if result > 9999 {
                result = value;
            }

            if reachable.insert(result) {
                queue.push_back(result);
            }
        }
    }

    let part2: u64 = reachable.iter().map(|&n| n as u64).sum();

    println!("\nPart Two:");
    println!("Numbers: {}", reachable.len());
    println!("Sum: {}", part2);
}
