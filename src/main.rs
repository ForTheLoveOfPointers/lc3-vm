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
    lc3.run()
        .map_err(|err| println!("Error running LC3 -- {}", err))
        .unwrap();
}
