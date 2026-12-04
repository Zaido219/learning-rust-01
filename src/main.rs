// Hello world that asks for your name
use::std::io::Write;
fn main() {
    // Hello word + user name
     // ask for user's name
    let mut input = String::new();
    print!("Please enter your name: ");
    //flush buffer
    std::io::stdout().flush().unwrap();
    std::io::stdin().read_line(&mut input).expect("Failed to read line");
     // string interpolate output string :
    //  trim \n from the input
    // in rust inline {} cant call methods
    println!("Hello, world: {}!", input.trim());
}
