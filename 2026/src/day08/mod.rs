pub fn solve(input: &str, offset: usize) -> String {
    let mut input = input.lines();
    let seed = input.next().unwrap().strip_prefix("Seed: ").unwrap().chars().collect::<Vec<_>>();
    let start =
        input.next().unwrap().strip_prefix("Password start: ").unwrap().parse::<usize>().unwrap();
    let start = start - 1 + offset;
    let length =
        input.next().unwrap().strip_prefix("Password length: ").unwrap().parse::<usize>().unwrap();

    (start..(start + length))
        .map(|mut i| {
            while i >= seed.len() {
                // work backwards from formula for https://en.wikipedia.org/wiki/Triangular_number
                let n = (usize::isqrt(1 + 8 * (i - seed.len())) - 1) / 2;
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
    assert_eq!("dceacbed", solve(sample, 0));
    assert_eq!("edebcaac", solve(sample, 100_000_000_000_000));
}

#[test]
pub fn input() {
    let input = include_str!("input.txt");
    assert_eq!("mhsvkpmhfdvksdpm", solve(input, 0));
    assert_eq!("vkpmshfdvkppdshf", solve(input, 100_000_000_000_000));
}
