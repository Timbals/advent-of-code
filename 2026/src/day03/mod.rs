use itertools::Itertools;
use std::cmp::min;

pub fn solve_first(input: &str) -> usize {
    let grid = input
        .trim()
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '#' => true,
                    '.' => false,
                    _ => unreachable!(),
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    let height = grid.len();
    let width = grid[0].len();

    let mut count = 0;
    for x in 0..width {
        for y in 0..height {
            let max_size = min(width - x, height - y);
            for size in 1..max_size {
                if grid[y][x] && grid[y][x + size] && grid[y + size][x] && grid[y + size][x + size]
                {
                    count += 1;
                }
            }
        }
    }
    count
}

pub fn solve_second(input: &str) -> usize {
    let grid = input
        .trim()
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '#' => true,
                    '.' => false,
                    _ => unreachable!(),
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    let height = grid.len();
    let width = grid[0].len();

    let mut count = 0;
    for x in 0..width {
        for y in 0..height {
            let max_dy = height - y;
            let max_dx = width - x;
            for dy in 0..max_dy {
                for dx in 1..max_dx {
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    let y1 = (x + dx).checked_sub(dy);
                    let y2 = x.checked_sub(dy);

                    let (Some(y1), Some(y2)) = (y1, y2) else {
                        continue;
                    };

                    if grid[y][x]
                        && grid[y + dy][x + dx]
                        && grid.get(y + dy + dx).and_then(|row| row.get(x + dx - dy)) == Some(&true)
                        && grid.get(y + dx).and_then(|row| row.get(x - dy)) == Some(&true)
                    {
                        // println!("{x} {y} {dx} {dy}");
                        count += 1;
                    }
                }
            }
        }
    }
    count
}

#[test]
pub fn sample() {
    for (input, result) in
        include_str!("sample.txt").split("\r\n\r\n").zip_eq([1, 1, 1, 1, 2, 2, 2, 2, 5, 30])
    {
        assert_eq!(result, solve_first(input));
    }

    for (input, result) in
        include_str!("sample2.txt").split("\r\n\r\n").zip_eq([1, 1, 1, 1, 6, 6, 5, 196])
    {
        assert_eq!(result, solve_second(input));
    }
}

#[test]
pub fn input() {
    let input = include_str!("input.txt");
    assert_eq!(322, solve_first(input));
    assert_eq!(1281, solve_second(input));
}
