//! `zakix_agent` parla JSON Lines su stdin e stdout; `zakix_agent pilot 1000` fa giocare il pilota e stampa
//! la tabella.

use std::io;

fn main() -> io::Result<()> {
    let words: Vec<String> = std::env::args().skip(1).collect();
    zakix_agent::start(&words, &mut io::stdin().lock(), &mut io::stdout().lock())
}
