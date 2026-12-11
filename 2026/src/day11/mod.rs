use itertools::Itertools;
use std::cmp::{max, min};

pub fn solve_first(input: &str) -> isize {
    input.lines().fold(2026, |acc, line| {
        let line = line.strip_prefix("acc = ").unwrap();
        let (instruction, condition) = line.split_once(" if acc ").unzip();
        let instruction = instruction.unwrap_or(line);

        if let Some(condition) = condition {
            if let Some(n) = condition.strip_prefix("< ") {
                if acc >= n.parse::<isize>().unwrap() {
                    return acc;
                }
            } else if let Some(n) = condition.strip_prefix("> ") {
                if acc <= n.parse::<isize>().unwrap() {
                    return acc;
                }
            } else {
                unreachable!()
            }
        }

        if let Some(n) = instruction.strip_prefix("acc + ") {
            acc + n.parse::<isize>().unwrap()
        } else if let Some(n) = instruction.strip_suffix(" - acc") {
            n.parse::<isize>().unwrap() - acc
        } else {
            unreachable!()
        }
    })
}

pub fn solve_second(input: &str) -> usize {
    input
        .lines()
        .rev()
        .fold(vec![2026..2027], |ranges, line| {
            ranges
                .into_iter()
                .flat_map(|range| {
                    let line = line.strip_prefix("acc = ").unwrap();
                    let (instruction, condition) = line.split_once(" if acc ").unzip();
                    let instruction = instruction.unwrap_or(line);

                    let range_before_op = if let Some(n) = instruction.strip_prefix("acc + ") {
                        let n = n.parse::<isize>().unwrap();
                        (range.start - n)..(range.end - n)
                    } else if let Some(n) = instruction.strip_suffix(" - acc") {
                        let n = n.parse::<isize>().unwrap();
                        let (a, b) = (n - range.start, n - range.end + 1);
                        min(a, b)..max(a, b) + 1
                    } else {
                        unreachable!()
                    };
                    if let Some(n) = condition.and_then(|x| x.strip_prefix("< ")) {
                        let n = n.parse::<isize>().unwrap();
                        [
                            max(range.start, n)..range.end,
                            range_before_op.start..min(range_before_op.end, n),
                        ]
                    } else if let Some(n) = condition.and_then(|x| x.strip_prefix("> ")) {
                        let n = n.parse::<isize>().unwrap();
                        [
                            range.start..min(range.end, n + 1),
                            max(range_before_op.start, n + 1)..range_before_op.end,
                        ]
                    } else {
                        [range_before_op, 0..0]
                    }
                })
                .filter(|range| !range.is_empty())
                .sorted_by_key(|range| range.start)
                .dedup()
                .coalesce(|a, b| if a.end == b.start { Ok(a.start..b.end) } else { Err((a, b)) })
                .collect()
        })
        .into_iter()
        // this assumes no overlapping ranges which I'm not sure is always true
        .map(|range| range.len())
        .sum()
}

#[test]
pub fn sample() {
    let sample = include_str!("sample.txt");
    assert_eq!(3545, solve_first(sample));
    assert_eq!(40, solve_second(sample));
}

#[test]
pub fn input() {
    let input = include_str!("input.txt");
    assert_eq!(8326563, solve_first(input));
    assert_eq!(133540831879376, solve_second(input));
}
