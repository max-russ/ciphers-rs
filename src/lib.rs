pub mod reverse {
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
}
pub mod cesear {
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
}
pub mod columnar_transposition {
    pub struct ColumnarTransposition {
        key: usize,
    }

    impl ColumnarTransposition {
        pub fn new(key: usize) -> ColumnarTransposition {
            ColumnarTransposition {
                key: key,
            }
        }

        pub fn encrypt(&self, mut plaintext: String) -> String {
            let mut ciphertext: String = String::new();
            let mut key_columns: Vec<Vec<char>>= vec![];
            while plaintext.len() != 0 {
                let mut key_box: Vec<char> = vec![];
                while key_box.len() != self.key {
                    key_box.push(plaintext.pop().expect("Need a char"));
                }
                key_columns.push(key_box);
            }
            for i in (0..self.key).rev() {
                for kb in key_columns.iter().rev() {
                    ciphertext.push(kb[i]);
                }

            }
            return ciphertext.to_string()
        }
    }
}
