use std::collections::{HashSet, VecDeque};

fn main() -> std::process::ExitCode {
    advent_of_code_2026::run(env!("CARGO_BIN_NAME"), "inputs/day5.txt", solve)
}


pub fn press(display: usize, button: &str) -> Option<usize> {
    match button {
        "bksp" => return Some(display / 10),
        "oct" => return format!("{display:o}").parse().ok(),
        _ => {}
    }

    if let Some(factor) = button.strip_prefix('*') {
        return display.checked_mul(factor.parse().ok()?);
    }
    if let Some(divisor) = button.strip_prefix('/') {
        return display.checked_div(divisor.parse().ok()?);
    }
    if let Some((from, to)) = button.split_once("->") {
        return display.to_string().replace(from, to).parse().ok();
    }

    if display == 0 {
        button.parse().ok()
    } else {
        format!("{display}{button}").parse().ok()
    }
}

fn solve(input: &str) -> Option<usize> {
    const MAX_DISPLAY: usize = 9999;

    let buttons = input
        .split_whitespace()
        .map(|token| token.strip_prefix('[')?.strip_suffix(']'))
        .collect::<Option<Vec<_>>>()?;

    let mut seen = HashSet::from([0]);
    let mut pending = VecDeque::from([0]);

    while let Some(display) = pending.pop_front() {
        // Результат вне экрана не даёт нового числа: кнопка оставляет display.
        let results = buttons
            .iter()
            .filter_map(|&button| press(display, button))
            .filter(|&result| result <= MAX_DISPLAY);

        for result in results {
            // insert возвращает true только для числа, которое мы ещё не видели.
            if seen.insert(result) {
                pending.push_back(result);
            }
        }
    }

    Some(seen.into_iter().sum())
}
