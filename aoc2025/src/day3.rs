fn part1(input: &str) -> u64 {
    let mut sum = 0;
    for line in input.trim().lines() {
        let digits: Vec<_> = line.trim().chars().collect();
        let (_, max_digit) = digits
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != digits.len() - 1)
            .max_by_key(|(_, v)| *v)
            .unwrap();

        let (i, first_digit) = digits
            .iter()
            .enumerate()
            .find(|(_, v)| *v == max_digit)
            .unwrap();

        let second_digit = line.chars().skip(i + 1).max().unwrap();

        let first_digit = first_digit.to_digit(10).unwrap() as u64;
        let second_digit = second_digit.to_digit(10).unwrap() as u64;
        let num: u64 = first_digit * 10 + second_digit;
        sum += num;
    }

    sum
}

fn part2(input: &str) -> u64 {
    const DIGIT_COUNT: u64 = 12;
    let mut sum = 0;
    for line in input.trim().lines() {
        let digits: Vec<_> = line.trim().chars().collect();
        let (_, max_digit) = digits
            .iter()
            .enumerate()
            .take_while(|(i, _)| (digits.len() - *i) as u64 >= DIGIT_COUNT)
            .max_by_key(|(_, v)| *v)
            .unwrap();

        let (i, first_digit) = digits
            .iter()
            .enumerate()
            .find(|(_, v)| *v == max_digit)
            .unwrap();

        let mut num = first_digit.to_digit(10).unwrap() as u64;
        let mut prev_index = i as u64;
        for remaining in 1..DIGIT_COUNT {
            let iter = digits.iter().enumerate().filter(|(i, _)| {
                *i as u64 > prev_index && (digits.len() - *i) as u64 >= DIGIT_COUNT - remaining
            });

            let (_, max_digit) = iter.clone().max_by_key(|(_, v)| *v).unwrap();

            let (i, first_digit) = iter.clone().find(|(_, v)| *v == max_digit).unwrap();

            prev_index = i as u64;
            num *= 10;
            num += first_digit.to_digit(10).unwrap() as u64;
        }

        sum += num;
    }

    sum
}

fn main() {
    let example = std::fs::read_to_string("inputs/day3_example.txt").expect("failed reading file");
    let puzzle = std::fs::read_to_string("inputs/day3_puzzle.txt").expect("failed reading file");
    println!("part1 example: {}", part1(&example));
    println!("part1 puzzle: {}", part1(&puzzle));
    println!();
    println!("part2 example: {}", part2(&example));
    println!("part2 puzzle: {}", part2(&puzzle));
}
