use std::{
    collections::HashMap,
    fs::File,
    io::{prelude::*, BufReader},
    path::Path,
};
use std::ops::Index;

fn lines_from_file(filename: impl AsRef<Path>) -> Vec<String> {
    let file = File::open(filename).expect("no such file");
    let buf = BufReader::new(file);
    buf.lines()
        .map(|l| l.expect("Could not parse line"))
        .collect()
}

fn main() -> Result<(), std::num::ParseIntError> {
    let file_path = "input.txt";
    println!("In file {}", file_path);

    let contents = lines_from_file(file_path);

    let mut graph: Graph = Graph{ nodes: HashMap::new() };

    for line in contents {
        if let (node, connections) = line.split_once( "-").unwrap()
        {
            let node_val = node.parse::<i32>()?;
            let connection_values : Vec<i32> = connections.split( "," ).collect::<Vec<&str>>().iter().map(|s| s.parse::<i32>().unwrap() ).collect();

            graph.add_connection( node_val, connection_values);
        }
    }

    println!("Total nodes: {}", graph.nodes.len());

    let middle_value = find_middle( graph );

    println!("Number in middle: {:?}", middle_value);
    Ok(())
}

#[derive(Debug, Clone)]
struct Graph {
    nodes: HashMap<i32, Vec<i32>>,
}

impl Graph {
    fn remove_nodes(&mut self, nodes_to_remove: Vec<i32>) {
        for node in nodes_to_remove {
            self.nodes.remove(&node);

            for connections in self.nodes.values_mut() {
                connections.retain(|&c| c != node);
            }
        }
    }
}

impl Graph {

    fn add_connection(&mut self, n : i32, connections : Vec<i32>) {
        self.nodes.entry(n).or_default().extend(connections.clone());
        for connection in connections.iter() {
            self.nodes.entry(*connection).or_default().push(n);
        }
    }

    fn get_nodes_with_N_neighbors( &self, n: i32 ) -> Vec<i32> {
        let mut result : Vec<i32> = vec![];

        for (node, connections) in self.nodes.iter() {
            if connections.len() == n as usize
            {
                result.push(*node);
            }
        }

        return result;
    }
}

fn find_middle(mut graph: Graph) -> i32 {
    while( true )
    {
        let num_nodes_remaining = graph.nodes.len();
        if( num_nodes_remaining == 1 )
        {
            break;
        }

        {
            let nodes_to_remove = graph.get_nodes_with_N_neighbors(1);
            graph.remove_nodes(nodes_to_remove);
        }
        {
            let nodes_to_remove = graph.get_nodes_with_N_neighbors(2);
            graph.remove_nodes(nodes_to_remove);
        }
    }

    return *graph.nodes.keys().next().unwrap();
}