mod config;

use config::Configuration;
use std::{env, println};

fn main() {
    // 1. read command line args
    let args: Vec<String> = env::args().collect();
    println!("Args: {:?}", args);
    // println!("Args: {:?}", env::args());
    // 2. create and verify a list of all files
    let _config = Configuration::new(args[1..].into());
    // 3. LOC Counting
    // - Read each file to vector of strings (lines)
    // - check if it ia a code line (implement some rules)

    // 4. Print lines of code to terminal
}
