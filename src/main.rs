use command_functionality::{Config, run};

use std::env;

use std::process;

use std::error::Error;

use std::fs;

use command_functionality::search;




fn main(){

    let config = Config::build(env::args()).unwrap_or_else(|err|{
        println!("Problem parsing arguments, {}", err);

        process::exit(1);
    });

println!("Searching for {}", config.search_name);
println!("Looking for {}", config.file_name);

if let Err(e) = run(config){
    println!("Application Error, {}", e);
    process::exit(1)
}

}



