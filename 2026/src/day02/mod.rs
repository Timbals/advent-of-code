use std::iter::once;

use itertools::Itertools;

fn char_to_index(c: char) -> isize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!(),
    }
}

fn distance(a: char, b: char) -> usize {
    if a == b {
        6
    } else {
        let (a, b) = (char_to_index(a), char_to_index(b));
        (b - a).rem_euclid(6) as usize
    }
}

pub fn solve_first(input: &str) -> usize {
    once('r').chain(input.trim().chars()).tuple_windows().map(|(a, b)| distance(a, b)).sum()
}

pub fn solve_second(input: &str) -> usize {
    let mut counts = input.trim().chars().counts();

    let mut result = 0;
    let mut current = 'r';
    while !counts.is_empty() {
        let next = *counts.keys().max_by_key(|&&b| distance(current, b)).unwrap();
        result += distance(current, next);
        *counts.get_mut(&next).unwrap() -= 1;
        if counts[&next] == 0 {
            counts.remove(&next);
        }
        current = next;
    }
    result
}

#[test]
pub fn sample() {
    assert_eq!(16, solve_first("obbvb"));
    assert_eq!(11, solve_first("roygbv"));
    assert_eq!(30, solve_first("vbgyor"));
    assert_eq!(35, solve_first("vvvvvv"));

    assert_eq!(32, solve_second("rybryb"));
    assert_eq!(33, solve_second("vrvbvg"));
    assert_eq!(55, solve_second("groovyyoyo"));
    assert_eq!(103, solve_second("roygbvroygbvroygbv"));
}

#[test]
pub fn input() {
    let input = include_str!("input.txt");
    assert_eq!(3914, solve_first(input));
    assert_eq!(6451, solve_second(input));
}
