mod record;

use cosmic::app::{Core, Task};
use cosmic::iced::{time, Alignment, Subscription};
use cosmic::widget::{button, icon, row};
use std::time::{Duration, Instant};
use cosmic::Element;
use tokio::sync::oneshot;

const RECORDING_ICON: &[u8] = include_bytes!("../res/recording.svg");

struct App {
    core: Core,
    /// Some while a recording (or the portal dialog before it) is running; send to stop.
    stop: Option<oneshot::Sender<()>>,
    /// When gst-launch started, for the elapsed-time label.
    started: Option<Instant>,
}

#[derive(Debug, Clone)]
enum Message {
    Toggle,
    Started(bool),
    Tick,
    Finished(Result<String, String>),
}

impl cosmic::Application for App {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Message;
    const APP_ID: &'static str = "io.github.fami_gb.CosmicExtQuickRec";

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, _flags: ()) -> (Self, Task<Message>) {
        (
            Self {
                core,
                stop: None,
                started: None,
            },
            Task::none(),
        )
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Toggle => {
                if let Some(stop) = self.stop.take() {
                    let _ = stop.send(());
                } else {
                    let (stop_tx, stop_rx) = oneshot::channel();
                    let (started_tx, started_rx) = oneshot::channel();
                    self.stop = Some(stop_tx);
                    return Task::batch([
                        cosmic::task::future(async move {
                            Message::Finished(record::record(stop_rx, started_tx).await)
                        }),
                        // Err means the portal was cancelled before recording began.
                        cosmic::task::future(async move {
                            Message::Started(started_rx.await.is_ok())
                        }),
                    ]);
                }
            }
            Message::Started(ok) => {
                if ok && self.stop.is_some() {
                    self.started = Some(Instant::now());
                }
            }
            Message::Tick => {}
            Message::Finished(result) => {
                self.stop = None;
                self.started = None;
                match result {
                    Ok(path) => eprintln!("quickrec: saved {path}"),
                    Err(err) => eprintln!("quickrec: {err}"),
                }
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let applet = &self.core.applet;
        let button = match self.started {
            // Horizontal panel: red dot plus elapsed time, e.g. "1:05".
            Some(started) if applet.is_horizontal() => {
                let secs = started.elapsed().as_secs();
                let size = applet.suggested_size(true).0 as f32;
                let (h, v) = applet.suggested_padding(true);
                let content = row![
                    icon(icon::from_svg_bytes(RECORDING_ICON).symbolic(false))
                        .width(cosmic::iced::Length::Fixed(size))
                        .height(cosmic::iced::Length::Fixed(size)),
                    applet.text(format_elapsed(secs)),
                ]
                .spacing(4)
                .align_y(Alignment::Center);
                button::custom(content)
                    .padding([v, h])
                    .class(cosmic::theme::Button::AppletIcon)
            }
            _ if self.stop.is_some() => applet
                .icon_button_from_handle(icon::from_svg_bytes(RECORDING_ICON).symbolic(false)),
            _ => applet.icon_button("media-record-symbolic"),
        };
        applet
            .autosize_window(button.on_press(Message::Toggle))
            .into()
    }

    fn subscription(&self) -> Subscription<Message> {
        if self.started.is_some() {
            time::every(Duration::from_secs(1)).map(|_| Message::Tick)
        } else {
            Subscription::none()
        }
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}

fn format_elapsed(secs: u64) -> String {
    let (h, m, s) = (secs / 3600, secs / 60 % 60, secs % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

#[test]
fn elapsed_format() {
    assert_eq!(format_elapsed(5), "0:05");
    assert_eq!(format_elapsed(65), "1:05");
    assert_eq!(format_elapsed(3661), "1:01:01");
}

fn main() -> cosmic::iced::Result {
    cosmic::applet::run::<App>(())
}
