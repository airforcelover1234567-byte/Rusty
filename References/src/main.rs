fn main() {
    let s1=String::from("hello");
    let len = calculate_length(&s1); //The ownership of s1 is given to the function
    println!("{},{}",s1,len); //Error if used without reference as we do not have ownership of this variable
    //References help us acess data without taking ownership of it

    let mut s2=String::from("hello");
    change(&mut s2);

    let mut s=String::from("hello");
    let r1=&s;
    let r2=&s; //This is not correct as this triggers a memory race where 2 pointers point to the same data
    // let r3=&mut s; Cannot borrow mutable reference if an immutable reference already exists
    println!("{}{}",r1,r2); //This is where the scope of r1 and r2 ends
    //so we can create a mutable reference here
    let r3=&mut s;
    println!("{}",r3);
}

fn calculate_length(s: &String) -> usize{ //Giving s as reference which are immutable
    let length:usize = s.len();
    length
}

fn change(some_string:&mut String){
    some_string.push_str(", world");
}
