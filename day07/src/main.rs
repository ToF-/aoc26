use std::collections::HashMap;
use std::fs;
type Coords = (i32, i32);
type Thing = String;

#[derive(Clone, Debug, PartialEq)]
enum Location {
    Absolute(Coords),
    Relative((Coords, Thing)),
    Between((Thing, Thing)),
}

fn read_puzzle_input(path: &str) -> HashMap<String, Location> {
    let contents = fs::read_to_string(path).expect(&format!("can't read file {}", path));
    let pairs: Vec<(String, Location)> = contents
        .lines()
        .map(|line| line.trim())
        .map(|line| parse_location(line))
        .collect();
    pairs.into_iter().collect()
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

fn look_for_thing(thing: &str, map: &HashMap<Thing, Location>) -> Location {
    if let Some(location) = map.get(thing) {
        match location {
            Location::Absolute(coords) => location.clone(),
            Location::Relative((ditance, other_thing)) => {
                let Location::Absolute(coords) = look_for_thing(other_thing, map) else { panic!() };
                Location::Absolute((coords.0 + ditance.0, coords.1 + ditance.1))
            }
            Location::Between((first, second)) => {
                let Location::Absolute((x0, y0)) = look_for_thing(first, map) else { panic!() };
                let Location::Absolute((x1, y1)) = look_for_thing(second, map) else { panic!() };
                let coords = ((x0 + x1) / 2, (y0 + y1) / 2);
                Location::Absolute(coords)
            },
        }
    } else {
        panic!("can't even find {}", thing)
    }
}
fn main() {
    let locations = read_puzzle_input("testdata/input.txt");
    println!("SHOVEL is at {:?}", look_for_thing("SHOVEL", &locations));
    println!("X is at {:?}", look_for_thing("X", &locations));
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
        assert_eq!(Location::Absolute((10185, 13797)), look_for_thing("SHOVEL", &locations));
    }
    #[test]
    fn findind_location_of_SHOVEL_for_input() {
        let locations = read_puzzle_input("testdata/input.txt");
        assert_eq!(Location::Absolute((16372, 16681)), look_for_thing("SHOVEL", &locations));
    }
}
