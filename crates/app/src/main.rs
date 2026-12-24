
use functs;

fn main() {
    println!();
    println!("Function Testing in Progress");


// String functions testing
    functs::hello_world(); // no frills simple greeting with function.

    let username = "kARL";
    functs::greet_user(username); // greet user with provided username using borrowed reference.(&str)

    let username = String::from("kARL"); // Shadowing previous username variable
    functs::save_user(username); //String used so takes ownership of the variable.
}
