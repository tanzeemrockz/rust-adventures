use std::io::{self, Write}; 

fn main() {
    println!("Welcome to rust-calcutor 🦀");
    println!("What would you like to do today?");
    println!("1.    Addition");
    println!("2.    Subtraction");
    println!("3.    Multiplication");
    let mut input: String = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let choice = input.trim();
    if choice == "1" {
        addition();
    } else if choice == "2" {
        subtraction();
    } else if choice == "3" {
        multiplication();
    } else {
        println!("ERR: Option not found.");
    }
}

fn addition() {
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
    println!("YAY!");
}

fn subtraction() {
    let mut num_1: String = String::new();
    println!("Basic subtraction calculator using Rust 🦀");
    print!("First number: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut num_1).unwrap();
    let first_num: i128 = num_1.trim().parse().unwrap();
    let mut num_2: String = String::new();
    print!("Second number: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut num_2).unwrap();
    let second_num: i128 = num_2.trim().parse().unwrap();
    println!("{} - {} = {}", first_num, second_num, first_num - second_num);
    println!("YAY!");
}

fn multiplication() {
    let mut num_1: String = String::new();
    println!("Basic multiplication calculator using Rust 🦀");
    print!("First number: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut num_1).unwrap();
    let first_num: i128 = num_1.trim().parse().unwrap();
    let mut num_2: String = String::new();
    print!("Second number: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut num_2).unwrap();
    let second_num: i128 = num_2.trim().parse().unwrap();
    println!("{} x {} = {}", first_num, second_num, first_num * second_num);
    println!("YAY!");
}