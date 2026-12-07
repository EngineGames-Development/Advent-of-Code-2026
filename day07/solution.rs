use std::collections::{HashMap, HashSet};
use std::fs;

#[derive(Clone)]
enum Instruction {
    At(String, f64, f64),
    Offset(String, String, f64, f64),
    Between(String, String, String),
}

struct Equation {
    terms: Vec<(usize, f64)>,
    bx: f64,
    by: f64,
}

fn solve(eqs: &[Equation], n: usize, axis: usize) -> Vec<f64> {
    let mut rhs = vec![0.0; n];

    for e in eqs {
        let b = if axis == 0 { e.bx } else { e.by };

        for &(i, c) in &e.terms {
            rhs[i] += c * b;
        }
    }

    let dot = |a: &[f64], b: &[f64]| -> f64 {
        a.iter().zip(b).map(|(x, y)| x * y).sum()
    };

    let mut x = vec![0.0; n];
    let mut r = rhs.clone();
    let mut p = r.clone();

    let mut rr = dot(&r, &r);
    let initial = rr.sqrt();

    for _ in 0..20000 {
        let mut ap = vec![0.0; n];

        // Calculate A-transpose * A * p
        for e in eqs {
            let t: f64 = e.terms.iter()
                .map(|&(i, c)| c * p[i])
                .sum();

            for &(i, c) in &e.terms {
                ap[i] += c * t;
            }
        }

        let denom = dot(&p, &ap);

        if denom.abs() < 1e-30 {
            break;
        }

        let alpha = rr / denom;

        for i in 0..n {
            x[i] += alpha * p[i];
            r[i] -= alpha * ap[i];
        }

        let next_rr = dot(&r, &r);

        if next_rr.sqrt() < 1e-10 * initial {
            break;
        }

        let beta = next_rr / rr;

        for i in 0..n {
            p[i] = r[i] + beta * p[i];
        }

        rr = next_rr;
    }

    x
}

fn main() {
    let input = fs::read_to_string("input.txt").unwrap();

    let mut instructions = Vec::new();
    let mut all_names = HashSet::new();

    for line in input.lines() {
        let p: Vec<&str> = line.split_whitespace().collect();

        if p.len() < 4 || p[1] != "is" {
            continue;
        }

        let name = p[0].to_string();
        all_names.insert(name.clone());

        if p[2] == "at" {
            let v: Vec<f64> = p[3]
                .split(',')
                .map(|s| s.parse().unwrap())
                .collect();

            instructions.push(Instruction::At(
                name, v[0], v[1]
            ));
        } else if p[2] == "between" {
            all_names.insert(p[3].to_string());
            all_names.insert(p[5].to_string());

            instructions.push(Instruction::Between(
                name,
                p[3].to_string(),
                p[5].to_string(),
            ));
        } else {
            let v: Vec<f64> = p[2]
                .split(',')
                .map(|s| s.parse().unwrap())
                .collect();

            all_names.insert(p[4].to_string());

            instructions.push(Instruction::Offset(
                name,
                p[4].to_string(),
                v[0],
                v[1],
            ));
        }
    }

    let names: Vec<String> = all_names.into_iter().collect();

    let indices: HashMap<String, usize> = names
        .iter()
        .enumerate()
        .map(|(i, name)| (name.clone(), i))
        .collect();

    let mut equations = Vec::new();

    for inst in instructions {
        let e = match inst {
            Instruction::At(name, x, y) => Equation {
                terms: vec![(indices[&name], 1.0)],
                bx: x,
                by: y,
            },

            Instruction::Offset(name, base, dx, dy) => Equation {
                terms: vec![
                    (indices[&name], 1.0),
                    (indices[&base], -1.0),
                ],
                bx: dx,
                by: dy,
            },

            Instruction::Between(name, a, b) => Equation {
                terms: vec![
                    (indices[&name], 2.0),
                    (indices[&a], -1.0),
                    (indices[&b], -1.0),
                ],
                bx: 0.0,
                by: 0.0,
            },
        };

        equations.push(e);
    }

    let xs = solve(&equations, names.len(), 0);
    let ys = solve(&equations, names.len(), 1);

    for target in ["SHOVEL", "X"] {
        let i = indices[target];

        println!(
            "{}: {},{}",
            target,
            xs[i].round() as i64,
            ys[i].round() as i64
        );
    }
}
