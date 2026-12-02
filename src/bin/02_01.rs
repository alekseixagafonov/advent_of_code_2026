fn main() -> std::process::ExitCode {
    advent_of_code_2026::run(env!("CARGO_BIN_NAME"), "inputs/day02.txt", solve)
}

fn solve(input: &str) -> Option<usize> {
    let colors = b"roygbv";
    let cycle = colors.len();
    let mut current = 0;
    let mut distance = 0;

    for instruction in input.trim().bytes() {
        let next = colors.iter().position(|&color| color == instruction)?;
        distance += (next + cycle - current - 1) % cycle + 1;
        current = next;
    }

    Some(distance)
}
