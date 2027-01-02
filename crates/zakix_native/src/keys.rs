//! Che cosa fa ogni tasto. Conta il posto sulla tastiera, non la lettera: WASD resta una croce ovunque.

use winit::keyboard::KeyCode;
use zakix_core::game::Mode;
use zakix_play::Button;

/// Ciò che chiede un tasto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    /// Muove il cursore finché è premuto.
    Hold(Button),
    /// Taglia.
    Cut,
    /// Ferma e riprende.
    Pause,
    /// Ricomincia.
    Again,
    /// Comincia una partita in un modo.
    Play(Mode),
    /// Accende e spegne il suono.
    Sound,
    /// Passa a tutto schermo, o torna alla finestra.
    FullScreen,
}

/// Il compito di un tasto, se ne ha uno.
#[must_use]
pub const fn key(code: KeyCode) -> Option<Key> {
    Some(match code {
        KeyCode::ArrowLeft | KeyCode::KeyA => Key::Hold(Button::Left),
        KeyCode::ArrowRight | KeyCode::KeyD => Key::Hold(Button::Right),
        KeyCode::ArrowUp | KeyCode::KeyW => Key::Hold(Button::Up),
        KeyCode::ArrowDown | KeyCode::KeyS => Key::Hold(Button::Down),
        KeyCode::Space | KeyCode::Enter => Key::Cut,
        KeyCode::KeyP | KeyCode::Escape => Key::Pause,
        KeyCode::KeyR => Key::Again,
        KeyCode::Digit1 => Key::Play(Mode::Tension),
        KeyCode::Digit2 => Key::Play(Mode::Daily),
        KeyCode::Digit3 => Key::Play(Mode::Flow),
        KeyCode::KeyM => Key::Sound,
        KeyCode::KeyF => Key::FullScreen,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_arrows_or_wasd_then_they_hold_the_same_four_directions() {
        for (arrow, letter, button) in [
            (KeyCode::ArrowLeft, KeyCode::KeyA, Button::Left),
            (KeyCode::ArrowRight, KeyCode::KeyD, Button::Right),
            (KeyCode::ArrowUp, KeyCode::KeyW, Button::Up),
            (KeyCode::ArrowDown, KeyCode::KeyS, Button::Down),
        ] {
            assert_eq!(key(arrow), Some(Key::Hold(button)));
            assert_eq!(key(letter), key(arrow));
        }
    }

    #[test]
    fn given_the_other_keys_then_each_has_its_job_or_none() {
        assert_eq!((key(KeyCode::Space), key(KeyCode::Enter)), (Some(Key::Cut), Some(Key::Cut)));
        assert_eq!((key(KeyCode::KeyP), key(KeyCode::Escape)), (Some(Key::Pause), Some(Key::Pause)));
        assert_eq!((key(KeyCode::KeyR), key(KeyCode::KeyF)), (Some(Key::Again), Some(Key::FullScreen)));
        assert_eq!(key(KeyCode::KeyM), Some(Key::Sound));
        let modes = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3].map(key);
        assert_eq!(modes, [Mode::Tension, Mode::Daily, Mode::Flow].map(|mode| Some(Key::Play(mode))));
        assert_eq!(key(KeyCode::KeyQ), None);
    }
}
