use std::collections::{HashSet, VecDeque};

pub fn solve_first(input: &str) -> usize {
    input
        .split("\r\n\r\n")
        .map(|region| {
            let grid =
                region.lines().map(|line| line.bytes().collect::<Vec<_>>()).collect::<Vec<_>>();

            let start_positions = grid
                .iter()
                .enumerate()
                .flat_map(|(y, row)| {
                    row.iter().enumerate().filter(|(_, v)| **v == b'@').map(move |(x, _)| (x, y))
                })
                .collect::<Vec<_>>();

            start_positions
                .into_iter()
                .map(|(x, y)| {
                    let mut visited = HashSet::new();
                    visited.insert((x, y));
                    let mut queue = VecDeque::new();
                    queue.push_back((x, y, 0));
                    while let Some((x, y, d)) = queue.pop_front() {
                        if grid[y][x] == b'S' {
                            return d;
                        }
                        if grid[y][x] == b'#' {
                            continue;
                        }
                        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                            let (nx, ny) = (x.wrapping_add_signed(dx), y.wrapping_add_signed(dy));
                            if visited.insert((nx, ny)) {
                                queue.push_back((nx, ny, d + 1));
                            }
                        }
                    }
                    unreachable!("no path to shelter")
                })
                .sum::<usize>()
        })
        .product()
}

pub fn solve_second(input: &str) -> usize {
    input
        .split("\r\n\r\n")
        .map(|region| {
            let grid =
                region.lines().map(|line| line.bytes().collect::<Vec<_>>()).collect::<Vec<_>>();

            let start_positions = grid
                .iter()
                .enumerate()
                .flat_map(|(y, row)| {
                    row.iter().enumerate().filter(|(_, v)| **v == b'@').map(move |(x, _)| (x, y))
                })
                .collect::<Vec<_>>();

            let mut visited = HashSet::new();
            visited.insert(start_positions.clone());
            let mut queue = VecDeque::new();
            queue.push_back((start_positions, 0));
            while let Some((positions, d)) = queue.pop_front() {
                if positions.iter().all(|&(x, y)| grid[y][x] == b'S') {
                    return d;
                }
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let new_positions = positions
                        .iter()
                        .map(|&(x, y)| {
                            let (nx, ny) = (x.wrapping_add_signed(dx), y.wrapping_add_signed(dy));
                            if grid[ny][nx] != b'#' { (nx, ny) } else { (x, y) }
                        })
                        .collect::<Vec<_>>();
                    if visited.insert(new_positions.clone()) {
                        queue.push_back((new_positions, d + 1));
                    }
                }
            }
            unreachable!("no path to shelter {:?}", visited.len())
        })
        .product()
}

#[test]
pub fn sample() {
    let sample = include_str!("sample.txt");
    assert_eq!(48384, solve_first(sample));
    assert_eq!(21 * 16 * 34, solve_second(sample));
}

#[test]
pub fn input() {
    let input = include_str!("input.txt");
    assert_eq!(31585075200, solve_first(input));
    assert_eq!(670680000, solve_second(input));
}
