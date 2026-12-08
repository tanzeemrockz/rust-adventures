use std::io::{self, Write}; 

fn main() {
    let mut num_1: String = String::new();
    println!("Basic addition calculator using Rust 🦀");
    print!("First number: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut num_1).unwrap();
    let first_num: i128 = num_1.trim().parse().unwrap();
    let mut num_2: String = String::new();
    print!("Second number: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut num_2).unwrap();
    let second_num: i128 = num_2.trim().parse().unwrap();
    println!("{} + {} = {}", first_num, second_num, first_num + second_num);
    println!("YAY!")
}