use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::env;
use std::fs;

// Shortest distance from `start` to every cell, ignoring other robots
fn bfs(open: &[bool], w: usize, start: usize) -> Vec<u32> {
    let mut dist = vec![u32::MAX; open.len()];
    let mut queue = VecDeque::from([start]);
    dist[start] = 0;
    while let Some(i) = queue.pop_front() {
        for j in [i - w, i + w, i - 1, i + 1] {
            if open[j] && dist[j] == u32::MAX {
                dist[j] = dist[i] + 1;
                queue.push_back(j);
            }
        }
    }
    dist
}

// All orderings of 0..n (regions only have a handful of robots)
fn permutations(n: usize) -> Vec<Vec<usize>> {
    if n == 0 {
        return vec![vec![]];
    }
    let mut out = Vec::new();
    for p in permutations(n - 1) {
        for k in 0..n {
            let mut q = p.clone();
            q.insert(k, n - 1);
            out.push(q);
        }
    }
    out
}

// Fewest moves to bring the robots into separate shelters (robots block
// each other). A* over the positions of all robots together; the estimate
// is the best assignment of robots to shelters if they could pass through
// each other, which never overestimates.
fn solve(open: &[bool], w: usize, robots: &[usize], shelters: &[usize]) -> u32 {
    let to_shelter: Vec<Vec<u32>> = shelters.iter().map(|&s| bfs(open, w, s)).collect();
    let perms = permutations(robots.len());

    let estimate = |pos: &[usize]| -> u32 {
        perms
            .iter()
            .map(|p| {
                p.iter()
                    .enumerate()
                    .map(|(r, &s)| to_shelter[s][pos[r]].min(u32::MAX / 8))
                    .sum::<u32>()
            })
            .min()
            .unwrap()
    };

    // Robots are identical, so a state is the sorted list of their positions.
    let mut start = robots.to_vec();
    start.sort();

    let mut best: HashMap<Vec<usize>, u32> = HashMap::new();
    let mut heap = BinaryHeap::new();
    best.insert(start.clone(), 0);
    heap.push(Reverse((estimate(&start), 0u32, start)));

    while let Some(Reverse((_, g, pos))) = heap.pop() {
        if best.get(&pos).map_or(false, |&b| b < g) {
            continue;
        }
        let h = estimate(&pos);
        if h == 0 {
            return g;
        }
        for r in 0..pos.len() {
            let i = pos[r];
            for j in [i - w, i + w, i - 1, i + 1] {
                if !open[j] || pos.contains(&j) {
                    continue;
                }
                let mut next = pos.clone();
                next[r] = j;
                next.sort();
                if best.get(&next).map_or(true, |&b| g + 1 < b) {
                    best.insert(next.clone(), g + 1);
                    heap.push(Reverse((g + 1 + estimate(&next), g + 1, next)));
                }
            }
        }
    }
    panic!("no solution");
}

// Part 2 (broadcast mode): every instruction moves all robots of a region
// at once. Robots that are furthest along the direction move first, so one
// robot can follow right behind another. Returns the new sorted positions.
fn broadcast(open: &[bool], pos: &[usize], d: isize) -> Vec<usize> {
    let mut order: Vec<usize> = (0..pos.len()).collect();
    order.sort_by_key(|&r| Reverse(pos[r] as isize * d.signum()));
    let mut next = pos.to_vec();
    for r in order {
        let j = (next[r] as isize + d) as usize;
        if open[j] && !next.contains(&j) {
            next[r] = j;
        }
    }
    next.sort();
    next
}

// A* over the positions of all robots. One instruction moves each robot at
// most one step, so "the robot furthest from any shelter" is a lower bound.
fn solve_broadcast(open: &[bool], w: usize, robots: &[usize], shelters: &[usize]) -> u32 {
    let mut dist = vec![u32::MAX; open.len()];
    let mut queue: VecDeque<usize> = shelters.iter().copied().collect();
    for &s in shelters {
        dist[s] = 0;
    }
    while let Some(i) = queue.pop_front() {
        for j in [i - w, i + w, i - 1, i + 1] {
            if open[j] && dist[j] == u32::MAX {
                dist[j] = dist[i] + 1;
                queue.push_back(j);
            }
        }
    }

    let estimate = |pos: &[usize]| pos.iter().map(|&i| dist[i]).max().unwrap();
    let dirs = [-(w as isize), w as isize, -1, 1];

    let mut start = robots.to_vec();
    start.sort();
    let mut best: HashMap<Vec<usize>, u32> = HashMap::new();
    let mut heap = BinaryHeap::new();
    best.insert(start.clone(), 0);
    heap.push(Reverse((estimate(&start), 0u32, start)));

    while let Some(Reverse((_, g, pos))) = heap.pop() {
        if best[&pos] < g {
            continue;
        }
        // Every robot stands on a shelter (and never two on one cell).
        if estimate(&pos) == 0 {
            return g;
        }
        for &d in &dirs {
            let next = broadcast(open, &pos, d);
            if best.get(&next).map_or(true, |&b| g + 1 < b) {
                best.insert(next.clone(), g + 1);
                heap.push(Reverse((g + 1 + estimate(&next), g + 1, next)));
            }
        }
    }
    panic!("no solution");
}

fn main() {
    let file = env::args().nth(1).unwrap_or_else(|| "input.txt".to_string());
    let input = fs::read_to_string(file).expect("could not read input");

    let mut product: u64 = 1;
    let mut product2: u64 = 1;
    for block in input.split("\n\n") {
        let lines: Vec<&str> = block.lines().map(|l| l.trim_end()).filter(|l| !l.is_empty()).collect();
        if lines.is_empty() {
            continue;
        }
        let w = lines[0].len();
        let cells: Vec<u8> = lines.iter().flat_map(|l| l.bytes()).collect();
        let open: Vec<bool> = cells.iter().map(|&c| c != b'#').collect();

        // Areas that are not connected to each other can be solved separately.
        let mut area = vec![usize::MAX; cells.len()];
        let mut total = 0;
        for i in 0..cells.len() {
            if !open[i] || area[i] != usize::MAX {
                continue;
            }
            let dist = bfs(&open, w, i);
            let members: Vec<usize> = (0..cells.len()).filter(|&j| dist[j] != u32::MAX).collect();
            for &j in &members {
                area[j] = i;
            }
            let robots: Vec<usize> = members.iter().copied().filter(|&j| cells[j] == b'@').collect();
            let shelters: Vec<usize> = members.iter().copied().filter(|&j| cells[j] == b'S').collect();
            if !robots.is_empty() {
                total += solve(&open, w, &robots, &shelters);
            }
        }
        product *= total as u64;

        let robots: Vec<usize> = (0..cells.len()).filter(|&i| cells[i] == b'@').collect();
        let shelters: Vec<usize> = (0..cells.len()).filter(|&i| cells[i] == b'S').collect();
        product2 *= solve_broadcast(&open, w, &robots, &shelters) as u64;
    }

    println!("Part 1: {}", product);
    println!("Part 2: {}", product2);
}
