use std::str::Chars;

struct ColorIter<'a> {
    input_chars: Chars<'a>,
    last_color: char,
}

impl ColorIter<'_> {
    fn new(input_chars: Chars) -> ColorIter {
        ColorIter {
            input_chars,
            last_color: 'r',
        }
    }
}

impl Iterator for ColorIter<'_> {
    type Item = usize;

    fn next(&mut self) -> Option<Self::Item> {
        const ROYGBV: &str = "roygbv";

        self.input_chars.next().map(|c| {
            let last_loc = ROYGBV.find(self.last_color).unwrap();
            let next_loc = ROYGBV.find(c).unwrap();
            self.last_color = c;
            if last_loc < next_loc {
                next_loc - last_loc
            } else {
                next_loc + 6 - last_loc
            }
        })
    }
}

fn part_one(input: &str) -> u64 {
    let color_iter = ColorIter::new(input.chars());
    color_iter.fold(0, |acc, x| acc + x as u64)
}

fn part_two(input: &str) -> u64 {
    const RVBGYO: &str = "rvbgyo";
    let mut input_rearranged = input.to_owned().chars().collect::<Vec<char>>();
    input_rearranged.sort_by(|a, b| RVBGYO.find(*a).unwrap().cmp(&RVBGYO.find(*b).unwrap()));
    let part_two_str = input_rearranged.iter().collect::<String>();
    part_one(&part_two_str)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_part_one() {
        assert_eq!(part_one("roygbv"), 11);
        assert_eq!(part_one("vbgyor"), 30);
        assert_eq!(part_one("vvvvvv"), 35);
    }

    #[test]
    fn example_part_two() {
        assert_eq!(part_two("rybryb"), 32);
        assert_eq!(part_two("vrvbvg"), 33);
        assert_eq!(part_two("groovyyoyo"), 55);
        assert_eq!(part_two("roygbvroygbvroygbv"), 103);
    }
}

fn main() {
    const INPUT: &str = include_str!("input.txt");
    println!("{} part one: {}", env!("CARGO_PKG_NAME"), part_one(INPUT));
    println!("{} part two: {}", env!("CARGO_PKG_NAME"), part_two(INPUT));
}
