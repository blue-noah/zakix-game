//! Il poco JSON che serve: oggetti piatti in ingresso, con testi e interi (ADR 0013). Niente dipendenze.

use std::iter::Peekable;
use std::str::Chars;

/// Un valore di una richiesta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    /// Un intero.
    Number(i64),
    /// Un testo, senza sequenze di escape.
    Text(String),
}

/// Una richiesta: i campi nell'ordine in cui sono scritti.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Object(Vec<(String, Value)>);

impl Object {
    /// Legge un oggetto piatto.
    ///
    /// # Errors
    ///
    /// Che cosa non va.
    pub fn read(line: &str) -> Result<Self, String> {
        let mut letters = line.chars().peekable();
        let mut fields = Vec::new();
        expect(&mut letters, '{')?;
        let mut after = next(&mut letters);
        while after != Some('}') {
            if after != Some('"') {
                return Err("manca \"".to_owned());
            }
            let name = text(&mut letters)?;
            expect(&mut letters, ':')?;
            fields.push((name, value(&mut letters)?));
            after = match next(&mut letters) {
                Some(',') => next(&mut letters),
                Some('}') => break,
                _ => return Err("manca una virgola o la parentesi chiusa".to_owned()),
            };
        }
        if next(&mut letters).is_some() {
            Err("c'è altro dopo l'oggetto".to_owned())
        } else {
            Ok(Self(fields))
        }
    }

    /// Il testo di un campo.
    #[must_use]
    pub fn text(&self, name: &str) -> Option<&str> {
        self.0.iter().find_map(|(field, value)| match value {
            Value::Text(text) if field == name => Some(text.as_str()),
            _ => None,
        })
    }

    /// L'intero di un campo, o quello dato se il campo non c'è.
    ///
    /// # Errors
    ///
    /// Il campo c'è, ma non è un intero che sta nel tipo chiesto.
    pub fn number<T: TryFrom<i64>>(&self, name: &str, absent: T) -> Result<T, String> {
        match self.0.iter().find(|(field, _)| field == name) {
            None => Ok(absent),
            Some((_, Value::Number(number))) => {
                T::try_from(*number).map_err(|_| format!("{name} è fuori dai limiti"))
            }
            Some(_) => Err(format!("{name} deve essere un intero")),
        }
    }
}

fn next(letters: &mut Peekable<Chars>) -> Option<char> {
    letters.find(|letter| !letter.is_ascii_whitespace())
}

fn expect(letters: &mut Peekable<Chars>, wanted: char) -> Result<(), String> {
    if next(letters) == Some(wanted) { Ok(()) } else { Err(format!("manca {wanted}")) }
}

fn text(letters: &mut Peekable<Chars>) -> Result<String, String> {
    let mut found = String::new();
    for letter in letters {
        match letter {
            '"' => return Ok(found),
            '\\' => return Err("le sequenze di escape non servono".to_owned()),
            _ => found.push(letter),
        }
    }
    Err("un testo non finisce".to_owned())
}

fn value(letters: &mut Peekable<Chars>) -> Result<Value, String> {
    match next(letters) {
        Some('"') => text(letters).map(Value::Text),
        Some(first) if first == '-' || first.is_ascii_digit() => {
            let mut digits = String::from(first);
            while let Some(digit) = letters.next_if(char::is_ascii_digit) {
                digits.push(digit);
            }
            digits.parse().map(Value::Number).map_err(|_| format!("{digits} non è un intero"))
        }
        _ => Err("i valori sono testi o interi".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_a_flat_object_when_reading_then_its_fields_are_there() {
        let object = Object::read(r#" { "cmd" : "cut", "x":-12 ,"y": 7} "#).unwrap();

        assert_eq!(object.text("cmd"), Some("cut"));
        assert_eq!(
            (object.number("x", 0), object.number("y", 0), object.number("z", 5)),
            (Ok(-12), Ok(7), Ok(5))
        );
        assert_eq!((object.text("x"), object.text("z")), (None, None));
        assert_eq!(Object::read("{}"), Ok(Object::default()));
    }

    #[test]
    fn given_a_field_of_another_kind_or_too_large_when_asking_then_it_is_an_error() {
        let object = Object::read(r#"{"x":"a","y":70000}"#).unwrap();

        assert_eq!(object.number("x", 0_i16), Err("x deve essere un intero".to_owned()));
        assert_eq!(object.number("y", 0_i16), Err("y è fuori dai limiti".to_owned()));
    }

    #[test]
    fn given_something_else_when_reading_then_it_says_what_is_wrong() {
        for (line, error) in [
            ("", "manca {"),
            ("[]", "manca {"),
            ("{1:2}", "manca \""),
            (r#"{"a"#, "un testo non finisce"),
            (r#"{"a" 1}"#, "manca :"),
            (r#"{"a":1 "b":2}"#, "manca una virgola o la parentesi chiusa"),
            (r#"{"a":1"#, "manca una virgola o la parentesi chiusa"),
            (r#"{"a":1} {"#, "c'è altro dopo l'oggetto"),
            (r#"{"a":true}"#, "i valori sono testi o interi"),
            (r#"{"a":-}"#, "- non è un intero"),
            (r#"{"a":"b"#, "un testo non finisce"),
            (r#"{"a":"\n"}"#, "le sequenze di escape non servono"),
        ] {
            assert_eq!(Object::read(line), Err(error.to_owned()), "{line}");
        }
    }
}
