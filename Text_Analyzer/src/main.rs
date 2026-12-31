use std::io;

fn bytes(s:&str) -> usize{
    let bytes=s.as_bytes();
    bytes.len()
}

fn words(s:&str) -> usize{
    let bytes=s.as_bytes();
    let mut vec: Vec<usize>=vec![];
    for(i,&items) in bytes.iter().enumerate(){
        if items== b' '{
            vec.push(i);
        }
    }
    vec.len()+1
    
}

fn main() {
    let mut input=String::new();
    println!("Enter a sentence: ");
    io::stdin().read_line(&mut input).expect("Enter a proper sentence");
    println!("Output");
    let byte_length=bytes(&input);
    let no_words=words(&input);
    println!("Bytes: {}",byte_length);
    println!("Words: {}",no_words);
}
