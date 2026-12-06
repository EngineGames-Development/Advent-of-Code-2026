use std::collections::VecDeque;
use std::io::{self, Read};

fn bfs(start: usize, graph: &[Vec<usize>], present: &[bool]) -> Vec<i64> {
    let mut dist = vec![-1; graph.len()];
    let mut queue = VecDeque::new();

    dist[start] = 0;
    queue.push_back(start);

    while let Some(u) = queue.pop_front() {
        for &v in &graph[u] {
            if dist[v] == -1 {
                dist[v] = dist[u] + 1;
                queue.push_back(v);
            }
        }
    }

    dist
}

fn transform(t: usize, x: i64, y: i64) -> (i64, i64) {
    match t {
        0 => (x, y),
        1 => (x, -y),
        2 => (-x, y),
        3 => (-x, -y),
        4 => (y, x),
        5 => (y, -x),
        6 => (-y, x),
        _ => (-y, -x),
    }
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut edges = Vec::new();
    let mut max_id = 0usize;

    for line in input.lines() {
        let line = line.trim().trim_matches('`');

        if let Some((a, b)) = line.split_once('-') {
            if let Ok(u) = a.trim().parse::<usize>() {
                max_id = max_id.max(u);

                for part in b.split(',') {
                    if let Ok(v) = part.trim().parse::<usize>() {
                        max_id = max_id.max(v);
                        edges.push((u, v));
                    }
                }
            }
        }
    }

    let mut graph = vec![Vec::new(); max_id + 1];
    let mut present = vec![false; max_id + 1];

    for (u, v) in edges {
        graph[u].push(v);
        graph[v].push(u);
        present[u] = true;
        present[v] = true;
    }

    for neighbors in &mut graph {
        neighbors.sort_unstable();
        neighbors.dedup();
    }

    let corners: Vec<usize> = (0..=max_id)
        .filter(|&i| present[i] && graph[i].len() == 2)
        .collect();

    assert_eq!(corners.len(), 4, "Expected exactly four corners");

    let distances: Vec<Vec<i64>> = corners
        .iter()
        .map(|&corner| bfs(corner, &graph, &present))
        .collect();

    let side = *distances[0]
        .iter()
        .filter(|&&d| d >= 0)
        .max()
        .unwrap() / 2;

    let opposite = (1..4)
        .find(|&i| distances[0][corners[i]] == 2 * side)
        .unwrap();

    let a = corners[0];
    let d = corners[opposite];

    let adjacent: Vec<usize> = (1..4)
        .filter(|&i| i != opposite)
        .collect();

    let b = corners[adjacent[0]];
    let c = corners[adjacent[1]];

    let da = &distances[0];
    let db = &distances[adjacent[0]];
    let dc = &distances[adjacent[1]];

    let part_one = (0..=max_id)
        .find(|&id| {
            present[id]
                && corners.iter().enumerate().all(|(i, _)| {
                    distances[i][id] == side
                })
        })
        .unwrap();

    println!("Part One: {}", part_one);

    let coordinate = |id: usize| -> (i64, i64) {
        let x = (da[id] - db[id] + side) / 2;
        let y = (da[id] - dc[id] + side) / 2;
        (x, y)
    };

    let p1 = coordinate(1);
    let p2 = coordinate(2);
    let p3 = coordinate(3);
    let p2026 = coordinate(2026);

    let targets = [(47i64, 30i64), (29, 59), (56, 35)];

    let mut answer = None;

    for t in 0..8 {
        let q1 = transform(t, p1.0, p1.1);
        let q2 = transform(t, p2.0, p2.1);
        let q3 = transform(t, p3.0, p3.1);

        if q2.0 - q1.0 == targets[1].0 - targets[0].0
            && q2.1 - q1.1 == targets[1].1 - targets[0].1
            && q3.0 - q1.0 == targets[2].0 - targets[0].0
            && q3.1 - q1.1 == targets[2].1 - targets[0].1
        {
            let tx = targets[0].0 - q1.0;
            let ty = targets[0].1 - q1.1;

            let q = transform(t, p2026.0, p2026.1);
            answer = Some((q.0 + tx, q.1 + ty));
            break;
        }
    }

    let (x, y) = answer.expect("Could not determine grid orientation");

    println!("Part Two: {},{}", x, y);
}
