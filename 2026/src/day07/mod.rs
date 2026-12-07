use std::collections::HashMap;

#[derive(Clone, Debug)]
struct Row {
    scalars: Vec<f32>,
    vector: (f32, f32),
}

pub fn solve(input: &str, target: &str) -> (usize, usize) {
    let mut locations = HashMap::new();
    macro_rules! get_index {
        ($location: expr) => {{
            let next_index = locations.len();
            *locations.entry($location).or_insert(next_index)
        }};
    }
    let mut matrix = input
        .lines()
        .map(|line| {
            let (location, instruction) = line.split_once(" is ").unwrap();
            let location = get_index!(location);

            if let Some(coordinates) = instruction.strip_prefix("at ") {
                let (x, y) = coordinates.split_once(',').unwrap();
                let vector = (x.parse().unwrap(), y.parse().unwrap());

                let mut scalars = vec![0.0; locations.len()];
                scalars[location] = 1.0;
                Row { scalars, vector }
            } else if let Some((offset, from)) = instruction.split_once(" from ") {
                let from = get_index!(from);
                let (x, y) = offset.split_once(',').unwrap();
                let vector = (x.parse().unwrap(), y.parse().unwrap());

                let mut scalars = vec![0.0; locations.len()];
                scalars[location] = 1.0;
                scalars[from] = -1.0;
                Row { scalars, vector }
            } else if let Some(between) = instruction.strip_prefix("between ") {
                let (a, b) = between.split_once(" and ").unwrap();
                let (a, b) = (get_index!(a), get_index!(b));

                let mut scalars = vec![0.0; locations.len()];
                scalars[location] = 2.0;
                scalars[a] = -1.0;
                scalars[b] = -1.0;
                Row { scalars, vector: (0.0, 0.0) }
            } else {
                unreachable!("invalid instruction: {instruction}")
            }
        })
        .collect::<Vec<_>>();
    let location_count = locations.len();
    let target_index = get_index!(target);
    for row in &mut matrix {
        row.scalars.resize(location_count, 0.0);
        // making the target the last column to not have to back-substitute later
        row.scalars.swap(target_index, location_count - 1);
    }

    // gaussian elimination
    let mut pivot_row_index = 0;
    let mut pivot_column = 0;
    while pivot_row_index < matrix.len() && pivot_column < location_count {
        let swap_row = matrix
            .iter()
            .enumerate()
            .skip(pivot_row_index)
            .max_by(|(_, a), (_, b)| {
                f32::total_cmp(&a.scalars[pivot_column].abs(), &b.scalars[pivot_column].abs())
            })
            .unwrap()
            .0;
        matrix.swap(swap_row, pivot_row_index);

        let pivot_row = matrix[pivot_row_index].clone();
        let pivot_value = pivot_row.scalars[pivot_column];

        if pivot_value == 0.0 {
            pivot_column += 1;
            continue;
        }

        for row in &mut matrix[pivot_row_index + 1..] {
            let value = row.scalars[pivot_column];
            if value != 0.0 {
                for column in 0..location_count {
                    row.scalars[column] -= pivot_row.scalars[column] * (value / pivot_value);
                }
                row.vector.0 -= pivot_row.vector.0 * (value / pivot_value);
                row.vector.1 -= pivot_row.vector.1 * (value / pivot_value);
            }
        }

        pivot_column += 1;
        pivot_row_index += 1;
    }

    let solution_row = matrix.last().unwrap();
    let x = (solution_row.vector.0 / solution_row.scalars[location_count - 1]).round() as usize;
    let y = (solution_row.vector.1 / solution_row.scalars[location_count - 1]).round() as usize;
    (x, y)
}

#[test]
pub fn sample() {
    let sample = include_str!("sample.txt");
    assert_eq!((10185, 13797), solve(sample, "SHOVEL"));
}

#[test]
pub fn input() {
    let input = include_str!("input.txt");
    assert_eq!((10475, 11012), solve(input, "SHOVEL"));
    assert_eq!((14327, 13754), solve(input, "X"));
}
