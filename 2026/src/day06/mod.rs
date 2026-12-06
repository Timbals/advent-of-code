use itertools::Itertools;
use std::collections::{HashMap, HashSet};

pub fn solve_first(input: &str) -> usize {
    let mut connections = HashMap::<usize, HashSet<usize>>::new();

    for line in input.lines() {
        let (from, to) = line.split_once('-').unwrap();
        let from = from.parse::<usize>().unwrap();
        let to = to.split(',').map(|x| x.parse::<usize>().unwrap());
        for to in to {
            connections.entry(from).or_default().insert(to);
            connections.entry(to).or_default().insert(from);
        }
    }

    let size = connections.len().isqrt();
    let counts = connections.iter().map(|(from, to)| (*from, to.len())).collect::<HashMap<_, _>>();

    let corner = *counts.iter().find(|(_, count)| **count == 2).unwrap().0;

    let mut current = corner;
    let mut start_row = HashSet::from([corner]);
    'outer: while start_row.len() != size {
        for &neighbor in &connections[&current] {
            if counts[&neighbor] <= 3 && !start_row.contains(&neighbor) {
                start_row.insert(neighbor);
                current = neighbor;
                continue 'outer;
            }
        }
    }

    let total_counts = connections.iter().map(|(_, to)| to.len()).counts();
    eprintln!("{size}x{size} {total_counts:?}");

    eprintln!("{start_row:?} y=0");
    let mut visited = start_row;

    for y in 1..size {
        let mut row = HashSet::new();

        'outer: while row.len() != size {
            for &neighbor in &connections[&current] {
                if !row.contains(&neighbor)
                    && !visited.contains(&neighbor)
                    && connections[&neighbor].iter().any(|nn| visited.contains(nn))
                {
                    if row.len() == size / 2 && y == size / 2 {
                        eprintln!("center: {neighbor}");
                        return neighbor;
                    }

                    row.insert(neighbor);
                    current = neighbor;
                    continue 'outer;
                }
            }
        }

        eprintln!("{row:?} y={y}");
        visited.extend(row.into_iter());
    }

    unreachable!("no solution")
}

pub fn solve_second(input: &str, coordinates: [(usize, usize); 3], id: usize) -> (usize, usize) {
    let mut connections = HashMap::<usize, HashSet<usize>>::new();

    for line in input.lines() {
        let (from, to) = line.split_once('-').unwrap();
        let from = from.parse::<usize>().unwrap();
        let to = to.split(',').map(|x| x.parse::<usize>().unwrap());
        for to in to {
            connections.entry(from).or_default().insert(to);
            connections.entry(to).or_default().insert(from);
        }
    }

    let size = connections.len().isqrt();
    let counts = connections.iter().map(|(from, to)| (*from, to.len())).collect::<HashMap<_, _>>();

    let mut grid = vec![vec![usize::MAX; size]; size];
    let mut grid_coordinates = [None; 4];

    let corner = *counts.iter().find(|(_, count)| **count == 2).unwrap().0;
    grid[0][0] = corner;
    if corner == 1 {
        grid_coordinates[0] = Some((0, 0));
    }
    if corner == 2 {
        grid_coordinates[1] = Some((0, 0));
    }
    if corner == 3 {
        grid_coordinates[2] = Some((0, 0));
    }
    if corner == id {
        grid_coordinates[3] = Some((0, 0));
    }

    let mut current = corner;
    let mut start_row = HashSet::from([corner]);
    'outer: while start_row.len() != size {
        for &neighbor in &connections[&current] {
            if counts[&neighbor] <= 3 && !start_row.contains(&neighbor) {
                let y = 0;
                let x = start_row.len();
                grid[y][x] = neighbor;
                if neighbor == 1 {
                    grid_coordinates[0] = Some((x, y));
                }
                if neighbor == 2 {
                    grid_coordinates[1] = Some((x, y));
                }
                if neighbor == 3 {
                    grid_coordinates[2] = Some((x, y));
                }
                if neighbor == id {
                    grid_coordinates[3] = Some((x, y));
                }

                start_row.insert(neighbor);
                current = neighbor;
                continue 'outer;
            }
        }
    }

    let mut visited = start_row;

    for y in 1..size {
        let mut row = HashSet::new();

        'outer: while row.len() != size {
            for &neighbor in &connections[&current] {
                if !row.contains(&neighbor)
                    && !visited.contains(&neighbor)
                    && connections[&neighbor].iter().any(|nn| visited.contains(nn))
                {
                    let x = if y % 2 == 0 { row.len() } else { size - 1 - row.len() };
                    grid[y][x] = neighbor;
                    if neighbor == 1 {
                        grid_coordinates[0] = Some((x, y));
                    }
                    if neighbor == 2 {
                        grid_coordinates[1] = Some((x, y));
                    }
                    if neighbor == 3 {
                        grid_coordinates[2] = Some((x, y));
                    }
                    if neighbor == id {
                        grid_coordinates[3] = Some((x, y));
                    }

                    row.insert(neighbor);
                    current = neighbor;
                    continue 'outer;
                }
            }
        }

        visited.extend(row.into_iter());
    }

    let mut grid_coordinates = grid_coordinates.map(|x| x.unwrap());

    eprintln!("{grid_coordinates:?}");

    if coordinates[1].0.abs_diff(coordinates[0].0)
        != grid_coordinates[1].0.abs_diff(grid_coordinates[0].0)
    {
        // flip x and y
        for (x, y) in &mut grid_coordinates {
            std::mem::swap(x, y);
        }
    }

    let x_sign_input = (coordinates[1].0 as isize - coordinates[0].0 as isize).signum();
    let y_sign_input = (coordinates[1].1 as isize - coordinates[0].1 as isize).signum();
    let x_sign_grid = (grid_coordinates[1].0 as isize - grid_coordinates[0].0 as isize).signum();
    let y_sign_grid = (grid_coordinates[1].1 as isize - grid_coordinates[0].1 as isize).signum();

    eprintln!(
        "diff input: {}, diff grid: {}",
        coordinates[1].0 as isize - coordinates[0].0 as isize,
        grid_coordinates[1].0 as isize - grid_coordinates[0].0 as isize
    );

    let x_sign = x_sign_input * x_sign_grid;
    let y_sign = y_sign_input * y_sign_grid;

    let x_diff = grid_coordinates[3].0 as isize - grid_coordinates[0].0 as isize;
    let y_diff = grid_coordinates[3].1 as isize - grid_coordinates[0].1 as isize;

    let x = (coordinates[0].0 as isize + x_sign * x_diff) as usize;
    let y = (coordinates[0].1 as isize + y_sign * y_diff) as usize;

    (x, y)
}

#[test]
pub fn sample() {
    let sample = include_str!("sample.txt");
    assert_eq!(6, solve_first(sample));
    assert_eq!((12, 22), solve_second(sample, [(11, 20), (10, 22), (12, 20)], 7));
}

#[test]
pub fn input() {
    let input = include_str!("input.txt");
    assert_eq!(1591, solve_first(input));
    assert_eq!((43, 53), solve_second(input, [(47, 30), (29, 59), (56, 35)], 2026));
}
