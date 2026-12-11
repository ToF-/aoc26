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

const EPSILON: f64 = 0.0000001;

fn add_coords(coords: Coords, other: Coords) -> Coords {
    let mut x = coords.0 + other.0;
    if x.abs() < EPSILON {
        x = 0.0
    };
    let mut y = coords.1 + other.1;
    if y.abs() < EPSILON {
        y = 0.0
    };
    (x, y)
}

fn divide_coords(coords: Coords, coeff: f64) -> Coords {
    (coords.0 / coeff, coords.1 / coeff)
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
    fn value(&self, coords: Coords) -> Coords {
        let (x, y) = coords;
        (x * self.coeff, y * self.coeff)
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
                terms: vec![Term::new(term, 1.0), Term::new(other, -1.0)],
                right_hand_side: parse_coords(coords),
            },
            [term, "is", "between", start, "and", end] => Self {
                terms: vec![
                    Term::new(term, 2.0),
                    Term::new(start, -1.0),
                    Term::new(end, -1.0),
                ],
                right_hand_side: (0.0, 0.0),
            },
            _ => todo!(),
        }
    }
    fn is_solved(&self) -> bool {
        self.terms.len() == 1 && self.terms[0].coeff == 1.0
    }
    fn value(&self) -> Coords {
        self.terms[0].value(self.right_hand_side)
    }

    fn pretty_print(&self) -> String {
        let mut result: String = String::new();
        for term in self.terms.clone().into_iter() {
            result.push_str(&format!("{}:{} ", term.name, term.coeff));
        }
        result.push_str(&format!("{:?}", self.right_hand_side));
        result
    }

    fn transpose(&self, number: usize) -> Option<Equation> {
        let mut new_equation = self.clone();
        if self.terms.len() < 3 {
            return None
        }; 
        if number == 1 {
            let temp: &Term = &self.terms[0];
            new_equation.terms[0] = self.terms[1].clone();
            new_equation.terms[1] = temp.clone();
        } else if number == 2 {
            let temp: &Term = &self.terms[0].clone();
            new_equation.terms[0] = self.terms[2].clone();
            new_equation.terms[2] = temp.clone();
        }
        Some(new_equation)
    }

    fn resolve(&mut self, values: &HashMap<String, Coords>) {
        let term = self.terms[0].clone();
        match self.terms.len() {
            1 => {
                if term.coeff > 1.0 {
                    self.right_hand_side = divide_coords(self.right_hand_side, term.coeff);
                    self.terms = vec![Term::new(&term.name, 1.0)];
                    assert!(self.is_solved());
                }
            }
            2 => {
                let other = self.terms[1].clone();
                if let Some(coords) = values.get(&other.name) {
                    let rhs = self.right_hand_side;
                    self.right_hand_side = add_coords(rhs, *coords);
                    self.terms = vec![Term::new(&term.name, term.coeff)];
                };
            }
            3 => {
                let start = self.terms[1].clone();
                let end = self.terms[2].clone();
                if let Some(start_coords) = values.get(&start.name) {
                    let rhs = self.right_hand_side;
                    self.right_hand_side = add_coords(rhs, *start_coords);
                    if let Some(end_coords) = values.get(&end.name) {
                        let rhs = self.right_hand_side;
                        self.right_hand_side = add_coords(rhs, *end_coords);
                        self.right_hand_side = divide_coords(self.right_hand_side, 2.0);
                        self.terms = vec![Term::new(&term.name, 1.0)];
                    } else {
                        self.terms = vec![
                            Term::new(&term.name, term.coeff),
                            Term::new(&end.name, end.coeff),
                        ];
                    }
                } else if let Some(end_coords) = values.get(&end.name) {
                    let rhs = self.right_hand_side;
                    self.right_hand_side = add_coords(rhs, *end_coords);
                    self.terms = vec![
                        Term::new(&term.name, term.coeff),
                        Term::new(&start.name, start.coeff),
                    ];
                }
            }
            _ => {
                panic!()
            }
        }
    }
}

#[derive(Clone, Debug)]
struct System {
    equations: HashMap<String, Equation>,
}

impl System {
    fn from(s: &str) -> Self {
        let mut equations: Vec<Equation> = s
            .lines()
            .map(|line| line.trim())
            .map(|line| Equation::from(&line))
            .collect();
        let mut transpositions = Vec::new();
        for equation in equations.iter() {
            if let Some(new_equation) = equation.transpose(1) {
                transpositions.push(new_equation.clone());
                println!("adding: {}", &new_equation.pretty_print());
            };
            if let Some(new_equation) = equation.transpose(2) {
                transpositions.push(new_equation.clone());
                println!("adding: {}", &new_equation.pretty_print());
            };
        };
        equations.append(&mut transpositions);
        Self {
            equations: equations
                .into_iter()
                .map(|eq| (eq.terms[0].name.clone(), eq))
                .collect(),
        }
    }
    fn values(&self) -> HashMap<String, Coords> {
        let mut map = HashMap::new();
        for (_, equation) in self.equations.clone() {
            if equation.is_solved() {
                map.insert(equation.terms[0].name.clone(), equation.right_hand_side);
            }
        }
        map
    }
    fn solve(&mut self, target: &str) -> Option<Coords> {
        let values = self.values();
        let result = values.get(target);
        if result.is_some() {
            result.copied()
        } else {
            let mut updates: Vec<(String, Equation)> = Vec::new();
            let mut all_solved = true;
            for (name, equation) in self.equations.iter() {
                let mut new_equation = equation.clone();
                new_equation.resolve(&values);
                println!("{}", new_equation.pretty_print());
                updates.push((name.to_string(), new_equation));
            }
            self.equations.extend(updates);
            None
        }
    }

    fn pretty_print(&self) {
        let mut result: String = String::new();
        for (name, equation) in self.equations.iter() {
            println!(
                "{} {} | {}",
                name,
                match equation.is_solved() {
                    true => "√",
                    false => " ",
                },
                equation.pretty_print()
            );
        }
    }
}

fn read_puzzle_input(path: &str) -> System {
    let contents = fs::read_to_string(path).expect(&format!("can't read file {}", path));
    System::from(&contents)
}

fn print_solution_for(target: &str, path: &str) {
    let mut system = read_puzzle_input(path);
    let mut solution_opt: Option<Coords> = None;
    while solution_opt.is_none() {
        solution_opt = system.solve(target);
    }
    println!("{:?}", solution_opt);
}
fn main() {
    print_solution_for("SHOVEL", "testdata/sample.txt");
    // print_solution_for("X", "testdata/input.txt");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsing_an_absolute_location_for_a_thing() {
        let line = "CSC is at 16393,16955";
        let equation = Equation::from(line);
        assert_eq!(
            String::from("CSC:1 (16393.0, 16955.0)"),
            equation.pretty_print()
        );
    }
    #[test]
    fn parsing_a_relative_location_for_a_thing() {
        let line = "SVCH is -127,+34 from TDC";
        let equation = Equation::from(line);
        assert_eq!(
            String::from("SVCH:1 TDC:-1 (-127.0, 34.0)"),
            equation.pretty_print()
        );
    }
    #[test]
    fn parsing_a_location_between_two_things() {
        let line = "MQGPS is between VGS and VVBKQQ";
        let equation = Equation::from(line);
        assert_eq!(
            String::from("MQGPS:2 VGS:-1 VVBKQQ:-1 (0.0, 0.0)"),
            equation.pretty_print()
        );
    }
    #[test]
    fn transposing_a_location_between_two_things() {
        let line = "M is between A and B";
        let equation = Equation::from(line);
        assert_eq!(
            String::from("M:2 A:-1 B:-1 (0.0, 0.0)"),
            equation.pretty_print()
        );
        let new_equation = Equation::transpose(&equation, 1).expect("can't transpose equation");
        assert_eq!(
            String::from("A:-1 M:2 B:-1 (0.0, 0.0)"),
            new_equation.pretty_print()
        );
        let new_equation = Equation::transpose(&equation, 2).expect("can't transpose equation");
        assert_eq!(
            String::from("B:-1 A:-1 M:2 (0.0, 0.0)"),
            new_equation.pretty_print()
        );

    }
    #[test]
    fn solving_a_single_term_with_coeff_greater_than_1() {
        let line = "A is at 4,8";
        let mut equation = Equation::from(line);
        equation.terms[0].coeff = 2.0;
        assert_eq!(String::from("A:2 (4.0, 8.0)"), equation.pretty_print());
        let values: HashMap<String, Coords> = vec![].into_iter().collect();
        equation.resolve(&values);
        assert!(equation.is_solved());
        assert_eq!(String::from("A:1 (2.0, 4.0)"), equation.pretty_print());
    }
    #[test]
    fn solving_a_relative_term() {
        let line = "B is -4,+2 from A";
        let mut equation = Equation::from(line);
        assert_eq!(
            String::from("B:1 A:-1 (-4.0, 2.0)"),
            equation.pretty_print()
        );
        let values: HashMap<String, Coords> =
            vec![(String::from("A"), (2.0, 4.0))].into_iter().collect();
        equation.resolve(&values);
        assert!(equation.is_solved());
        assert_eq!(String::from("B:1 (-2.0, 6.0)"), equation.pretty_print());
    }
    #[test]
    fn solving_a_between_term() {
        let line = "M is between A and B";
        let mut equation = Equation::from(line);
        assert_eq!(
            String::from("M:2 A:-1 B:-1 (0.0, 0.0)"),
            equation.pretty_print()
        );
        let values: HashMap<String, Coords> = vec![
            (String::from("B"), (2.0, 4.0)),
            (String::from("A"), (24.0, 32.0)),
        ]
        .into_iter()
        .collect();
        equation.resolve(&values);
        assert!(equation.is_solved());
        assert_eq!(String::from("M:1 (13.0, 18.0)"), equation.pretty_print());
    }
    #[test]
    fn partially_solving_a_between_term_with_start_missing() {
        let line = "M is between A and B";
        let mut equation = Equation::from(line);
        assert_eq!(
            String::from("M:2 A:-1 B:-1 (0.0, 0.0)"),
            equation.pretty_print()
        );
        let values: HashMap<String, Coords> =
            vec![(String::from("B"), (2.0, 4.0))].into_iter().collect();
        equation.resolve(&values);
        assert!(!equation.is_solved());
        assert_eq!(String::from("M:2 A:-1 (2.0, 4.0)"), equation.pretty_print());
    }
    #[test]
    fn partially_solving_a_between_term_with_end_missing() {
        let line = "M is between A and B";
        let mut equation = Equation::from(line);
        assert_eq!(
            String::from("M:2 A:-1 B:-1 (0.0, 0.0)"),
            equation.pretty_print()
        );
        let values: HashMap<String, Coords> = vec![(String::from("A"), (24.0, 32.0))]
            .into_iter()
            .collect();
        equation.resolve(&values);
        assert_eq!(
            String::from("M:2 B:-1 (24.0, 32.0)"),
            equation.pretty_print()
        );
    }
}
