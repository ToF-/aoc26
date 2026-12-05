use std::collections::HashMap;
use std::fs;


fn color_to_i32(color: char) -> i32 {
    match color {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("incorrect color")
    }
}

const COLOR_MAX: i32 = 6;

fn distance(origin: i32, destination: i32) -> i32 {
    let relative_distance = destination - origin;
    if relative_distance > 0 {
        relative_distance
    } else {
        COLOR_MAX + relative_distance
    }
}

fn total_distance_for_program(program: &str) -> i32 {
    let mut total = 0;
    let mut position = color_to_i32('r');
    for target in program.chars() {
        let destination = color_to_i32(target);
        let distance = distance(position % COLOR_MAX, destination);
        position += distance;
        total += distance;
    };
    total
}

fn total_distance_for_rearranged_program(program: &str) -> i32 {
    let mut rearranged: HashMap<i32, usize> = HashMap::new();
    let mut target_nb = 0;
    for target in program.chars() {
        let color_value = color_to_i32(target);
        rearranged.entry(color_value)
            .and_modify(|count| *count += 1)
            .or_insert(1);
        target_nb += 1;
        };
    let mut total = 0;
    let mut position = color_to_i32('r');
    while target_nb > 0 {
        let mut best_value: i32 = 0;
        let mut best_distance: i32 = 0;
        for value in 0..COLOR_MAX {
            if let Some(count) = rearranged.get(&value) 
                && *count > 0 {
                    let destination = value;
                    let distance = distance(position % COLOR_MAX, destination);
                    if distance > best_distance {
                        best_distance = distance;
                        best_value = value;
                    }
            }
        };
        position += best_distance;
        total += best_distance;
        rearranged.entry(best_value)
            .and_modify(|count| *count -= 1);
        target_nb -= 1;
    }
    total
}
fn read_puzzle_input(path: &str) -> String {
    let contents = fs::read_to_string(path)
        .expect(&format!("can't read file {}", path));
    contents.trim().to_string()
}

fn main() {
    let program = read_puzzle_input("testdata/input.txt");
    println!("total distance for program {}: {}", &program, total_distance_for_program(&program));
    println!("total distance for rearranged program {}: {}", &program, total_distance_for_rearranged_program(&program));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn some_sample_tests() {
        assert_eq!(16, total_distance_for_program("obbvb"));
        assert_eq!(11, total_distance_for_program("roygbv"));
        assert_eq!(30, total_distance_for_program("vbgyor"));
        assert_eq!(35, total_distance_for_program("vvvvvv"));
        assert_eq!(32, total_distance_for_rearranged_program("rybryb"));
        assert_eq!(33, total_distance_for_rearranged_program("vrvbgv"));
        assert_eq!(55, total_distance_for_rearranged_program("groovyyoyo"));
        assert_eq!(103, total_distance_for_rearranged_program("roygbvroygbvroygbv"));
    }
}

