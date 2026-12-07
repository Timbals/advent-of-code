use itertools::Itertools;
use std::{
    collections::{HashMap, HashSet},
    iter::zip,
    ops::{Div, DivAssign, Mul, MulAssign, Sub},
};

#[derive(Debug)]
enum Instruction<'a> {
    At(usize, usize),
    Offset(isize, isize, &'a str),
    Between(&'a str, &'a str),
}

pub fn solve_first(input: &str) -> (usize, usize) {
    let instructions = input
        .lines()
        .map(|line| {
            let (location, instruction) = line.split_once(" is ").unwrap();

            let instruction = if let Some(coordinates) = instruction.strip_prefix("at ") {
                let (x, y) = coordinates.split_once(',').unwrap();
                let (x, y) = (x.parse().unwrap(), y.parse().unwrap());
                Instruction::At(x, y)
            } else if let Some((offset, from)) = instruction.split_once(" from ") {
                let (x, y) = offset.split_once(',').unwrap();
                let (x, y) = (x.parse().unwrap(), y.parse().unwrap());
                Instruction::Offset(x, y, from)
            } else if let Some(between) = instruction.strip_prefix("between ") {
                let (a, b) = between.split_once(" and ").unwrap();
                Instruction::Between(a, b)
            } else {
                unreachable!("invalid instruction: {instruction}")
            };

            (location, instruction)
        })
        .collect::<HashMap<_, _>>();

    fn find(location: &str, instructions: &HashMap<&str, Instruction<'_>>) -> (usize, usize) {
        match instructions[location] {
            Instruction::At(x, y) => (x, y),
            Instruction::Offset(dx, dy, from) => {
                let (x, y) = find(from, instructions);
                (x.checked_add_signed(dx).unwrap(), y.checked_add_signed(dy).unwrap())
            }
            Instruction::Between(a, b) => {
                let (xa, ya) = find(a, instructions);
                let (xb, yb) = find(b, instructions);
                (usize::midpoint(xa, xb), usize::midpoint(ya, yb))
            }
        }
    }

    find("SHOVEL", &instructions)
}

#[derive(Copy, Clone, Debug)]
enum Instruction2<'a> {
    At(usize, usize),
    Offset(isize, isize, &'a str),
    Between(&'a str, &'a str),
    Extrapolate(&'a str, &'a str),
}

#[derive(Clone, Debug)]
struct Row {
    scalars: Vec<f32>,
    vector: (f32, f32),
}

impl Mul<f32> for Row {
    type Output = Row;

    fn mul(mut self, rhs: f32) -> Self::Output {
        for scalar in &mut self.scalars {
            *scalar *= rhs;
        }
        self.vector.0 *= rhs;
        self.vector.1 *= rhs;
        self
    }
}

impl Div<f32> for Row {
    type Output = Row;

    fn div(mut self, rhs: f32) -> Self::Output {
        for scalar in &mut self.scalars {
            *scalar /= rhs;
        }
        self.vector.0 /= rhs;
        self.vector.1 /= rhs;
        self
    }
}

impl Sub for Row {
    type Output = Row;

    fn sub(mut self, rhs: Self) -> Self::Output {
        for (lhs, rhs) in zip(&mut self.scalars, rhs.scalars) {
            *lhs -= rhs;
        }
        self.vector.0 -= rhs.vector.0;
        self.vector.1 -= rhs.vector.1;
        self
    }
}

pub fn solve_second(input: &str, target: &str) -> (usize, usize) {
    let mut locations = HashSet::new();
    let mut instructions = input
        .lines()
        .flat_map(|line| {
            let (location, instruction) = line.split_once(" is ").unwrap();
            locations.insert(location);

            if let Some(coordinates) = instruction.strip_prefix("at ") {
                let (x, y) = coordinates.split_once(',').unwrap();
                let (x, y) = (x.parse().unwrap(), y.parse().unwrap());
                vec![(location, Instruction2::At(x, y))]
            } else if let Some((offset, from)) = instruction.split_once(" from ") {
                locations.insert(from);
                let (x, y) = offset.split_once(',').unwrap();
                let (x, y) = (x.parse().unwrap(), y.parse().unwrap());
                vec![
                    (location, Instruction2::Offset(x, y, from)),
                    (from, Instruction2::Offset(-x, -y, location)),
                ]
            } else if let Some(between) = instruction.strip_prefix("between ") {
                let (a, b) = between.split_once(" and ").unwrap();
                locations.insert(a);
                locations.insert(b);
                vec![
                    (location, Instruction2::Between(a, b)),
                    (b, Instruction2::Extrapolate(a, location)),
                    (a, Instruction2::Extrapolate(b, location)),
                ]
            } else {
                unreachable!("invalid instruction: {instruction}")
            }
        })
        .into_group_map();
    let instructions = input
        .lines()
        .map(|line| {
            let (location, instruction) = line.split_once(" is ").unwrap();
            locations.insert(location);

            let instruction = if let Some(coordinates) = instruction.strip_prefix("at ") {
                let (x, y) = coordinates.split_once(',').unwrap();
                let (x, y) = (x.parse().unwrap(), y.parse().unwrap());
                Instruction::At(x, y)
            } else if let Some((offset, from)) = instruction.split_once(" from ") {
                locations.insert(from);
                let (x, y) = offset.split_once(',').unwrap();
                let (x, y) = (x.parse().unwrap(), y.parse().unwrap());
                Instruction::Offset(x, y, from)
            } else if let Some(between) = instruction.strip_prefix("between ") {
                let (a, b) = between.split_once(" and ").unwrap();
                locations.extend([a, b]);
                Instruction::Between(a, b)
            } else {
                unreachable!("invalid instruction: {instruction}")
            };

            (location, instruction)
        })
        .into_group_map();

    let mut locations = locations.into_iter().collect::<Vec<_>>();
    let location_count = locations.len();
    let target_index =
        locations.iter().enumerate().find(|(_, location)| **location == target).unwrap().0;
    locations.swap(target_index, location_count - 1);
    let indices = locations
        .iter()
        .copied()
        .enumerate()
        .map(|(i, location)| (location, i))
        .collect::<HashMap<_, _>>();

    let mut rows = instructions
        .into_iter()
        .flat_map(|(location, instructions)| {
            instructions.into_iter().map(|instruction| {
                let mut scalars = vec![0.0; location_count];
                match instruction {
                    Instruction::At(x, y) => {
                        scalars[indices[location]] = 1.0;
                        Row { scalars, vector: (x as f32, y as f32) }
                    }
                    Instruction::Offset(x, y, from) => {
                        scalars[indices[location]] = 1.0;
                        scalars[indices[from]] = -1.0;
                        Row { scalars, vector: (x as f32, y as f32) }
                    }
                    Instruction::Between(a, b) => {
                        scalars[indices[location]] = 2.0;
                        scalars[indices[a]] = -1.0;
                        scalars[indices[b]] = -1.0;
                        Row { scalars, vector: (0.0, 0.0) }
                    }
                }
            })
        })
        .collect::<Vec<_>>();

    // TODO integer gaussian elimination
    let mut row_index = 0;
    for column in 0..location_count {
        if row_index >= rows.len() {
            break;
        }

        let pivot_index = rows
            .iter()
            .enumerate()
            .skip(row_index)
            .max_by(|(_, a), (_, b)| a.scalars[column].abs().total_cmp(&b.scalars[column].abs()))
            .unwrap()
            .0;
        rows.swap(pivot_index, row_index);

        let pivot_row = rows[row_index].clone();
        let pivot_value = pivot_row.scalars[column];

        if pivot_value == 0.0 {
            continue;
        }

        for row in &mut rows[row_index + 1..] {
            let value = row.scalars[column];
            if value != 0.0 {
                *row = row.clone() - pivot_row.clone() * (value / pivot_value);
            }
        }

        row_index += 1;
    }

    let solution_row = rows.last().unwrap();
    let x = (solution_row.vector.0 / solution_row.scalars[location_count - 1]).round() as usize;
    let y = (solution_row.vector.1 / solution_row.scalars[location_count - 1]).round() as usize;
    (x, y)
}

#[test]
pub fn sample() {
    let sample = include_str!("sample.txt");
    assert_eq!((10185, 13797), solve_first(sample));
}

#[test]
pub fn input() {
    let input = include_str!("input.txt");
    assert_eq!((10475, 11012), solve_first(input));
    assert_eq!((14327, 13754), solve_second(input, "X"));
}
