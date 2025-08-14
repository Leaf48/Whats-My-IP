use std::{net::IpAddr, time::Duration};

use iced::{
    time,
    widget::{button, column, container, text},
    Color, Element, Font, Length, Size, Subscription, Task,
};

#[tokio::main]
pub async fn main() -> iced::Result {
    iced::application("What is My IP", IP::update, IP::view)
        .window_size(Size::new(300.0, 80.0))
        .resizable(false)
        .level(iced::window::Level::AlwaysOnTop)
        .subscription(IP::subscription)
        .run_with(|| (IP::new(), Task::done(Message::Update)))
}

#[derive(Debug)]
struct IP {
    old: Option<IpAddr>,
    current: Option<IpAddr>,
}

#[derive(Debug, Clone)]
pub enum Message {
    Update,
    Fetched(Result<IpAddr, String>),
    CopyToClipboard(String),
}

impl IP {
    fn new() -> Self {
        Self {
            current: None,
            old: None,
        }
    }

    // Issue Message::Update periodically
    fn subscription(&self) -> Subscription<Message> {
        time::every(Duration::from_secs(10)).map(|_| Message::Update)
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            // Dispatch fetch_ip func result by calling Message::Fetched
            Message::Update => Task::perform(fetch_ip(), Message::Fetched),
            Message::Fetched(Ok(ip)) => {
                println!("Updating...");
                self.old = self.current;
                self.current = Some(ip);
                Task::none()
            }
            Message::Fetched(Err(err)) => {
                eprintln!("{}", err);
                Task::none()
            }
            Message::CopyToClipboard(ip) => iced::clipboard::write::<Message>(ip),
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let ip_text = self
            .current
            .map(|v| v.to_string())
            .unwrap_or("No IP".into());

        let background_color = if self.current != self.old {
            iced::Background::Color([1.0, 0.0, 0.0].into())
        } else {
            iced::Background::Color([0.0, 0.0, 0.0].into())
        };

        container(column![button(
            container(
                text(ip_text.clone())
                    .size(32)
                    .font(Font {
                        weight: iced::font::Weight::Bold,
                        ..Font::default()
                    })
                    .color(Color::from_rgb(1.0, 1.0, 1.0))
            )
            .padding(2)
        )
        .on_press(Message::CopyToClipboard(ip_text))
        .style(|_theme, _status| iced::widget::button::Style {
            background: Some(iced::Background::Color(Color::from_rgba(
                0.0, 0.0, 0.0, 0.0
            ))),
            ..iced::widget::button::Style::default()
        })])
        .style(move |_theme| iced::widget::container::Style {
            background: Some(background_color),
            ..iced::widget::container::Style::default()
        })
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .into()
    }
}

impl Default for IP {
    fn default() -> Self {
        Self::new()
    }
}

async fn fetch_ip() -> Result<IpAddr, String> {
    let body = reqwest::get("https://api.ipify.org")
        .await
        .map_err(|e| e.to_string())?
        .text()
        .await
        .map_err(|e| e.to_string())?;

    body.parse::<IpAddr>().map_err(|e| e.to_string())
}
