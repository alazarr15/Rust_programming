// variables are immutable by default
//we use mut to make a variable mutable
//&mut {variable name} used to pass a mutable variable value as reference to a function
// crate is a collection of Rust source code files

use std::io;  // importing input/output library to use from standard library doc
use rand::prelude::*;

use std::cmp::Ordering;

fn main() {
println!("Guess the number!");
let secret_number = rand::rng().random_range(1..=100);

println!("The secret number is: {secret_number}"); // this line is for debugging purposes, we will remove it later

loop {
println!("Please input your guess.");

let mut guess = String::new(); // by using mut we can change the value of the variable guess, and we are creating a new instance of the String type

io::stdin()
    .read_line(&mut guess) // to read user input and appeanding it to the string guess, we are referencing which string to append to by using the &mut guess syntax, which gives us a mutable reference to the value of guess
    .expect("failed to read line");

// trim() method removes whitespace from the beginning and end of a string
// parse() method converts a string to another type, in this case u32
// expect() method is used to handle errors, if the parse() method fails, it will print the message "please type a number!" and exit the program
//u32 is an unsigned 32-bit integer type,
//  which means it can only hold positive numbers and zero,
//  and has a maximum value of 4,294,967,295
// we are shadowing the previous guess variable
//  by creating a new variable with the same name, 
// but with a different type (u32 instead of String)
let guess: u32 = match guess.trim().parse() {
    Ok(num) => num,
    Err(_) => { println!(" You alright i say number you say other!");
      continue;
} // if the user input is not a number, we will continue the loop and ask for input again
};

println!("You guessed: {guess}");

// match is an expression made up of arms,
// each arm consists of a pattern and the code 
// that should be run if the value given to match fits that pattern

match guess.cmp(&secret_number){
    Ordering::Less => println!("Too small!"),
    Ordering::Greater => println!("Too big!"),
    Ordering::Equal => {
        println!("You win!");
        break;
    }
}
}
}
