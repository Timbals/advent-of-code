use std::cmp::{max, min};

use itertools::Itertools;

pub fn solve_first(input: &str) -> isize {
    input.lines().fold(2026, |acc, line| {
        let line = line.strip_prefix("acc = ").unwrap();
        let (instruction, condition) = line.split_once(" if acc ").unzip();
        let instruction = instruction.unwrap_or(line);

        if let Some(condition) = condition {
            if let Some(n) = condition.strip_prefix("< ") {
                let n = n.parse::<isize>().unwrap();
                if acc >= n {
                    return acc;
                }
            } else if let Some(n) = condition.strip_prefix("> ") {
                let n = n.parse::<isize>().unwrap();
                if acc <= n {
                    return acc;
                }
            } else {
                unreachable!()
            }
        }

        if let Some(n) = instruction.strip_prefix("acc + ") {
            let n = n.parse::<isize>().unwrap();
            acc + n
        } else if let Some(n) = instruction.strip_suffix(" - acc") {
            let n = n.parse::<isize>().unwrap();
            n - acc
        } else {
            unreachable!()
        }
    })
}

pub fn solve_second(input: &str) -> usize {
    // TODO might have to switch to ranges
    input
        .lines()
        .rev()
        .fold(vec![2026..2027], |ranges, line| {
            // eprintln!("{ranges:?}");
            // let mut vec = set.iter().cloned().collect::<Vec<_>>();
            // vec.sort();
            // println!("{}: {line} {} {}", set.len(), vec.first().unwrap(), vec.last().unwrap());
            // if vec.last().unwrap() - vec.first().unwrap() + 1 != vec.len() as isize {
            //     println!("{vec:?}");
            // }
            ranges
                .into_iter()
                .flat_map(|range| {
                    let line = line.strip_prefix("acc = ").unwrap();
                    let (instruction, condition) = line.split_once(" if acc ").unzip();
                    let instruction = instruction.unwrap_or(line);

                    let mut out = Vec::new();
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
                    if let Some(condition) = condition {
                        if let Some(n) = condition.strip_prefix("< ") {
                            let n = n.parse::<isize>().unwrap();
                            out.push(max(range.start, n)..range.end);
                            out.push(range_before_op.start..min(range_before_op.end, n));
                        } else if let Some(n) = condition.strip_prefix("> ") {
                            let n = n.parse::<isize>().unwrap();
                            out.push(range.start..min(range.end, n + 1));
                            out.push(max(range_before_op.start, n + 1)..range_before_op.end);
                        } else {
                            unreachable!()
                        }
                    } else {
                        out.push(range_before_op);
                    }
                    out
                })
                .filter(|range| !range.is_empty())
                .sorted_by_key(|range| range.start)
                .dedup()
                .coalesce(|a, b| if a.end == b.start { Ok(a.start..b.end) } else { Err((a, b)) })
                .collect()
        })
        .into_iter()
        // TODO overlapping ranges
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
