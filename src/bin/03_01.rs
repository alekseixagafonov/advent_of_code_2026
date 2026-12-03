fn main() -> std::process::ExitCode {
    advent_of_code_2026::run(env!("CARGO_BIN_NAME"), "inputs/day03.txt", solve)
}

fn solve(input: &str) -> Option<usize> {
    let grid: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
    let Some(first_row) = grid.first() else {
        return Some(0);
    };

    let height = grid.len();
    let width = first_row.len();
    assert!(grid.iter().all(|row| row.len() == width));

    let mut count = 0;
    for row in 0..height {
        for col in 0..width {
            if grid[row][col] != b'#' {
                continue;
            }

            let limit = (height - row).min(width - col);
            for offset in 1..limit {
                let bottom = row + offset;
                let right = col + offset;

                if grid[row][right] == b'#'
                    && grid[bottom][col] == b'#'
                    && grid[bottom][right] == b'#'
                {
                    count += 1;
                }
            }
        }
    }

    Some(count)
}
