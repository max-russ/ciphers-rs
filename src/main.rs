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
}

pub struct Reverse {}

impl Reverse {
    pub fn cipher(plaintext: String) -> String {
        let mut ciphertext: String = String::new();
        for c in plaintext.chars().rev() {
            ciphertext.push(c);
        }
        return ciphertext.to_string();
    }
}

pub struct Cesear {
    key: usize,
    alphabet: Vec<char>,
}

impl Cesear {
    pub fn new(key: usize, alphabet: Vec<char>) -> Cesear {
        Cesear {
            key: key,
            alphabet: alphabet,
        }
    }

    pub fn encrypt(&self, plaintext: String) -> String {
        let mut ciphertext: String = String::new();
        for c in plaintext.to_uppercase().chars() {
            let mut index = 0;
            for (i, v) in self.alphabet.iter().enumerate() {
                if c == *v {
                    index = i;
                }
            }
            ciphertext.push(self.alphabet[(index + self.key) % self.alphabet.len()]);
        }
        return ciphertext.to_string();
    }
    pub fn decrypt(&self, plaintext: String) -> String {
        let mut ciphertext: String = String::new();
        for c in plaintext.to_uppercase().chars() {
            let mut index = 0;
            for (i, v) in self.alphabet.iter().enumerate() {
                if c == *v {
                    index = i;
                }
            }
            let subtract = index as i32 - self.key as i32;
            if subtract < 0 {
                index += 26;
            }
            ciphertext.push(self.alphabet[(index - self.key) % self.alphabet.len()]);
        }
        return ciphertext.to_string();
    }
}
