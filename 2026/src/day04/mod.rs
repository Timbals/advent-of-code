use std::{
    collections::HashSet,
    iter::{repeat_n, zip},
};

use itertools::Itertools;

pub fn solve_first(input: &str) -> usize {
    input
        .lines()
        .map(|barcode| {
            let mut chars = barcode.chars().collect::<HashSet<_>>();
            chars.remove(&'?');

            if chars.len() <= 1 {
                return 1;
            }

            let mut count = 2;
            loop {
                'candidates: for candidate in
                    repeat_n(chars.iter(), count).multi_cartesian_product()
                {
                    for (&a, b) in zip(candidate.into_iter().cycle(), barcode.chars()) {
                        if a != b && b != '?' {
                            continue 'candidates;
                        }
                    }
                    return count;
                }
                count += 1;
            }
        })
        .sum()
}

pub fn solve_second(input: &str) -> usize {
    let barcode = input.replace(&['\n', '\r'], "");

    'outer: for count in 1..barcode.len() {
        let mut instructions = vec![None; count];
        for (i, c) in barcode.chars().enumerate() {
            if c == '?' {
                continue;
            }

            let i = i % count;
            if let Some(other) = instructions[i]
                && other != c
            {
                continue 'outer;
            }
            instructions[i] = Some(c);
        }
        return count;
    }

    unreachable!("no solution")
}

#[test]
pub fn sample() {
    assert_eq!(16, solve_first(include_str!("sample1.txt")));
    assert_eq!(16, solve_second(include_str!("sample2.txt")));
}

#[test]
pub fn input() {
    let input = include_str!("input.txt");
    assert_eq!(7973, solve_first(input));
    assert_eq!(1919, solve_second(input));
}
