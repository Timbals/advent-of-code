use itertools::Itertools;
use std::{
    mem::replace,
    ops::{BitAnd, BitAndAssign, BitOr, Not},
};

#[derive(Copy, Clone, Debug, PartialEq)]
#[repr(u8)]
enum Trace {
    Obstruction = 1,
    Vertical = 2,
    Horizontal = 4,
    CornerTopLeft = 8,
    CornerTopRight = 16,
    CornerBottomLeft = 32,
    CornerBottomRight = 64,
}

// never contains `Trace::Obstruction`
#[derive(Copy, Clone, Debug)]
struct TraceSet(u8);

impl From<Trace> for TraceSet {
    fn from(value: Trace) -> Self {
        Self(value as u8) & ALL
    }
}

impl BitOr for Trace {
    type Output = TraceSet;

    fn bitor(self, rhs: Self) -> Self::Output {
        TraceSet::from(self) | TraceSet::from(rhs)
    }
}

impl BitOr for TraceSet {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

impl BitOr<Trace> for TraceSet {
    type Output = Self;

    fn bitor(self, rhs: Trace) -> Self::Output {
        Self(self.0 | rhs as u8)
    }
}

impl BitAnd for TraceSet {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        Self(self.0 & rhs.0)
    }
}

impl BitAndAssign for TraceSet {
    fn bitand_assign(&mut self, rhs: Self) {
        *self = *self & rhs;
    }
}

impl Not for TraceSet {
    type Output = TraceSet;

    fn not(self) -> Self::Output {
        Self((!self.0) & ALL.0)
    }
}

static ALL: TraceSet = TraceSet(
    Trace::Vertical as u8
        | Trace::Horizontal as u8
        | Trace::CornerTopLeft as u8
        | Trace::CornerTopRight as u8
        | Trace::CornerBottomLeft as u8
        | Trace::CornerBottomRight as u8,
);
static RIGHT: TraceSet =
    TraceSet(Trace::Horizontal as u8 | Trace::CornerTopLeft as u8 | Trace::CornerBottomLeft as u8);
static LEFT: TraceSet = TraceSet(
    Trace::Horizontal as u8 | Trace::CornerTopRight as u8 | Trace::CornerBottomRight as u8,
);
static UP: TraceSet = TraceSet(
    Trace::Vertical as u8 | Trace::CornerBottomLeft as u8 | Trace::CornerBottomRight as u8,
);
static DOWN: TraceSet =
    TraceSet(Trace::Vertical as u8 | Trace::CornerTopLeft as u8 | Trace::CornerTopRight as u8);

impl Trace {
    fn from_char(c: char) -> Option<Self> {
        match c {
            '#' => Some(Self::Obstruction),
            '.' => None,
            '|' => Some(Self::Vertical),
            '-' => Some(Self::Horizontal),
            'F' => Some(Self::CornerTopLeft),
            '7' => Some(Self::CornerTopRight),
            'L' => Some(Self::CornerBottomLeft),
            'J' => Some(Self::CornerBottomRight),
            _ => unreachable!(),
        }
    }

    fn from_index(index: u32) -> Self {
        match index {
            0 => Self::Obstruction,
            1 => Self::Vertical,
            2 => Self::Horizontal,
            3 => Self::CornerTopLeft,
            4 => Self::CornerTopRight,
            5 => Self::CornerBottomLeft,
            6 => Self::CornerBottomRight,
            _ => unreachable!(),
        }
    }

    fn valid_left(self) -> TraceSet {
        match self {
            Trace::Obstruction
            | Trace::Vertical
            | Trace::CornerTopLeft
            | Trace::CornerBottomLeft => !RIGHT,
            Trace::Horizontal | Trace::CornerTopRight | Trace::CornerBottomRight => RIGHT,
        }
    }

    fn valid_right(self) -> TraceSet {
        match self {
            Trace::Obstruction
            | Trace::Vertical
            | Trace::CornerTopRight
            | Trace::CornerBottomRight => !LEFT,
            Trace::Horizontal | Trace::CornerTopLeft | Trace::CornerBottomLeft => LEFT,
        }
    }

    fn valid_up(self) -> TraceSet {
        match self {
            Trace::Obstruction
            | Trace::Horizontal
            | Trace::CornerTopLeft
            | Trace::CornerTopRight => !DOWN,
            Trace::Vertical | Trace::CornerBottomLeft | Trace::CornerBottomRight => DOWN,
        }
    }

    fn valid_down(self) -> TraceSet {
        match self {
            Trace::Obstruction
            | Trace::Horizontal
            | Trace::CornerBottomLeft
            | Trace::CornerBottomRight => !UP,
            Trace::Vertical | Trace::CornerTopLeft | Trace::CornerTopRight => UP,
        }
    }
}

// wave function collapse
fn collapse(x: usize, y: usize, value: Trace, solution: &mut [Vec<TraceSet>]) {
    solution[y][x] = TraceSet::from(value);

    if let Some(neighbor) = solution[y].get_mut(x.wrapping_sub(1)) {
        *neighbor &= value.valid_left();
    }
    if let Some(neighbor) = solution[y].get_mut(x + 1) {
        *neighbor &= value.valid_right();
    }
    if let Some(neighbor) = solution.get_mut(y.wrapping_sub(1)).map(|row| &mut row[x]) {
        *neighbor &= value.valid_up();
    }
    if let Some(neighbor) = solution.get_mut(y + 1).map(|row| &mut row[x]) {
        *neighbor &= value.valid_down();
    }
}

fn solve_to_fixed_point(
    grid: &mut [Vec<Option<Trace>>],
    solution: &mut [Vec<TraceSet>],
) -> Vec<(usize, usize)> {
    let height = grid.len();
    let width = grid[0].len();
    let mut fixed_point = false;
    let mut changed = Vec::new();
    while !fixed_point {
        fixed_point = true;
        for y in 0..height {
            for x in 0..width {
                if grid[y][x].is_none() && solution[y][x].0.count_ones() == 1 {
                    fixed_point = false;
                    let value = Trace::from_index(solution[y][x].0.lowest_one().unwrap());
                    grid[y][x] = Some(value);
                    changed.push((x, y));
                    collapse(x, y, value, solution);
                }
            }
        }
    }
    changed
}

fn calculate_time(grid: &[Vec<Option<Trace>>]) -> usize {
    grid.iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter().enumerate().map(move |(x, value)| {
                (1 + y + x * 1000)
                    * match value {
                        Some(Trace::Vertical) => 2,
                        Some(Trace::Horizontal) => 3,
                        Some(Trace::CornerTopLeft) => 5,
                        Some(Trace::CornerTopRight) => 7,
                        Some(Trace::CornerBottomLeft) => 11,
                        Some(Trace::CornerBottomRight) => 13,
                        _ => 0,
                    }
            })
        })
        .sum::<usize>()
}

fn step(x: usize, y: usize, value: Trace, visited: &mut Vec<Vec<bool>>) -> Option<(usize, usize)> {
    if (RIGHT & value.into()).0 != 0 && !replace(&mut visited[y][x + 1], true) {
        Some((x + 1, y))
    } else if (LEFT & value.into()).0 != 0 && !replace(&mut visited[y][x - 1], true) {
        Some((x - 1, y))
    } else if (DOWN & value.into()).0 != 0 && !replace(&mut visited[y + 1][x], true) {
        Some((x, y + 1))
    } else if (UP & value.into()).0 != 0 && !replace(&mut visited[y - 1][x], true) {
        Some((x, y - 1))
    } else {
        None
    }
}

pub fn solve(input: &str, part2: bool) -> usize {
    let mut grid = input
        .lines()
        .map(|line| line.chars().map(Trace::from_char).collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let height = grid.len();
    let width = grid[0].len();

    let mut sets = vec![vec![ALL; width]; height];
    for x in 0..width {
        sets[0][x] &= !UP;
        sets[height - 1][x] &= !DOWN;
    }
    for row in &mut sets {
        row[0] &= !LEFT;
        row[width - 1] &= !RIGHT;
    }

    for (y, row) in grid.iter().enumerate() {
        for (x, value) in row.iter().copied().enumerate() {
            if let Some(value) = value {
                collapse(x, y, value, &mut sets);
            }
        }
    }

    solve_to_fixed_point(&mut grid, &mut sets);

    if !part2 {
        return calculate_time(&grid);
    }

    fn find_incorrect_loop(
        grid: &[Vec<Option<Trace>>],
        start_candidates: Vec<(usize, usize)>,
        mut visited: Vec<Vec<bool>>,
    ) -> Option<usize> {
        for (start_x, start_y) in start_candidates.into_iter() {
            if replace(&mut visited[start_y][start_x], true) {
                continue;
            }
            let (mut x, mut y) = (start_x, start_y);
            let mut count = 1;
            while let Some(value) = grid[y][x] {
                if let Some((nx, ny)) = step(x, y, value, &mut visited) {
                    (x, y) = (nx, ny);
                    count += 1;
                    continue;
                }
                if (UP & value.into()).0 != 0 && !replace(&mut visited[y - 1][x], true) {
                    (x, y) = (x, y - 1);
                    count += 1;
                    continue;
                }
                if count != 2 && (RIGHT & value.into()).0 != 0 && (x + 1, y) == (start_x, start_y) {
                    return Some(count);
                }
                if count != 2 && (LEFT & value.into()).0 != 0 && (x - 1, y) == (start_x, start_y) {
                    return Some(count);
                }
                if count != 2 && (DOWN & value.into()).0 != 0 && (x, y + 1) == (start_x, start_y) {
                    return Some(count);
                }
                if count != 2 && (UP & value.into()).0 != 0 && (x, y - 1) == (start_x, start_y) {
                    return Some(count);
                }
                break;
            }
        }

        None
    }

    fn find_loop(
        grid: Vec<Vec<Option<Trace>>>,
        sets: Vec<Vec<TraceSet>>,
        target_count: usize,
        (mut x, mut y): (usize, usize),
        mut visited: Vec<Vec<bool>>,
    ) -> Option<Vec<Vec<Option<Trace>>>> {
        while let Some(value) = grid[y][x] {
            if let Some((nx, ny)) = step(x, y, value, &mut visited) {
                (x, y) = (nx, ny);
                continue;
            }
            if visited.into_iter().flat_map(|row| row.into_iter()).filter(|&x| x).count()
                == target_count
            {
                return Some(grid);
            } else {
                // loop that isn't a full loop
                return None;
            }
        }

        let mut possible_values = sets[y][x];
        while let Some(possible_value) = possible_values.0.highest_one() {
            possible_values.0 &= !(1 << possible_value);
            let possible_value = Trace::from_index(possible_value);
            let mut grid = grid.clone();
            let mut solution = sets.clone();
            let visited = visited.clone();
            grid[y][x] = Some(possible_value);
            collapse(x, y, possible_value, &mut solution);
            let start_candidates = solve_to_fixed_point(&mut grid, &mut solution);

            // detect if there is any loop that isn't the final loop
            if let Some(loop_size) = find_incorrect_loop(&grid, start_candidates, visited.clone())
                && loop_size != target_count
            {
                continue;
            }

            if let Some(grid_loop) = find_loop(grid, solution, target_count, (x, y), visited) {
                return Some(grid_loop);
            }
        }

        None
    }
    let (start_y, start_x) = Itertools::cartesian_product(0..height, 0..width)
        .find(|&(y, x)| grid[y][x] != Some(Trace::Obstruction) && grid[y][x].is_some())
        .unwrap();
    let target_count = Itertools::cartesian_product(0..height, 0..width)
        .filter(|&(y, x)| grid[y][x] != Some(Trace::Obstruction))
        .count();

    for y in 0..height {
        for x in 0..width {
            let mut possible_values = sets[y][x];
            while let Some(possible_value) = possible_values.0.highest_one() {
                possible_values.0 &= !(1 << possible_value);
                let possible_value = Trace::from_index(possible_value);
                let mut grid = grid.clone();
                let mut solution_clone = sets.clone();
                grid[y][x] = Some(possible_value);
                collapse(x, y, possible_value, &mut solution_clone);
                let start_candidates = solve_to_fixed_point(&mut grid, &mut solution_clone);

                // detect if there is any loop that isn't the final loop
                if let Some(loop_size) =
                    find_incorrect_loop(&grid, start_candidates, vec![vec![false; width]; height])
                    && loop_size != target_count
                {
                    sets[y][x].0 &= !(possible_value as u8);
                }
            }
        }
    }
    solve_to_fixed_point(&mut grid, &mut sets);

    let mut visited = vec![vec![false; width]; height];
    visited[start_y][start_x] = true;

    let grid = find_loop(grid, sets, target_count, (start_x, start_y), visited).unwrap();

    calculate_time(&grid)
}

#[test]
pub fn sample() {
    assert_eq!(290521, solve(include_str!("sample1.txt"), false));
    assert_eq!(50104, solve(include_str!("sample2.txt"), false));
    assert_eq!(1853455, solve(include_str!("sample3.txt"), false));
    assert_eq!(662985, solve(include_str!("sample1.txt"), true));
    assert_eq!(2663193, solve(include_str!("sample3.txt"), true));
}

#[test]
pub fn input() {
    let input = include_str!("input.txt");
    assert_eq!(8055099007, solve(input, false));
    assert_eq!(8729634752, solve(input, true));
}
