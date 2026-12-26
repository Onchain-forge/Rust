fn main() {
    /*
    loop {
	   println!("again!");
	}
    */

    //using loops to return a value
    /*
    let mut counter = 0;

    let result = loop {
	counter += 1;

	if counter==10{
	   break counter*2;
	}
    };

    println!("The result is {result}");
    */

    // loop labels
    /*
    let mut count =0;
    'counting_up: loop {
	println!("count is {count}");
	let mut remaining = 10;

	loop {
	   println!("Remaining is {remaining}");

	   if remaining==9{break;}
	   if count==2 {
	 	   break 'counting_up;
		}
	   remaining -= 1;
	}
	count +=1;
    }

    println!("Result is {count}");
    */

    // while loop
    /*
    let mut num = 3;

    while num!=0 {
	println!("{num}");

	num -= 1;
    }

    println!("Lights off!");
   */

    // looping through a collection using while
    /*
    let a = [1,2,3,4,5];
    let mut index =0;

    while index < 5 {
	println!("{}\t",a[index]);

	index +=1;
    }
    */

   // looping through array using for 
   /*
   let a = [1,2,3,4,5];
   for numbers in a {
	println!("{numbers}\n");
   }
   */


  // using for loop inplace of while loop as well for countdown
  /*
  for numbers in (1..4).rev() {  //.rev() method is to reverse the range i.e. 3,2,1
	println!("{numbers}");
  }
  println!("Lights off!");
  */

  //Practise
  /* 1. temperature conversion celcius to farenhite
  let temp_c:f64 = 25.0;
  let temp_f:f64 = (temp_c * (9.0/5.0))+32.0;

  println!("Temperature in farenhite: {temp_f}");
  */

  let mut n = 3;
  let mut a = 0;
  let mut b = 1;

  println!("{a}");
  println!("{b}");

  while n<=5 {
  let mut c = a+b;
  a=b;
  b=c;	
  println!("{c}");

  n += 1;
}

}
