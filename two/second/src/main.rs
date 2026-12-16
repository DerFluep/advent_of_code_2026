use std::fs;

fn convert_to_vec(input: String) -> Vec<u8> {
    let mut vec = Vec::new();
    for char in input.chars() {
        match char {
            'r' => vec.push(6),
            'v' => vec.push(5),
            'b' => vec.push(4),
            'g' => vec.push(3),
            'y' => vec.push(2),
            'o' => vec.push(1),
            _ => {}
        }
    }
    vec
}

fn convert_to_string(input: Vec<u8>) -> String {
    let mut string = String::new();
    for num in input.iter() {
        match num {
            6 => string.push('r'),
            5 => string.push('v'),
            4 => string.push('b'),
            3 => string.push('g'),
            2 => string.push('y'),
            1 => string.push('o'),
            _ => {}
        }
    }
    string
}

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

    let mut converted = convert_to_vec(file);
    converted.sort();
    converted.reverse(); // Sort the vector so the numbers with the longest path way are at the
    // beginning
    let final_string = convert_to_string(converted);

    println!("Total steps: {}", count_steps(final_string));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_one() {
        let string = "rybryb".to_string();
        let mut converted = convert_to_vec(string);
        converted.sort();
        converted.reverse();
        let final_string = convert_to_string(converted);

        assert_eq!(count_steps(final_string), 32);
    }

    #[test]
    fn example_two() {
        let string = "vrvbvg".to_string();
        let mut converted = convert_to_vec(string);
        converted.sort();
        converted.reverse();
        let final_string = convert_to_string(converted);

        assert_eq!(count_steps(final_string), 33);
    }

    #[test]
    fn example_three() {
        let string = "groovyyoyo".to_string();
        let mut converted = convert_to_vec(string);
        converted.sort();
        converted.reverse();
        let final_string = convert_to_string(converted);

        assert_eq!(count_steps(final_string), 55);
    }

    #[test]
    fn example_four() {
        let string = "roygbvroygbvroygbv".to_string();
        let mut converted = convert_to_vec(string);
        converted.sort();
        converted.reverse();
        let final_string = convert_to_string(converted);

        assert_eq!(count_steps(final_string), 103);
    }
}
