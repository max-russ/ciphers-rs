use ciphers_rs::reverse::Reverse;
use ciphers_rs::cesear::Cesear;
use ciphers_rs::columnar_transposition::ColumnarTransposition;

static ALPHABET: &[char] = &[
    'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S',
    'T', 'U', 'V', 'W', 'X', 'Y', 'Z',
];

fn main() {
    let c = Reverse::cipher("foobarbaz".to_string());
    println!("{c}");
    let c = Reverse::cipher(c);
    println!("{c}");
    let cesear = Cesear::new(13, ALPHABET.to_vec());
    let c = Cesear::encrypt(&cesear, "foobarbaz".to_string());
    println!("{c}");
    let c = Cesear::decrypt(&cesear, c.to_string());
    println!("{c}");
    let c = ColumnarTransposition::encrypt(&ColumnarTransposition::new(3), "foobarbaz".to_string());
    println!("{c}");
    let c = ColumnarTransposition::encrypt(&ColumnarTransposition::new(8), "Common sense is not so common.".to_string());
    println!("{c}");
    let c = ColumnarTransposition::decrypt(&ColumnarTransposition::new(8), c);
    println!("{c}");
}


