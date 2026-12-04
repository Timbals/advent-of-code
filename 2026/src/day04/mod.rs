pub fn solve_first(input: &str) -> usize {
    input.lines().map(|barcode| solve_second(barcode)).sum()
}

pub fn solve_second(input: &str) -> usize {
    let barcode = input.replace(&['\n', '\r'], "");

    'outer: for count in 1..=barcode.len() {
        let mut instructions = vec![None; count];
        for (i, c) in barcode.chars().enumerate().filter(|(_, c)| *c != '?') {
            let instruction = &mut instructions[i % count];
            if instruction.is_some() && *instruction != Some(c) {
                continue 'outer;
            }
            *instruction = Some(c);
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
