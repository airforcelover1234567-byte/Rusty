use std::io;

fn main() {
    let t:bool=true;
    let x:i32=32;
    let y:f32=3.01;
    let z:char='t';

    //tuples=Group of numbers whose size cannot be shrunk or increased
    let tup:(i32,f64,u8)=(500,3.00,1);
    let (_a,b,_c)=tup;
    let five_hundred=tup.0;
    println!("THe value of b is {b}");
    println!("{five_hundred}");

    //arrays=All elements must be of the same type
    //Its size cannot be changed
    let arr:[i32;6]=[1,2,3,4,5,6];
    let first=arr[0];
    let second=arr[1];
    println!("{first},{second}");

    let mut choice=String::new();
    println!("Enter the array element you want to access:");
    io::stdin().read_line(&mut choice).expect("Enter a valid number");

    let choice: usize=choice.trim().parse().expect("THe index entered is not a number");

    let element=arr[choice];
    println!("The value of the index {choice} is {element}");
}
