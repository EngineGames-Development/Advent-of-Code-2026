use std::env;
use std::fs;

enum Kind {
    Add, // acc = acc + X
    Sub, // acc = X - acc
}

struct Instruction {
    kind: Kind,
    x: i64,
    cond: Option<(char, i64)>, // "if acc < Y" or "if acc > Y"
}

fn parse(line: &str) -> Option<Instruction> {
    let rest = line.trim().strip_prefix("acc = ")?;
    let (expr, cond) = match rest.split_once(" if acc ") {
        Some((e, c)) => {
            let op = c.chars().next()?;
            let y = c[1..].trim().parse().ok()?;
            (e, Some((op, y)))
        }
        None => (rest, None),
    };
    if let Some(x) = expr.strip_prefix("acc + ") {
        Some(Instruction { kind: Kind::Add, x: x.parse().ok()?, cond })
    } else {
        let x = expr.strip_suffix(" - acc")?;
        Some(Instruction { kind: Kind::Sub, x: x.parse().ok()?, cond })
    }
}

// Run the program top to bottom, starting with the item number
fn run(program: &[Instruction], mut acc: i64) -> i64 {
    for ins in program {
        let allowed = match ins.cond {
            Some(('<', y)) => acc < y,
            Some(('>', y)) => acc > y,
            _ => true,
        };
        if allowed {
            acc = match ins.kind {
                Kind::Add => acc + ins.x,
                Kind::Sub => ins.x - acc,
            };
        }
    }
    acc
}

// Part 2: run the program on ALL integers at once. Every step maps whole
// ranges of numbers one-to-one, so it is enough to remember which values acc
// can have and from how many different start values: a sorted list of
// disjoint ranges [lo, hi], each with a count.
const INF: i128 = 1 << 100;

type Ranges = Vec<(i128, i128, u128)>;

// Merge overlapping ranges by adding up their counts
fn normalize(ranges: Ranges) -> Ranges {
    let mut events: Vec<(i128, i128)> = Vec::new(); // (position, +count / -count)
    for &(lo, hi, n) in &ranges {
        events.push((lo, n as i128));
        events.push((hi + 1, -(n as i128)));
    }
    events.sort();

    let mut out: Ranges = Vec::new();
    let mut count: i128 = 0;
    let mut i = 0;
    while i < events.len() {
        let pos = events[i].0;
        while i < events.len() && events[i].0 == pos {
            count += events[i].1;
            i += 1;
        }
        if count > 0 && i < events.len() {
            let end = events[i].0 - 1;
            // Join with the previous range if it continues with the same count
            match out.last_mut() {
                Some(last) if last.1 + 1 == pos && last.2 == count as u128 => last.1 = end,
                _ => out.push((pos, end, count as u128)),
            }
        }
    }
    out
}

fn count_inputs(program: &[Instruction], target: i64) -> u128 {
    let mut ranges: Ranges = vec![(-INF, INF, 1)];

    for ins in program {
        // Values for which this instruction runs: [a, b]
        let (a, b) = match ins.cond {
            None => (-INF, INF),
            Some(('<', y)) => (-INF, y as i128 - 1),
            Some((_, y)) => (y as i128 + 1, INF),
        };
        let x = ins.x as i128;

        let mut next: Ranges = Vec::new();
        for (lo, hi, n) in ranges {
            let (rlo, rhi) = (lo.max(a), hi.min(b));
            if rlo > rhi {
                next.push((lo, hi, n));
                continue;
            }
            // The part where the instruction runs moves (or is mirrored)
            match ins.kind {
                Kind::Add => next.push((rlo + x, rhi + x, n)),
                Kind::Sub => next.push((x - rhi, x - rlo, n)),
            }
            // The parts where it is skipped stay where they are
            if lo < rlo {
                next.push((lo, rlo - 1, n));
            }
            if rhi < hi {
                next.push((rhi + 1, hi, n));
            }
        }
        ranges = normalize(next);
    }

    let target = target as i128;
    ranges
        .iter()
        .filter(|r| r.0 <= target && target <= r.1)
        .map(|r| r.2)
        .sum()
}

fn main() {
    let file = env::args().nth(1).unwrap_or_else(|| "input.txt".to_string());
    let input = fs::read_to_string(file).expect("could not read input");
    let program: Vec<Instruction> = input.lines().filter_map(parse).collect();

    println!("Part 1: {}", run(&program, 2026));
    println!("Part 2: {}", count_inputs(&program, 2026));
}
