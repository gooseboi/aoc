fn main() {
    let example = std::fs::read_to_string("inputs/day6_example.txt").expect("failed reading file");
    let puzzle = std::fs::read_to_string("inputs/day6_puzzle.txt").expect("failed reading file");
    println!("part1 example: {}", part1(&example));
    println!("part1 puzzle: {}", part1(&puzzle));
    println!();
}
