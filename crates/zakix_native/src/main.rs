//! La finestra sul Mac: gli eventi entrano in un [`zakix_play::Player`], i quadri vanno alla GPU.
//! Nessuna regola di gioco, qui.

#[cfg(target_os = "macos")]
fn main() -> Result<(), zakix_native::gpu::Error> {
    window::run()
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("Zakix, per ora, apre una finestra solo sul Mac.");
}

/// Il ciclo degli eventi di winit.
#[cfg(target_os = "macos")]
mod window {
    use std::path::PathBuf;
    use std::process::Command;
    use std::sync::Arc;
    use std::time::{Instant, SystemTime, UNIX_EPOCH};
    use std::{env, fs};

    use super::speaker::Speaker;
    use winit::application::ApplicationHandler;
    use winit::dpi::LogicalSize;
    use winit::event::{ElementState, KeyEvent, MouseButton, WindowEvent};
    use winit::event_loop::{ActiveEventLoop, EventLoop};
    use winit::keyboard::{KeyCode, PhysicalKey};
    use winit::window::{Fullscreen, Window, WindowId};
    use zakix_audio::Cue;
    use zakix_core::game::Mode;
    use zakix_native::gpu::{Error, Gpu};
    use zakix_native::keys::{self, Key};
    use zakix_native::place::{self, Screen};
    use zakix_play::{Day, Player, Setup};
    use zakix_scene::{List, View};

    struct App {
        player: Player,
        list: List,
        speaker: Option<Speaker>,
        file: PathBuf,
        window: Option<(Arc<Window>, Gpu, Screen)>,
        mouse: (f64, f64),
        last: Instant,
        /// Perché ci si è fermati, se non è per scelta di chi gioca.
        trouble: Option<Error>,
    }

    /// Una preferenza del sistema, come la scrive `defaults`.
    fn preference(words: &[&str]) -> String {
        let answer = Command::new("/usr/bin/defaults").arg("read").args(words).output();
        answer.map_or_else(|_| String::new(), |answer| String::from_utf8_lossy(&answer.stdout).into_owned())
    }

    fn now() -> (Day, u32) {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
        (Day::of(now.as_secs()), now.subsec_nanos())
    }

    pub fn run() -> Result<(), Error> {
        let file = place::file(&PathBuf::from(env::var_os("HOME").ok_or("manca HOME")?));
        let (day, seed) = now();
        let setup = Setup {
            view: View::new(1_000, 760),
            language: place::language(&preference(&["-g", "AppleLanguages"])),
            calm: preference(&["com.apple.universalaccess", "reduceMotion"]).trim() == "1",
            day,
            seed,
        };
        let mut app = App {
            player: Player::new(setup, &fs::read_to_string(&file).unwrap_or_default()),
            list: List::new(),
            speaker: Speaker::open().inspect_err(|error| eprintln!("Zakix: senza suono: {error}")).ok(),
            file,
            window: None,
            mouse: (0.0, 0.0),
            last: Instant::now(),
            trouble: None,
        };
        EventLoop::new()?.run_app(&mut app)?;
        app.trouble.map_or(Ok(()), Err)
    }

    impl App {
        fn open(&mut self, events: &ActiveEventLoop) -> Result<(), Error> {
            let looks = Window::default_attributes()
                .with_title("Zakix")
                .with_inner_size(LogicalSize::new(1_000, 760))
                .with_min_inner_size(LogicalSize::new(320, 420));
            let window = Arc::new(events.create_window(looks)?);
            let size = window.inner_size();
            let gpu = Gpu::new(Arc::clone(&window), size.width, size.height)?;
            let screen = Screen::new(size.width, size.height, window.scale_factor());
            self.player.resize(screen.view);
            self.last = Instant::now();
            window.request_redraw();
            self.window = Some((window, gpu, screen));
            Ok(())
        }

        fn measure(&mut self) {
            if let Some((window, gpu, screen)) = &mut self.window {
                let size = window.inner_size();
                gpu.resize(size.width, size.height);
                *screen = Screen::new(size.width, size.height, window.scale_factor());
                self.player.resize(screen.view);
            }
        }

        fn frame(&mut self) {
            let loud = self.player.records().sound;
            let passed = self.last.elapsed();
            self.last = Instant::now();
            self.player.advance(
                u32::try_from(passed.as_micros()).unwrap_or(u32::MAX),
                &mut |session, events| {
                    if let (true, Some(speaker), Some(cue)) =
                        (loud, &mut self.speaker, Cue::of(session, events))
                    {
                        speaker.play(cue, session.game().world_index());
                    }
                },
            );
            self.player.draw(&mut self.list);
            if let Some((window, gpu, screen)) = &mut self.window {
                gpu.draw(&self.list, screen.scale);
                window.request_redraw();
            }
            if let Some(text) = self.player.save()
                && let Err(error) = place::save(&self.file, text)
            {
                eprintln!("Zakix: i record non si salvano: {error}");
            }
        }

        fn key(&mut self, code: KeyCode, down: bool) {
            match keys::key(code) {
                Some(Key::Hold(button)) => self.player.hold(button, down),
                Some(Key::Cut) if down => self.player.strike(),
                Some(Key::Pause) if down => self.player.pause(!self.player.paused()),
                Some(Key::Again) if down => self.player.again(),
                Some(Key::Play(mode)) if down => self.play(mode),
                Some(Key::Sound) if down => self.sound(),
                Some(Key::FullScreen) if down => self.full_screen(),
                _ => {}
            }
        }

        fn play(&mut self, mode: Mode) {
            self.player.today(now().0);
            self.player.play(mode);
        }

        fn sound(&mut self) {
            let on = !self.player.records().sound;
            self.player.sound(on);
            if let (false, Some(speaker)) = (on, &self.speaker) {
                speaker.hush();
            }
        }

        fn full_screen(&self) {
            if let Some((window, ..)) = &self.window {
                let full = window.fullscreen().is_none().then_some(Fullscreen::Borderless(None));
                window.set_fullscreen(full);
            }
        }

        fn mouse(&mut self, state: ElementState) {
            if state == ElementState::Released {
                self.player.release();
            } else if let Some((_, _, screen)) = &self.window {
                let (x, y) = screen.point(self.mouse.0, self.mouse.1);
                self.player.press(x, y);
            }
        }
    }

    impl ApplicationHandler for App {
        fn resumed(&mut self, events: &ActiveEventLoop) {
            if self.window.is_none()
                && let Err(error) = self.open(events)
            {
                self.trouble = Some(error);
                events.exit();
            }
        }

        fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
            match event {
                WindowEvent::CloseRequested => events.exit(),
                WindowEvent::RedrawRequested => self.frame(),
                WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => self.measure(),
                WindowEvent::Focused(false) => self.player.pause(true),
                WindowEvent::CursorMoved { position, .. } => {
                    self.mouse = (position.x, position.y);
                    if let Some((_, _, screen)) = &self.window {
                        let (x, y) = screen.point(position.x, position.y);
                        self.player.slide(x, y);
                    }
                }
                WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => self.mouse(state),
                WindowEvent::KeyboardInput {
                    event: KeyEvent { physical_key: PhysicalKey::Code(code), state, repeat: false, .. },
                    ..
                } => self.key(code, state.is_pressed()),
                _ => {}
            }
        }
    }
}

/// L'uscita audio: riceve dei suoni già calcolati, e li dà a cpal.
#[cfg(target_os = "macos")]
mod speaker {
    use std::sync::Arc;
    use std::sync::mpsc::{Sender, channel};

    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use zakix_audio::{Cue, Mixer, Shelf};
    use zakix_native::gpu::Error;

    /// Suona. Se non c'è una scheda audio si gioca in silenzio.
    pub struct Speaker {
        _stream: cpal::Stream,
        shelf: Shelf,
        /// Un suono, o niente per zittire tutto.
        orders: Sender<Option<Arc<[f32]>>>,
    }

    impl Speaker {
        pub fn open() -> Result<Self, Error> {
            let device = cpal::default_host().default_output_device().ok_or("nessuna uscita audio")?;
            let supported = device.default_output_config()?;
            if supported.sample_format() != cpal::SampleFormat::F32 {
                return Err("l'uscita audio non vuole campioni f32".into());
            }
            let config = supported.config();
            let (rate, channels) = (config.sample_rate, usize::from(config.channels));
            let (orders, received) = channel::<Option<Arc<[f32]>>>();
            let mut mixer = Mixer::default();
            let stream = device.build_output_stream(
                config,
                move |out: &mut [f32], _: &cpal::OutputCallbackInfo| {
                    for order in received.try_iter() {
                        match order {
                            Some(sound) => mixer.play(sound),
                            None => mixer.hush(),
                        }
                    }
                    mixer.fill(out, channels);
                },
                |error| eprintln!("Zakix, audio: {error}"),
                None,
            )?;
            stream.play()?;
            Ok(Self { _stream: stream, shelf: Shelf::new(rate), orders })
        }

        pub fn play(&mut self, cue: Cue, world: usize) {
            // Se il filo dell'audio si è fermato, si gioca in silenzio.
            let _ = self.orders.send(Some(self.shelf.take(cue, world)));
        }

        pub fn hush(&self) {
            let _ = self.orders.send(None);
        }
    }
}
