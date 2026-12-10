use std::collections::HashMap;
use std::collections::HashSet;
use std::fs;
type Coords = (i32, i32);
type Thing = String;

#[derive(Clone, Debug, PartialEq)]
enum Location {
    Absolute(Coords),
    Relative((Coords, Thing)),
    Between((Thing, Thing)),
    Extends((Thing, Thing)),
}

impl Location {
    fn is_between(&self) -> bool {
        match self {
            Location::Between(_) => true,
            _ => false,
        }
    }
    fn pretty_print(&self) -> String {
        match self {
            Location::Absolute((x0, y0)) => format!(" is at ({},{})", x0, y0),
            Location::Relative(((dx, dy), other)) => format!(" is ({},{}) from {}", dx, dy, other),
            Location::Between((start, end)) => format!(" is between {} and {}", start, end),
            Location::Extends((mid, end)) => format!(" extends {} and {}", mid, end),
        }
    }
}

fn read_puzzle_input(path: &str) -> HashMap<String, Location> {
    let mut map = HashMap::new();
    let contents = fs::read_to_string(path).expect(&format!("can't read file {}", path));
    let pairs: Vec<(String, Location)> = contents
        .lines()
        .map(|line| line.trim())
        .map(|line| parse_location(line))
        .collect();
    map = pairs.clone().into_iter().collect();
    let betweens = pairs
        .iter()
        .filter(|(thing, location)| location.is_between());
    for (thing, location) in betweens {
        let Location::Between((start, end)) = location else {
            panic!()
        };
        let mut key = start.to_string();
        key.push('?');
        map.insert(key, Location::Extends((thing.to_string(), end.to_string())));
        let mut key = end.to_string();
        key.push('?');
        map.insert(
            key,
            Location::Extends((thing.to_string(), start.to_string())),
        );
    }
    map.clone()
}

fn parse_location(line: &str) -> (Thing, Location) {
    let words: Vec<&str> = line.split_whitespace().collect();
    let thing = words[0];
    if words[2] == "at" {
        let coords_word = words[3];
        let (left, right) = coords_word.split_once(',').expect("missing comma");
        let x = left.trim().parse().expect("illegal number");
        let y = right.trim().parse().expect("illegal number");
        let coords = (x, y);
        (thing.to_string(), Location::Absolute(coords))
    } else if words[3] == "from" {
        let coords_word = words[2];
        let other_thing = words[4];
        let (left, right) = coords_word.split_once(',').expect("missing comma");
        let x = left.trim().parse().expect("illegal number");
        let y = right.trim().parse().expect("illegal number");
        let coords = (x, y);
        (
            thing.to_string(),
            Location::Relative((coords, String::from(other_thing))),
        )
    } else {
        let first_thing = words[3];
        let other_thing = words[5];
        (
            thing.to_string(),
            Location::Between((first_thing.to_string(), other_thing.to_string())),
        )
    }
}

fn look_for_thing(
    thing: &str,
    map: &HashMap<Thing, Location>,
    memo: &mut HashSet<Thing>,
) -> Location {
    if memo.contains(thing) {
        panic!("cycle with {}", thing);
    };
    if let Some(location) = map.get(thing) {
        memo.insert(thing.to_string());
        println!("lookup {} : {}", &thing, &location.pretty_print());
        match location {
            Location::Absolute(coords) => location.clone(),
            Location::Relative((ditance, other_thing)) => {
                let Location::Absolute(coords) = look_for_thing(other_thing, map, memo) else {
                    panic!()
                };
                Location::Absolute((coords.0 + ditance.0, coords.1 + ditance.1))
            }
            Location::Between((first, second)) => {
                let Location::Absolute((x0, y0)) = look_for_thing(first, map, memo) else {
                    panic!()
                };
                let Location::Absolute((x1, y1)) = look_for_thing(second, map, memo) else {
                    panic!()
                };
                let coords = ((x0 + x1) / 2, (y0 + y1) / 2);
                Location::Absolute(coords)
            }
            Location::Extends((middle, end)) => {
                panic!("don't know how to find: {}", thing)
            }
        }
    } else {
        let mut extended_key: String = thing.to_string();
        extended_key.push('?');
        if let Some(location) = map.get(&extended_key) {
            let Location::Extends((mid, end)) = location else {
                panic!()
            };
            let loc_mid = look_for_thing(&mid, map, memo);
            let loc_end = look_for_thing(&end, map, memo);
            println!("to solve: {},{}", mid, end);
            dbg!(&loc_mid);
            dbg!(&loc_end);
        }
        todo!();
    }
}

fn pretty_print(map: &HashMap<Thing, Location>) {
    for (key, location) in map.iter() {
        let line = location.pretty_print();
        println!("{} {}", key, line);
    }
}

fn main() {
    // let locations = read_puzzle_input("testdata/sample.txt");
    let locations = read_puzzle_input("testdata/input.txt");
    let mut memo = HashSet::new();
    println!("X is at {:?}", look_for_thing("X", &locations, &mut memo));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsing_an_absolute_location_for_a_thing() {
        let line = "CSC is at 16393,16955";
        let (thing, location) = parse_location(line);
        assert_eq!(String::from("CSC"), thing);
        assert_eq!(Location::Absolute((16393, 16955)), location);
    }
    #[test]
    fn parsing_a_relative_location_for_a_thing() {
        let line = "SVCH is -127,+34 from TDC";
        let (thing, location) = parse_location(line);
        assert_eq!(String::from("SVCH"), thing);
        assert_eq!(
            Location::Relative(((-127, 34), String::from("TDC"))),
            location
        );
    }
    #[test]
    fn parsing_a_location_between_two_things() {
        let line = "MQGPS is between VGS and VVBKQQ";
        let (thing, location) = parse_location(line);
        assert_eq!(String::from("MQGPS"), thing);
        assert_eq!(
            Location::Between((String::from("VGS"), String::from("VVBKQQ"))),
            location
        );
    }
    #[test]
    fn findind_location_of_SHOVEL_for_sample() {
        let locations = read_puzzle_input("testdata/sample.txt");
        assert_eq!(
            Location::Absolute((10185, 13797)),
            look_for_thing("SHOVEL", &locations)
        );
    }
    #[test]
    fn findind_location_of_SHOVEL_for_input() {
        let locations = read_puzzle_input("testdata/input.txt");
        assert_eq!(
            Location::Absolute((16372, 16681)),
            look_for_thing("SHOVEL", &locations)
        );
    }
}
