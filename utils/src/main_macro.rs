#[macro_export]
macro_rules! aoc_main {
    () => {
        fn main() {
            const INPUT: &str = include_str!("input.txt");
            println!("{} part one: {}", env!("CARGO_PKG_NAME"), part_one(INPUT));
            println!("{} part two: {}", env!("CARGO_PKG_NAME"), part_two(INPUT));
        }
    };
}
