use std::collections::HashSet;

fn main() -> std::process::ExitCode {
    advent_of_code_2026::run(env!("CARGO_BIN_NAME"), "inputs/day5.txt", solve)
}

fn solve(input: &str) -> Option<usize> {
    // Собираем список кнопок. Если у кнопки нет скобки, collect вернёт None.
    let buttons: Vec<_> = input
        .split_whitespace()
        .map(|token| token.strip_prefix('[')?.strip_suffix(']'))
        .collect::<Option<_>>()?;

    let press = |display: usize, button: &str| -> Option<usize> {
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
    };

    let start = HashSet::from([0]);
    let (_, all) = (0..3).try_fold((start.clone(), start), |(current, mut all), _| {
        let next: HashSet<_> = current
            .into_iter()
            .flat_map(|display| buttons.iter().map(move |&button| press(display, button)))
            .collect::<Option<_>>()?;

        all.extend(next.iter().copied());
        Some((next, all))
    })?;

    Some(all.into_iter().sum())
}
