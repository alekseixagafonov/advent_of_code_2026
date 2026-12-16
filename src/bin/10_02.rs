use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

const DIRECTIONS: [(isize, isize); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];
const UNREACHABLE: usize = usize::MAX;

struct Maze {
    start: usize,
    shelter: usize,
    moves: Vec<[usize; 4]>,
    predecessors: Vec<[Vec<usize>; 4]>,
}

struct PairDistances {
    first: usize,
    second: usize,
    second_size: usize,
    distances: Vec<usize>,
}

fn main() -> std::process::ExitCode {
    advent_of_code_2026::run(env!("CARGO_BIN_NAME"), "inputs/input.txt", solve)
}

fn parse_region(rows: &[&str]) -> Option<Vec<Maze>> {
    let height = rows.len();
    let width = rows.first()?.len();
    if width == 0 || rows.iter().any(|row| row.len() != width) {
        return None;
    }

    let grid: Vec<_> = rows.iter().flat_map(|line| line.bytes()).collect();
    if grid
        .iter()
        .any(|tile| !matches!(tile, b'#' | b'.' | b'@' | b'S'))
    {
        return None;
    }
    let neighbors = |cell: usize| {
        let (row, col) = (cell / width, cell % width);
        DIRECTIONS.map(|(dr, dc)| {
            let row = row.checked_add_signed(dr)?;
            let col = col.checked_add_signed(dc)?;
            if row < height && col < width && grid[row * width + col] != b'#' {
                Some(row * width + col)
            } else {
                None
            }
        })
    };

    let mut local_index = vec![UNREACHABLE; grid.len()];
    let mut mazes = Vec::new();
    for first in 0..grid.len() {
        if grid[first] == b'#' || local_index[first] != UNREACHABLE {
            continue;
        }
        let mut cells = vec![first];
        local_index[first] = 0;
        let mut index = 0;
        while index < cells.len() {
            for next in neighbors(cells[index]).into_iter().flatten() {
                if local_index[next] == UNREACHABLE {
                    local_index[next] = cells.len();
                    cells.push(next);
                }
            }
            index += 1;
        }

        let starts: Vec<_> = cells
            .iter()
            .copied()
            .filter(|&cell| grid[cell] == b'@')
            .collect();
        if starts.is_empty() {
            continue;
        }
        let shelters: Vec<_> = cells
            .iter()
            .copied()
            .filter(|&cell| grid[cell] == b'S')
            .collect();
        let ([start], [shelter]) = (starts.as_slice(), shelters.as_slice()) else {
            return None;
        };

        let moves: Vec<_> = cells
            .iter()
            .map(|&cell| neighbors(cell).map(|next| local_index[next.unwrap_or(cell)]))
            .collect();
        let mut predecessors = vec![[const { Vec::new() }; 4]; cells.len()];
        for (cell, moves) in moves.iter().enumerate() {
            for (direction, &next) in moves.iter().enumerate() {
                predecessors[next][direction].push(cell);
            }
        }
        mazes.push(Maze {
            start: local_index[*start],
            shelter: local_index[*shelter],
            moves,
            predecessors,
        });
    }
    Some(mazes)
}

fn pair_distances(first: &Maze, second: &Maze) -> Vec<usize> {
    let second_size = second.moves.len();
    let mut distances = vec![UNREACHABLE; first.moves.len() * second_size];
    let goal = first.shelter * second_size + second.shelter;
    distances[goal] = 0;
    let mut queue = VecDeque::from([goal]);

    while let Some(state) = queue.pop_front() {
        let (a, b) = (state / second_size, state % second_size);
        let distance = distances[state] + 1;
        for direction in 0..DIRECTIONS.len() {
            for &previous_a in &first.predecessors[a][direction] {
                for &previous_b in &second.predecessors[b][direction] {
                    let previous = previous_a * second_size + previous_b;
                    if distances[previous] == UNREACHABLE {
                        distances[previous] = distance;
                        queue.push_back(previous);
                    }
                }
            }
        }
    }
    distances
}

fn minimum_commands(mazes: &[Maze]) -> Option<usize> {
    if mazes.is_empty() {
        return Some(0);
    }
    if let [maze] = mazes {
        let mut queue = VecDeque::from([(maze.start, 0)]);
        let mut seen = vec![false; maze.moves.len()];
        seen[maze.start] = true;
        while let Some((cell, steps)) = queue.pop_front() {
            if cell == maze.shelter {
                return Some(steps);
            }
            for next in maze.moves[cell] {
                if !seen[next] {
                    seen[next] = true;
                    queue.push_back((next, steps + 1));
                }
            }
        }
        return None;
    }

    let mut pairs = Vec::new();
    for (first, maze) in mazes.iter().enumerate() {
        for (second, other) in mazes.iter().enumerate().skip(first + 1) {
            pairs.push(PairDistances {
                first,
                second,
                second_size: other.moves.len(),
                distances: pair_distances(maze, other),
            });
        }
    }
    let estimate = |positions: &[usize]| {
        pairs
            .iter()
            .map(|pair| {
                pair.distances[positions[pair.first] * pair.second_size + positions[pair.second]]
            })
            .max()
            .unwrap_or(0)
    };

    let start: Vec<_> = mazes.iter().map(|maze| maze.start).collect();
    let start_estimate = estimate(&start);
    if start_estimate == UNREACHABLE {
        return None;
    }
    let mut best = HashMap::from([(start.clone(), 0)]);
    let mut queue = BinaryHeap::from([(Reverse(start_estimate), 0, start)]);
    while let Some((Reverse(priority), commands, positions)) = queue.pop() {
        if best[&positions] != commands {
            continue;
        }
        if priority == commands {
            return Some(commands);
        }

        for direction in 0..DIRECTIONS.len() {
            let next: Vec<_> = mazes
                .iter()
                .zip(&positions)
                .map(|(maze, &cell)| maze.moves[cell][direction])
                .collect();
            let next_commands = commands + 1;
            if best.get(&next).is_some_and(|&known| known <= next_commands) {
                continue;
            }

            let remaining = estimate(&next);
            if remaining != UNREACHABLE {
                best.insert(next.clone(), next_commands);
                queue.push((Reverse(next_commands + remaining), next_commands, next));
            }
        }
    }
    None
}

fn solve(input: &str) -> Option<u128> {
    let lines: Vec<_> = input.lines().collect();
    lines
        .split(|line| line.trim().is_empty())
        .filter(|region| !region.is_empty())
        .try_fold(1_u128, |product, region| {
            product.checked_mul(minimum_commands(&parse_region(region)?)? as u128)
        })
}
