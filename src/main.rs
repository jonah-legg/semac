use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args_os()
        .map(|x| x.into_string())
        .collect::<Result<_,_>>()
        .unwrap_or_else(|x| {
            println!("'{x:?}' could not be parsed. This is most likely due \
                    the string containing invalid UTF-8.");
            process::exit(1);
        });
            
    dbg!(args);
}
