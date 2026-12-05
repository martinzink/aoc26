use std::collections::HashMap;

fn digits(value: u32) -> Vec<u32> {
    value.to_string().chars().map(|d| d.to_digit(10).unwrap()).collect()
}

fn safety(value: u32, res: u32) -> u32 {
    if res > 9999 {
        value
    } else {
        res
    }
}

fn append(value: u32, x: u32) -> u32 {
    assert!(x < 10);
    value * 10 + x
}

fn multiple(value: u32, x: u32) -> u32 {
    assert!(x < 10);
    value * x
}

fn div(value: u32, x: u32) -> u32 {
    assert!(x < 10);
    value / x
}

fn replace(value: u32, from: u32, to: u32) -> u32 {
    assert!(from <= to);
    digits(value).iter_mut().fold(0, |acc, d| acc*10 + if *d == from { to } else {*d})
}

fn bksp(value: u32) -> u32 {
    value / 10
}

fn oct(value: u32) -> u32 {
   format!("{value:o}").chars().map(|d| d.to_digit(8).unwrap()).fold(0, |acc, d| acc*10 + d)
}

fn parse(input: &str, number_of_pushes: usize) -> u32 {
    //let mut graph = petgraph::Graph::<u32, ()>::new();
    //let mut node_map = HashMap::new();
    //node_map.insert(0, graph.add_node(0));
    let mut latest_nodes = vec![0u32];
    let mut new_nodes = vec![];
    for _ in 0..number_of_pushes {
        for button in input.split(' ') {
            match &button[1..button.len() - 1] {
                "bksp" => {
                    for latest_node in latest_nodes.iter() {
                        new_nodes.push(safety(*latest_node, bksp(*latest_node)));
                    }
                }
                "oct" => {
                    for latest_node in latest_nodes.iter() {
                        new_nodes.push(safety(*latest_node, oct(*latest_node)));
                    }
                }
                btn_str => {
                    if btn_str.len() == 1 {
                        let num = btn_str.parse::<u32>().unwrap();
                        for latest_node in latest_nodes.iter() {
                            new_nodes.push(safety(*latest_node, append(*latest_node, num)));
                        }
                    } else if btn_str.starts_with('*') {
                        let num = btn_str[1..].parse::<u32>().unwrap();
                        for latest_node in latest_nodes.iter() {
                            new_nodes.push(safety(*latest_node, multiple(*latest_node, num)));
                        }
                    } else if btn_str.starts_with('/') {
                        let num = btn_str[1..].parse::<u32>().unwrap();
                        for latest_node in latest_nodes.iter() {
                            new_nodes.push(safety(*latest_node, div(*latest_node, num)));
                        }
                    } else if let Some((x, y)) = btn_str.split_once("->") {
                        for latest_node in latest_nodes.iter() {
                            new_nodes.push(safety(*latest_node, replace(*latest_node, x.parse().unwrap(), y.parse().unwrap())));
                        }
                    } else {
                        panic!("Unexpected button");
                    }
                }
            }
        }
        latest_nodes.clear();
        new_nodes.sort();
        new_nodes.dedup();
        if new_nodes == latest_nodes {
            break;
        }
        latest_nodes = std::mem::take(&mut new_nodes);
        println!("{}", latest_nodes.iter().fold(0, |acc, d| acc + d));

    }
    println!("{:?}", latest_nodes);
    latest_nodes.iter().fold(0, |acc, d| acc + d)

}

fn part_one(input: &str) -> u32 {
    parse(input, 3)
}

fn part_two(input: &str) -> u32 {
    parse(input, 100)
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
        assert_eq!(part_two(EXAMPLE), 0);
    }
}

fn main() {
    const INPUT: &str = include_str!("input.txt");
    println!("{} part one: {}", env!("CARGO_PKG_NAME"), part_one(INPUT));
    println!("{} part two: {}", env!("CARGO_PKG_NAME"), part_two(INPUT));
}
