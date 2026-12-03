#[derive(Debug)]
struct Present {
    outlay: [[char; 3]; 3],
}

impl Present {
    fn parse(input: &str) -> Self {
        let lines = input.split("\n").collect::<Vec<&str>>();
        assert_eq!(lines.len(), 3);
        let line1 = lines[0].chars().collect::<Vec<char>>();
        let line2 = lines[1].chars().collect::<Vec<char>>();
        let line3 = lines[2].chars().collect::<Vec<char>>();
        Present {
            outlay: [
                line1.try_into().unwrap(),
                line2.try_into().unwrap(),
                line3.try_into().unwrap(),
            ],
        }
    }

    fn parse_presents(input: &str) -> [Self; 6] {
        let presents_str = input.split_once("\n\n\n").unwrap().0;
        presents_str
            .split("\n\n")
            .map(|s| Present::parse(s.split_once("\n").unwrap().1))
            .collect::<Vec<Self>>()
            .try_into()
            .unwrap()
    }

    fn size(&self) -> usize {
        self.outlay.iter().fold(0, |acc, row| {
            acc + row
                .iter()
                .fold(0, |acc, c| acc + if *c == '#' { 1 } else { 0 })
        })
    }
}

struct Tree {
    size_w: usize,
    size_h: usize,
    presents: [usize; 6],
}

impl Tree {
    fn parse(input: &str) -> Vec<Self> {
        let trees_str = input.split_once("\n\n\n").unwrap().1;

        trees_str
            .lines()
            .map(|line| {
                let (size_str, presents_str) = line.split_once(": ").unwrap();
                let (size_w_str, size_h_str) = size_str.split_once('x').unwrap();
                let (size_w, size_h) = (
                    size_w_str.parse::<usize>().unwrap(),
                    size_h_str.parse::<usize>().unwrap(),
                );
                let presents: [usize; 6] = presents_str
                    .split(' ')
                    .map(|s| s.parse::<usize>().unwrap())
                    .collect::<Vec<usize>>()
                    .try_into()
                    .unwrap();
                Tree {
                    size_w,
                    size_h,
                    presents,
                }
            })
            .collect()
    }
}

fn part_one(input: &str) -> u64 {
    let mut layout_obviously_too_small = 0;
    let presents = Present::parse_presents(input);
    let trees = Tree::parse(input);
    for tree in &trees {
        let available_size = tree.size_w * tree.size_h;
        let overall_present_size =
            tree.presents
                .iter()
                .enumerate()
                .fold(0, |acc, (present_id, num_of_presents)| {
                    acc + presents[present_id].size() * num_of_presents
                });
        if overall_present_size > available_size {
            layout_obviously_too_small += 1;
        }
    }
    trees.len() as u64 - layout_obviously_too_small as u64
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = include_str!("example.txt");

    #[test]
    fn example_part_one() {
        assert_eq!(part_one(EXAMPLE), 2);
    }
}

fn main() {
    const INPUT: &str = include_str!("input.txt");
    println!("{} part one: {}", env!("CARGO_PKG_NAME"), part_one(INPUT));
}
