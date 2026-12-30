fn main() {
    fn _a(){
        let _x = "hello";
        let _y=22;
        b();
    }
    fn b(){
        let _x=String::from("world");
    }
    //Ownership Rules
    //Each value in rust has 1 owner
    //There can only be 1 owner at a time
    //When the owner goes out of scope, the value will be dropped

    {//s is not valid here since its not declared
        let s=String::from("hello"); //s is valid from this point onward
        // do stuff with s
    } //this scope is now over , s is no longer valid

    // let x=5;
    // let y=x; Copy

    // let s1=String::from("hello");
    // let s2=s1.clone(); Instead of shallow copy, rust invalidates s1 ,Move(not shallow copy)
    // println!("{}",s1); shows a compile time error has s1 is invalidated due it being moved
    // println!("{}",s2);

    //Ownership of Functions
    // let s=String::from("hello");
    // takes_ownership(s);
    // println!("{}",s); //passing s gives ownership of s to the function

    // let x=5;
    // makes_copy(x);
    // println!("{}",x);

    // fn takes_ownership(some_string:String){
    //     println!("{}",some_string);
    // }

    // fn makes_copy(some_integer:i32){
    //     println!("{}",x);
    // }

    // let s1=gives_ownership();
    // println!("s1={}",s1);

    // fn gives_ownership()->String{
    //     let some_string=String::from("hello");
    //     some_string
    // }

    //Giving Ownership and Taking back

    let s1=gives_ownership();
    let s2=String::from("hello");
    let s3=takes_and_gives_back(s2);
    println!("s1={},s3={}",s1,s3);

    fn gives_ownership() -> String{
        let some_String=String::from("hello");
        some_String
    }

    fn takes_and_gives_back(a_string:String) -> String{
        a_string
    }

}
