use std::collections::{HashMap, VecDeque};

const TRACES: [(u8, usize, [bool; 4]); 6] = [
    (b'|', 2, [true, false, true, false]),
    (b'-', 3, [false, true, false, true]),
    (b'F', 5, [false, true, true, false]),
    (b'7', 7, [false, false, true, true]),
    (b'L', 11, [true, true, false, false]),
    (b'J', 13, [true, false, false, true]),
];
const ALL_SHAPES: u8 = (1 << TRACES.len()) - 1;
const DIRECTIONS: [(isize, isize); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];

struct Board {
    neighbors: Vec<[Option<usize>; 4]>,
    exits: [u8; 4],
}

fn main() -> std::process::ExitCode {
    advent_of_code_2026::run(env!("CARGO_BIN_NAME"), "inputs/input.txt", solve)
}

impl Board {
    fn propagate(&self, shapes: &mut [u8], mut queue: VecDeque<usize>) -> Option<()> {
        loop {
            // Если сосед допускает только одно состояние провода, согласуем обе клетки.
            while let Some(cell) = queue.pop_front() {
                if shapes[cell] == 0 {
                    return None;
                }
                for (direction, &neighbor) in self.neighbors[cell].iter().enumerate() {
                    let Some(neighbor) = neighbor else { continue };
                    let exit = self.exits[direction];
                    let opposite = self.exits[(direction + 2) % 4];
                    let mut remaining = shapes[neighbor];
                    if shapes[cell] & exit == 0 {
                        remaining &= !opposite;
                    }
                    if shapes[cell] & !exit == 0 {
                        remaining &= opposite;
                    }
                    if remaining != shapes[neighbor] {
                        shapes[neighbor] = remaining;
                        queue.push_back(neighbor);
                    }
                }
            }

            // Обязательные провода образуют цепочки. Найдём клетки каждой цепочки.
            let mut component = vec![usize::MAX; shapes.len()];
            let mut sizes = Vec::new();
            let mut stack = Vec::new();
            for start in 0..shapes.len() {
                if component[start] != usize::MAX {
                    continue;
                }
                let id = sizes.len();
                let mut size = 0;
                let mut closed = true;
                component[start] = id;
                stack.push(start);
                while let Some(cell) = stack.pop() {
                    size += 1;
                    let mut degree = 0;
                    for (direction, &neighbor) in self.neighbors[cell].iter().enumerate() {
                        let Some(neighbor) = neighbor else { continue };
                        if shapes[cell] & !self.exits[direction] == 0 {
                            degree += 1;
                            if component[neighbor] == usize::MAX {
                                component[neighbor] = id;
                                stack.push(neighbor);
                            }
                        }
                    }
                    closed &= degree == 2;
                }
                if closed && size < shapes.len() {
                    return None;
                }
                sizes.push(size);
            }

            // Запрещаем замыкать цепочку раньше, чем она охватит всю плату.
            for (cell, neighbors) in self.neighbors.iter().enumerate() {
                let id = component[cell];
                if sizes[id] == shapes.len() {
                    continue;
                }
                for (direction, &neighbor) in neighbors.iter().enumerate() {
                    let Some(neighbor) = neighbor else { continue };
                    let exit = self.exits[direction];
                    if component[neighbor] == id
                        && shapes[cell] & exit != 0
                        && shapes[cell] & !exit != 0
                    {
                        shapes[cell] &= !exit;
                        queue.push_back(cell);
                    }
                }
            }

            if queue.is_empty() {
                return Some(());
            }
        }
    }

    fn connected(&self, shapes: &[u8]) -> bool {
        let mut seen = vec![false; shapes.len()];
        let mut stack = vec![0];
        seen[0] = true;
        let mut count = 0;
        while let Some(cell) = stack.pop() {
            count += 1;
            for (direction, &neighbor) in self.neighbors[cell].iter().enumerate() {
                let Some(neighbor) = neighbor else { continue };
                if !seen[neighbor] && shapes[cell] & self.exits[direction] != 0 {
                    seen[neighbor] = true;
                    stack.push(neighbor);
                }
            }
        }
        count == shapes.len()
    }

    fn repair(&self, mut shapes: Vec<u8>, queue: VecDeque<usize>) -> Option<Vec<u8>> {
        self.propagate(&mut shapes, queue)?;
        // Даже возможными проводами все клетки должны быть достижимы.
        if !self.connected(&shapes) {
            return None;
        }

        // При нескольких вариантах начинаем с клетки с наименьшим выбором.
        let choice = shapes
            .iter()
            .enumerate()
            .filter(|&(_, mask)| mask.count_ones() > 1)
            .min_by_key(|&(_, mask)| mask.count_ones());
        let Some((cell, &options)) = choice else {
            return Some(shapes);
        };

        for index in 0..TRACES.len() {
            let shape = 1 << index;
            if options & shape != 0 {
                let mut attempt = shapes.clone();
                attempt[cell] = shape;
                if let Some(result) = self.repair(attempt, VecDeque::from([cell])) {
                    return Some(result);
                }
            }
        }
        None
    }
}

fn solve(input: &str) -> Option<usize> {
    let rows: Vec<_> = input.lines().map(str::as_bytes).collect();
    let mut ids = HashMap::new();
    let mut cells = Vec::new();
    for (row, line) in rows.iter().enumerate() {
        for (col, &tile) in line.iter().enumerate() {
            if tile != b'#' {
                ids.insert((row, col), cells.len());
                cells.push((row, col, tile));
            }
        }
    }
    if cells.is_empty() {
        return None;
    }

    let mut exits = [0; 4];
    for (index, (_, _, openings)) in TRACES.into_iter().enumerate() {
        for (direction, open) in openings.into_iter().enumerate() {
            if open {
                exits[direction] |= 1 << index;
            }
        }
    }

    let mut shapes = Vec::new();
    let mut neighbors = Vec::new();
    for &(row, col, tile) in &cells {
        let adjacent = DIRECTIONS.map(|(dr, dc)| {
            ids.get(&(row.checked_add_signed(dr)?, col.checked_add_signed(dc)?))
                .copied()
        });
        let mut mask = if tile == b'.' {
            ALL_SHAPES
        } else {
            1 << TRACES.iter().position(|&(symbol, _, _)| symbol == tile)?
        };
        for (direction, neighbor) in adjacent.iter().enumerate() {
            if neighbor.is_none() {
                mask &= !exits[direction];
            }
        }
        neighbors.push(adjacent);
        shapes.push(mask);
    }

    let board = Board { neighbors, exits };
    let repaired = board.repair(shapes, (0..cells.len()).collect())?;
    let total = cells
        .into_iter()
        .zip(repaired)
        .map(|((row, col, _), mask)| {
            let (_, base_time, _) = TRACES[mask.trailing_zeros() as usize];
            base_time * (1 + row + 1000 * col)
        })
        .sum();
    Some(total)
}
