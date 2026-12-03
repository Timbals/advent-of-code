use std::cmp::min;

fn parse(input: &str) -> (usize, Vec<Vec<bool>>) {
    let grid = input
        .trim()
        .lines()
        .map(|line| line.chars().map(|c| c == '#').collect::<Vec<_>>())
        .collect::<Vec<_>>();
    (grid.len(), grid)
}

pub fn solve_first(input: &str) -> usize {
    let (size, grid) = parse(input);

    let mut count = 0;
    for x in 0..size {
        for y in 0..size {
            for size in 1..min(size - x, size - y) {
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
    let (size, grid) = parse(input);

    let mut count = 0;
    for x in 0..size {
        for y in 0..size {
            for dx in 1..min(size - x, size - y) {
                for dy in 0..min(size - y, min(x + 1, size - y - dx)) {
                    if grid[y][x]
                        && grid[y + dy][x + dx]
                        && grid[y + dy + dx][x + dx - dy]
                        && grid[y + dx][x - dy]
                    {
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
    use itertools::zip_eq;

    for (input, result) in
        zip_eq(include_str!("sample1.txt").split('-'), [1, 1, 1, 1, 2, 2, 2, 2, 5, 30])
    {
        assert_eq!(result, solve_first(input));
    }

    for (input, result) in
        zip_eq(include_str!("sample2.txt").split('-'), [1, 1, 1, 1, 6, 6, 5, 196])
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
