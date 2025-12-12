use iced::widget::{button, container, text};
use iced::{Fill, Font, Theme, Element};
use iced::window::{self, icon};
use image::GenericImageView;
use std::fs;

struct State {
    toggled: bool,
    username: String,
}

impl Default for State {
    fn default() -> Self {
        Self {
            toggled: false,
            username: "Kenobi".to_string(),
        }
    }
}

#[derive(Debug, Clone)]
enum Message {
    Toggle,
}

fn main() -> iced::Result {
    iced::application(new, update, view)
        .window(window::Settings {
            icon: make_icon(),
            ..Default::default()
        })
        .run()
}

fn new() -> State {
    State::default()
}

fn make_icon() -> Option<window::Icon> {
    if let Ok(bytes) = fs::read("assets/icon.png") {
        if let Ok(img) = image::load_from_memory(&bytes) {
            let rgba = img.to_rgba8().into_raw();
            let (w, h) = img.dimensions();
            if let Ok(ic) = icon::from_rgba(rgba, w, h) {
                return Some(ic);
            }
        }
    }
    let w = 64u32;
    let h = 64u32;
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let idx = ((y * w + x) * 4) as usize;
            rgba[idx] = 0x33;       // R
            rgba[idx + 1] = 0x99;   // G
            rgba[idx + 2] = 0xFF;   // B
            rgba[idx + 3] = 0xFF;   // A
        }
    }
    icon::from_rgba(rgba, w, h).ok()
}
fn update(state: &mut State, message: Message) {
    match message {
        Message::Toggle => {
            state.toggled = !state.toggled;
            state.username = state.toggled.to_string()
        }
    }
}

fn view(state: &State) -> Element<'_, Message> {
    let content: String = if state.toggled {
        format!("22General Kenobi!\n- Hello there! {}", state.username)
    } else {
        "- Hello there!\n- General Kenobi!".to_string()
    };


    let label = text(content)
        .font(Font::MONOSPACE)
        .size(30)
        .line_height(1.5)
        .style(|theme: &Theme| iced::widget::text::Style {
            color: Some(theme.palette().primary),
        });

    container(
        button(label).on_press(Message::Toggle))
        .center_x(Fill)
        .center_y(Fill)
        .into()
}
