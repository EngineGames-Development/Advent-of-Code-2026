use std::env;
use std::fs;

// Part 2: every edge between two neighbouring tiles is "on", "off"
// or unknown. Each trace tile needs exactly two "on" edges, and all on-edges
// together must form one single closed loop.

const U: u8 = 1;
const R: u8 = 2;
const D: u8 = 4;
const L: u8 = 8;

const SHAPES: [(char, u8, u64); 6] = [
    ('|', U | D, 2),
    ('-', L | R, 3),
    ('F', D | R, 5),
    ('7', D | L, 7),
    ('L', U | R, 11),
    ('J', U | L, 13),
];

const ALL: u8 = 0b11_1111;
const UNKNOWN: i8 = -1;

enum Undo {
    Edge(usize),
    Partner(usize, usize),
    Counters(usize, bool),
}

struct Solver {
    h: usize,
    w: usize,
    wall: Vec<bool>,
    edge: Vec<i8>,       // right edge of cell i at i, down edge at h*w + i
    partner: Vec<usize>, // other end of the path a path end belongs to
    on_total: usize,
    closed: bool,
    cells: usize,
    trail: Vec<Undo>,
    queue: Vec<usize>,
}

impl Solver {
    // Edge of a cell in a direction, or None if it leads off the board / into '#'
    fn edge_id(&self, i: usize, dir: u8) -> Option<usize> {
        let (r, c) = (i / self.w, i % self.w);
        let n = self.h * self.w;
        let (e, other) = match dir {
            U if r > 0 => (n + i - self.w, i - self.w),
            D if r + 1 < self.h => (n + i, i + self.w),
            L if c > 0 => (i - 1, i - 1),
            R if c + 1 < self.w => (i, i + 1),
            _ => return None,
        };
        if self.wall[other] { None } else { Some(e) }
    }

    fn ends(&self, e: usize) -> (usize, usize) {
        let n = self.h * self.w;
        if e < n { (e, e + 1) } else { (e - n, e - n + self.w) }
    }

    fn set(&mut self, e: usize, val: i8) -> bool {
        if self.edge[e] != UNKNOWN {
            return self.edge[e] == val;
        }
        self.trail.push(Undo::Edge(e));
        self.edge[e] = val;
        let (a, b) = self.ends(e);
        self.queue.push(a);
        self.queue.push(b);
        if val == 0 {
            return true;
        }

        self.trail.push(Undo::Counters(self.on_total, self.closed));
        self.on_total += 1;
        let (ea, eb) = (self.partner[a], self.partner[b]);
        if ea == b {
            // This edge closes a loop: only fine if it is the whole board.
            self.closed = true;
            return self.on_total == self.cells;
        }
        self.trail.push(Undo::Partner(ea, self.partner[ea]));
        self.trail.push(Undo::Partner(eb, self.partner[eb]));
        self.partner[ea] = eb;
        self.partner[eb] = ea;

        // Joining the two new path ends directly would close a too small loop.
        if self.on_total + 1 < self.cells {
            for dir in [U, R, D, L] {
                if let Some(e2) = self.edge_id(ea, dir) {
                    let (x, y) = self.ends(e2);
                    if e2 != e && (x == eb || y == eb) && !self.set(e2, 0) {
                        return false;
                    }
                }
            }
        }
        true
    }

    fn propagate(&mut self) -> bool {
        while let Some(i) = self.queue.pop() {
            let mut on = 0;
            let mut unknown = Vec::with_capacity(4);
            for dir in [U, R, D, L] {
                match self.edge_id(i, dir) {
                    Some(e) if self.edge[e] == 1 => on += 1,
                    Some(e) if self.edge[e] == UNKNOWN => unknown.push(e),
                    _ => {}
                }
            }
            if on > 2 || on + unknown.len() < 2 {
                return false;
            }
            let val = if on == 2 {
                0
            } else if on + unknown.len() == 2 {
                1
            } else {
                continue;
            };
            for e in unknown {
                if !self.set(e, val) {
                    return false;
                }
            }
        }
        true
    }

    fn undo(&mut self, mark: usize) {
        while self.trail.len() > mark {
            match self.trail.pop().unwrap() {
                Undo::Edge(e) => self.edge[e] = UNKNOWN,
                Undo::Partner(i, old) => self.partner[i] = old,
                Undo::Counters(t, c) => {
                    self.on_total = t;
                    self.closed = c;
                }
            }
        }
        self.queue.clear();
    }

    // Pick an unknown edge to guess, preferring the end of a path with
    // the fewest options.
    fn pick(&self) -> Option<usize> {
        let mut best: Option<(usize, usize)> = None;
        for i in 0..self.h * self.w {
            if self.wall[i] {
                continue;
            }
            let mut on = 0;
            let mut unknown = Vec::new();
            for dir in [U, R, D, L] {
                match self.edge_id(i, dir) {
                    Some(e) if self.edge[e] == 1 => on += 1,
                    Some(e) if self.edge[e] == UNKNOWN => unknown.push(e),
                    _ => {}
                }
            }
            if unknown.is_empty() {
                continue;
            }
            let score = if on == 1 { unknown.len() } else { 10 + unknown.len() };
            if best.map_or(true, |(s, _)| score < s) {
                best = Some((score, unknown[0]));
                if score == 2 {
                    break;
                }
            }
        }
        best.map(|(_, e)| e)
    }

    fn solve(&mut self) -> bool {
        if !self.propagate() {
            return false;
        }
        if self.closed {
            return true;
        }
        let Some(e) = self.pick() else { return false };
        for val in [1, 0] {
            let mark = self.trail.len();
            if self.set(e, val) && self.solve() {
                return true;
            }
            self.undo(mark);
        }
        false
    }
}

fn part2(grid: &[Vec<char>]) -> u64 {
    let h = grid.len();
    let w = grid[0].len();
    let wall: Vec<bool> = grid.iter().flatten().map(|&ch| ch == '#').collect();
    let cells = wall.iter().filter(|&&x| !x).count();

    let mut s = Solver {
        h, w, wall,
        edge: vec![UNKNOWN; 2 * h * w],
        partner: (0..h * w).collect(),
        on_total: 0,
        closed: false,
        cells,
        trail: Vec::new(),
        queue: (0..h * w).collect(),
    };

    // Known traces fix all four of their edges.
    for i in 0..h * w {
        let ch = grid[i / w][i % w];
        if let Some(&(_, mask, _)) = SHAPES.iter().find(|s| s.0 == ch) {
            for dir in [U, R, D, L] {
                let val = if mask & dir != 0 { 1 } else { 0 };
                match s.edge_id(i, dir) {
                    Some(e) => assert!(s.set(e, val), "contradiction in input"),
                    None => assert!(val == 0, "trace points at a wall"),
                }
            }
        }
    }

    let wall2 = s.wall.clone();
    s.queue.retain(|&i| !wall2[i]);
    assert!(s.solve(), "no solution");

    let mut total = 0;
    for i in 0..h * w {
        if s.wall[i] {
            continue;
        }
        let mut mask = 0;
        for dir in [U, R, D, L] {
            if let Some(e) = s.edge_id(i, dir) {
                if s.edge[e] == 1 {
                    mask |= dir;
                }
            }
        }
        let shape = SHAPES.iter().find(|s| s.1 == mask).unwrap();
        total += shape.2 * (1 + (i / w) as u64 + 1000 * (i % w) as u64);
    }
    total
}

// Part 1: cross out shapes that cannot fit next to their neighbours until
// nothing changes, then count every tile with exactly one shape left.
fn part1(grid: &[Vec<char>]) -> u64 {

    let h = grid.len();
    let w = grid[0].len();

    // For every tile a bitmask of the shapes it could still be
    // (bit i = SHAPES[i]). None means obstruction.
    let mut cand: Vec<Vec<Option<u8>>> = grid
        .iter()
        .map(|row| {
            row.iter()
                .map(|&ch| match ch {
                    '#' => None,
                    '.' => Some(ALL),
                    _ => Some(1 << SHAPES.iter().position(|s| s.0 == ch).expect("unknown tile")),
                })
                .collect()
        })
        .collect();

    let dirs: [(isize, isize, u8, u8); 4] = [(-1, 0, U, D), (0, 1, R, L), (1, 0, D, U), (0, -1, L, R)];

    // Remove shapes that no neighbour can agree with, until nothing changes.
    let mut changed = true;
    while changed {
        changed = false;

        for r in 0..h {
            for c in 0..w {
                let Some(mut set) = cand[r][c] else { continue };

                for &(dr, dc, bit, back) in &dirs {
                    let nr = r as isize + dr;
                    let nc = c as isize + dc;

                    // Which answers can the neighbour give? (connects, doesn't)
                    let (mut yes, mut no) = (false, false);
                    let neighbour = if nr < 0 || nc < 0 || nr >= h as isize || nc >= w as isize {
                        None
                    } else {
                        cand[nr as usize][nc as usize]
                    };

                    match neighbour {
                        None => no = true,
                        Some(ns) => {
                            for (i, s) in SHAPES.iter().enumerate() {
                                if ns & (1 << i) != 0 {
                                    if s.1 & back != 0 { yes = true } else { no = true }
                                }
                            }
                        }
                    }

                    for (i, s) in SHAPES.iter().enumerate() {
                        if set & (1 << i) == 0 {
                            continue;
                        }
                        let connects = s.1 & bit != 0;
                        if (connects && !yes) || (!connects && !no) {
                            set &= !(1 << i);
                            changed = true;
                        }
                    }
                }

                cand[r][c] = Some(set);
            }
        }
    }

    let mut total: u64 = 0;
    for r in 0..h {
        for c in 0..w {
            if let Some(set) = cand[r][c] {
                if set.count_ones() == 1 {
                    let i = set.trailing_zeros() as usize;
                    total += SHAPES[i].2 * (1 + r as u64 + 1000 * c as u64);
                }
            }
        }
    }

    total
}

fn main() {
    let file = env::args().nth(1).unwrap_or_else(|| "input.txt".to_string());
    let input = fs::read_to_string(file).expect("could not read input");
    let grid: Vec<Vec<char>> = input
        .lines()
        .map(|l| l.trim_end().chars().collect())
        .filter(|l: &Vec<char>| !l.is_empty())
        .collect();

    println!("Part 1: {}", part1(&grid));

    // The search can recurse deeply, so give it a big stack.
    let p2 = std::thread::Builder::new()
        .stack_size(1 << 30)
        .spawn(move || part2(&grid))
        .unwrap()
        .join()
        .unwrap();
    println!("Part 2: {}", p2);
}
