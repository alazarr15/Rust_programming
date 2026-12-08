// variables are immutable by default
//we use mut to make a variable mutable
//&mut {variable name} used to pass a mutable variable value as reference to a function

use std::io;  // importing input/output library to use from standard library doc


fn main() {
println!("Guess the number!");

println!("Please input your guess.");

let mut guess = String::new(); // by using mut we can change the value of the variable guess, and we are creating a new instance of the String type

io::stdin()
    .read_line(&mut guess) // to read user input and appeanding it to the string guess, we are referencing which string to append to by using the &mut guess syntax, which gives us a mutable reference to the value of guess
    .expect("failed to read line");

println!("You guessed: {guess}");
}
