use std::collections::HashMap;
use std::collections::HashSet;
use std::fs;
type Coords = (f64, f64);
type Thing = String;

fn parse_coords(s: &str) -> Coords {
    let (x, y) = s.split_once(',').expect("missing comma");
    let x = x.trim().parse().unwrap();
    let y = y.trim().parse().unwrap();
    (x, y)
}

#[derive(Clone, Debug, PartialEq)]
struct Term {
    name: String,
    coeff: f64,
}

impl Term {
    fn new(s: &str, coeff: f64) -> Self {
        Self {
            name: s.to_string(),
            coeff,
    }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Equation {
    terms: Vec<Term>,
    right_hand_side: Coords,
}

impl Equation {
    fn from(s: &str) -> Self {
        let words: Vec<&str> = s.split_whitespace().collect();
        match words[..] {
            [term, "is", "at", coords] => Self {
                terms: vec![Term::new(term, 1.0)],
                right_hand_side: parse_coords(coords),
            },
            [term, "is", coords, "from", other] => Self {
                terms: vec![Term::new(term, 1.0),Term::new(other, -1.0)] ,
                right_hand_side: parse_coords(coords),
            },
            [term, "is", "between", start, "and", end] => Self {
                terms: vec![
                    Term::new(term, 2.0),
                    Term::new(start,  -1.0),
                    Term::new(end, -1.0),
                ],
                right_hand_side: (0.0, 0.0),
            },
            _ => todo!(),
        }
    }
    fn is_solved(&self) -> bool {
        self.terms.len() == 1
    }
}

#[derive(Clone, Debug)]
struct System {
    equations: HashMap<String, Equation>,
}

impl System {
    fn from(s: &str) -> Self {
        let equations: Vec<Equation> = s
            .lines()
            .map(|line| line.trim())
            .map(|line| Equation::from(&line))
            .collect();
        Self {
            equations: equations
                .into_iter()
                .map(|eq| (eq.terms[0].name.clone(), eq))
                .collect(),
        }
    }
}

fn read_puzzle_input(path: &str) -> System {
    let contents = fs::read_to_string(path).expect(&format!("can't read file {}", path));
    System::from(&contents)
}

fn main() {
    let equations = read_puzzle_input("testdata/sample.txt");
    println!("{:?}", &equations)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsing_an_absolute_location_for_a_thing() {
        let line = "CSC is at 16393,16955";
        let equation = Equation::from(line);
        assert_eq!(Some(1.0), equation.terms.get("CSC").copied());
        assert_eq!((16393.0, 16955.0), equation.right_hand_side);
    }
    #[test]
    fn parsing_a_relative_location_for_a_thing() {
        let line = "SVCH is -127,+34 from TDC";
        let equation = Equation::from(line);
        assert_eq!(Some(1.0), equation.terms.get("SVCH").copied());
        assert_eq!(Some(-1.0), equation.terms.get("TDC").copied());
        assert_eq!((-127.0, 34.0), equation.right_hand_side);
    }
    #[test]
    fn parsing_a_location_between_two_things() {
        let line = "MQGPS is between VGS and VVBKQQ";
        let equation = Equation::from(line);
        assert_eq!(Some(-1.0), equation.terms.get("VGS").copied());
        assert_eq!(Some(-1.0), equation.terms.get("VVBKQQ").copied());
        assert_eq!(Some(2.0), equation.terms.get("MQGPS").copied());
        assert_eq!((0.0, 0.0), equation.right_hand_side);
    }
}
