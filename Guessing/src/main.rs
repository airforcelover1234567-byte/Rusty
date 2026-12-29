use std::io;
use rand::prelude::*;
use std::cmp::Ordering;

fn main(){
    println!("Game to guess a number");
    let secret_number=rand::rng().random_range(1..=100);

    loop{
        println!("Please input your guess");
        let mut guess=String::new();
        io::stdin().read_line(&mut guess).expect("Failed to read the line");

        let guess:u32= match guess.trim().parse(){
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("You have guessed {guess}");

        match guess.cmp(&secret_number){
            Ordering::Less => println!("Too small"),
            Ordering::Equal => {
                println!("Congratulations. You have guessed the correct number");
                break;
            },
            Ordering::Greater => println!(" Too big"),
        }
    }
}