use std::collections::HashSet;

fn main() -> std::process::ExitCode {
    advent_of_code_2026::run(env!("CARGO_BIN_NAME"), "inputs/day03.txt", solve)
}

fn solve(input: &str) -> Option<usize> {
    let mut trees = HashSet::new();
    for (y, row) in input.lines().enumerate() {
        for (x, cell) in row.bytes().enumerate() {
            if cell == b'#' {
                trees.insert((x as isize, y as isize));
            }
        }
    }

    let mut count = 0;
    for &(x1, y1) in &trees {
        for &(x2, y2) in &trees {
            let dx = x2 - x1;
            let dy = y2 - y1;

            if dx <= 0 || dy < 0 {
                continue;
            }

            if trees.contains(&(x1 - dy, y1 + dx)) && trees.contains(&(x2 - dy, y2 + dx)) {
                count += 1;
            }
        }
    }

    Some(count)
}
