pub fn solve_first(input: &str) -> String {
    let mut input = input.lines();
    let mut string = input.next().unwrap().strip_prefix("Seed: ").unwrap().as_bytes().to_vec();
    let start =
        input.next().unwrap().strip_prefix("Password start: ").unwrap().parse::<usize>().unwrap();
    let start = start - 1;
    let length = input.next().unwrap().strip_prefix("Password length: ").unwrap().parse().unwrap();

    let mut n = 0;
    while string.len() < start + length {
        let extend = string[n..][..n + 1].to_owned();
        string.extend(extend.into_iter().rev());
        n += 1;
    }

    str::from_utf8(&string[start..][..length]).unwrap().to_owned()
}

pub fn solve_second(input: &str) -> String {
    let mut input = input.lines();
    let seed = input.next().unwrap().strip_prefix("Seed: ").unwrap().chars().collect::<Vec<_>>();
    let start =
        input.next().unwrap().strip_prefix("Password start: ").unwrap().parse::<usize>().unwrap();
    let start = start - 1 + 100_000_000_000_000;
    let length =
        input.next().unwrap().strip_prefix("Password length: ").unwrap().parse::<usize>().unwrap();

    let calc_n = |i| (usize::isqrt(1 + 8 * (i - seed.len())) - 1) / 2;

    (start..(start + length))
        .map(|mut i| {
            while i >= seed.len() {
                let n = calc_n(i);
                let sum = ((n + 1) * n) / 2;
                let remainder = i - (sum + seed.len());
                i = n + (n - remainder);
            }
            seed[i]
        })
        .collect()
}

#[test]
pub fn sample() {
    let sample = include_str!("sample.txt");
    assert_eq!("dceacbed", solve_first(sample));
    assert_eq!("edebcaac", solve_second(sample));
}

#[test]
pub fn input() {
    let input = include_str!("input.txt");
    assert_eq!("mhsvkpmhfdvksdpm", solve_first(input));
    assert_eq!("vkpmshfdvkppdshf", solve_second(input));
}
