use std::path::PathBuf;

use vm::lc3::Lc3;

use clap::Parser;

#[derive(Debug, Parser)]
struct Args {
    #[arg(short, long)]
    program: PathBuf,
}

fn main() {
    let args = Args::parse();
    let mut lc3 = Lc3::new(args.program);
    match lc3.run() {
        Ok(()) => println!("200 OK"),
        Err(x) => println!("{}", x),
    }
}
