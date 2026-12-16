use std::fs;

fn lookup(char: &char) -> Result<u16, &'static str> {
    match char {
        'r' => Ok(0),
        'o' => Ok(1),
        'y' => Ok(2),
        'g' => Ok(3),
        'b' => Ok(4),
        'v' => Ok(5),
        _ => Err("No valid char!"),
    }
}

fn count_steps(input: String) -> u16 {
    let mut current_waypoint = 'r';
    let mut step_count = 0;

    for char in input.chars() {
        let new_waypoint = char;
        let a = match lookup(&current_waypoint) {
            Ok(v) => v,
            Err(e) => {
                println!("Lookup error: {e:?}: {current_waypoint:?}");
                continue;
            }
        };
        let b = match lookup(&new_waypoint) {
            Ok(v) => v,
            Err(e) => {
                println!("Lookup error: {e:?}: {new_waypoint:?}");
                continue;
            }
        };

        let steps = if a < b { b - a } else { 6 - a + b };
        step_count += steps;
        current_waypoint = char;
    }
    step_count
}

fn main() {
    // Read each line into Vector and parse into u32 numbers
    let input_file = "input";
    let mut file = fs::read_to_string(input_file).expect("Can't read file to string");
    file = file.trim().to_string();

    println!("Total steps: {}", count_steps(file));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_one() {
        assert_eq!(count_steps("obbvb".to_string()), 16);
    }

    #[test]
    fn example_two() {
        assert_eq!(count_steps("roygbv".to_string()), 11);
    }

    #[test]
    fn example_three() {
        assert_eq!(count_steps("vbgyor".to_string()), 30);
    }

    #[test]
    fn example_four() {
        assert_eq!(count_steps("vvvvvv".to_string()), 35);
    }
}
