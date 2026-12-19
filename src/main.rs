mod record;

use cosmic::app::{Core, Task};
use cosmic::widget::icon;
use cosmic::Element;
use tokio::sync::oneshot;

const RECORDING_ICON: &[u8] = include_bytes!("../res/recording.svg");

struct App {
    core: Core,
    /// Some while a recording (or the portal dialog before it) is running; send to stop.
    stop: Option<oneshot::Sender<()>>,
}

#[derive(Debug, Clone)]
enum Message {
    Toggle,
    Finished(Result<String, String>),
}

impl cosmic::Application for App {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Message;
    const APP_ID: &'static str = "io.github.fami_gb.CosmicRec";

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, _flags: ()) -> (Self, Task<Message>) {
        (Self { core, stop: None }, Task::none())
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Toggle => {
                if let Some(stop) = self.stop.take() {
                    let _ = stop.send(());
                } else {
                    let (tx, rx) = oneshot::channel();
                    self.stop = Some(tx);
                    return cosmic::task::future(async move {
                        Message::Finished(record::record(rx).await)
                    });
                }
            }
            Message::Finished(result) => {
                self.stop = None;
                match result {
                    Ok(path) => eprintln!("cosmic-rec: saved {path}"),
                    Err(err) => eprintln!("cosmic-rec: {err}"),
                }
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let button = if self.stop.is_some() {
            self.core
                .applet
                .icon_button_from_handle(icon::from_svg_bytes(RECORDING_ICON).symbolic(false))
        } else {
            self.core.applet.icon_button("media-record-symbolic")
        };
        button.on_press(Message::Toggle).into()
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}

fn main() -> cosmic::iced::Result {
    cosmic::applet::run::<App>(())
}
