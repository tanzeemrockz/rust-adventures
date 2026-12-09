use std::io::{self, Write}; 

fn main() {
    loop {
        println!("Welcome to rust-calcutor 🦀");
        println!("What would you like to do today?");
        println!("1.    Addition");
        println!("2.    Subtraction");
        println!("3.    Multiplication");
        println!("4.    Quit");
        let mut input: String = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let choice = input.trim();
        if choice == "1" {
            addition();
        } else if choice == "2" {
            subtraction();
        } else if choice == "3" {
            multiplication();
        } else if choice == "4" {
            std::process::exit(0)
        } else {
            println!("ERR: Option not found.");
        }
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
    println!("Continue with addition? Y/n");
    let mut continueadd: String = String::new();
    io::stdin().read_line(&mut continueadd).unwrap();
    let choice: String = continueadd.to_lowercase();
    if choice == "y\r\n" {
        addition();
    } else if choice == "\r\n" {
        addition();
    } else if choice == "n\r\n" {
        return;
    } else {
        println!("ERR: Invalid option selected. Press either Y or enter to proceed and N to go to main menu.")
    }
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
    println!("Continue with subraction? Y/n");
    let mut continuesub: String = String::new();
    io::stdin().read_line(&mut continuesub).unwrap();
    let choice: String = continuesub.to_lowercase();
    if choice == "y\r\n" {
        subtraction();
    } else if choice == "\r\n" {
        subtraction();
    } else if choice == "n\r\n" {
        return;
    } else {
        println!("ERR: Invalid option selected. Press either Y or enter to proceed and N to go to main menu.")
    }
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
    println!("Continue with multiplication? Y/n");
    let mut continuemul: String = String::new();
    io::stdin().read_line(&mut continuemul).unwrap();
    let choice: String = continuemul.to_lowercase();
    if choice == "y\r\n" {
        multiplication();
    } else if choice == "\r\n" {
        multiplication();
    } else if choice == "n\r\n" {
        return;
    } else {
        println!("ERR: Invalid option selected. Press either Y or enter to proceed and N to go to mai menu.")
    }
}