use std::fs;

fn color_to_index(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Unknown color: {}", c),
    }
}

fn solve_part1(program: &str) -> usize {
    let mut current_pos = 0;
    let mut total_distance = 0;

    for c in program.trim().chars() {
        let target_pos = color_to_index(c);
        let mut step = (target_pos + 6 - current_pos) % 6;
        if step == 0 {
            step = 6;
        }
        total_distance += step;
        current_pos = target_pos;
    }

    total_distance
}

fn solve_part2(program: &str) -> usize {
    let mut counts = [0usize; 6];
    let mut total_instructions = 0;

    for c in program.trim().chars() {
        counts[color_to_index(c)] += 1;
        total_instructions += 1;
    }

    let mut current_pos = 0;
    let mut total_distance = 0;

    for _ in 0..total_instructions {
        for step in (1..=6).rev() {
            let target_pos = (current_pos + step) % 6;
            if counts[target_pos] > 0 {
                counts[target_pos] -= 1;
                total_distance += step;
                current_pos = target_pos;
                break;
            }
        }
    }

    total_distance
}

fn main() {
    assert_eq!(solve_part1("obbvb"), 16);
    assert_eq!(solve_part1("roygbv"), 11);
    assert_eq!(solve_part1("vbgyor"), 30);
    assert_eq!(solve_part1("vvvvvv"), 35);

    assert_eq!(solve_part2("rybryb"), 32);
    assert_eq!(solve_part2("vrvbvg"), 33);
    assert_eq!(solve_part2("groovyyoyo"), 55);
    assert_eq!(solve_part2("roygbvroygbvroygbv"), 103);

    let input = fs::read_to_string("input.txt").expect("Failed to read input.txt");

    println!("Part 1: {}", solve_part1(&input));
    println!("Part 2: {}", solve_part2(&input));
}
