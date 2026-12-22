use iced::widget::{Space, button, container, row, text};
use iced::{
    Alignment, Border, Color, Element, Length, Point, Size, Subscription, Task, time, window,
};
use ravenshell::config::ConfigLoader;
use ravenshell::config::service::spawn_wallpaper_hot_reload;
use std::path::PathBuf;
use std::time::Duration;

#[derive(Default)]
struct Dock {
    clock: String,
    active: usize,
}

#[derive(Debug, Clone)]
enum Message {
    Tick,
    Clicked(usize),
    Quit,
}

fn main() -> iced::Result {
    // Hot-reload `wallpaper.json` (config root overridable for tests via
    // RAVENSHELL_CONFIG_DIR). The service prints every accepted reload.
    let config_root = std::env::var_os("RAVENSHELL_CONFIG_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(ConfigLoader::default_root);
    let _wallpaper_hot_reload = spawn_wallpaper_hot_reload(config_root);

    iced::application("dock", update, view)
        .window(window::Settings {
            size: Size::new(520.0, 64.0),
            // adjust for your screen: x = (screen_w - 520) / 2, y = screen_h - 64 - margin
            position: window::Position::Centered,
            decorations: false,
            transparent: true,
            resizable: false,
            level: window::Level::AlwaysOnTop,
            ..Default::default()
        })
        .style(|_, _| iced::application::Appearance {
            background_color: Color::TRANSPARENT,
            text_color: Color::WHITE,
        })
        .subscription(|_| time::every(Duration::from_secs(1)).map(|_| Message::Tick))
        .run()
}

fn update(d: &mut Dock, msg: Message) -> Task<Message> {
    match msg {
        Message::Tick => d.clock = chrono::Local::now().format("%H:%M:%S").to_string(),
        Message::Clicked(i) => d.active = i,
        Message::Quit => return iced::exit(),
    }
    Task::none()
}

fn view(d: &Dock) -> Element<Message> {
    let icons = ["Files", "Web", "Term", "Music", "Mail"];

    let mut items = row![].spacing(8).align_y(Alignment::Center);
    for (i, name) in icons.iter().enumerate() {
        let b = button(text(*name).size(14))
            .padding([10, 14])
            .on_press(Message::Clicked(i));
        items = items.push(if i == d.active {
            b
        } else {
            b.style(button::secondary)
        });
    }
    items = items
        .push(Space::with_width(Length::Fill))
        .push(text(&d.clock).size(14))
        .push(button("x").on_press(Message::Quit));

    container(items)
        .padding(8)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_| container::Style {
            background: Some(Color::from_rgba(0.08, 0.08, 0.1, 0.88).into()),
            border: Border {
                radius: 18.0.into(),
                ..Default::default()
            },
            ..Default::default()
        })
        .into()
}
