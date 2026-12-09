use itertools::Itertools;
use std::{
    collections::{HashSet, VecDeque},
    ops::{BitAnd, BitAndAssign, BitOr, Not},
    sync::Mutex,
    time::{Duration, Instant},
};

pub static LAST_STATE: Mutex<State> =
    Mutex::new(State { last_update: None, grid: Vec::new(), visited: None, best_visited: None });

#[derive(Clone)]
pub struct State {
    pub last_update: Option<Instant>,
    pub grid: Vec<Vec<Option<Trace>>>,
    pub visited: Option<HashSet<(usize, usize)>>,
    pub best_visited: Option<HashSet<(usize, usize)>>,
}

#[derive(Copy, Clone, Debug, PartialEq)]
#[repr(u8)]
pub enum Trace {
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
pub struct TraceSet(u8);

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
fn collapse_bits(x: usize, y: usize, value: Trace, solution: &mut Vec<Vec<TraceSet>>) {
    solution[y][x] = TraceSet::from(value);

    if let Some(neighbor) = solution[y].get_mut(x.wrapping_sub(1)) {
        *neighbor = *neighbor & value.valid_left();
    }
    if let Some(neighbor) = solution[y].get_mut(x + 1) {
        *neighbor = *neighbor & value.valid_right();
    }
    if let Some(neighbor) = solution.get_mut(y.wrapping_sub(1)).map(|row| &mut row[x]) {
        *neighbor = *neighbor & value.valid_up();
    }
    if let Some(neighbor) = solution.get_mut(y + 1).map(|row| &mut row[x]) {
        *neighbor = *neighbor & value.valid_down();
    }
}

// wave function collapse
fn collapse(x: usize, y: usize, value: char, solution: &mut Vec<Vec<HashSet<char>>>) {
    solution[y][x] = HashSet::from([value]);

    if (value == '#' || value == '|' || value == 'F' || value == 'L')
        && let Some(neighbor) = solution[y].get_mut(x.wrapping_sub(1))
    {
        neighbor.remove(&'-');
        neighbor.remove(&'F');
        neighbor.remove(&'L');
    }
    if (value == '#' || value == '|' || value == '7' || value == 'J')
        && let Some(neighbor) = solution[y].get_mut(x + 1)
    {
        neighbor.remove(&'-');
        neighbor.remove(&'7');
        neighbor.remove(&'J');
    }
    if (value == '#' || value == '-' || value == 'F' || value == '7')
        && let Some(neighbor) = solution.get_mut(y.wrapping_sub(1)).map(|row| &mut row[x])
    {
        neighbor.remove(&'|');
        neighbor.remove(&'F');
        neighbor.remove(&'7');
    }
    if (value == '#' || value == '-' || value == 'L' || value == 'J')
        && let Some(neighbor) = solution.get_mut(y + 1).map(|row| &mut row[x])
    {
        neighbor.remove(&'|');
        neighbor.remove(&'L');
        neighbor.remove(&'J');
    }

    if (value == '-' || value == 'F' || value == 'L')
        && let Some(neighbor) = solution[y].get_mut(x + 1)
    {
        neighbor.remove(&'|');
        neighbor.remove(&'F');
        neighbor.remove(&'L');
    }
    if (value == '-' || value == '7' || value == 'J')
        && let Some(neighbor) = solution[y].get_mut(x.wrapping_sub(1))
    {
        neighbor.remove(&'|');
        neighbor.remove(&'7');
        neighbor.remove(&'J');
    }
    if (value == '|' || value == 'F' || value == '7')
        && let Some(neighbor) = solution.get_mut(y + 1).map(|row| &mut row[x])
    {
        neighbor.remove(&'-');
        neighbor.remove(&'F');
        neighbor.remove(&'7');
    }
    if (value == '|' || value == 'L' || value == 'J')
        && let Some(neighbor) = solution.get_mut(y.wrapping_sub(1)).map(|row| &mut row[x])
    {
        neighbor.remove(&'-');
        neighbor.remove(&'L');
        neighbor.remove(&'J');
    }
}

pub fn solve_first_bits(input: &str) -> usize {
    let mut grid = input
        .lines()
        .map(|line| line.chars().map(Trace::from_char).collect::<Vec<_>>())
        .collect::<Vec<_>>();
    // wave function collapse
    let height = grid.len();
    let width = grid[0].len();

    let mut solution = vec![vec![ALL; width]; height];
    for x in 0..width {
        solution[0][x] &= !UP;
        solution[height - 1][x] &= !DOWN;
    }
    for y in 0..height {
        solution[y][0] &= !LEFT;
        solution[y][width - 1] &= !RIGHT;
    }

    for (y, row) in grid.iter().enumerate() {
        for (x, value) in row.iter().copied().enumerate() {
            if let Some(value) = value {
                collapse_bits(x, y, value, &mut solution);
            }
        }
    }

    let mut fixed_point = false;
    while !fixed_point {
        fixed_point = true;
        for y in 0..height {
            for x in 0..width {
                if grid[y][x].is_none() && solution[y][x].0.count_ones() == 1 {
                    fixed_point = false;
                    let value = Trace::from_index(solution[y][x].0.lowest_one().unwrap());
                    grid[y][x] = Some(value);
                    collapse_bits(x, y, value, &mut solution);
                }
            }
        }
    }

    let mut result = 0;
    for y in 0..height {
        for x in 0..width {
            let time = match grid[y][x] {
                Some(Trace::Vertical) => 2,
                Some(Trace::Horizontal) => 3,
                Some(Trace::CornerTopLeft) => 5,
                Some(Trace::CornerTopRight) => 7,
                Some(Trace::CornerBottomLeft) => 11,
                Some(Trace::CornerBottomRight) => 13,
                _ => 0,
            };
            result += time * (1 + y + x * 1000);
        }
    }

    result
}

pub fn solve_second_bits(input: &str) -> usize {
    let mut grid = input
        .lines()
        .map(|line| line.chars().map(Trace::from_char).collect::<Vec<_>>())
        .collect::<Vec<_>>();
    // wave function collapse
    let height = grid.len();
    let width = grid[0].len();

    let mut solution = vec![vec![ALL; width]; height];
    for x in 0..width {
        solution[0][x] &= !UP;
        solution[height - 1][x] &= !DOWN;
    }
    for y in 0..height {
        solution[y][0] &= !LEFT;
        solution[y][width - 1] &= !RIGHT;
    }

    for (y, row) in grid.iter().enumerate() {
        for (x, value) in row.iter().copied().enumerate() {
            if let Some(value) = value {
                collapse_bits(x, y, value, &mut solution);
            }
        }
    }

    fn solve_to_fixed_point(grid: &mut Vec<Vec<Option<Trace>>>, solution: &mut Vec<Vec<TraceSet>>) {
        let height = grid.len();
        let width = grid[0].len();
        let mut fixed_point = false;
        while !fixed_point {
            fixed_point = true;
            for y in 0..height {
                for x in 0..width {
                    if grid[y][x].is_none() && solution[y][x].0.count_ones() == 1 {
                        fixed_point = false;
                        let value = Trace::from_index(solution[y][x].0.lowest_one().unwrap());
                        grid[y][x] = Some(value);
                        collapse_bits(x, y, value, solution);
                    }
                }
            }
        }
    }
    solve_to_fixed_point(&mut grid, &mut solution);

    fn find_incorrect_loop(
        grid: &Vec<Vec<Option<Trace>>>,
        mut visited: HashSet<(usize, usize)>,
    ) -> usize {
        let height = grid.len();
        let width = grid[0].len();

        let start_candidates = Itertools::cartesian_product(0..height, 0..width)
            .filter(|&(y, x)| grid[y][x] != Some(Trace::Obstruction) && grid[y][x].is_some());

        for (start_y, start_x) in start_candidates {
            if !visited.insert((start_x, start_y)) {
                continue;
            }
            let (mut x, mut y) = (start_x, start_y);
            let mut count = 1;
            while let Some(value) = grid[y][x] {
                assert!(value != Trace::Obstruction);
                if (RIGHT & value.into()).0 != 0 && visited.insert((x + 1, y)) {
                    (x, y) = (x + 1, y);
                    count += 1;
                    continue;
                }
                if (LEFT & value.into()).0 != 0 && visited.insert((x - 1, y)) {
                    (x, y) = (x - 1, y);
                    count += 1;
                    continue;
                }
                if (DOWN & value.into()).0 != 0 && visited.insert((x, y + 1)) {
                    (x, y) = (x, y + 1);
                    count += 1;
                    continue;
                }
                if (UP & value.into()).0 != 0 && visited.insert((x, y - 1)) {
                    (x, y) = (x, y - 1);
                    count += 1;
                    continue;
                }
                if count != 2 && (RIGHT & value.into()).0 != 0 && (x + 1, y) == (start_x, start_y) {
                    return count;
                }
                if count != 2 && (LEFT & value.into()).0 != 0 && (x - 1, y) == (start_x, start_y) {
                    return count;
                }
                if count != 2 && (DOWN & value.into()).0 != 0 && (x, y + 1) == (start_x, start_y) {
                    return count;
                }
                if count != 2 && (UP & value.into()).0 != 0 && (x, y - 1) == (start_x, start_y) {
                    return count;
                }
                break;
            }
        }

        0
    }

    fn find_loop2(
        grid: Vec<Vec<Option<Trace>>>,
        solution: Vec<Vec<TraceSet>>,
        target_count: usize,
        (mut x, mut y): (usize, usize),
        mut visited: HashSet<(usize, usize)>,
    ) -> Option<Vec<Vec<Option<Trace>>>> {
        while let Some(value) = grid[y][x] {
            if (RIGHT & value.into()).0 != 0 && visited.insert((x + 1, y)) {
                (x, y) = (x + 1, y);
                continue;
            }
            if (LEFT & value.into()).0 != 0 && visited.insert((x - 1, y)) {
                (x, y) = (x - 1, y);
                continue;
            }
            if (DOWN & value.into()).0 != 0 && visited.insert((x, y + 1)) {
                (x, y) = (x, y + 1);
                continue;
            }
            if (UP & value.into()).0 != 0 && visited.insert((x, y - 1)) {
                (x, y) = (x, y - 1);
                continue;
            }
            if visited.len() == target_count {
                return Some(grid);
            } else {
                // loop that isn't a full loop
                return None;
            }
        }

        {
            let mut state = LAST_STATE.lock().unwrap();
            if state.last_update.is_none()
                || state
                    .last_update
                    .map(|last_update| last_update.elapsed() > Duration::from_millis(100))
                    .unwrap_or(false)
            {
                let best_visited = if let Some(old) = state.best_visited.as_ref() {
                    if old.len() > visited.len() { old.clone() } else { visited.clone() }
                } else {
                    visited.clone()
                };
                *state = State {
                    last_update: Some(Instant::now()),
                    grid: grid.clone(),
                    visited: Some(visited.clone()),
                    best_visited: Some(best_visited),
                };
            }
        }

        let mut possible_values = solution[y][x];
        while let Some(possible_value) = possible_values.0.highest_one() {
            possible_values.0 &= !(1 << possible_value);
            let possible_value = Trace::from_index(possible_value);
            let mut grid = grid.clone();
            let mut solution = solution.clone();
            let visited = visited.clone();
            grid[y][x] = Some(possible_value);
            collapse_bits(x, y, possible_value, &mut solution);
            solve_to_fixed_point(&mut grid, &mut solution);

            // detect if there is any loop that isn't the final loop
            let loop_size = find_incorrect_loop(&grid, visited.clone());
            if loop_size != 0 && loop_size != target_count {
                continue;
            }

            if let Some(grid_loop) = find_loop2(grid, solution, target_count, (x, y), visited) {
                return Some(grid_loop);
            }
        }

        None
    }
    fn find_loop2_breadth(
        grid: Vec<Vec<Option<Trace>>>,
        solution: Vec<Vec<TraceSet>>,
        target_count: usize,
        (x, y): (usize, usize),
        visited: HashSet<(usize, usize)>,
    ) -> Option<Vec<Vec<Option<Trace>>>> {
        let mut queue = Vec::new();
        queue.push((grid, solution, x, y, visited));

        // TODO use heap
        'outer: while let Some(i) =
            queue.iter().position_max_by_key(|(_, _, _, _, visited)| visited.len())
        {
            let (grid, solution, mut x, mut y, mut visited) = queue.swap_remove(0);
            while let Some(value) = grid[y][x] {
                if (RIGHT & value.into()).0 != 0 && visited.insert((x + 1, y)) {
                    (x, y) = (x + 1, y);
                    continue;
                }
                if (LEFT & value.into()).0 != 0 && visited.insert((x - 1, y)) {
                    (x, y) = (x - 1, y);
                    continue;
                }
                if (DOWN & value.into()).0 != 0 && visited.insert((x, y + 1)) {
                    (x, y) = (x, y + 1);
                    continue;
                }
                if (UP & value.into()).0 != 0 && visited.insert((x, y - 1)) {
                    (x, y) = (x, y - 1);
                    continue;
                }
                if visited.len() == target_count {
                    return Some(grid);
                } else {
                    // loop that isn't a full loop
                    continue 'outer;
                }
            }

            {
                let mut state = LAST_STATE.lock().unwrap();
                if state.last_update.is_none()
                    || state
                        .last_update
                        .map(|last_update| last_update.elapsed() > Duration::from_millis(100))
                        .unwrap_or(false)
                {
                    let best_visited = if let Some(old) = state.best_visited.as_ref() {
                        if old.len() > visited.len() { old.clone() } else { visited.clone() }
                    } else {
                        visited.clone()
                    };
                    *state = State {
                        last_update: Some(Instant::now()),
                        grid: grid.clone(),
                        visited: Some(visited.clone()),
                        best_visited: Some(best_visited),
                    };
                }
            }

            let mut possible_values = solution[y][x];
            while let Some(possible_value) = possible_values.0.highest_one() {
                possible_values.0 &= !(1 << possible_value);
                let possible_value = Trace::from_index(possible_value);
                let mut grid = grid.clone();
                let mut solution = solution.clone();
                let visited = visited.clone();
                grid[y][x] = Some(possible_value);
                collapse_bits(x, y, possible_value, &mut solution);
                solve_to_fixed_point(&mut grid, &mut solution);

                queue.push((grid, solution, x, y, visited));
            }
        }

        None
    }
    let (start_y, start_x) = Itertools::cartesian_product(0..height, 0..width)
        .find(|&(y, x)| grid[y][x] != Some(Trace::Obstruction) && grid[y][x] != None)
        .unwrap();
    let target_count = Itertools::cartesian_product(0..height, 0..width)
        .filter(|&(y, x)| grid[y][x] != Some(Trace::Obstruction))
        .count();

    for _ in 0..4 {
        let mut removed = 0;
        for y in 0..height {
            eprintln!("{y}");
            for x in 0..width {
                let mut possible_values = solution[y][x];
                while let Some(possible_value) = possible_values.0.highest_one() {
                    possible_values.0 &= !(1 << possible_value);
                    let possible_value = Trace::from_index(possible_value);
                    let mut grid = grid.clone();
                    let mut solution_clone = solution.clone();
                    grid[y][x] = Some(possible_value);
                    collapse_bits(x, y, possible_value, &mut solution_clone);
                    solve_to_fixed_point(&mut grid, &mut solution_clone);

                    // detect if there is any loop that isn't the final loop
                    let loop_size = find_incorrect_loop(&grid, HashSet::new());
                    if loop_size != 0 && loop_size != target_count {
                        solution[y][x].0 &= !(possible_value as u8);
                        removed += 1;
                    }
                }
            }
        }
        solve_to_fixed_point(&mut grid, &mut solution);
        eprintln!("removed: {removed}");
    }

    let grid = find_loop2(
        grid,
        solution,
        target_count,
        (start_x, start_y),
        HashSet::from([(start_x, start_y)]),
    )
    .unwrap();

    let mut result = 0;
    for y in 0..height {
        for x in 0..width {
            let time = match grid[y][x] {
                Some(Trace::Vertical) => 2,
                Some(Trace::Horizontal) => 3,
                Some(Trace::CornerTopLeft) => 5,
                Some(Trace::CornerTopRight) => 7,
                Some(Trace::CornerBottomLeft) => 11,
                Some(Trace::CornerBottomRight) => 13,
                _ => 0,
            };
            result += time * (1 + y + x * 1000);
        }
    }

    result
}

pub fn solve_first(input: &str) -> usize {
    let mut grid = input.lines().map(|line| line.chars().collect::<Vec<_>>()).collect::<Vec<_>>();
    // wave function collapse
    let height = grid.len();
    let width = grid[0].len();

    let default = HashSet::from(['|', '-', 'F', '7', 'L', 'J']);
    let mut solution = vec![vec![default; width]; height];
    for x in 0..width {
        solution[0][x].remove(&'|');
        solution[0][x].remove(&'L');
        solution[0][x].remove(&'J');
        solution[height - 1][x].remove(&'|');
        solution[height - 1][x].remove(&'F');
        solution[height - 1][x].remove(&'7');
    }
    for y in 0..height {
        solution[y][0].remove(&'-');
        solution[y][0].remove(&'7');
        solution[y][0].remove(&'J');
        solution[y][width - 1].remove(&'-');
        solution[y][width - 1].remove(&'F');
        solution[y][width - 1].remove(&'L');
    }

    for (y, row) in grid.iter().enumerate() {
        for (x, value) in row.iter().copied().enumerate() {
            if value != '.' {
                collapse(x, y, value, &mut solution);
            }
        }
    }

    let mut fixed_point = false;
    while !fixed_point {
        fixed_point = true;
        for y in 0..height {
            for x in 0..width {
                if grid[y][x] == '.'
                    && let Ok(&value) = solution[y][x].iter().exactly_one()
                {
                    fixed_point = false;
                    grid[y][x] = value;
                    collapse(x, y, value, &mut solution);
                }
            }
        }
    }

    let mut result = 0;
    for y in 0..height {
        for x in 0..width {
            let time = match grid[y][x] {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0,
            };
            result += time * (1 + y + x * 1000);
        }
    }

    result
}

pub fn solve_second(input: &str) -> usize {
    let mut grid = input.lines().map(|line| line.chars().collect::<Vec<_>>()).collect::<Vec<_>>();
    let height = grid.len();
    let width = grid[0].len();

    let default = HashSet::from(['|', '-', 'F', '7', 'L', 'J']);
    let mut solution = vec![vec![default; width]; height];
    for x in 0..width {
        solution[0][x].remove(&'|');
        solution[0][x].remove(&'L');
        solution[0][x].remove(&'J');
        solution[height - 1][x].remove(&'|');
        solution[height - 1][x].remove(&'F');
        solution[height - 1][x].remove(&'7');
    }
    for y in 0..height {
        solution[y][0].remove(&'-');
        solution[y][0].remove(&'7');
        solution[y][0].remove(&'J');
        solution[y][width - 1].remove(&'-');
        solution[y][width - 1].remove(&'F');
        solution[y][width - 1].remove(&'L');
    }

    for (y, row) in grid.iter().enumerate() {
        for (x, value) in row.iter().copied().enumerate() {
            if value != '.' {
                collapse(x, y, value, &mut solution);
            }
        }
    }

    fn solve_to_fixed_point(grid: &mut Vec<Vec<char>>, solution: &mut Vec<Vec<HashSet<char>>>) {
        let height = grid.len();
        let width = grid[0].len();
        let mut fixed_point = false;
        while !fixed_point {
            fixed_point = true;
            for y in 0..height {
                for x in 0..width {
                    if grid[y][x] == '.'
                        && let Ok(&value) = solution[y][x].iter().exactly_one()
                    {
                        fixed_point = false;
                        grid[y][x] = value;
                        collapse(x, y, value, solution);
                    }
                }
            }
        }
    }

    solve_to_fixed_point(&mut grid, &mut solution);

    fn find_loop(
        grid: Vec<Vec<char>>,
        solution: Vec<Vec<HashSet<char>>>,
    ) -> Option<Vec<Vec<char>>> {
        let height = grid.len();
        let width = grid[0].len();
        if let Some((y, x)) =
            Itertools::cartesian_product(0..height, 0..width).find(|&(y, x)| grid[y][x] == '.')
        {
            for possible_value in solution[y][x].clone() {
                let mut grid = grid.clone();
                let mut solution = solution.clone();
                grid[y][x] = possible_value;
                collapse(x, y, possible_value, &mut solution);
                solve_to_fixed_point(&mut grid, &mut solution);
                if let Some(grid_loop) = find_loop(grid, solution) {
                    return Some(grid_loop);
                }
            }
            None
        } else {
            let target_count = Itertools::cartesian_product(0..height, 0..width)
                .filter(|&(y, x)| grid[y][x] != '#')
                .count();
            let (start_y, start_x) = Itertools::cartesian_product(0..height, 0..width)
                .find(|&(y, x)| grid[y][x] != '#')
                .unwrap();
            let mut next = Some((start_x, start_y));
            let mut visited = HashSet::from([(start_x, start_y)]);
            while let Some((x, y)) = next.take() {
                let value = grid[y][x];
                if (value == '-' || value == 'F' || value == 'L') && visited.insert((x + 1, y)) {
                    next = Some((x + 1, y));
                    continue;
                }
                if (value == '-' || value == '7' || value == 'J') && visited.insert((x - 1, y)) {
                    next = Some((x - 1, y));
                    continue;
                }
                if (value == '|' || value == 'F' || value == '7') && visited.insert((x, y + 1)) {
                    next = Some((x, y + 1));
                    continue;
                }
                if (value == '|' || value == 'L' || value == 'J') && visited.insert((x, y - 1)) {
                    next = Some((x, y - 1));
                    continue;
                }
            }
            if visited.len() == target_count { Some(grid) } else { None }
        }
    }
    // let grid = find_loop(grid, solution).unwrap();

    fn find_loop2(
        grid: Vec<Vec<char>>,
        solution: Vec<Vec<HashSet<char>>>,
        target_count: usize,
        (mut x, mut y): (usize, usize),
        mut visited: HashSet<(usize, usize)>,
    ) -> Option<Vec<Vec<char>>> {
        while grid[y][x] != '.' {
            let value = grid[y][x];
            if (value == '-' || value == 'F' || value == 'L') && visited.insert((x + 1, y)) {
                (x, y) = (x + 1, y);
                continue;
            }
            if (value == '-' || value == '7' || value == 'J') && visited.insert((x - 1, y)) {
                (x, y) = (x - 1, y);
                continue;
            }
            if (value == '|' || value == 'F' || value == '7') && visited.insert((x, y + 1)) {
                (x, y) = (x, y + 1);
                continue;
            }
            if (value == '|' || value == 'L' || value == 'J') && visited.insert((x, y - 1)) {
                (x, y) = (x, y - 1);
                continue;
            }
            if visited.len() == target_count {
                return Some(grid);
            } else {
                // loop that isn't a full loop
                return None;
            }
        }

        for possible_value in solution[y][x].clone() {
            let mut grid = grid.clone();
            let mut solution = solution.clone();
            let visited = visited.clone();
            grid[y][x] = possible_value;
            collapse(x, y, possible_value, &mut solution);
            solve_to_fixed_point(&mut grid, &mut solution);
            if let Some(grid_loop) = find_loop2(grid, solution, target_count, (x, y), visited) {
                return Some(grid_loop);
            }
        }

        None
    }
    let (start_y, start_x) = Itertools::cartesian_product(0..height, 0..width)
        .find(|&(y, x)| grid[y][x] != '#' && grid[y][x] != '.')
        .unwrap();
    let target_count = Itertools::cartesian_product(0..height, 0..width)
        .filter(|&(y, x)| grid[y][x] != '#')
        .count();
    let grid = find_loop2(
        grid,
        solution,
        target_count,
        (start_x, start_y),
        HashSet::from([(start_x, start_y)]),
    )
    .unwrap();

    eprintln!("{grid:?}");

    let mut result = 0;
    for y in 0..height {
        for x in 0..width {
            let time = match grid[y][x] {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0,
            };
            result += time * (1 + y + x * 1000);
        }
    }

    result
}

#[test]
pub fn sample() {
    assert_eq!(290521, solve_first_bits(include_str!("sample1.txt")));
    assert_eq!(50104, solve_first_bits(include_str!("sample2.txt")));
    assert_eq!(1853455, solve_first_bits(include_str!("sample3.txt")));
    assert_eq!(662985, solve_second_bits(include_str!("sample1.txt")));
    assert_eq!(2663193, solve_second_bits(include_str!("sample3.txt")));
}

#[test]
pub fn input() {
    let input = include_str!("input.txt");
    assert_eq!(8055099007, solve_first_bits(input));
    assert_eq!(8729634752, solve_second_bits(input));
}
