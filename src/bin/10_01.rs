use std::collections::VecDeque;

fn main() -> std::process::ExitCode {
    advent_of_code_2026::run(env!("CARGO_BIN_NAME"), "inputs/day10.txt", solve)
}

struct Edge {
    to: usize,
    reverse: usize,
    capacity: usize,
    cost: i64,
}

fn add_edge(graph: &mut [Vec<Edge>], from: usize, to: usize, capacity: usize, cost: i64) {
    let forward_index = graph[from].len();
    let reverse_index = graph[to].len();
    graph[from].push(Edge {
        to,
        reverse: reverse_index,
        capacity,
        cost,
    });
    graph[to].push(Edge {
        to: from,
        reverse: forward_index,
        capacity: 0,
        cost: -cost,
    });
}

fn minimum_moves(rows: &[&str]) -> Option<u128> {
    let height = rows.len();
    let width = rows.first()?.len();
    if rows.iter().any(|row| row.len() != width) {
        return None;
    }

    let source = height * width;
    let sink = source + 1;
    let mut graph: Vec<Vec<Edge>> = (0..=sink).map(|_| Vec::new()).collect();
    let mut robots = Vec::new();
    let mut shelters = Vec::new();

    for (row, line) in rows.iter().enumerate() {
        for (col, cell) in line.bytes().enumerate() {
            let node = row * width + col;
            match cell {
                b'@' => robots.push(node),
                b'S' => shelters.push(node),
                b'.' | b'#' => {}
                _ => return None,
            }
        }
    }

    if robots.len() > shelters.len() {
        return None;
    }

    for (row, line) in rows.iter().enumerate() {
        for (col, cell) in line.bytes().enumerate() {
            if cell == b'#' {
                continue;
            }
            for (next_row, next_col) in [(row, col + 1), (row + 1, col)] {
                let neighbor = rows
                    .get(next_row)
                    .and_then(|line| line.as_bytes().get(next_col));
                if let Some(&tile) = neighbor {
                    if tile != b'#' {
                        let from = row * width + col;
                        let to = next_row * width + next_col;
                        add_edge(&mut graph, from, to, robots.len(), 1);
                        add_edge(&mut graph, to, from, robots.len(), 1);
                    }
                }
            }
        }
    }

    for &robot in &robots {
        add_edge(&mut graph, source, robot, 1, 0);
    }
    for shelter in shelters {
        // Пропускаем через укрытие в сток максимум одного робота.
        add_edge(&mut graph, shelter, sink, 1, 0);
    }

    let mut total = 0_i64;
    for _ in 0..robots.len() {
        let mut distance = vec![i64::MAX; graph.len()];
        let mut previous = vec![None; graph.len()];
        let mut queued = vec![false; graph.len()];
        let mut queue = VecDeque::from([source]);
        distance[source] = 0;
        queued[source] = true;

        while let Some(from) = queue.pop_front() {
            queued[from] = false;
            for (index, edge) in graph[from].iter().enumerate() {
                if edge.capacity == 0 {
                    continue;
                }
                let candidate = distance[from].checked_add(edge.cost)?;
                if candidate < distance[edge.to] {
                    distance[edge.to] = candidate;
                    previous[edge.to] = Some((from, index));
                    if !queued[edge.to] {
                        queued[edge.to] = true;
                        queue.push_back(edge.to);
                    }
                }
            }
        }

        previous[sink]?;
        total = total.checked_add(distance[sink])?;

        let mut to = sink;
        while to != source {
            let (from, index) = previous[to]?;
            let reverse = graph[from][index].reverse;
            graph[from][index].capacity -= 1;
            graph[to][reverse].capacity += 1;
            to = from;
        }
    }

    u128::try_from(total).ok()
}

fn solve(input: &str) -> Option<u128> {
    let lines: Vec<_> = input.lines().collect();
    let mut regions = lines
        .split(|line| line.trim().is_empty())
        .filter(|region| !region.is_empty());

    regions.try_fold(1_u128, |product, region| {
        product.checked_mul(minimum_moves(region)?)
    })
}
