fn main() {
	let x = 3;

	/*
	if x<5 {
           println!("Hello, world!");
	} else {
	   println!("Bye world!");
	}
	*/

	//handling multiple if else statement
	
	if x%3==0 {
		println!("Divisible by 3");
	}
	else {
		if x%2==0{
			println!("Divisible by 2");
		}
		else {
			println!("Not divsible");
		}
	}
	
}
