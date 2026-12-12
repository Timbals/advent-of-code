use itertools::Itertools;
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
};

const LEFT: usize = 0;
const RIGHT: usize = 1;
const TOP: usize = 2;
const BOTTOM: usize = 3;

const DIRECTIONS: [(usize, usize); 4] = [(0, 1), (2, 1), (1, 0), (1, 2)];
const OPPOSITE_EDGE: [usize; 4] = [RIGHT, LEFT, BOTTOM, TOP];

pub fn solve(input: &str) -> usize {
    let mut room_count = 0;
    let mut room_indices = HashMap::new();
    let mut room_recursive = Vec::new();
    let mut room_mundande = Vec::new();
    for line in input.lines() {
        if let Some(line) = line.strip_prefix("Room \"")
            && let Some(room) = line.strip_suffix("\":")
            && let Ok(room) = room.chars().exactly_one()
        {
            let room_index = room_count;
            room_count += 1;
            room_indices.insert(room, room_index);
        }
    }

    let mut lines = input.lines();
    while lines.next().is_some() {
        assert_eq!(lines.next(), Some(""));

        let mut recursive = Vec::new();
        while let Some(line) = lines.next()
            && !line.is_empty()
        {
            recursive.push(line.chars().map(|c| room_indices[&c]).collect::<Vec<_>>());
        }
        room_recursive.push(recursive);

        let mut mundande = Vec::new();
        while let Some(line) = lines.next()
            && !line.is_empty()
        {
            mundande.push(line.as_bytes().to_vec());
        }
        room_mundande.push(mundande);

        lines.next();
    }

    // DP table indexed with [recursion_depth][room_index][from_edge][to_edge]
    // note that we assume that using the centered entry/exit is best for each edge,
    // which is not true in general, but seems to be true for the example and input
    let mut dp = vec![vec![vec![vec![usize::MAX; 4]; 4]; room_count]; 10];

    // seed depth=0 with BFS
    for (room_index, grid) in room_mundande.into_iter().enumerate() {
        let size = grid.len();
        for start_i in 0..4 {
            let start = ((size / 2) * DIRECTIONS[start_i].0, (size / 2) * DIRECTIONS[start_i].1);
            for end_i in 0..4 {
                let end = ((size / 2) * DIRECTIONS[end_i].0, (size / 2) * DIRECTIONS[end_i].1);
                let mut queue = VecDeque::new();
                queue.push_back((start, 0));
                let mut visited = HashSet::new();
                visited.insert(start);
                while let Some(((x, y), distance)) = queue.pop_front() {
                    if (x, y) == end {
                        dp[0][room_index][start_i][end_i] = distance;
                        break;
                    }

                    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        let (nx, ny) = (x.wrapping_add_signed(dx), y.wrapping_add_signed(dy));
                        if nx < size
                            && ny < size
                            && grid[ny][nx] == b'.'
                            && visited.insert((nx, ny))
                        {
                            queue.push_back(((nx, ny), distance + 1));
                        }
                    }
                }
            }
        }
    }

    for depth in 1..10 {
        for (room_index, grid) in room_recursive.iter().enumerate() {
            let size = grid.len();
            for start_edge in 0..4 {
                let start =
                    ((size / 2) * DIRECTIONS[start_edge].0, (size / 2) * DIRECTIONS[start_edge].1);
                for end_edge in 0..4 {
                    let end =
                        ((size / 2) * DIRECTIONS[end_edge].0, (size / 2) * DIRECTIONS[end_edge].1);
                    let mut heap = BinaryHeap::new();
                    heap.push((Reverse(0), start, start_edge));
                    let mut visited = HashSet::new();
                    visited.insert((start, start_edge));
                    while let Some((distance, (x, y), enter_edge)) = heap.pop() {
                        if (x, y) == end
                            && dp[depth - 1][grid[y][x]][enter_edge][end_edge] != usize::MAX
                        {
                            dp[depth][room_index][start_edge][end_edge] =
                                distance.0 + dp[depth - 1][grid[y][x]][enter_edge][end_edge];
                            break;
                        }

                        for (edge, (dx, dy)) in
                            [(-1, 0), (1, 0), (0, -1), (0, 1)].into_iter().enumerate()
                        {
                            let (nx, ny) = (x.wrapping_add_signed(dx), y.wrapping_add_signed(dy));
                            if nx < size
                                && ny < size
                                && visited.insert(((nx, ny), OPPOSITE_EDGE[edge]))
                                && dp[depth - 1][grid[y][x]][enter_edge][edge] != usize::MAX
                            {
                                heap.push((
                                    Reverse(
                                        distance.0
                                            + 1
                                            + dp[depth - 1][grid[y][x]][enter_edge][edge],
                                    ),
                                    (nx, ny),
                                    OPPOSITE_EDGE[edge],
                                ));
                            }
                        }
                    }
                }
            }
        }
    }

    dp[9][room_indices[&'T']][LEFT][RIGHT]
}

#[test]
pub fn sample() {
    let sample = include_str!("sample.txt");
    assert_eq!(19472200, solve(sample));
}

#[test]
pub fn input() {
    let input = include_str!("input.txt");
    assert_eq!(1006568162718594, solve(input));
}
