//! Zakix senza schermo: un agente lo gioca in JSON Lines, e un pilota lo bilancia (ADR 0013).

pub mod json;
pub mod pilot;
pub mod protocol;

use std::io::{self, BufRead, Write};

/// Parte secondo le parole della riga di comando: `pilot <partite>` stampa la tabella, niente parla il
/// protocollo fino alla fine dell'ingresso.
///
/// # Errors
///
/// Un errore di lettura o di scrittura, o parole che non si capiscono.
pub fn start(words: &[String], input: &mut dyn BufRead, output: &mut dyn Write) -> io::Result<()> {
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    match words[..] {
        [] => serve(input, output),
        ["pilot", games] => {
            let games = games.parse().map_err(|_| io::Error::other("quante partite?"))?;
            output.write_all(pilot::table(games).as_bytes())
        }
        _ => Err(io::Error::other("uso: zakix_agent [pilot <partite>]")),
    }
}

fn serve(input: &mut dyn BufRead, output: &mut dyn Write) -> io::Result<()> {
    let mut table = protocol::Table::default();
    for line in input.lines() {
        let line = line?;
        if !line.trim().is_empty() {
            writeln!(output, "{}", table.handle(&line))?;
            output.flush()?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(words: &[&str], input: &str) -> io::Result<String> {
        let words: Vec<String> = words.iter().map(|word| (*word).to_owned()).collect();
        let mut output = Vec::new();
        start(&words, &mut input.as_bytes(), &mut output)?;
        Ok(String::from_utf8(output).unwrap())
    }

    /// Un lato che si rompe alla prima scrittura, o all'invio.
    struct Broken {
        writes: bool,
    }

    impl Write for Broken {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if self.writes { Ok(bytes.len()) } else { Err(io::Error::other("rotto")) }
        }

        fn flush(&mut self) -> io::Result<()> {
            Err(io::Error::other("rotto"))
        }
    }

    #[test]
    fn given_requests_when_serving_then_there_is_an_answer_for_each_and_empty_lines_are_skipped() {
        let text = run(&[], "{\"cmd\":\"observe\"}\n\n  \n{\"cmd\":\"step\"}\n").unwrap();

        assert_eq!(text.lines().count(), 2);
        assert!(text.lines().all(|line| line.starts_with(r#"{"protocol":1,"step":"#)));
    }

    #[test]
    fn given_a_broken_side_when_serving_then_it_is_an_error() {
        for writes in [false, true] {
            let mut input = "{\"cmd\":\"observe\"}\n".as_bytes();
            assert!(start(&[], &mut input, &mut Broken { writes }).is_err());
        }
        assert!(start(&[], &mut &b"\xff\n"[..], &mut Vec::new()).is_err());
    }

    #[test]
    fn given_the_pilot_when_starting_then_it_prints_its_table() {
        assert!(run(&["pilot", "1"], "").unwrap().contains("| temerario |"));
        assert_eq!(run(&["pilot", "tante"], "").unwrap_err().to_string(), "quante partite?");
        assert!(run(&["gioca"], "").unwrap_err().to_string().starts_with("uso:"));
    }
}
