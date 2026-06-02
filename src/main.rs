use mwc::word_counter::WordCounter;
use mwc::cli::Cli;

fn main(){
    let path = match Cli::parse() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("Error parsing CLI arguments: {}", e);
            return;
        }
    };

    if path.is_dir() {
        dbg!("TODO: Make walking through all the folders!");
        return 
    }

    let wc = WordCounter::new();

    dbg!(path.is_absolute(), path.is_relative(), path.is_symlink(), path.is_dir(), path.is_file(), wc);
}
