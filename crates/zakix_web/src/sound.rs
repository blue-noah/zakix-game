//! I suoni nel browser, con `WebAudio` (ADR 0010).

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use wasm_bindgen::prelude::*;
use web_sys::{AudioBuffer, AudioContext, AudioContextState};
use zakix_audio::{Cue, render};

/// Il browser non fa suonare niente prima di un gesto: fino ad allora non c'è un contesto.
#[derive(Default)]
pub struct Sound {
    context: Option<AudioContext>,
    known: HashMap<(Cue, usize), AudioBuffer>,
}

impl Sound {
    /// C'è stato un gesto: da qui si può suonare. Anche dopo una pausa decisa dal sistema.
    pub fn wake(&mut self) {
        if self.context.is_none() {
            self.context = AudioContext::new().ok();
        }
        if let Some(context) = &self.context
            && context.state() != AudioContextState::Running
        {
            // Se il browser rifiuta, si riprova al prossimo gesto.
            let _ = context.resume();
        }
    }

    /// Se sta suonando, o può farlo.
    pub fn ready(&self) -> bool {
        self.context.as_ref().is_some_and(|context| context.state() == AudioContextState::Running)
    }

    /// Suona ciò che è successo in un mondo. Un suono mancato non ferma il gioco.
    pub fn play(&mut self, cue: Cue, world: usize) {
        if self.ready() {
            let _ = self.try_play(cue, world);
        }
    }

    fn try_play(&mut self, cue: Cue, world: usize) -> Result<(), JsValue> {
        let Some(context) = &self.context else { return Ok(()) };
        if let Entry::Vacant(place) = self.known.entry((cue, world)) {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "campioni al secondo"
            )]
            let samples = render(cue, world, context.sample_rate() as u32);
            let length = u32::try_from(samples.len()).unwrap_or_default();
            let buffer = context.create_buffer(1, length, context.sample_rate())?;
            buffer.copy_to_channel(&samples, 0)?;
            place.insert(buffer);
        }
        let source = context.create_buffer_source()?;
        source.set_buffer(self.known.get(&(cue, world)));
        source.connect_with_audio_node(&context.destination())?;
        source.start()
    }
}
