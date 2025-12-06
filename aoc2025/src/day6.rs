fn part1(input: &str) -> u64 {
    let mut nums: Vec<Vec<_>> = vec![];
    let mut syms: Vec<_> = vec![];
    for line in input.lines() {
        let line = line.trim();
        if matches!(&line[0..1], "*" | "+") {
            syms = line.split_whitespace().collect();
        } else {
            nums.push(
                line.split_whitespace()
                    .map(|n| n.parse::<u64>().unwrap())
                    .collect(),
            );
        }
    }

    let mut sum = 0;
    for col in 0..nums[0].len() {
        let op = syms[col];
        let mut res = match op {
            "*" => 1,
            "+" => 0,
            _ => panic!("bruh"),
        };
        for row in &nums {
            let n = row[col];
            match op {
                "*" => res *= n,
                "+" => res += n,
                _ => panic!("bruh"),
            };
        }
        sum += res;
    }

    sum
}

fn main() {
    let example = std::fs::read_to_string("inputs/day6_example.txt").expect("failed reading file");
    let puzzle = std::fs::read_to_string("inputs/day6_puzzle.txt").expect("failed reading file");
    println!("part1 example: {}", part1(&example));
    println!("part1 puzzle: {}", part1(&puzzle));
    println!();
}
