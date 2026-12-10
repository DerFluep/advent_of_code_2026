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

    fn count_up(&mut self) {
        self.count += 1;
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

    // count each number
    counter_vec.push(NumberCounter::new(numbers[0], 1));
    for n in numbers[1..].iter() {
        if counter_vec.last().unwrap().number == *n {
            counter_vec.last_mut().unwrap().count_up();
        } else {
            counter_vec.push(NumberCounter::new(*n, 1));
        }
    }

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
