//retun with no variables.
pub fn hello_world(){
    println!();
    println!("01: Simple Function with no variables");
    println!("Hello World!");
}
//no return takes &str as arg.
pub fn greet_user(un: &str){
    println!();
    println!("02: Requires &str arg for username.");
    println!("Hello {un}");
}

pub fn save_user(sn: String){
    println!();
    println!("03: Uses String as arg so takes ownership of variable");
    println!("Hello {sn}");
}

