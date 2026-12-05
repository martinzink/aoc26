use std::collections::HashSet;

fn safety(val: u32) -> Option<u32> {
    if val > 9999 { None } else { Some(val) }
}

enum Btn {
    Append(u32),
    Multiple(u32),
    Div(u32),
    Replace(u32, u32),
    Backspace,
    Octal,
}

fn digits(value: u32) -> Vec<u32> {
    value
        .to_string()
        .chars()
        .map(|d| d.to_digit(10).unwrap())
        .collect()
}

impl Btn {
    fn new(s: &str) -> Btn {
        if s.len() == 1 {
            Btn::Append(s.parse().unwrap())
        } else if let Some((_, v)) = s.split_once('*') {
            Btn::Multiple(v.parse().unwrap())
        } else if let Some((_, v)) = s.split_once('/') {
            Btn::Div(v.parse().unwrap())
        } else if let Some((x, y)) = s.split_once("->") {
            Btn::Replace(x.parse().unwrap(), y.parse().unwrap())
        } else if s == "oct" {
            Btn::Octal
        } else if s == "bksp" {
            Btn::Backspace
        } else {
            panic!();
        }
    }

    fn calc(&self, val: u32) -> Option<u32> {
        match self {
            Btn::Append(m) => safety(val * 10 + m),
            Btn::Multiple(x) => safety(val * x),
            Btn::Div(x) => safety(val / x),
            Btn::Replace(f, t) => safety(
                digits(val)
                    .iter_mut()
                    .fold(0, |acc, d| acc * 10 + if d == f { t } else { d }),
            ),
            Btn::Backspace => safety(val / 10),
            Btn::Octal => safety(
                format!("{val:o}")
                    .chars()
                    .map(|d| d.to_digit(8).unwrap())
                    .fold(0, |acc, d| acc * 10 + d),
            ),
        }
    }
}

struct Microwave {
    buttons: Vec<Btn>,
    nodes: HashSet<u32>,
    latest_nodes: HashSet<u32>,
}

impl Microwave {
    fn new(input: &str) -> Self {
        let mut buttons = vec![];
        for button in input.split(' ') {
            buttons.push(Btn::new(&button[1..button.len() - 1]));
        }
        let mut nodes = HashSet::new();
        nodes.insert(0);
        let mut latest_nodes = HashSet::new();
        latest_nodes.insert(0);
        Self {
            buttons,
            nodes,
            latest_nodes,
        }
    }

    fn push(&mut self) -> bool {
        let mut new_nodes = HashSet::new();
        for node in &self.latest_nodes {
            for btn in self.buttons.iter() {
                match btn.calc(*node) {
                    Some(c) => {
                        if !self.nodes.contains(&c) {
                            new_nodes.insert(c);
                            self.nodes.insert(c);
                        }
                    }
                    None => {}
                }
            }
        }
        self.latest_nodes = new_nodes;
        !self.latest_nodes.is_empty()
    }

    fn calc_sum(&mut self) -> u32 {
        self.nodes.iter().fold(0, |acc, node| acc + node)
    }
}

fn part_one(input: &str) -> u32 {
    let mut micro = Microwave::new(input);
    for _ in 0..3 {
        micro.push();
    }
    micro.calc_sum()
}

fn part_two(input: &str) -> u32 {
    let mut micro = Microwave::new(input);
    while micro.push() {}
    micro.calc_sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = include_str!("example.txt");
    #[test]
    fn example_part_one() {
        assert_eq!(part_one(EXAMPLE), 4268);
    }

    #[test]
    fn example_part_two() {
        assert_eq!(part_two(EXAMPLE), 35332647);
    }
}

fn main() {
    const INPUT: &str = include_str!("input.txt");
    println!("{} part one: {}", env!("CARGO_PKG_NAME"), part_one(INPUT));
    println!("{} part two: {}", env!("CARGO_PKG_NAME"), part_two(INPUT));
}
