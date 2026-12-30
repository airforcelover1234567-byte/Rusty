fn main() {
    {  //s is not valid here since it is not declared
        // let s="hello";  //s is valid from this point forward

        //do stuff with s   
    }//This scope is now over and s is no longer valid

    let mut s=String::from("Hello");
    s.push_str(", world!"); //This appends world to s
    println!("{}",s);
}
