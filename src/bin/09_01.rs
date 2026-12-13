use std::cell::Cell;

fn main() -> std::process::ExitCode {
    advent_of_code_2026::run(env!("CARGO_BIN_NAME"), "inputs/day09.txt", solve)
}

enum Side {
    Blocked,
    Possible,
    Required,
}

fn repair_cell(map: &[Vec<Cell<u8>>], row: usize, col: usize) -> bool {
    let cell = &map[row][col];
    if cell.get() != b'.' {
        return false;
    }

    let up = row
        .checked_sub(1)
        .and_then(|r| map.get(r))
        .and_then(|line| line.get(col))
        .map(Cell::get);
    let right = map[row].get(col + 1).map(Cell::get);
    let down = map
        .get(row + 1)
        .and_then(|line| line.get(col))
        .map(Cell::get);
    let left = col
        .checked_sub(1)
        .and_then(|c| map[row].get(c))
        .map(Cell::get);

    let sides = [
        match up {
            Some(b'|' | b'F' | b'7') => Side::Required,
            Some(b'.') => Side::Possible,
            _ => Side::Blocked,
        },
        match right {
            Some(b'-' | b'7' | b'J') => Side::Required,
            Some(b'.') => Side::Possible,
            _ => Side::Blocked,
        },
        match down {
            Some(b'|' | b'L' | b'J') => Side::Required,
            Some(b'.') => Side::Possible,
            _ => Side::Blocked,
        },
        match left {
            Some(b'-' | b'F' | b'L') => Side::Required,
            Some(b'.') => Side::Possible,
            _ => Side::Blocked,
        },
    ];

    let shapes = [
        (b'|', [true, false, true, false]),
        (b'-', [false, true, false, true]),
        (b'F', [false, true, true, false]),
        (b'7', [false, false, true, true]),
        (b'L', [true, true, false, false]),
        (b'J', [true, false, false, true]),
    ];

    let mut candidate = None;
    for (shape, openings) in shapes {
        let fits = sides
            .iter()
            .zip(openings)
            .all(|(side, is_open)| match (side, is_open) {
                (Side::Blocked, true) | (Side::Required, false) => false,
                _ => true,
            });

        if fits {
            if candidate.is_some() {
                return false;
            }
            candidate = Some(shape);
        }
    }

    match candidate {
        Some(shape) => {
            cell.set(shape);
            true
        }
        None => false,
    }
}

fn solve(input: &str) -> Option<usize> {
    let map: Vec<Vec<Cell<u8>>> = input
        .lines()
        .map(|line| line.bytes().map(Cell::new).collect())
        .collect();

    loop {
        let mut changed = false;
        for (row, line) in map.iter().enumerate() {
            for col in 0..line.len() {
                if repair_cell(&map, row, col) {
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }

    let mut total = 0;
    for (row, line) in map.iter().enumerate() {
        for (col, cell) in line.iter().enumerate() {
            let base_time = match cell.get() {
                b'|' => 2,
                b'-' => 3,
                b'F' => 5,
                b'7' => 7,
                b'L' => 11,
                b'J' => 13,
                b'#' | b'.' => 0,
                _ => return None,
            };
            total += base_time * (1 + row + 1000 * col);
        }
    }
    Some(total)
}
