use std::collections::{HashMap, HashSet};

fn parse(input: &str) -> HashMap<usize, HashSet<usize>> {
    let mut connections = HashMap::<usize, HashSet<usize>>::new();
    for line in input.lines() {
        let (from, to) = line.split_once('-').unwrap();
        let from = from.parse::<usize>().unwrap();
        for to in to.split(',').map(|x| x.parse::<usize>().unwrap()) {
            connections.entry(from).or_default().insert(to);
            connections.entry(to).or_default().insert(from);
        }
    }
    connections
}

fn visit_grid(input: &str, mut callback: impl FnMut(usize, usize, usize, usize)) {
    let connections = parse(input);
    let size = connections.len().isqrt();
    let corner = *connections.iter().find(|(_, neighbors)| neighbors.len() == 2).unwrap().0;

    let mut current = corner;
    let mut visited = HashSet::new();
    let mut row = HashSet::from([current]);
    callback(current, 0, 0, size);
    for y in 0..size {
        while row.len() != size {
            for &next in &connections[&current] {
                let adjacent = if visited.is_empty() {
                    connections[&next].len() <= 3
                } else {
                    connections[&next].iter().any(|nn| visited.contains(nn))
                };
                if !row.contains(&next) && !visited.contains(&next) && adjacent {
                    let x = if y % 2 == 0 { row.len() } else { size - 1 - row.len() };
                    callback(next, x, y, size);

                    row.insert(next);
                    current = next;
                    break;
                }
            }
        }

        visited.extend(row.drain());
    }
}

pub fn solve_first(input: &str) -> usize {
    let mut result = None;
    visit_grid(input, |id, x, y, size| {
        if x == size / 2 && y == size / 2 {
            assert!(result.replace(id).is_none());
        }
    });
    result.unwrap()
}

pub fn solve_second(
    input: &str,
    [(x1, y1), (x2, y2)]: [(usize, usize); 2],
    target_id: usize,
) -> (usize, usize) {
    let (mut first, mut second, mut target) = (None, None, None);
    visit_grid(input, |id, x, y, _| match id {
        1 => first = Some((x, y)),
        2 => second = Some((x, y)),
        id if id == target_id => target = Some((x, y)),
        _ => {}
    });
    let ((mut x1_grid, mut y1_grid), (mut x2_grid, mut y2_grid), (mut xt_grid, mut yt_grid)) =
        (first.unwrap(), second.unwrap(), target.unwrap());

    debug_assert!(x1 != x2 && y1 != y2 && x1.abs_diff(x2) != y1.abs_diff(y2));

    if x1.abs_diff(x2) != x1_grid.abs_diff(x2_grid) {
        std::mem::swap(&mut x1_grid, &mut y1_grid);
        std::mem::swap(&mut x2_grid, &mut y2_grid);
        std::mem::swap(&mut xt_grid, &mut yt_grid);
    }
    let x_sign = if (x2 < x1) == (x2_grid < x1_grid) { 1 } else { -1 };
    let y_sign = if (y2 < y1) == (y2_grid < y1_grid) { 1 } else { -1 };

    let xt = (x1 as isize + x_sign * (xt_grid as isize - x1_grid as isize)) as usize;
    let yt = (y1 as isize + y_sign * (yt_grid as isize - y1_grid as isize)) as usize;
    (xt, yt)
}

#[test]
pub fn sample() {
    let sample = include_str!("sample.txt");
    assert_eq!(6, solve_first(sample));
    assert_eq!((12, 22), solve_second(sample, [(11, 20), (10, 22)], 7));
}

#[test]
pub fn input() {
    let input = include_str!("input.txt");
    assert_eq!(1591, solve_first(input));
    assert_eq!((43, 53), solve_second(input, [(47, 30), (29, 59)], 2026));
}
