use std::io;
use rand::prelude::*;

fn main(){
    println!("Game to guess a number");
    let secret_number=rand::rng().random_range(1..=100);
    println!("{secret_number}");

    println!("Please input your guess");
    let mut guess=String::new();
    io::stdin().read_line(&mut guess).expect("Failed to read the line");

    println!("You have guessed {guess}");
}