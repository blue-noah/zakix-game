//! Lo schermo, la lingua e il posto dei salvataggi.

use std::path::{Path, PathBuf};
use std::{fs, io};

use zakix_scene::{Language, View};

/// Il lato più lungo che la scena conosce, in punti.
const LONGEST: f64 = 2_000.0;

/// Una finestra, e quanto è grande sul suo schermo un punto della scena.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Screen {
    /// Ciò che vede la scena.
    pub view: View,
    /// Quanti punti veri fa un punto della scena.
    pub scale: f64,
}

impl Screen {
    /// Una finestra di `width` × `height` punti veri, su uno schermo che ne ha `density` per punto.
    #[must_use]
    pub fn new(width: u32, height: u32, density: f64) -> Self {
        let scale = density.max(f64::from(width.max(height)) / LONGEST);
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "sono al più 2 000")]
        let side = |side: u32| (f64::from(side) / scale) as u16;
        Self { view: View::new(side(width), side(height)), scale }
    }

    /// Da un punto vero a uno della scena.
    #[must_use]
    pub fn point(&self, x: f64, y: f64) -> (i16, i16) {
        #[expect(clippy::cast_possible_truncation, reason = "fuori dallo schermo ci si ferma al limite")]
        let whole = |value: f64| (value / self.scale) as i16;
        (whole(x), whole(y))
    }
}

/// La lingua, da una variabile come `LANG` o da un elenco di preferenze del sistema.
#[must_use]
pub fn language(name: &str) -> Language {
    if name.trim_start_matches(['(', '"', ' ', '\n']).starts_with("it") {
        Language::Italian
    } else {
        Language::English
    }
}

/// Dove si salva, nella cartella di casa.
#[must_use]
pub fn file(home: &Path) -> PathBuf {
    home.join("Library/Application Support/Zakix/records.txt")
}

/// Scrive un salvataggio tutto insieme: se qualcosa va male, resta quello di prima.
///
/// # Errors
///
/// La cartella o il file non si possono scrivere.
pub fn save(file: &Path, text: &str) -> io::Result<()> {
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    let draft = file.with_extension("new");
    fs::write(&draft, text)?;
    fs::rename(draft, file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_a_window_then_the_scene_sees_points_and_not_pixels() {
        let retina = Screen::new(2_560, 1_600, 2.0);

        assert_eq!(retina, Screen { view: View::new(1_280, 800), scale: 2.0 });
        assert_eq!(retina.point(200.0, 90.0), (100, 45));
    }

    #[test]
    fn given_a_huge_window_then_the_picture_grows_instead() {
        let huge = Screen::new(5_000, 2_500, 1.0);

        assert_eq!(huge, Screen { view: View::new(2_000, 1_000), scale: 2.5 });
    }

    #[test]
    fn given_the_language_of_the_system_then_italian_is_for_italians() {
        assert_eq!(language("it_IT.UTF-8"), Language::Italian);
        assert_eq!(language("(\n    \"it-IT\",\n    \"en-IT\"\n)"), Language::Italian);
        assert_eq!(language("en_US.UTF-8"), Language::English);
        assert_eq!(language(""), Language::English);
    }

    #[test]
    fn given_a_save_then_it_replaces_the_one_before_and_makes_its_folder() {
        let home = std::env::temp_dir().join(format!("zakix-{}", std::process::id()));
        let file = file(&home);

        save(&file, "uno").unwrap();
        save(&file, "due").unwrap();

        assert_eq!(fs::read_to_string(&file).unwrap(), "due");
        assert_eq!(fs::read_dir(file.parent().unwrap()).unwrap().count(), 1);
        assert!(save(&file.join("sotto un file"), "tre").is_err());
        assert!(save(Path::new("/"), "tre").is_err());
        fs::remove_dir_all(home).unwrap();
    }
}
