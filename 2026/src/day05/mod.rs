use itertools::{Itertools, chain};
use std::{collections::HashSet, iter::repeat_n};

enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(String, String),
    Oct,
    Backspace,
}

impl Button {
    fn parse(input: &str) -> Self {
        let input = input.trim_matches(&['[', ']']);
        if input == "bksp" {
            Self::Backspace
        } else if input == "oct" {
            Self::Oct
        } else if let Some((from, to)) = input.split_once("->") {
            Self::Replace(from.to_owned(), to.to_owned())
        } else if let Some(number) = input.strip_prefix('/') {
            Self::Divide(number.parse().unwrap())
        } else if let Some(number) = input.strip_prefix('*') {
            Self::Multiply(number.parse().unwrap())
        } else if let Ok(number) = input.parse() {
            Self::Append(number)
        } else {
            unreachable!("invalid button: [{input:?}]")
        }
    }

    fn apply(state: usize, button: &Self) -> usize {
        match button {
            Button::Append(number) => state * 10 + number,
            Button::Multiply(number) => state * number,
            Button::Divide(number) => state / number,
            Button::Replace(from, to) => state.to_string().replace(from, to).parse().unwrap(),
            Button::Oct => format!("{state:o}").parse().unwrap(),
            Button::Backspace => state / 10,
        }
    }
}

pub fn solve_first(input: &str) -> usize {
    let buttons = input.trim().split_whitespace().map(Button::parse).collect::<Vec<_>>();

    chain!(
        repeat_n(buttons.iter(), 1).multi_cartesian_product(),
        repeat_n(buttons.iter(), 2).multi_cartesian_product(),
        repeat_n(buttons.iter(), 3).multi_cartesian_product(),
    )
    .map(|presses| presses.into_iter().fold(0, Button::apply))
    .collect::<HashSet<_>>()
    .into_iter()
    .sum()
}

pub fn solve_second(input: &str) -> usize {
    let buttons = input.trim().split_whitespace().map(Button::parse).collect::<Vec<_>>();

    let mut reachable = HashSet::new();
    let mut stack = vec![0];

    while let Some(current) = stack.pop() {
        for button in &buttons {
            let next = Button::apply(current, button);
            if next < 10000 && reachable.insert(next) {
                stack.push(next);
            }
        }
    }

    reachable.into_iter().sum()
}

#[test]
pub fn sample() {
    let sample = include_str!("sample.txt");
    assert_eq!(4268, solve_first(sample));
    assert_eq!(35332647, solve_second(sample));
}

#[test]
pub fn input() {
    let input = include_str!("input.txt");
    assert_eq!(17893, solve_first(input));
    assert_eq!(45651060, solve_second(input));
}
