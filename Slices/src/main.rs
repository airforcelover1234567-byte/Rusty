
fn main() {
   //Example-Slice of Array of characters
   let arr:[char;5]=['a','b','c','d','e'];
   let slice: &[char] = &arr[1..3]; //Helps us view the elements of a contiguos data types without taking ownership
   println!("{:?}",slice); //The slice accesses index 1 and 2 and not the specified index

   //Example
   let vec: Vec<i32>=vec![10,20,30,40,50];
   let slice2: &[i32] = &vec[2..3];
   println!("{:?}",slice2);

   //Example
   let s=String::from("hello world");
   let hello: &str=&s[0..5];
   let world: &str=&s[6..11];

   //Shortcut for initial index
   let s1=String::from("hello");
   let slice3 =&s1[..4];
   println!("{}",slice3); 

   //Shortcut for final index
   let len=s.len();
   let slice4=&s1[..len];
   println!("{}",slice4);
} 