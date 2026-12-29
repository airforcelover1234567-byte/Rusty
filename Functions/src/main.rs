use std::io;

fn another_function(x:i32){
    println!("This is another function");
    println!("The value of x is {x}");
}
fn units(me:i32,unit:char){
    println!("THe value of the measurement is {me}{unit}");
}
fn add(num1:i32,num2:i32) -> i32 {
    num1+num2
}
fn main() {
    println!("This is the main function");
    another_function(5);
    units(5,'m');

    let mut x=String::new();
    let mut y=String::new();
    io::stdin().read_line(&mut x).expect("Enter a valid number");
    let x: i32=x.trim().parse().expect("Some error happened");
    io::stdin().read_line(&mut y).expect("Enter a valid number");
    let y: i32=y.trim().parse().expect("Some error happened");

    println!("{}",add(x,y));
}