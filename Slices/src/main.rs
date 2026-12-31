
fn main() {
   //Example-Slice of Array of characters
   let arr:[char;5]=['a','b','c','d','e'];
   let slice: &[char] = &arr[1..3]; //Helps us view the elements of a contiguos data types without taking ownership
   println!("{:?}",slice); //The slice accesses index 1 and 2 and not the specified index
}