use std::fs::{self};

fn main() {
    // Read each line into Vector and parse into u32 numbers
    let input_file = "example";
    let file = fs::read_to_string(input_file).expect("Can't read file to string");
    for n in 0..file.len() {
        println!("{:?}", file.chars().nth(n).unwrap());
    }
}
