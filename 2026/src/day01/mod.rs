use itertools::Itertools;

pub fn solve_first(input: &str) -> usize {
    input
        .lines()
        .map(|x| x.parse::<usize>().unwrap())
        .counts()
        .into_iter()
        .k_largest_by_key(3, |&(_, count)| count)
        .map(|(id, _)| id)
        .product()
}

pub fn solve_second(input: &str) -> usize {
    input
        .lines()
        .map(|x| x.parse::<usize>().unwrap())
        .counts()
        .into_iter()
        .k_smallest_by_key(3, |&(_, count)| count)
        .map(|(id, _)| id)
        .product()
}

#[test]
pub fn sample() {
    let sample = include_str!("sample.txt");
    assert_eq!(186276, solve_first(sample));
    assert_eq!(193050, solve_second(sample));
}

#[test]
pub fn input() {
    let input = include_str!("input.txt");
    assert_eq!(118738980, solve_first(input));
    assert_eq!(151461720, solve_second(input));
}
