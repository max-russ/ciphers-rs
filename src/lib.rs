pub mod reverse {
    pub struct Reverse {}

    impl Reverse {
        pub fn cipher(plaintext: String) -> String {
            let mut ciphertext: String = String::new();
            for c in plaintext.chars().rev() {
                ciphertext.push(c);
            }
            ciphertext.to_string()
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
                key,
                alphabet,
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
                if self.alphabet.contains(&c)  {
                    ciphertext.push(self.alphabet[(index + self.key) % self.alphabet.len()]);
                } else {
                    ciphertext.push(c)
                }
            }
            ciphertext.to_string()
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
                if self.alphabet.contains(&c)  {
                    let subtract = index as i32 - self.key as i32;
                    if subtract < 0 {
                        index += 26;
                    }
                    ciphertext.push(self.alphabet[(index - self.key) % self.alphabet.len()]);
                } else {
                    ciphertext.push(c)
                }
            }
            ciphertext.to_string()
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
                key,
            }
        }

        pub fn encrypt(&self, mut data: String) -> String {
            let mut ciphertext: String = String::new();
            let mut key_columns: Vec<Vec<char>>= vec![];
            while data.len() % self.key != 0 { //pad out to key size
                data.push(' ');
            }
            while !data.is_empty() {
                let mut key_box: Vec<char> = vec![];
                while key_box.len() != self.key {
                    key_box.push(data.pop().expect("Need a char"));
                }
                key_columns.push(key_box);
            }
            for i in (0..self.key).rev() {
                for kb in key_columns.iter().rev() {
                    ciphertext.push(kb[i]);
                }

            }
            ciphertext.to_string()
        }

        pub fn decrypt(&self, mut data: String) -> String {
            let mut plaintext: String = String::new();
            let mut key_columns: Vec<Vec<char>>=Vec::with_capacity(self.key);
            let mut column_width = 1;
            while data.len() - (column_width * self.key) > 0 {
                column_width += 1
            }
            for _ in 0..self.key {
                let key_box: Vec<char> = vec!['A'; column_width];
                key_columns.push(key_box);
            }
            let mut working_row = 0;
            let mut row_index = 0;
            while working_row < self.key {
                if row_index == column_width {
                    working_row += 1;
                    row_index = 0;
                    continue
                }
                key_columns[working_row][row_index] = data.pop().expect("need a char");
                row_index += 1;
            }
            //need to go backwards because pushes put first cell first
            for i in (0..column_width).rev() {
                for j in (0..self.key).rev() {
                    plaintext.push(key_columns[j][i])
                }
            }
            //trim padded whitespace at end
            plaintext.trim_end().to_string()
        }
    }
}
// pub mod affine {
//     pub struct Affine {
//         key_A: usize,
//         key_B: usize,
//         alphabet: Vec<char>,
//     }
//
//     impl Affine {
//         pub fn encrypt(&self, mut data: String) -> String {
//             let mut ciphertext: String = String::new();
//             return ciphertext.to_string();
//         }
//     }
// }
