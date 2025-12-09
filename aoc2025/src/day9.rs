fn area(a: &(u64, u64), b: &(u64, u64)) -> u64 {
    (a.1.abs_diff(b.1) + 1) * (a.0.abs_diff(b.0) + 1)
}

fn part1(input: &str) -> u64 {
    let coords = input
        .trim()
        .lines()
        .map(|line| {
            let (n1, n2) = line.trim().split_once(',').unwrap();
            let n1 = n1.parse::<u64>().unwrap();
            let n2 = n2.parse::<u64>().unwrap();
            (n1, n2)
        })
        .collect::<Vec<_>>();

    let (c1, c2) = coords
        .iter()
        .flat_map(|c1| coords.iter().map(move |c2| (c1, c2)))
        .max_by_key(|(c1, c2)| area(c1, c2))
        .unwrap();

    area(c1, c2)
}

fn main() {
    let example = std::fs::read_to_string("inputs/day9_example.txt").expect("failed reading file");
    let puzzle = std::fs::read_to_string("inputs/day9_puzzle.txt").expect("failed reading file");
    println!("part1 example: {}", part1(&example));
    println!("part1 puzzle: {}", part1(&puzzle));
    println!();
}
