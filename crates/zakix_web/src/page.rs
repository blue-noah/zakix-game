//! La pagina: misure, comandi, pulsanti, salvataggi.

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::prelude::*;
use web_sys::{
    Document, Event, Gamepad, HtmlCanvasElement, HtmlElement, KeyboardEvent, PointerEvent, Window,
};
use zakix_audio::Cue;
use zakix_core::game::Mode;
use zakix_play::{Button, Day, Player, Setup};
use zakix_scene::{Language, List, View};

use crate::canvas::Painter;
use crate::sound::Sound;

const SAVE: &str = "zakix";
const MODES: [(Mode, &str); 3] = [(Mode::Tension, "tension"), (Mode::Daily, "daily"), (Mode::Flow, "flow")];
/// Oltre questi punti veri per punto non si vede differenza, e si disegna di più.
const SHARPEST: f64 = 3.0;
/// Il lato più lungo che la scena conosce.
const LONGEST: f64 = 2_000.0;

struct App {
    window: Window,
    document: Document,
    canvas: HtmlCanvasElement,
    painter: Painter,
    player: Player,
    list: List,
    sound: Sound,
    last: f64,
    /// Quanti punti della pagina fa uno della scena: 1, se non è uno schermo enorme.
    page: f64,
    /// Il dito che sta tagliando: gli altri non contano.
    finger: Option<i32>,
    /// I pulsanti del gamepad un quadro fa: direzioni e taglio.
    pad: [bool; 5],
    told: String,
}

type Shared = Rc<RefCell<App>>;
type Frame = Closure<dyn FnMut(f64)>;

#[expect(clippy::cast_possible_truncation, reason = "una conversione così si ferma ai limiti del tipo")]
fn whole(value: f64) -> i16 {
    value as i16
}

fn today() -> Day {
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "i secondi dal 1970")]
    Day::of((js_sys::Date::now() / 1_000.0) as u64)
}

impl App {
    fn find(&self, id: &str) -> Option<HtmlElement> {
        self.document.get_element_by_id(id)?.dyn_into().ok()
    }

    /// Porta il canvas alla misura che ha nella pagina.
    fn measure(&mut self) {
        let (width, height) = (f64::from(self.canvas.client_width()), f64::from(self.canvas.client_height()));
        self.page = (width.max(height) / LONGEST).max(1.0);
        let sharp = self.window.device_pixel_ratio().min(SHARPEST);
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "misure di schermo")]
        let pixels = |side: f64| (side * sharp) as u32;
        if (self.canvas.width(), self.canvas.height()) != (pixels(width), pixels(height)) {
            self.canvas.set_width(pixels(width));
            self.canvas.set_height(pixels(height));
        }
        self.painter.zoom(self.page * sharp);
        let side = |side: f64| whole(side / self.page).unsigned_abs();
        self.player.resize(View::new(side(width), side(height)));
    }

    fn frame(&mut self, now: f64) -> Result<(), JsValue> {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "microsecondi di un quadro"
        )]
        let micros = ((now - self.last).max(0.0) * 1_000.0) as u32;
        self.last = now;
        self.gamepad();
        let loud = self.player.records().sound;
        self.player.advance(micros, &mut |session, events| {
            if let (true, Some(cue)) = (loud, Cue::of(session, events)) {
                self.sound.play(cue, session.game().world_index());
            }
        });
        self.player.draw(&mut self.list);
        self.painter.draw(&self.list, self.canvas.width().into(), self.canvas.height().into())?;
        if let Some(text) = self.player.save()
            && let Ok(Some(storage)) = self.window.local_storage()
        {
            // Senza spazio, o in una finestra privata, si gioca lo stesso.
            let _ = storage.set_item(SAVE, text);
        }
        self.tell()
    }

    /// Dice alla pagina com'è la partita: ai pulsanti, a chi non vede lo schermo e alle prove.
    fn tell(&mut self) -> Result<(), JsValue> {
        let session = self.player.session();
        let state = if session.over() {
            "over"
        } else if self.player.paused() {
            "paused"
        } else if session.started() {
            "playing"
        } else {
            "ready"
        };
        let told = format!(
            "{state} {} {} {:?} {:?} {:?}",
            session.cuts(),
            session.score(),
            session.mode(),
            (self.player.records().sound, self.sound.ready()),
            self.player.cursor(),
        );
        if told == self.told {
            return Ok(());
        }
        let data = self.canvas.dataset();
        data.set("state", state)?;
        data.set("cuts", &session.cuts().to_string())?;
        data.set("score", &session.score().to_string())?;
        if let Some(at) = self.player.cursor() {
            data.set("cursor", &format!("{},{}", at.x(), at.y()))?;
        }
        data.set("audio", if self.sound.ready() { "running" } else { "waiting" })?;
        if let Some(button) = self.find("sound") {
            let on = self.player.records().sound;
            button.set_attribute("aria-pressed", if on { "true" } else { "false" })?;
        }
        for (mode, id) in MODES {
            if let Some(button) = self.find(id) {
                button
                    .set_attribute("aria-pressed", if session.mode() == mode { "true" } else { "false" })?;
            }
        }
        if let Some(status) = self.find("status") {
            let words = if state == "over" {
                status.dataset().get("points").unwrap_or_default()
            } else {
                String::new()
            };
            let score = if state == "over" { session.score().to_string() } else { String::new() };
            status.set_text_content(Some(&format!("{score} {words}")));
        }
        self.told = told;
        Ok(())
    }

    fn place(&self, event: &PointerEvent) -> (i16, i16) {
        (whole(f64::from(event.offset_x()) / self.page), whole(f64::from(event.offset_y()) / self.page))
    }

    fn key(&mut self, event: &KeyboardEvent, down: bool) {
        self.sound.wake();
        if event.ctrl_key() || event.meta_key() || event.alt_key() {
            return;
        }
        let code = event.code();
        let button = match code.as_str() {
            "ArrowLeft" | "KeyA" => Some(Button::Left),
            "ArrowRight" | "KeyD" => Some(Button::Right),
            "ArrowUp" | "KeyW" => Some(Button::Up),
            "ArrowDown" | "KeyS" => Some(Button::Down),
            _ => None,
        };
        if let Some(button) = button {
            event.prevent_default();
            self.player.hold(button, down);
            return;
        }
        // Con il fuoco su un pulsante della pagina, spazio e invio premono quello.
        let on_button = self.document.active_element().is_some_and(|element| element.tag_name() == "BUTTON");
        if !down || event.repeat() {
            return;
        }
        match code.as_str() {
            "Space" | "Enter" if !on_button => {
                event.prevent_default();
                self.player.strike();
            }
            "KeyP" | "Escape" => self.player.pause(!self.player.paused()),
            "KeyM" => self.player.sound(!self.player.records().sound),
            "KeyR" => self.player.again(),
            _ => {}
        }
    }

    fn gamepad(&mut self) {
        let Ok(pads) = self.window.navigator().get_gamepads() else { return };
        let Some(pad) = pads.iter().find_map(|pad| pad.dyn_into::<Gamepad>().ok()) else { return };
        let buttons = pad.buttons();
        let pressed = |index: u32| {
            buttons.get(index).dyn_into::<web_sys::GamepadButton>().is_ok_and(|button| button.pressed())
        };
        let axis = |index: u32| pad.axes().get(index).as_f64().unwrap_or(0.0);
        let now = [
            pressed(14) || axis(0) < -0.5,
            pressed(15) || axis(0) > 0.5,
            pressed(12) || axis(1) < -0.5,
            pressed(13) || axis(1) > 0.5,
            pressed(0) || pressed(1),
        ];
        for (index, button) in [Button::Left, Button::Right, Button::Up, Button::Down].into_iter().enumerate()
        {
            if now[index] != self.pad[index] {
                self.player.hold(button, now[index]);
            }
        }
        if now[4] && !self.pad[4] {
            self.player.strike();
        }
        self.pad = now;
    }
}

/// Collega un evento a ciò che fa. Resta collegato finché c'è la pagina.
fn on<E: JsCast + 'static>(
    target: &web_sys::EventTarget,
    name: &str,
    app: &Shared,
    act: impl Fn(&mut App, &E) + 'static,
) -> Result<(), JsValue> {
    let app = Rc::clone(app);
    let heard = Closure::<dyn FnMut(Event)>::new(move |event: Event| {
        act(&mut app.borrow_mut(), event.unchecked_ref());
    });
    target.add_event_listener_with_callback(name, heard.as_ref().unchecked_ref())?;
    heard.forget();
    Ok(())
}

pub fn start() -> Result<(), JsValue> {
    let window = web_sys::window().ok_or("manca la finestra")?;
    let document = window.document().ok_or("manca il documento")?;
    let canvas: HtmlCanvasElement =
        document.get_element_by_id("game").ok_or("manca il canvas #game")?.dyn_into()?;
    let saved =
        window.local_storage().ok().flatten().and_then(|storage| storage.get_item(SAVE).ok().flatten());
    let italian = window.navigator().language().is_some_and(|language| language.starts_with("it"));
    let calm = window.match_media("(prefers-reduced-motion: reduce)")?.is_some_and(|query| query.matches());
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "un numero a caso")]
    let seed = (js_sys::Math::random() * f64::from(u32::MAX)) as u32;
    let setup = Setup {
        view: View::new(375, 740),
        language: if italian { Language::Italian } else { Language::English },
        calm,
        day: today(),
        seed,
    };
    let app = Rc::new(RefCell::new(App {
        painter: Painter::new(&canvas)?,
        player: Player::new(setup, &saved.unwrap_or_default()),
        list: List::new(),
        sound: Sound::default(),
        last: window.performance().map_or(0.0, |clock| clock.now()),
        page: 1.0,
        finger: None,
        pad: [false; 5],
        told: String::new(),
        window: window.clone(),
        document: document.clone(),
        canvas: canvas.clone(),
    }));
    app.borrow_mut().measure();
    listen(&window, &document, &canvas, &app)?;

    // Il ciclo dei quadri: ognuno chiede il prossimo.
    let next: Rc<RefCell<Option<Frame>>> = Rc::default();
    let again = Rc::clone(&next);
    let frames = window.clone();
    *next.borrow_mut() = Some(Closure::new(move |now: f64| {
        if let Err(error) = app.borrow_mut().frame(now) {
            wasm_bindgen::throw_val(error);
        }
        if let Some(frame) = &*again.borrow() {
            let _ = frames.request_animation_frame(frame.as_ref().unchecked_ref());
        }
    }));
    if let Some(frame) = &*next.borrow() {
        window.request_animation_frame(frame.as_ref().unchecked_ref())?;
    }
    Ok(())
}

fn listen(
    window: &Window,
    document: &Document,
    canvas: &HtmlCanvasElement,
    app: &Shared,
) -> Result<(), JsValue> {
    on(canvas, "pointerdown", app, |app, event: &PointerEvent| {
        if app.finger.is_none() && event.button() == 0 {
            // Il dito continua a contare anche se esce dal canvas.
            let _ = app.canvas.set_pointer_capture(event.pointer_id());
            app.finger = Some(event.pointer_id());
            let (x, y) = app.place(event);
            app.player.press(x, y);
        }
    })?;
    on(canvas, "pointermove", app, |app, event: &PointerEvent| {
        if app.finger == Some(event.pointer_id()) {
            let (x, y) = app.place(event);
            app.player.slide(x, y);
        }
    })?;
    on(canvas, "pointerup", app, |app, event: &PointerEvent| {
        // Con un dito il gesto che fa partire il suono è questo, non quando si appoggia.
        app.sound.wake();
        if app.finger == Some(event.pointer_id()) {
            app.finger = None;
            app.player.release();
        }
    })?;
    on(canvas, "pointercancel", app, |app, event: &PointerEvent| {
        if app.finger == Some(event.pointer_id()) {
            app.finger = None;
            app.player.cancel();
        }
    })?;
    on(window, "keydown", app, |app, event: &KeyboardEvent| app.key(event, true))?;
    on(window, "keyup", app, |app, event: &KeyboardEvent| app.key(event, false))?;
    on(window, "resize", app, |app, _: &Event| app.measure())?;
    on(window, "blur", app, |app, _: &Event| app.player.pause(true))?;
    on(document, "visibilitychange", app, |app, _: &Event| {
        if app.document.hidden() {
            app.player.pause(true);
        } else {
            // Può essere passata la mezzanotte.
            app.player.today(today());
        }
    })?;
    if let Some(button) = document.get_element_by_id("sound") {
        on(&button, "click", app, |app, event: &Event| {
            app.sound.wake();
            app.player.sound(!app.player.records().sound);
            leave(event);
        })?;
    }
    for (mode, id) in MODES {
        if let Some(button) = document.get_element_by_id(id) {
            on(&button, "click", app, move |app, event: &Event| {
                app.player.today(today());
                app.player.play(mode);
                app.sound.wake();
                leave(event);
            })?;
        }
    }
    Ok(())
}

/// Dopo un clic la tastiera torna al gioco, tranne per chi arriva al pulsante con il tabulatore: i clic della
/// tastiera hanno zero come dettaglio.
fn leave(event: &Event) {
    let pointed = event.dyn_ref::<web_sys::MouseEvent>().is_some_and(|event| event.detail() > 0);
    if let (Some(target), true) = (event.current_target(), pointed) {
        let _ = target.unchecked_into::<HtmlElement>().blur();
    }
}
