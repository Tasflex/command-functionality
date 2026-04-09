use std::{error::Error, fs, env};

pub struct Config{
 pub   search_name : String,
  pub  file_name : String,
  pub ignore_case : bool,
}


impl Config{
  pub  fn build(mut args : impl Iterator<Item = String>) -> Result<Config, & 'static str>{
  args.next();

     let search_name = match args.next(){
        Some(arg) => arg,
        None => return Err("Didn't get a query String")
     };

     let file_name  = match args.next(){
        Some(arg) => arg,
        None => return Err("Couldn't find the file")
     };

     let ignore_case = env::var("IGNORE_CASE").is_ok();

     Ok(Config{search_name, file_name, ignore_case})

  }
}

 pub fn run(config : Config) -> Result<(), Box<dyn Error>>{
    let content = fs::read_to_string(config.file_name)?;

    for line in search(&config.search_name, &content){
        println!("{}", line);
    }

Ok(())
 }


pub fn search<'a>(search_name : &str, content: & 'a str) ->Vec<& 'a str>{
    content
    .lines()
    .filter(|line|line.contains(search_name))
    .collect()
}