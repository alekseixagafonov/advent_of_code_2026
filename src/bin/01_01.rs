fn main() -> std::process::ExitCode {
    advent_of_code_2026::run(env!("CARGO_BIN_NAME"), "inputs/day01.txt", solve)
}

fn solve(input: &str) -> Option<u64> {
    use std::cmp::Reverse;
    use std::collections::HashMap;

    let mut counts = HashMap::new();
    for line in input.lines().map(str::trim).filter(|line| !line.is_empty()) {
        let id = line.parse::<u64>().ok()?;
        *counts.entry(id).or_insert(0_usize) += 1;
    }

    let mut entries: Vec<_> = counts.into_iter().collect();
    entries.sort_unstable_by_key(|&(id, count)| (Reverse(count), id));

    let top_entries = entries.get(..3)?;
    Some(top_entries.iter().map(|&(id, _)| id).product())
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn test() {
        let input =
            "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n";

        assert_eq!(solve(input), Some(186_276));
    }
}
