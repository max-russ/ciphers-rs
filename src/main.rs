use std::fs;
use clap::Parser;
use clap::Subcommand;
// use ciphers_rs::reverse::Reverse;
use ciphers_rs::cesear::Cesear;
// use ciphers_rs::columnar_transposition::ColumnarTransposition;

static ALPHABET: &[char] = &[
    'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S',
    'T', 'U', 'V', 'W', 'X', 'Y', 'Z',
];

fn read_file(path: &str) -> String {
    let contents = fs::read_to_string(path).expect("Unable to read {path}");
    return contents
}

#[derive(Parser)]
#[command(version, about)]
struct Args {
    #[command[subcommand]]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Cesear {
        #[arg(short, long)]
        action: String,
        #[arg(short, long)]
        input: String,
        #[arg(short, long)]
        key: usize,
    }
}


fn main() {
    let args = Args::parse();

    let c = match args.command {
        Command::Cesear {action, input, key} => cesear(action, key, ALPHABET.to_vec(), input),
    };

    println!("{c}");
}

fn cesear(action: String, key: usize, alphabet: Vec<char>, input: String) -> String{
    let cesear = Cesear::new(key, alphabet);
    let c = match action.as_str() {
        "encrypt" => Cesear::encrypt(&cesear, input.to_string()),
        "decrypt" => Cesear::decrypt(&cesear, input.to_string()),
        _ => "help".to_string(),
    };
    return c
}


// fn old_main() {
//     let c = Reverse::cipher("foobarbaz".to_string());
//     println!("{c}");
//     let c = Reverse::cipher(c);
//     println!("{c}");
//     println!("{c}");
//     let c = Cesear::decrypt(&cesear, c.to_string());
//     println!("{c}");
//     let c = ColumnarTransposition::encrypt(&ColumnarTransposition::new(3), "foobarbaz".to_string());
//     println!("{c}");
//     let c = ColumnarTransposition::encrypt(&ColumnarTransposition::new(8), "Common sense is not so common.".to_string());
//     println!("{c}");
//     let c = ColumnarTransposition::decrypt(&ColumnarTransposition::new(8), c);
//     println!("{c}");
//     let contents = read_file("text2.txt");
//     let c = ColumnarTransposition::encrypt(&ColumnarTransposition::new(10), contents);
//     println!("{c}");
//     _ = fs::write("text2.encrypted.txt", &c);
//     let c = ColumnarTransposition::decrypt(&ColumnarTransposition::new(10), c);
//     println!("{c}");
//     _ = fs::write("text2.decrypted.txt", c);
// }


