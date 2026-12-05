use regex::Regex;
use std::collections::HashMap;
use std::ops::BitXor;
use z3::Solver;

#[derive(Debug)]
struct Machine {
    target: u32,
    buttons: Vec<u32>,
}

impl Machine {
    fn parse(input: &str) -> Vec<Self> {
        let re = Regex::new(r"\[(.*)\] (.*) \{").unwrap();
        input
            .lines()
            .map(|line| {
                let captures = re.captures(line).unwrap();
                let mut lights_str = captures[1].replace('#', "1");
                lights_str = lights_str.replace('.', "0");
                let indicator_lights = u32::from_str_radix(&lights_str, 2).unwrap();

                let buttons = captures[2]
                    .split(' ')
                    .map(|b| {
                        b[1..b.len() - 1]
                            .split(',')
                            .map(|n| n.parse::<usize>().unwrap())
                            .collect::<Vec<usize>>()
                    })
                    .map(|button_ones| {
                        let mut button_str = String::new();
                        for i in 0..lights_str.len() {
                            button_str += if button_ones.contains(&i) { "1" } else { "0" };
                        }
                        u32::from_str_radix(&button_str, 2).unwrap()
                    })
                    .collect::<Vec<u32>>();

                Machine {
                    target: indicator_lights,
                    buttons,
                }
            })
            .collect::<Vec<Machine>>()
    }
}

fn part_one(input: &str) -> u64 {
    let machines = Machine::parse(input);
    let mut result = 0;
    for machine in machines.iter() {
        let mut graph: petgraph::graph::UnGraph<u32, ()> =
            petgraph::graph::UnGraph::new_undirected();
        let mut node_ids = HashMap::new();
        let mut new_nodes = HashMap::new();
        let zero = 0;
        node_ids.insert(zero.clone(), graph.add_node(zero));
        for button in &machine.buttons {
            for (state, node_id) in &node_ids {
                let next_state = state.bitxor(button);
                if !node_ids.contains_key(&next_state) {
                    new_nodes.insert(next_state, graph.add_node(next_state));
                }
                let mut new_node_id = node_ids.get(&next_state);
                if new_node_id == None {
                    new_node_id = new_nodes.get(&next_state);
                }
                graph.add_edge(node_id.clone(), new_node_id.unwrap().clone(), ());
            }
            node_ids.extend(new_nodes.drain());
        }
        let target_id = node_ids.get(&machine.target).unwrap();
        let res = petgraph::algo::dijkstra(
            &graph,
            *node_ids.get(&0u32).unwrap(),
            Some(*target_id),
            |_| 1,
        );
        result += res[target_id] as u64;
    }

    result
}

#[derive(Debug)]
struct Machine2 {
    target: Vec<u32>,
    buttons: Vec<Vec<usize>>,
}

impl Machine2 {
    fn parse(input: &str) -> Vec<Self> {
        let re = Regex::new(r"\[(.*)\] (.*) \{(.*)\}").unwrap();
        input
            .lines()
            .map(|line| {
                let captures = re.captures(line).unwrap();

                let buttons = captures[2]
                    .split(' ')
                    .map(|b| {
                        b[1..b.len() - 1]
                            .split(',')
                            .map(|n| n.parse::<usize>().unwrap())
                            .collect::<Vec<usize>>()
                    })
                    .collect::<Vec<Vec<usize>>>();
                let target = captures[3]
                    .split(',')
                    .map(|n| n.parse::<u32>().unwrap())
                    .collect::<Vec<u32>>();

                Machine2 { target, buttons }
            })
            .collect::<Vec<Machine2>>()
    }
}

fn part_two(input: &str) -> u64 {
    let mut result = 0u64;
    let machines = Machine2::parse(input);
    let mut counter = 0;
    for machine in machines.iter() {
        println!("{:?}", counter);
        counter += 1;
        let solver = Solver::new();

        let z3_consts = machine
            .buttons
            .iter()
            .enumerate()
            .map(|(i, _b)| {
                let c = z3::ast::Int::new_const(format!("button_{}", i));
                solver.assert(c.ge(0));
                return c;
            })
            .collect::<Vec<_>>();
        for (i, target) in machine.target.iter().enumerate() {
            let button_ids = machine
                .buttons
                .iter()
                .enumerate()
                .filter(|(_bt_id, toggles)| toggles.contains(&i))
                .map(|(bt_id, _toggles)| &z3_consts[bt_id])
                .collect::<Vec<_>>();
            solver.assert(
                button_ids
                    .iter()
                    .map(|a| *a)
                    .sum::<z3::ast::Int>()
                    .eq(*target),
            );
        }
        let mut min = u64::MAX;
        for solution in solver.solutions(z3_consts, true) {
            let s = solution.iter().map(|a| a.as_u64().unwrap()).sum::<u64>();
            min = min.min(s);
        }
        result += min;
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = include_str!("example.txt");

    #[test]
    fn example_part_one() {
        assert_eq!(part_one(EXAMPLE), 7);
    }

    #[test]
    fn example_part_two() {
        assert_eq!(part_two(EXAMPLE), 33);
    }
}

fn main() {
    const INPUT: &str = include_str!("input.txt");
    println!("{} part one: {}", env!("CARGO_PKG_NAME"), part_one(INPUT));
    println!("{} part two: {}", env!("CARGO_PKG_NAME"), part_two(INPUT));
}
