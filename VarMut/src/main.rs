
fn main(){
    let mut x=6;
    println!("THe value of x is {x}");
    x=7;
    println!("THe value of x is {x}");
    const THREE_HOURS_IN_SECONDS: u32=3*60*60;
    println!("{THREE_HOURS_IN_SECONDS}");

    let y=5;
    let y=y+1;
    {
        let y=y*2;
        println!("{}",y);
    }
    println!("{y}");
}