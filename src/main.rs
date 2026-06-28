use std::io::{self, Read};

use factory_machines::minimum_time_binary_search;

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut iter = input.split_whitespace();

    let n: usize = iter.next().unwrap().parse().unwrap();
    let target: u64 = iter.next().unwrap().parse().unwrap();

    let mut machines = Vec::with_capacity(n);

    for _ in 0..n {
        machines.push(iter.next().unwrap().parse::<u64>().unwrap());
    }

    println!("{}", minimum_time_binary_search(&machines, target));
}