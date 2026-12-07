use std::collections::HashSet;
use std::collections::VecDeque;
type Value = usize;

fn change_digit_stop_at_zero(value: Value, from: Value, to: Value) -> Value {
    if value > 0 {
        let mut digit = value % 10;
        let mut rest = change_digit_stop_at_zero(value / 10, from, to);
        if digit == from {
            digit = to
        };
        rest * 10 + digit
    } else {
        value
    }
}
fn change_digit(value: Value, from: Value, to: Value) -> Value {
    let mut digit = value % 10;
    let rest = change_digit_stop_at_zero(value / 10, from, to);
    if digit == from {
        digit = to
    };
    rest * 10 + digit
}

// 123 -> 3
//  15 -> 7
//   1 -> 1
fn convert_octal(value: Value) -> Value {
    if value > 0 {
        let digit = value % 8;
        let rest = convert_octal(value / 8);
        rest * 10 + digit
    } else {
        0
    }
}

fn press(button: usize, value: Value) -> Value {
    match button {
        0 => value / 3,
        1 => value * 10 + 7,
        2 => value * 9,
        3 => change_digit(value, 0, 1),
        4 => value * 10 + 9,
        5 => value * 6,
        6 => value / 10,
        7 => change_digit(value, 1, 9),
        8 => convert_octal(value),
        _ => panic!("illegal button"),
    }
}

fn press_combo(buttons: &Vec<usize>) -> Value {
    let mut value: Value = 0;
    for button in buttons.iter() {
        value = press(*button, value)
    }
    value
}
fn label(button: usize) -> String {
    let label = match button {
        0 => "[/3]",
        1 => "[7]",
        2 => "[*9]",
        3 => "[0->1]",
        4 => "[9]",
        5 => "[*6]",
        6 => "[bksp]",
        7 => "[1->9]",
        8 => "[oct]",
        _ => panic!("illegal button"),
    };
    label.to_string()
}

fn print_combo(combo: &Vec<usize>) -> String {
    let mut result = String::new();
    for button in combo.iter() {
        result.push_str(&label(*button))
    }
    result
}
const MAX_BUTTON: usize = 9;

fn sum_obtainable_numbers(limit: Value, max_op: usize) -> Value {
    let mut numbers: HashSet<Value> = HashSet::new();
    let mut queue: VecDeque<(Value, usize)> = VecDeque::new();
    queue.push_back((0, 0));
    while let Some((n, nb_op)) = queue.pop_front() {
        if nb_op < max_op {
            for button in 0..MAX_BUTTON {
                let m = press(button, n);
                if m != n && !numbers.contains(&m) && m < limit {
                    println!("{} {} [{}] → {}", n, label(button), nb_op + 1, m);
                    queue.push_back((m, nb_op + 1));
                    let _ = numbers.insert(m);
                }
            }
        }
    }
    numbers.iter().sum()
}

fn main() {
    println!("{}", sum_obtainable_numbers(1000, 3));
    println!("{}", sum_obtainable_numbers(10000, 100));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changing_digit() {
        assert_eq!(7, change_digit(0, 0, 7));
        assert_eq!(38198, change_digit(34194, 4, 8));
    }

    #[test]
    fn converting_to_octal() {
        assert_eq!(173, convert_octal(123));
        assert_eq!(255, convert_octal(173));
    }

    #[test]
    fn pressing_button() {
        assert_eq!(111, press(0, 333));
        assert_eq!(1117, press(1, 111));
        assert_eq!(999, press(2, 111));
        assert_eq!(4817, press(3, 4807));
        assert_eq!(48079, press(4, 4807));
        assert_eq!(666, press(5, 111));
        assert_eq!(480, press(6, 4807));
        assert_eq!(4897, press(7, 4817));
        assert_eq!(100, press(8, 64));
    }
    #[test]
    fn solving_part_1_puzzle() {
        assert_eq!(23444, sum_obtainable_numbers(1000, 3))
    }
    #[test]
    fn solving_part_2_puzzle() {
        assert_eq!(0, sum_obtainable_numbers(10000, 100))
    }
}
