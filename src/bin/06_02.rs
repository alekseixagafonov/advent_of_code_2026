use std::collections::{HashMap, VecDeque, HashSet};

type Point = (isize, isize);

pub type Neighbors = HashMap<usize, HashSet<usize>>;


fn main() -> std::process::ExitCode {
    advent_of_code_2026::run(env!("CARGO_BIN_NAME"), "inputs/day06.txt", solve)
}

fn solve(input: &str) -> Option<String> {
    let (x, y) = locate(input, [(47, 30), (29, 59), (56, 35)], 2026)?;
    Some(format!("{x},{y}"))
}

fn parse(input: &str) -> Option<Neighbors> {
    let mut neighbors = Neighbors::new();
    for line in input.lines().map(str::trim).filter(|line| !line.is_empty()) {
        let (left, right) = line.split_once('-')?;
        let light = left.trim().parse().ok()?;

        for id in right.split(',') {
            let other = id.trim().parse().ok()?;
            // Каждый провод работает в обе стороны.
            neighbors.entry(light).or_default().insert(other);
            neighbors.entry(other).or_default().insert(light);
        }
    }

    Some(neighbors)
}

fn corners(neighbors: &Neighbors) -> Option<[usize; 4]> {
    let mut corners = Vec::new();
    for (&light, connected) in neighbors {
        if connected.len() == 2 {
            corners.push(light);
        }
    }
    corners.try_into().ok()
}

pub fn distances_from(neighbors: &Neighbors, start: usize) -> Option<HashMap<usize, usize>> {
    let mut distance = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);

    while let Some(light) = queue.pop_front() {
        let steps = distance[&light];
        for &other in neighbors.get(&light)? {
            if !distance.contains_key(&other) {
                distance.insert(other, steps + 1);
                queue.push_back(other);
            }
        }
    }

    Some(distance)
}

fn locate(input: &str, anchors: [Point; 3], target: usize) -> Option<Point> {
    let neighbors = parse(input)?;
    let corners = corners(&neighbors)?;

    //
    // (0, side) +---------+ (side, side)
    //           |         |
    //           |   *     |  * = лампочка (x, y)
    //           |         |
    //    (0, 0) A---------B (side, 0)
    //

    let origin = corners[0];
    let from_origin = distances_from(&neighbors, origin)?;
    let (side, adjacent) = corners[1..]
        .iter()
        .filter_map(|&corner| Some((*from_origin.get(&corner)?, corner)))
        .min()?;
    let from_adjacent = distances_from(&neighbors, adjacent)?;
    let side = side as isize; // Длина стороны в шагах по проводам.

    // 2. До первого угла x + y шагов. До второго — side - x + y.
    let local_position = |light: usize| -> Option<Point> {
        let d_origin = *from_origin.get(&light)? as isize;
        let d_adjacent = *from_adjacent.get(&light)? as isize;
        let x = (d_origin + side - d_adjacent) / 2;
        let y = d_origin - x;
        Some((x, y))
    };
    let first = local_position(1)?;
    let second = local_position(2)?;
    let third = local_position(3)?;
    let target = local_position(target)?;


    //
    //  3---4                 4---2                    4---2
    //  |   |      ---->      |   |       ---->       |   |
    //  1---2                 3---1                    3---1
    //
    for swap_axes in [false, true] {
        for (sign_x, sign_y) in [(1, 1), (1, -1), (-1, 1), (-1, -1)] {
            let orient = |(x, y): Point| {
                let (x, y) = if swap_axes { (y, x) } else { (x, y) };
                (x * sign_x, y * sign_y)
            };

            let (first_x, first_y) = orient(first);
            let dx = anchors[0].0 - first_x;
            let dy = anchors[0].1 - first_y;
            let position = |point| {
                let (x, y) = orient(point);
                (x + dx, y + dy)
            };

            if position(second) == anchors[1] && position(third) == anchors[2] {
                return Some(position(target));
            }
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::locate;

    #[test]
    fn aligns_the_example_grid() {
        let input = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";

        assert_eq!(
            locate(input, [(11, 20), (10, 22), (12, 20)], 7),
            Some((12, 22))
        );
    }
}
