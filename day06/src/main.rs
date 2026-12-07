use std::collections::VecDeque;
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

const MAX_CONNECTIONS: usize = 3000;

fn undirected_graph(connections: Vec<(usize, Vec<usize>)>, max_connections: usize) -> Vec<Vec<usize>> {
    let mut result: Vec<Vec<usize>> = vec![vec![];max_connections];
    for (node, nodes) in connections {
        for dest in nodes {
            result[node].push(dest);
            result[dest].push(node);
        }
    };
    result
}

fn find_center(graph: Vec<Vec<usize>>, max_connections: usize) -> usize {
    let mut set: Vec<bool> = vec![false;max_connections];
    let mut queue: VecDeque<usize> = VecDeque::new();
    let mut last: usize = 0;
    for (index, nodes) in graph.iter().enumerate() {
        if nodes.len() == 2 {
            queue.push_back(index);
        }
    };
    while let Some(node) = queue.pop_front() {
        set[node] = true;
        last = node;
        for dest in graph[node].iter() {
            if ! set[*dest] {
                queue.push_back(*dest);
                set[*dest] = true;
            }
        }
    }
    last
}
fn main() {
    let connections = read_puzzle_input("testdata/sample.txt");
    let graph = undirected_graph(connections, 10);
    for (i, nodes) in graph.iter().enumerate() {
        println!("{}:{:?}", i, nodes)
    }
    println!("{}", find_center(graph, 10));
    let connections = read_puzzle_input("testdata/input.txt");
    let graph = undirected_graph(connections, MAX_CONNECTIONS);
    for (i, nodes) in graph.iter().enumerate() {
        println!("{}:{:?}", i, nodes)
    }
    println!("{}", find_center(graph, MAX_CONNECTIONS));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_center_part_1() {
    let connections = read_puzzle_input("testdata/input.txt");
    let graph = undirected_graph(connections, MAX_CONNECTIONS);
    assert_eq!(1631, find_center(graph, MAX_CONNECTIONS));
    }
}
