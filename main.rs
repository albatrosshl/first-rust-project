use std::io;

fn main() {
    const SECONDS_IN_MINUTE: i32 = 60;

    println!("how many minutes do you want to convert ");

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    // Trim the newline and parse the input
    let num_input: i32 = input.trim().parse().expect("Not a valid number");

    let minute_in_seconds: i32 = SECONDS_IN_MINUTE * num_input;

    println!("Your result is: {} seconds!", minute_in_seconds);
}