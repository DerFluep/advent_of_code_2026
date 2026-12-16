use std::fs::{self};

struct Line {
    a: [usize; 2],
    b: [usize; 2],
}

impl Line {
    fn new(a_x: usize, a_y: usize, b_x: usize, b_y: usize) -> Self {
        Line {
            a: [a_x, a_y],
            b: [b_x, b_y],
        }
    }

    fn rotate(&mut self, angle: f32) {
        let radians = angle.to_radians();
        let a_x = self.a[0];
        let a_y = self.a[1];
        let b_x = self.b[0];
        let b_y = self.b[1];

        let x = b_x - a_x;
        let y = b_y - a_y;
        let x1 = x as f32 * radians.cos() - y as f32 * radians.sin();
        let y1 = x as f32 * radians.sin() + y as f32 * radians.cos();

        self.b[0] = x1.abs() as usize + a_x;
        self.b[1] = y1.abs() as usize + a_y;
    }
}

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

fn count_squares(input: &[Vec<i32>]) -> i32 {
    let mut counter = 0;

    for y in 0..input.len() - 1 {
        for x in 0..input[0].len() - 1 {
            if input[y][x] == 1 {
                let max_x = input[0].len() - x;
                let max_y = input.len() - y;
                let max_offset = max_x.min(max_y);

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

fn count_rotated_squares(input: &[Vec<i32>]) -> i32 {
    let mut counter = 0;

    for y in 0..input.len() - 1 {
        for x in 0..input[0].len() - 1 {
            if input[y][x] == 1 {
                let max_x = input[0].len() - x;
                let max_y = input.len() - y;

                for y_add in y..max_y {
                    for x_add in x..max_x {
                        if input[y + y_add][x + x_add] == 1 {
                            let mut line = Line::new(x, y, x + x_add, y + y_add);
                            line.rotate(90.0);
                            if input[line.b[1]][line.b[0]] == 1 {
                                counter += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    counter
}

fn main() {
    let input_file = "example";
    let mut file = fs::read_to_string(input_file).expect("Can't read file to string");
    file = file.trim().to_string();

    let grid = convert_to_grid(file);

    let squares = count_squares(&grid);
    let rot_squares = count_rotated_squares(&grid);
    println!("Count: {}", squares + rot_squares);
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
        assert_eq!(count_squares(&grid), 1);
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
        assert_eq!(count_squares(&grid), 1);
    }

    #[test]
    fn three() {
        let string = "#..#
.##.
.##.
#..#"
            .to_string();
        let grid = convert_to_grid(string);
        assert_eq!(count_squares(&grid), 2);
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
        assert_eq!(count_squares(&grid), 5);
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
        assert_eq!(count_squares(&grid), 30);
    }
}
