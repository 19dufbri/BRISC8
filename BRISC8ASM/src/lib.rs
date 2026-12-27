use std::io::BufRead ;

use crate::lexer::Lexer;
use crate::generator::Generator;

mod lexer;
mod generator;

pub fn assemble<T: BufRead>(input: T) -> ([u8; 256], u8) {
    let tokenizer = Lexer::new(input);
    let tokens = tokenizer.collect::<Result<Vec<_>, _>>();
    if let Err(err) = tokens {
        dbg!(err);
        panic!("At the disco!");
    }

    let mut generator = Generator::new();
    return generator.assemble(tokens.unwrap()).unwrap();
}
