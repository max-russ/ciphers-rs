use rand::{rng, Rng};
use rand::distr::{Alphabetic, Alphanumeric};
use ciphers_rs::reverse::Reverse;
use ciphers_rs::cesear::Cesear;
use ciphers_rs::columnar_transposition::ColumnarTransposition;

static ALPHABET: &[char] = &[
    'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S',
'T', 'U', 'V', 'W', 'X', 'Y', 'Z',
];

#[test]
fn test_valid_reverse_cipher() {
    // let plaintexts: Vec<String> = vec![];
    for _ in 0..10 {
        let plaintext: String = rng()
        .sample_iter(&Alphanumeric)
        .take(30)
        .map(char::from)
        .collect();
        let ciphertext = Reverse::cipher(plaintext.clone());
        let second_plaintext = Reverse::cipher(ciphertext);
        assert_eq!(second_plaintext, plaintext);
    }
}

#[test]
fn test_valid_cesear_cipher() {
    // let plaintexts: Vec<String> = vec![];
    for _ in 0..10 {
        let key = rng().random_range(1..25);
        let cipher_object = Cesear::new(key as usize, ALPHABET.to_vec());
        let plaintext: String = rng()
        .sample_iter(&Alphabetic)
        .take(30)
        .map(char::from)
        .collect();
        let ciphertext = Cesear::encrypt(&cipher_object, plaintext.clone());
        let second_plaintext = Cesear::decrypt(&cipher_object, ciphertext);
        assert_eq!(second_plaintext, plaintext.to_uppercase());
    }
}

#[test]
fn test_valid_columnar_transposition_cipher() {
    // let plaintexts: Vec<String> = vec![];
    for _ in 0..10 {
        let key = rng().random_range(1..25);
        let cipher_object = ColumnarTransposition::new(key as usize);
        let plaintext: String = rng()
        .sample_iter(&Alphabetic)
        .take(30)
        .map(char::from)
        .collect();
        let ciphertext = ColumnarTransposition::encrypt(&cipher_object, plaintext.clone());
        let second_plaintext = ColumnarTransposition::decrypt(&cipher_object, ciphertext);
        assert_eq!(second_plaintext.trim_end(), plaintext);
    }
}
