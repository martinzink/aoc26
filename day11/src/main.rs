use petgraph::Graph;
use petgraph::visit::EdgeRef;
use std::collections::HashMap;
use std::hash::RandomState;

struct ServerRack {
    graph: Graph<String, ()>,
    node_ids: HashMap<String, petgraph::graph::NodeIndex>,
}

impl ServerRack {
    fn parse(input: &str) -> ServerRack {
        let mut node_ids = HashMap::new();
        let node_strs = input
            .lines()
            .map(|line| line.split_once(": ").unwrap().0.to_string())
            .collect::<Vec<String>>();

        let mut graph: Graph<String, ()> = Graph::new();
        node_ids.insert("out".to_string(), graph.add_node("out".to_string()));
        for node in node_strs {
            node_ids.insert(node.clone(), graph.add_node(node));
        }
        input.lines().for_each(|line| {
            let (node, targets) = line.split_once(": ").unwrap();
            let node_id = node_ids.get(node).unwrap();
            targets.split(" ").for_each(|target| {
                let target_id = node_ids.get(target).unwrap();
                graph.add_edge(*node_id, *target_id, ());
            })
        });

        ServerRack { graph, node_ids }
    }

    fn get_node(&self, node_id: &str) -> &petgraph::graph::NodeIndex {
        self.node_ids.get(node_id).unwrap()
    }
}

fn part_one(input: &str) -> u64 {
    let server_rack = ServerRack::parse(input);
    let paths = petgraph::algo::all_simple_paths::<Vec<_>, _, RandomState>(
        &server_rack.graph,
        *server_rack.node_ids.get("you").unwrap(),
        *server_rack.node_ids.get("out").unwrap(),
        0,
        None,
    )
    .collect::<Vec<_>>();
    paths.len() as u64
}

fn ways_from(server: &ServerRack, from: &str) -> HashMap<petgraph::graph::NodeIndex, u64> {
    let mut ways: HashMap<petgraph::graph::NodeIndex, u64> = HashMap::new();
    ways.insert(*server.get_node(from), 1);

    let toposorted = petgraph::algo::toposort(&server.graph, None).unwrap();

    for nx in toposorted
        .iter()
        .skip_while(|n| *n != server.get_node(from))
    {
        let ways_to_here = *ways.get(&nx).unwrap_or(&0);
        for edge in server.graph.edges(*nx) {
            *ways.entry(edge.target()).or_insert(0) += ways_to_here;
        }
    }
    ways
}

fn part_two(input: &str) -> u64 {
    let server_rack = ServerRack::parse(input);
    let ways_from_svr = ways_from(&server_rack, "svr");
    let ways_from_fft = ways_from(&server_rack, "fft");
    let ways_from_dac = ways_from(&server_rack, "dac");
    ways_from_svr.get(server_rack.get_node("fft")).unwrap()
        * ways_from_fft.get(server_rack.get_node("dac")).unwrap()
        * ways_from_dac.get(server_rack.get_node("out")).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = include_str!("example.txt");
    const EXAMPLE_2: &str = include_str!("example_2.txt");

    #[test]
    fn example_part_one() {
        assert_eq!(part_one(EXAMPLE), 5);
    }

    #[test]
    fn example_part_two() {
        assert_eq!(part_two(EXAMPLE_2), 2);
    }
}

fn main() {
    const INPUT: &str = include_str!("input.txt");
    println!("{} part one: {}", env!("CARGO_PKG_NAME"), part_one(INPUT));
    println!("{} part two: {}", env!("CARGO_PKG_NAME"), part_two(INPUT));
}
