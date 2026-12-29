fn main() {
    let number=6;
    if number<5{
        println!("The condition was true");
    } else{
        println!("The condition was false");
    }
    let condition=true;
    let number=if condition {5} else {6};
    println!("{}",number);

    //Loop-A loop that runs infinitely until we explicitly tell it to stop
    let mut counter=0;
    let result=loop{
        counter+=1;
        if counter==10{
            break counter*2;
        }
    };
    println!("{}",result);

    let mut number=3;
    while number != 0{
        println!("{}",number);
        number-=1;
    }

    let a=[10,20,30,40,50,60];
    for element in a{
        println!("{}",element);
    }

    let numbers=25;
    for i in (0..numbers){
        println!("{}",i);
    }
}
