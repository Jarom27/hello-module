use std::io;
use std::io::Write;
fn main() {
    println!("Hello, world!");

    let mut user_name: String = String::new();
    io::stdin().read_line(&mut user_name).expect("Failed to read line");
    println!("Hello, {}!", user_name.trim());
    
    print!("How many times do you want to be greeted? ");
    io::stdout().flush().expect("Could not flush stdout");

    let mut times: String = String::new();
    io::stdin().read_line(&mut times).expect("Failed to read line");
    let times: u32 = times.trim().parse().expect("Please type a number!");
    
    for _ in 0..times {
        println!("Hello, {}!", user_name.trim());   
    }
}
