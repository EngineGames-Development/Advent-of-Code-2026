use std::fs;

fn main() {
    let text = fs::read_to_string("input.txt").unwrap();
    let grid: Vec<&[u8]> = text.lines().map(|line| line.as_bytes()).collect();

    let mut trees = Vec::new();
    for r in 0..grid.len() {
        for c in 0..grid[r].len() {
            if grid[r][c] == b'#' {
                trees.push((r as isize, c as isize));
            }
        }
    }

    let mut squares = 0;

    for &(r1, c1) in &trees {
        for &(r2, c2) in &trees {
            if r1 == r2 && c1 == c2 {
                continue;
            }

            let down = r2 - r1;
            let right = c2 - c1;

            let r3 = r2 + right;
            let c3 = c2 - down;

            let r4 = r1 + right;
            let c4 = c1 - down;

            if has_tree(&grid, r3, c3) && has_tree(&grid, r4, c4) {
                squares += 1;
            }
        }
    }

    println!("{}", squares / 4);
}

fn has_tree(grid: &[&[u8]], r: isize, c: isize) -> bool {
    if r < 0 || c < 0 {
        return false;
    }
    grid.get(r as usize)
        .and_then(|row| row.get(c as usize))
        == Some(&b'#')
}
