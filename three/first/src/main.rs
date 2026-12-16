use std::fs::{self};

fn convert_to_grid(input: String) -> Vec<Vec<i32>> {
    let mut grid = Vec::new();

    for line in input.lines() {
        let mut line_converted = Vec::new();
        for char in line.chars() {
            match char {
                '#' => line_converted.push(1),
                '.' => line_converted.push(0),
                _ => {}
            }
        }
        grid.push(line_converted);
    }
    grid
}

fn count_squares(input: Vec<Vec<i32>>) -> i32 {
    let mut counter = 0;

    for y in 0..input.len() - 1 {
        for x in 0..input[0].len() - 1 {
            if input[y][x] == 1 {
                let max_x = input[0].len() - x;
                let max_y = input.len() - y;
                let max_offset = if max_x < max_y { max_x } else { max_y };

                for offset in 1..max_offset {
                    if input[y + offset][x] == 1
                        && input[y][x + offset] == 1
                        && input[y + offset][x + offset] == 1
                    {
                        counter += 1;
                    }
                }
            }
        }
    }
    counter
}

fn main() {
    let input_file = "input";
    let mut file = fs::read_to_string(input_file).expect("Can't read file to string");
    file = file.trim().to_string();

    let grid = convert_to_grid(file);

    println!("Count: {}", count_squares(grid));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one() {
        let string = "#...#
.....
.....
.....
#...#"
            .to_string();
        let grid = convert_to_grid(string);
        assert_eq!(count_squares(grid), 1);
    }

    #[test]
    fn two() {
        let string = "#.###
.##.#
##.##
.#.#.
.##.#"
            .to_string();
        let grid = convert_to_grid(string);
        assert_eq!(count_squares(grid), 1);
    }

    #[test]
    fn three() {
        let string = "#..#
.##.
.##.
#..#"
            .to_string();
        let grid = convert_to_grid(string);
        assert_eq!(count_squares(grid), 2);
    }

    #[test]
    fn four() {
        let string = "#.#.#
.....
#.#.#
.....
#.#.#"
            .to_string();
        let grid = convert_to_grid(string);
        assert_eq!(count_squares(grid), 5);
    }

    #[test]
    fn five() {
        let string = "#####
#####
#####
#####
#####"
            .to_string();
        let grid = convert_to_grid(string);
        assert_eq!(count_squares(grid), 30);
    }
}
