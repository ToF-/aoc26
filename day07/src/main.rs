use std::collections::HashMap;
use std::collections::HashSet;
use std::f64::EPSILON;
use std::fs;

type Coeff = f64;
type Coords = (f64, f64);

fn parse_coords(s: &str) -> Coords {
    let (x, y) = s.split_once(',').expect("incorrect coords");
    (x.parse().unwrap(), y.parse().unwrap())
}

#[derive(Clone, Debug, PartialEq)]
enum Instruction<'a> {
    At(&'a str, Coords),
    From(&'a str, Coords, &'a str),
    Between(&'a str, &'a str, &'a str),
}

impl<'a> Instruction<'a> {
    fn from_str(s: &'a str) -> Self {
        let words: Vec<&str> = s.split_whitespace().collect();
        match words[..] {
            [target, "is", "at", coords] => Self::At(target, parse_coords(coords)),
            [target, "is", coords, "from", relative] => {
                Self::From(target, parse_coords(coords), relative)
            }
            [target, "is", "between", start, "and", end] => Self::Between(target, start, end),
            _ => todo!(),
        }
    }
}

type Puzzle<'a> = Vec<Instruction<'a>>;

#[derive(Clone, Debug)]
struct Equation<'a> {
    variable: &'a str,
    terms: HashMap<&'a str, Coeff>,
    right_hand_side: Coords,
}

impl<'a> Equation<'a> {
    fn is_solved(&self) -> bool {
        self.terms.len() == 1
    }

    fn eliminate(&mut self, solver: Equation<'a>) {
        let pivot = solver.variable;
        let coeff_pivot = solver.terms.get(pivot).unwrap();
        if let Some(coeff) = self.terms.get(pivot) {
            let factor = coeff / coeff_pivot;
            println!(
                "\telim : {:?} …\t with factor: {}",
                self.pretty_print(),
                factor
            );
            for (name, coeff) in solver.terms {
                *self.terms.entry(name).or_insert(0.0) -= factor * coeff;
            }
            self.right_hand_side.0 -= factor * solver.right_hand_side.0;
            self.right_hand_side.1 -= factor * solver.right_hand_side.1;
            self.terms.remove(pivot);
            self.terms.retain(|_, c| c.abs() > EPSILON);
            if self.terms.len() == 1
                && let Some((_,coeff)) = self.terms.iter().next()
                && *coeff > 1.0
            {
                self.right_hand_side.0 -= solver.right_hand_side.0 / *coeff;
                self.right_hand_side.1 -= solver.right_hand_side.1 / *coeff;
            }
            println!("\tinto : {:?} ", self.pretty_print());
        }
    }
    fn pretty_print(&self) -> String {
        let mut result: String = format!("{} : ", self.variable);
        for (name, coeff) in self.terms.clone() {
            result.push_str(&format!("  {} {}  ", coeff, name))
        }
        result.push_str(&format!("{:?}", self.right_hand_side));
        result
    }
}

impl<'a> From<&Instruction<'a>> for Equation<'a> {
    fn from(instruction: &Instruction<'a>) -> Self {
        let (target, terms, rhs) = match *instruction {
            Instruction::At(target, coords) => (target, HashMap::from([(target, 1.0)]), coords),
            Instruction::From(target, coords, relative) => (
                target,
                HashMap::from([(target, 1.0), (relative, -1.0)]),
                coords,
            ),
            Instruction::Between(target, start, end) => (
                target,
                HashMap::from([(target, 2.0), (start, -1.0), (end, -1.0)]),
                (0.0, 0.0),
            ),
        };
        Self {
            variable: target,
            terms: terms,
            right_hand_side: rhs,
        }
    }
}

struct System<'a> {
    solved: HashMap<&'a str, Equation<'a>>,
}

fn parse_puzzle<'a>(contents: &'a str) -> Puzzle<'a> {
    contents
        .lines()
        .map(Instruction::from_str)
        .collect::<Puzzle>()
        .clone()
}

fn solve<'a>(puzzle: &'a Puzzle) -> System<'a> {
    let mut solved_equations: HashMap<&'a str, Equation<'a>> = HashMap::new();
    let mut equations: Vec<Equation> = Vec::new();
    for instruction in puzzle.iter() {
        let equation = Equation::from(instruction);
        if equation.is_solved() {
            solved_equations.insert(equation.variable, equation.clone());
        };
        equations.push(equation);
    }
    let mut solving = true;
    let mut count = 0;
    while solving && count < 4 {
        solving = false;
        count += 1;
        println!("ROUND {}", count);
        let mut s = String::from("SOLVERS:");
        for solver in solved_equations.clone().values() {
            s.push_str(&format!("{} ", solver.variable));
        }
        println!("{}", s);
        for solver in solved_equations.clone().values() {
            println!("solver: {:?}", &solver.pretty_print());
            for (index, mut eq) in equations.iter_mut().enumerate() {
                if !eq.is_solved() {
                    solving = true;
                    let mut equation = eq.clone();
                    eq.eliminate(solver.clone());
                    if eq.is_solved() {
                        solved_equations.insert(eq.variable, equation);
                    }
                }
            }
        }
    }
    System {
        solved: solved_equations,
    }
}

fn main() {
    // let path = "testdata/input.txt";
    let path = "testdata/sample.txt";
    let contents = fs::read_to_string(path).expect(&format!("can't read file {}", path));
    let puzzle = parse_puzzle(&contents);
    let system = solve(&puzzle);
    println!("{:?}", system.solved);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsing_an_instruction() {
        assert_eq!(
            Instruction::At("A", (23.0, -17.0)),
            Instruction::from_str("A is at 23,-17")
        );
        assert_eq!(
            Instruction::At("B", (4807.0, -42.0)),
            Instruction::from_str("B is at 4807,-42")
        );
        assert_eq!(
            Instruction::From("C", (10.0, 15.0), "D"),
            Instruction::from_str("C is 10,15 from D")
        );
        assert_eq!(
            Instruction::Between("E", "F", "G"),
            Instruction::from_str("E is between F and G")
        );
    }
    #[test]
    fn equation_from_instruction() {
        let equation = Equation::from(Instruction::from_str("A is at 23,-17"));
        assert_eq!(1, equation.terms.len());
        assert_eq!(1.0, *equation.terms.get("A").unwrap());
        assert_eq!((23.0, -17.0), equation.right_hand_side);

        let equation = Equation::from(Instruction::from_str("C is 10,15 from D"));
        assert_eq!(2, equation.terms.len());
        assert_eq!(1.0, *equation.terms.get("C").unwrap());
        assert_eq!(-1.0, *equation.terms.get("D").unwrap());
        assert_eq!((10.0, 15.0), equation.right_hand_side);

        let equation = Equation::from(Instruction::from_str("E is between F and G"));
        assert_eq!(3, equation.terms.len());
        assert_eq!(2.0, *equation.terms.get("E").unwrap());
        assert_eq!(-1.0, *equation.terms.get("F").unwrap());
        assert_eq!(-1.0, *equation.terms.get("G").unwrap());
        assert_eq!((0.0, 0.0), equation.right_hand_side);
    }
}
