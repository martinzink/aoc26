
use itertools::Itertools;

struct Barcode {
    chars: Vec<char>,
}

impl Barcode {
    fn new(input: &str) -> Self {
        Self{chars: input.chars().collect()}
    }
    fn get_cost(&self) -> usize {
        for pattern_len in 1..self.chars.len()+1 {
            if (0..pattern_len).all(|p| {
                self.chars.iter().skip(p).step_by(pattern_len).filter(|c| **c!='?').all_equal()
            }) {
                return pattern_len;
            }
        }
        self.chars.len()
    }
}

fn part_two(input: &str) -> usize {
    let input_p2 = input.replace("\n", "");
    part_one(&input_p2)
}

fn part_one(input: &str) -> usize {
    let mut total = 0;
    for barcode_str in input.lines() {
        let barcode = Barcode::new(barcode_str);
        total += barcode.get_cost();
    }

    total
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = include_str!("example.txt");
    #[test]
    fn example_part_one() {
        assert_eq!(Barcode::new("yrrorrrrrrrrrrrrrrrrrrrrrrrrrrrrr?").get_cost(), 33);
        assert_eq!(Barcode::new("rorov").get_cost(), 5);
        assert_eq!(Barcode::new("????r?o?").get_cost(), 3);
        assert_eq!(Barcode::new("o???b?g").get_cost(), 5);
        assert_eq!(Barcode::new("??oyo??v").get_cost(), 6);
        assert_eq!(Barcode::new("??b?g").get_cost(), 3);
        assert_eq!(Barcode::new("??v?gg??").get_cost(), 4);
        assert_eq!(Barcode::new("??b?????").get_cost(),  1);
        assert_eq!(Barcode::new("???").get_cost(),  1);
        assert_eq!(Barcode::new("rgbrgbrgbr").get_cost(),  3);
        assert_eq!(Barcode::new("?rv").get_cost(),  2);
        assert_eq!(Barcode::new("o??v???y").get_cost(),  5);
        assert_eq!(Barcode::new("??bg?v??").get_cost(),  4);
        assert_eq!(Barcode::new("y??").get_cost(),  1);
        assert_eq!(Barcode::new("??g???").get_cost(),  1);
        assert_eq!(Barcode::new("???r").get_cost(),  1);
        assert_eq!(Barcode::new("bg????").get_cost(),  2);
        assert_eq!(Barcode::new("r????rv").get_cost(),  4);
        assert_eq!(Barcode::new("??").get_cost(),  1);
        assert_eq!(Barcode::new("?y?b").get_cost(),  3);
        assert_eq!(Barcode::new("gg?g").get_cost(),  1);
        assert_eq!(Barcode::new("r?").get_cost(),  1);

        assert_eq!(part_one(EXAMPLE), 16);
    }

    #[test]
    fn example_part_two() {
        assert_eq!(part_two(EXAMPLE), 43);
    }
}

fn main() {
    const INPUT: &str = include_str!("input.txt");
    println!("{} part one: {}", env!("CARGO_PKG_NAME"), part_one(INPUT));
    println!("{} part two: {}", env!("CARGO_PKG_NAME"), part_two(INPUT));
}
