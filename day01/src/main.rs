use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

fn parse_input(input: &str) -> HashMap<u32, u32> {
    let mut map = HashMap::new();
    input
        .lines().for_each(|line| {
        let num = line.parse::<u32>().unwrap();
        *map.entry(num).or_insert(0) += 1;
    });
    map
}

fn part_one(input: &str) -> u32 {
    let mut inputs = parse_input(input);
    let mut heap = BinaryHeap::new();
    for (val, count) in inputs {
        heap.push((count, val));
    }


    let most_freq = heap.pop().unwrap().1;
    let sec_freq = heap.pop().unwrap().1;
    let third_freq = heap.pop().unwrap().1;
    most_freq * sec_freq * third_freq
}

fn part_two(input: &str) -> u32 {
    let mut inputs = parse_input(input);
    let mut heap = BinaryHeap::new();
    for (val, count) in inputs {
        heap.push(Reverse((count, val)));
    }


    let most_freq = heap.pop().unwrap().0.1;
    let sec_freq = heap.pop().unwrap().0.1;
    let third_freq = heap.pop().unwrap().0.1;
    most_freq * sec_freq * third_freq
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = include_str!("example.txt");
    #[test]
    fn example_part_one() {
        assert_eq!(part_one(EXAMPLE), 186276);
    }

    #[test]
    fn example_part_two() {
        assert_eq!(part_two(EXAMPLE), 193050);
    }
}

fn main() {
    const INPUT: &str = include_str!("input.txt");
    println!("{} part one: {}", env!("CARGO_PKG_NAME"), part_one(INPUT));
    println!("{} part two: {}", env!("CARGO_PKG_NAME"), part_two(INPUT));
}
