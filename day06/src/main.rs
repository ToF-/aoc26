use std::fs;
use std::error::Error;

fn parse_line(line: &str) -> (usize, Vec<usize>) {
    let (head, rest) = line
        .trim()
        .split_once('-')
        .ok_or("Missing '-' separator")
        .expect("illegal data");

    let node: usize = head.trim().parse().expect("illegal data");

    let nodes: Vec<usize> = rest
        .split(',')
        .map(|s| s.trim().parse::<usize>().expect("illegal data"))
        .collect::<Vec<usize>>();

    (node, nodes)
}
fn read_puzzle_input(path: &str) -> Vec<(usize, Vec<usize>)> {
    let contents: String = fs::read_to_string(path).expect(&format!("can't read file {}", path));
    contents
        .lines()
        .map(|line| parse_line(&line))
        .collect()
}

const MAX_CONNECTIONS: usize = 1500;
fn undirect_connections(connections: Vec<(usize, Vec<usize>)>, max_connections: usize) -> Vec<Vec<usize>> {
    let mut result: Vec<Vec<usize>> = vec![vec![];max_connections];
    for (node, nodes) in connections {
        for dest in nodes {
            result[node].push(dest);
            result[dest].push(node)
        }
    };
    result.sort_by(|a,b| a.len().cmp(&b.len()));
    result
}


fn main() {
    let connections = read_puzzle_input("testdata/sample.txt");
    let undirect = undirect_connections(connections, 10);
    for (i, nodes) in undirect.iter().enumerate() {
        println!("{}:{:?}", i, nodes)

    }
}
