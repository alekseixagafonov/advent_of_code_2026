fn main() -> std::process::ExitCode {
    advent_of_code_2026::run(env!("CARGO_BIN_NAME"), "inputs/day04.txt", solve)
}

fn solve(input: &str) -> Option<usize> {
    let mut answer = 0;
    for barcode in input.lines().map(str::trim).filter(|line| !line.is_empty()) {
        let mut sequence = vec![0; barcode.len()];

        let shortest = (1..=barcode.len())
            .find(|&len| {
                sequence[..len].fill(0);

                for (i, b) in barcode.bytes().enumerate() {
                    if b == b'?' {
                        continue;
                    }
                    let slot = &mut sequence[i % len];
                    if *slot == 0 {
                        *slot = b;
                    } else if *slot != b {
                        return false;
                    }
                }

                true
            })
            .expect("The full barcode length always works");

        answer += shortest;
    }

    Some(answer)
}
