use std::io;

fn menu(){
    println!("1.Addtion");
    println!("2.Subtraction");
    println!("3.Multilication");
    println!("4.Division");
    println!("5.Factorial");
    println!("6.Prime Checker");
    println!("7.Fibonacci");
    println!("8.Exit");
}

fn add(i:u32,j:u32) -> u32{
    i+j
}
fn sub(i:u32,j:u32) -> u32{
    i-j
}
fn mult(i:u32,j:u32) -> u32{
    i*j
}
fn div(i:u32,j:u32) -> u32{
    i/j
}

fn factorial(num:u128) -> u128{
    if num==0|1{
        return 1;
    } else{
        return factorial(num)*factorial(num-1);
    }
}

fn main() {
    println!("==MATH ENGINE==");
    menu();

    println!("Enter your choice: ");
    let mut choice=String::new();
    io::stdin().read_line(&mut choice).expect("Could not fetch input");
    let choice:i32=choice.trim().parse().expect("Failed");

    println!("Enter first number: ");
    let mut num1=String::new();
    io::stdin().read_line(&mut num1).expect("Could not fetch input");
    let num1:u32=num1.trim().parse().expect("Failed");

    println!("Enter second number: ");
    let mut num2=String::new();
    io::stdin().read_line(&mut num2).expect("Could not fetch input");
    let num2:u32=num2.trim().parse().expect("Failed");


    match choice{
        1 => println!("{}",add(num1,num2)),
        2 => println!("{}",sub(num1,num2)),
        3 => println!("{}",mult(num1,num2)),
        4 => println!("{}",div(num1,num2)),
        5 =>{
            println!("Enter the number you want the factorial of: ");
            let mut fact_num=String::new();
            io::stdin().read_line(&mut fact_num).expect("Failed");
            let fact_num:u128=fact_num.trim().parse().expect("Failed");
            println!("{}",factorial(fact_num));
        },
        _ => println!("Invalid Choice"),
    };
}
