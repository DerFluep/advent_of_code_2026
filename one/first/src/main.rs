use std::{
    fs::File,
    io::{BufRead, BufReader},
};

struct NumberCounter {
    number: u32,
    count: u16,
}

impl NumberCounter {
    fn new(number: u32, count: u16) -> Self {
        NumberCounter { number, count }
    }
}

fn main() {
    // Read each line into Vector and parse into u32 numbers
    let input_file = "input";
    let file = File::open(input_file).expect("Can't open file");
    let reader = BufReader::new(file);

    let mut numbers: Vec<u32> = Vec::new();

    for line_result in reader.lines() {
        let line = line_result.expect("Cant read line");
        let line = line.trim();
        numbers.push(line.parse().expect("Cant parse String into u32"));
    }

    // Sort the numbers
    numbers.sort();

    let mut counter_vec: Vec<NumberCounter> = Vec::new();
    let mut current_num = numbers[0]; // start with the first number
    let mut counter = 0;

    // count each number
    for number in numbers.iter() {
        if *number != current_num {
            counter_vec.push(NumberCounter::new(current_num, counter));
            current_num = *number;
            counter = 0;
        }
        counter += 1;
    }
    // TODO: there must be a solution to include this directly in the loop
    counter_vec.push(NumberCounter::new(current_num, counter));

    // sort by count and reverse
    counter_vec.sort_by_key(|a| a.count);
    counter_vec.reverse();

    let mut ids: Vec<u32> = Vec::new();

    // collect the first 3 elements, e.g. the highest counts
    for n in counter_vec[0..3].iter() {
        ids.push(n.number);
        println!("Num: {}, Count: {}", n.number, n.count);
    }

    // calculate the product and with that the final answer
    let product: u32 = ids.iter().product();
    println!("Product: {}", product);
}
