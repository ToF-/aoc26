use std::fs;
use std::collections::HashSet;
use std::collections::HashMap;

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
            [target, "is", coords, "from", relative] => Self::From(target, parse_coords(coords), relative),
            [target, "is", "between", start, "and", end] => Self::Between(target, start, end),
            _ => todo!(),
        }
    }

}

type Puzzle<'a> = Vec<Instruction<'a>>;

struct Equation<'a> {
    terms: HashMap<&'a str,Coeff>,
    right_hand_side: Coords,
}

impl<'a> From<Instruction<'a>> for Equation<'a> {
    fn from(instruction: Instruction<'a>) -> Self {
        let (terms, rhs) = match instruction {
            Instruction::At(target, coords) => (HashMap::from([(target, 1.0)]), coords),
            Instruction::From(target, coords, relative) => (HashMap::from([(target, 1.0),(relative, -1.0)]), coords),
            Instruction::Between(target,start, end) => (HashMap::from([(target, 2.0),(start, -1.0),(end, -1.0)]), (0.0, 0.0)),
        };
        Self {
            terms: terms,
            right_hand_side: rhs,
        }
    }
}

struct System<'a> {
    equations: HashMap<&'a str, Equation<'a>>
}

fn parse_puzzle<'a>(contents: &'a str) -> Puzzle<'a> {
    contents.lines()
    .map(|line| {
        Instruction::from_str(line)
    })
    .collect::<Puzzle>()
        .clone()
}

fn main() {
    // let path = "testdata/input.txt";
    let path = "testdata/sample.txt";
    let contents = fs::read_to_string(path)
        .expect(&format!("can't read fie {}", path));
    let puzzle = parse_puzzle(&contents);
    dbg!(&puzzle);
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsing_an_instruction() {
        assert_eq!(Instruction::At("A", (23.0, -17.0)), Instruction::from_str("A is at 23,-17"));
        assert_eq!(Instruction::At("B", (4807.0, -42.0)), Instruction::from_str("B is at 4807,-42"));
        assert_eq!(Instruction::From("C",(10.0,15.0),"D"), Instruction::from_str("C is 10,15 from D"));
        assert_eq!(Instruction::Between("E","F","G"), Instruction::from_str("E is between F and G"));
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

