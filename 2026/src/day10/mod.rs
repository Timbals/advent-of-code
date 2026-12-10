use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashSet, VecDeque},
};

fn positions(grid: &Vec<Vec<u8>>, needle: u8) -> impl Iterator<Item = (usize, usize)> {
    grid.iter().enumerate().flat_map(move |(y, row)| {
        row.iter().enumerate().filter(move |(_, v)| **v == needle).map(move |(x, _)| (x, y))
    })
}

pub fn solve_first(input: &str) -> usize {
    input
        .replace('\r', "")
        .split("\n\n")
        .map(|region| {
            let grid =
                region.lines().map(|line| line.bytes().collect::<Vec<_>>()).collect::<Vec<_>>();

            positions(&grid, b'@')
                .map(|(x, y)| {
                    let mut visited = HashSet::from([(x, y)]);
                    let mut queue = VecDeque::from([(x, y, 0)]);
                    while let Some((x, y, d)) = queue.pop_front() {
                        if grid[y][x] == b'S' {
                            return d;
                        }
                        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                            let (nx, ny) = (x.wrapping_add_signed(dx), y.wrapping_add_signed(dy));
                            if grid[y][x] != b'#' && visited.insert((nx, ny)) {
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
        .replace('\r', "")
        .split("\n\n")
        .map(|region| {
            let grid =
                region.lines().map(|line| line.bytes().collect::<Vec<_>>()).collect::<Vec<_>>();

            // use max of distances from non-broadcast mode as A* heuristic
            let mut simple_distance = vec![vec![None; grid[0].len()]; grid.len()];
            for (x, y) in positions(&grid, b'S') {
                simple_distance[y][x] = Some(0);
                let mut visited = HashSet::from([(x, y)]);
                let mut queue = VecDeque::from([(x, y, 0)]);
                while let Some((x, y, d)) = queue.pop_front() {
                    simple_distance[y][x] = Some(d);
                    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        let (nx, ny) = (x.wrapping_add_signed(dx), y.wrapping_add_signed(dy));
                        if grid[y][x] != b'#' && visited.insert((nx, ny)) {
                            queue.push_back((nx, ny, d + 1));
                        }
                    }
                }
            }
            let heuristic = |positions: &[(usize, usize)]| {
                positions.iter().map(|&(x, y)| simple_distance[y][x].unwrap()).max().unwrap()
            };

            let start_positions = positions(&grid, b'@').collect::<Vec<_>>();
            let mut visited = HashSet::from([start_positions.clone()]);
            let mut heap =
                BinaryHeap::from([Reverse((heuristic(&start_positions), 0, start_positions))]);
            while let Some(Reverse((_, d, positions))) = heap.pop() {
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
                        heap.push(Reverse((
                            heuristic(&new_positions) + d + 1,
                            d + 1,
                            new_positions,
                        )));
                    }
                }
            }
            unreachable!("no path to shelter")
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
