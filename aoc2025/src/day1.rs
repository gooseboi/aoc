fn part1(input: &str) -> u32 {
    let mut dial: i32 = 50;
    let mut count = 0;
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let dir = &line[0..1];
        let num: i32 = line[1..].parse().expect("is a number");
        match dir {
            "R" => dial += num,
            "L" => dial -= num,
            _ => panic!("invalid dir {dir}"),
        }

        if dial < 0 {
            while !(0..100).contains(&dial) {
                dial += 100;
            }
        } else if dial >= 100 {
            while !(0..100).contains(&dial) {
                dial -= 100;
            }
        }

        if dial == 0 {
            count += 1;
        }
    }

    count
}

fn part2(input: &str) -> u32 {
    let mut dial: i32 = 50;
    let mut count = 0;
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let dir = &line[0..1];
        let num: i32 = line[1..].parse().expect("is a number");
        for _ in 0..num {
            match dir {
                "R" => dial += 1,
                "L" => dial -= 1,
                _ => panic!("invalid dir {dir}"),
            }

            if dial < 0 {
                dial += 100;
            } else if dial >= 100 {
                dial -= 100;
            }

            if dial == 0 {
                count += 1;
            }
        }
    }

    count
}

fn main() {
    let example = std::fs::read_to_string("inputs/day1_example.txt").expect("failed reading file");
    let puzzle = std::fs::read_to_string("inputs/day1_puzzle.txt").expect("failed reading file");
    println!("part1 example: {}", part1(&example));
    println!("part1 puzzle: {}", part1(&puzzle));
    println!();
    println!("part2 example: {}", part2(&example));
    println!("part2 puzzle: {}", part2(&puzzle));
}
