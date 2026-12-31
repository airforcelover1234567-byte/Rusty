fn main() {
    //Strings
    let s=String::from("hello world");
    let word=first_word(&s);
    println!("The s is {}",s);
    println!("the first word is {}",word);

    // //Problem
    // s.clear(); This empties the string making it equal to ""
    // println!("The s is {}",s);
    // println!("the first word is {}",word);

    //String Literals
    let s2="second world";
    let word2=first_word(&s2);
    println!("The s is {}",s2);
    println!("the first word is {}",word2);
}

//Using no slices
fn first_word(s: &str) -> &str{
    let bytes=s.as_bytes(); //Convert string into bytes

    //Iterate through the bytes and return index of first space
    for(i,&item) in bytes.iter().enumerate(){
        if item== b' ' { //If the byte is a space thats the ending of the first word
            return &s[0..i]; //Return the slice of the first word
        }
    }
    //If no space is found, return the length of the string
    // s.len()
    &s[..]
}