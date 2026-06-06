use walkdir::WalkDir;
use std::env;

fn file_searcher(){
    let args:Vec<String>=env::args().collect();
    if args.len()<2 {
        eprintln!("Usage: {} <path>",args[0]);
        return;
    }

    let path=&args[1];
    for entry in WalkDir::new(path).into_iter() {
        match entry {
            Ok(dir)=>{
                println!("{}",dir.path().display())
            }
            Err(e)=> {
                eprintln!("Error: {}",e)
            }
        }
    };
}
fn main() {
    file_searcher();
}                           