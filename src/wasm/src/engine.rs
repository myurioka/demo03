use crate::browser::{self, LoopClosure};
use crate::common::FRAME_SIZE;
use anyhow::{Result, anyhow};
use async_trait::async_trait;
use futures::channel::{
    mpsc::{UnboundedReceiver, unbounded},
    oneshot::channel,
};

use std::{cell::RefCell, collections::HashMap, rc::Rc, sync::Mutex};
use wasm_bindgen::{JsCast, JsValue, prelude::Closure};
use web_sys::{CanvasRenderingContext2d, HtmlImageElement, Touch, TouchEvent, TouchList};

#[derive(Clone, Copy, Default)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

pub enum Font {
    Larger,
    Middle,
    Smaller,
}
impl Font {
    pub fn get(&self) -> String {
        match self {
            Font::Larger => "24px MyFont".to_string(),
            Font::Middle => "18px MyFont".to_string(),
            Font::Smaller => "14px MyFont".to_string(),
            _ => "18px Myfont".to_string(),
        }
    }
}
pub enum Color {
    Black,
    DarkGreen,
    DeepGreen,
    MiddleGreen,
    Green,
    LightGreen,
    MintGreen,
    PaleGreen,
}
impl Color {
    pub fn get(&self) -> String {
        match self {
            Color::Black => "#000000".to_string(),
            Color::DarkGreen => "#1b271bff".to_string(),
            Color::DeepGreen => "#293d29ff".to_string(),
            Color::Green => "#2e492eff".to_string(),
            Color::LightGreen => "#395c39ff".to_string(),
            Color::MintGreen => "#72F285".to_string(),
            _ => "#428C47".to_string(),
        }
    }
}
pub enum Align {
    Center,
    Left,
    Right,
}
impl Align {
    pub fn get(&self) -> String {
        match self {
            Align::Center => "center".to_string(),
            Align::Left => "left".to_string(),
            Align::Right => "right".to_string(),
            _ => "center".to_string(),
        }
    }
}

pub struct Message {}
impl Message {
    pub fn new() -> Self {
        Message {}
    }
    pub fn draw(&self, renderer: &Renderer, msg: &[String], image: HtmlImageElement) {
        let _ = renderer.polygon(
            &Point { x: 400.0, y: 275.0 },
            &Point { x: 525.0, y: 150.0 },
            &Point { x: 526.0, y: 750.0 },
            &Point { x: 402.0, y: 625.0 },
            Color::Green,
        );
        let _ = renderer.polygon(
            &Point { x: -75.0, y: 150.0 },
            &Point { x: 50.0, y: 275.0 },
            &Point { x: 50.0, y: 625.0 },
            &Point { x: -75.0, y: 750.0 },
            Color::Green,
        );
        let _ = renderer.polygon(
            &Point { x: 325.0, y: 350.0 },
            &Point { x: 400.0, y: 275.0 },
            &Point { x: 400.0, y: 625.0 },
            &Point { x: 325.0, y: 550.0 },
            Color::Green,
        );

        let _ = renderer.polygon(
            &Point { x: 50.0, y: 275.0 },
            &Point { x: 125.0, y: 350.0 },
            &Point { x: 125.0, y: 550.0 },
            &Point { x: 50.0, y: 625.0 },
            Color::Green,
        );
        let mut _interval = 0.0;
        for _m in msg {
            let _ = renderer.text(
                &Point {
                    x: 50.0,
                    y: 360.0 + _interval,
                },
                _m,
                Align::Left,
                Font::Middle,
                Color::Green,
            );
            _interval += 20.0;
        }
    }
}

pub struct Renderer {
    context: CanvasRenderingContext2d,
}

impl Renderer {
    pub fn clear(&self) {
        self.context.clear_rect(
            0.0,
            0.0,
            browser::canvas().unwrap().client_width().into(),
            browser::canvas().unwrap().client_height().into(),
        );
    }
    pub fn draw_image(
        &self,
        image: &HtmlImageElement,
        _sx: f32,
        _sy: f32,
        _sw: f32,
        _sh: f32,
        _dx: f32,
        _dy: f32,
        _dw: f32,
        _dh: f32,
    ) {
        self.context.begin_path();
        let _ = self
            .context
            .draw_image_with_html_image_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
                image, _sx as f64, _sy as f64, _sw as f64, _sh as f64, _dx as f64, _dy as f64,
                _dw as f64, _dh as f64,
            )
            .expect("Drawing is throwing excecptions! Unrecoverable error.");
    }

    pub fn text(&self, point: &Point, text: &str, align: Align, font: Font, color: Color) {
        self.context.set_fill_style_str(&color.get());
        match align {
            Align::Center => self.context.set_text_align(&align.get()),
            Align::Left => self.context.set_text_align(&align.get()),
            Align::Right => self.context.set_text_align(&align.get()),
            _ => self.context.set_text_align(&align.get()),
        }
        self.context.set_font(&font.get());
        let _ = self.context.fill_text(text, point.x as f64, point.y as f64);
    }
    pub fn rect(&self, p: &Point, width: f32, height: f32, color: Color, alpha: f64) {
        self.context.set_global_alpha(alpha.into());
        self.context.set_stroke_style_str(&color.get());
        self.context.set_fill_style_str(&color.get());
        self.context.begin_path();
        self.context
            .rect(p.x as f64, p.y as f64, width as f64, height as f64);
        self.context.close_path();
        self.context.fill();
        self.context.set_global_alpha(1.0);
    }
    pub fn polygon(&self, a: &Point, b: &Point, c: &Point, d: &Point, color: Color) {
        self.context.set_stroke_style_str(&color.get());
        self.context.set_fill_style_str(&color.get());
        self.context.begin_path();
        self.context.move_to(a.x as f64, a.y as f64);
        self.context.line_to(b.x as f64, b.y as f64);
        self.context.line_to(c.x as f64, c.y as f64);
        self.context.line_to(d.x as f64, d.y as f64);
        self.context.line_to(a.x as f64, a.y as f64);
        self.context.close_path();
        self.context.stroke();
        self.context.fill();
    }
}

pub async fn load_image(source: &str) -> Result<HtmlImageElement> {
    let image = browser::new_image()?;
    let (complete_tx, complete_rx) = channel::<Result<()>>();
    let success_tx = Rc::new(Mutex::new(Some(complete_tx)));
    let error_tx = Rc::clone(&success_tx);
    let success_callback = browser::closure_once(move || {
        if let Some(success_tx) = success_tx.lock().ok().and_then(|mut opt| opt.take()) {
            if let Err(err) = success_tx.send(Ok(())) {
                error!("Could not send successful image loaded message! {:#?}", err);
            }
        }
    });

    let error_callback: Closure<dyn FnMut(JsValue)> = browser::closure_once(move |err| {
        if let Some(error_tx) = error_tx.lock().ok().and_then(|mut opt| opt.take()) {
            if let Err(err) = error_tx.send(Err(anyhow!("Error Loading Image: {:#?}", err))) {
                error!("Could not send error message on loading image! {:#?}", err);
            }
        }
    });

    image.set_onload(Some(success_callback.as_ref().unchecked_ref()));
    image.set_onerror(Some(error_callback.as_ref().unchecked_ref()));
    image.set_src(source);

    complete_rx.await??;

    Ok(image)
}

#[async_trait(?Send)]
pub trait Game {
    async fn initialize(&self) -> Result<Box<dyn Game>>;
    fn update(&mut self, keystate: &KeyState, touchstate: &TouchState);
    fn draw(&self, renderer: &Renderer);
}

pub struct GameLoop {
    last_frame: f64,
    accumulated_delta: f64,
}
type SharedLoopClosure = Rc<RefCell<Option<LoopClosure>>>;

impl GameLoop {
    pub async fn start(game: impl Game + 'static) -> Result<()> {
        let mut keyevent_receiver = prepare_input()?;
        let mut touch_receiver = prepare_touch_input()?;
        let mut game = game.initialize().await?;
        let mut game_loop = GameLoop {
            last_frame: browser::now()?.into(),
            accumulated_delta: 0.0,
        };

        let renderer = Renderer {
            context: browser::context()?,
        };

        let f: SharedLoopClosure = Rc::new(RefCell::new(None));
        let g = f.clone();

        let mut keystate = KeyState::new();
        let mut touchstate = TouchState::new(
            browser::canvas()?.offset_left(),
            browser::canvas().unwrap().client_width(),
            browser::canvas().unwrap().client_height(),
        );

        *g.borrow_mut() = Some(browser::create_raf_closure(move |perf: f64| {
            process_input(&mut keystate, &mut keyevent_receiver);
            process_touch_input(&mut touchstate, &mut touch_receiver);

            game_loop.accumulated_delta += perf - game_loop.last_frame;
            while game_loop.accumulated_delta > FRAME_SIZE {
                game.update(&keystate, &touchstate);
                game_loop.accumulated_delta -= FRAME_SIZE;
            }
            let _last_frame = browser::now().unwrap();
            game.draw(&renderer);
            game_loop.last_frame = _last_frame;

            let _ = browser::request_animation_frame(f.borrow().as_ref().unwrap());
        }));

        browser::request_animation_frame(
            g.borrow()
                .as_ref()
                .ok_or_else(|| anyhow!("GameLoop: Loop is None"))?,
        )?;
        Ok(())
    }
}

pub struct TouchState {
    x: i32,        // client_x
    y: i32,        // client_y
    s: bool,       // true: pressed, false: unpressed
    offset_x: i32, // Canvas offset
    screen_width: i32,
    screen_height: i32,
}
impl TouchState {
    fn new(offset_x: i32, screen_width: i32, screen_height: i32) -> Self {
        return TouchState {
            x: 0,
            y: 0,
            s: false,
            offset_x: offset_x,
            screen_width: screen_width,
            screen_height: screen_height,
        };
    }
    pub fn touch_pressed(&self) -> &str {
        let _width: i32 = (self.screen_width / 3) as i32;
        let _height: i32 = (self.screen_height / 3) as i32;
        let _x = self.x - self.offset_x;
        let _y = self.y;
        if self.s {
            if _x < _width && _y > _height && _y < 2 * _height {
                return "ArrowLeft";
            } else if _x > _width && _x < 2 * _width && _y < _height {
                return "ArrowUp";
            } else if _x > _width && _x < 2 * _width && _y > _height && _y < 2 * _height {
                return "Space";
            } else if _x > 2 * _width && _y > _height && _y < 2 * _height {
                return "ArrowRight";
            } else if _x > _width && _x < 2 * _width && _y > 2 * _height {
                return "ArrowDown";
            }
        }
        return "";
    }
    fn set_pressed(&mut self, _x: i32, _y: i32) {
        self.x = _x;
        self.y = _y;
        self.s = true;
    }

    fn set_released(&mut self) {
        self.s = false;
    }
}
enum TouchPress {
    TouchStart(TouchEvent),
    TouchEnd(),
}

fn process_touch_input(state: &mut TouchState, touch_receiver: &mut UnboundedReceiver<TouchPress>) {
    loop {
        match touch_receiver.try_next() {
            Ok(None) => break,
            Err(_err) => break,
            Ok(Some(evt)) => match evt {
                TouchPress::TouchStart(evt) => {
                    let _list: TouchList = evt.touches();
                    let _touch: Touch = _list.item(0).unwrap();
                    state.set_pressed(_touch.client_x(), _touch.client_y());
                }
                TouchPress::TouchEnd() => {
                    state.set_released();
                }
            },
        };
    }
}

// For Touch Input
fn prepare_touch_input() -> Result<UnboundedReceiver<TouchPress>> {
    let (touch_start_sender, touch_receiver) = unbounded();
    let touch_start_sender = Rc::new(RefCell::new(touch_start_sender));
    let touch_end_sender = Rc::clone(&touch_start_sender);
    let ontouchstart = browser::closure_wrap(Box::new(move |_touchcode: TouchEvent| {
        let _ = touch_start_sender
            .borrow_mut()
            .start_send(TouchPress::TouchStart(_touchcode));
    }) as Box<dyn FnMut(TouchEvent)>);
    let ontouchend = browser::closure_wrap(Box::new(move |_touchcode: TouchEvent| {
        let _ = touch_end_sender
            .borrow_mut()
            .start_send(TouchPress::TouchEnd());
    }) as Box<dyn FnMut(TouchEvent)>);

    browser::canvas()?.set_ontouchstart(Some(ontouchstart.as_ref().unchecked_ref()));
    browser::canvas()?.set_ontouchend(Some(ontouchend.as_ref().unchecked_ref()));
    ontouchstart.forget();
    ontouchend.forget();

    Ok(touch_receiver)
}

pub struct KeyState {
    pressed_keys: HashMap<String, web_sys::KeyboardEvent>,
}

impl KeyState {
    fn new() -> Self {
        return KeyState {
            pressed_keys: HashMap::new(),
        };
    }
    pub fn is_pressed(&self, code: &str) -> bool {
        self.pressed_keys.contains_key(code)
    }

    fn set_pressed(&mut self, code: &str, event: web_sys::KeyboardEvent) {
        self.pressed_keys.insert(code.into(), event);
    }

    fn set_released(&mut self, code: &str) {
        self.pressed_keys.remove(code.into());
    }
}

enum KeyPress {
    KeyUp(web_sys::KeyboardEvent),
    KeyDown(web_sys::KeyboardEvent),
}

fn process_input(state: &mut KeyState, keyevent_receiver: &mut UnboundedReceiver<KeyPress>) {
    loop {
        match keyevent_receiver.try_next() {
            Ok(None) => break,
            Err(_err) => break,
            Ok(Some(evt)) => match evt {
                KeyPress::KeyUp(evt) => state.set_released(&evt.code()),
                KeyPress::KeyDown(evt) => state.set_pressed(&evt.code(), evt),
            },
        };
    }
}

// For Keypress Input
fn prepare_input() -> Result<UnboundedReceiver<KeyPress>> {
    let (keydown_sender, keyevent_receiver) = unbounded();
    let keydown_sender = Rc::new(RefCell::new(keydown_sender));
    let keyup_sender = Rc::clone(&keydown_sender);
    let onkeydown = browser::closure_wrap(Box::new(move |keycode: web_sys::KeyboardEvent| {
        let _ = keydown_sender
            .borrow_mut()
            .start_send(KeyPress::KeyDown(keycode));
    }) as Box<dyn FnMut(web_sys::KeyboardEvent)>);

    let onkeyup = browser::closure_wrap(Box::new(move |keycode: web_sys::KeyboardEvent| {
        let _ = keyup_sender
            .borrow_mut()
            .start_send(KeyPress::KeyUp(keycode));
    }) as Box<dyn FnMut(web_sys::KeyboardEvent)>);

    browser::canvas()?.set_onkeydown(Some(onkeydown.as_ref().unchecked_ref()));
    browser::canvas()?.set_onkeyup(Some(onkeyup.as_ref().unchecked_ref()));
    onkeydown.forget();
    onkeyup.forget();

    Ok(keyevent_receiver)
}
