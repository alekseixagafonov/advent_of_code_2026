fn main() -> std::process::ExitCode {
    advent_of_code_2026::run(env!("CARGO_BIN_NAME"), "inputs/day02.txt", solve)
}

fn solve(input: &str) -> Option<usize> {
    let colors = b"roygbv";
    let sort_order = b"rvbgyo";
    let cycle = colors.len();
    let mut current = 0;
    let mut distance = 0;

    let mut bytes = input.trim().as_bytes().to_vec();
    bytes.sort_by_key(|byte| {
        sort_order
            .iter()
            .position(|color| color == byte)
            .unwrap_or(sort_order.len())
    });

    for instruction in bytes {
        let next = colors.iter().position(|&color| color == instruction)?;
        distance += (next + cycle - current - 1) % cycle + 1;
        current = next;
    }

    Some(distance)
}
