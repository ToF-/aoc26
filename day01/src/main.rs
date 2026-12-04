use std::collections::HashMap;
use std::fs;
fn read_puzzle_input(path: &str) -> Vec<i32> {
    let contents = fs::read_to_string(path)
        .expect(&format!("can't read file {}", path));
    contents
        .lines()
        .map(|line| line.trim())
        .map(|line| line.parse::<i32>()
            .expect("incorrect integer format"))
        .collect()
}

fn main() {
    let ids = read_puzzle_input("testdata/input.txt");
    let mut tally: HashMap<i32,usize> = HashMap::new();
    for id in ids.iter() {
        tally.entry(*id) 
            .and_modify(|count| *count += 1)
            .or_insert(1);
    };
    let mut records: Vec<(i32,usize)> = tally.into_iter().collect();
    records.sort_by(| (id_a,count_a), (id_b,count_b) |
        count_b.cmp(&count_a)
    );
    let (a,b,c) = (records[0].0, records[1].0, records[2].0);
    println!("{} * {} * {}  = {}", a, b, c, a*b*c);
}
