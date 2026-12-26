fn main() {
   /* let x = 5;
    println!("The value of x is: {x}");
    let x= x+1;
    println!("The value of x is: {x}");
    {
	let x = x*2;
	println!("Value of x in inner scope: {x}");
    }
    println!("Value of x is: {x}");
   */

   /* FLoating point data type
   let y = 2.0 //f64
   let x :f32 = 2.0 //f32
   */

   // Tuple in Rust
   /*
   let x:(u32,f64,bool) = (35,3.5,true);
   let y=(23,4,567.45);
   let (p,q,r) = y;
   println!("Element in tupple is: {0}",x.0); */

   // Array in Rust
   let a = [1,2,3,4,5];
   
   //initialization of array
   let a = [3;5];  //square bracket then initialized value followed by semicolon and then array size
   
   //access element
   let first = a[0];

   println!("{first}");
   
   		

}
