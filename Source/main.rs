use std::io;

fn main() {
    let mut user_input: String = String::new();
    io::stdin().read_line(&mut user_input).expect("Read Error!");

    let number: i32 = user_input.trim().parse().unwrap_or(0);

    if (number % 2) == 0 { println!("Number is Even!"); }
    else                 { println!("Number is Odd!");  }
}
