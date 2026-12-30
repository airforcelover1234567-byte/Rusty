fn main() {
    let mut s=String::from("hello");
    process(&s);
    s.push_str(",Rounak"); //Ownership gone after here
    println!("{}",s);
}
fn process(s:&String){
    println!("{}",s);
}