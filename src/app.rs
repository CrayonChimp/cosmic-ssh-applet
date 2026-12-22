// SPDX-License-Identifier: MPL-2.0

use crate::config::Config;
use crate::ssh;
use cosmic::cosmic_config::{self, CosmicConfigEntry};
use cosmic::iced::Alignment;
use cosmic::iced::{Length, Limits, Rectangle, Subscription, Vector, window::Id};
use cosmic::prelude::*;
use cosmic::surface::action::{app_popup, destroy_popup};
use cosmic::widget;

#[derive(Default)]
pub struct AppModel {
    core: cosmic::Core,
    popup: Option<Id>,
    config: Config,
    hosts: Vec<String>,
}

#[derive(Debug, Clone)]
pub enum Message {
    OpenPopup { offset: Vector, bounds: Rectangle },
    PopupClosed(Id),
    Surface(cosmic::surface::Action<Message>),
    UpdateConfig(Config),
    RefreshHosts,
    Connect(String),
}

impl AppModel {
    fn popup_content(&self) -> Element<'_, Message> {
        let header = widget::row::with_children(vec![
            widget::icon::from_name("network-server-symbolic")
                .size(18)
                .into(),
            widget::space::horizontal().width(Length::Fixed(4.0)).into(),
            widget::text("SSH Hosts").size(14).into(),
            widget::space::horizontal().width(Length::Fill).into(),
            widget::button::icon(widget::icon::from_name("view-refresh-symbolic"))
                .extra_small()
                .on_press(Message::RefreshHosts)
                .into(),
        ])
        .align_y(Alignment::Center)
        .height(Length::Fixed(32.0));

        let mut host_list = widget::list_column().list_item_padding([2, 8]);

        for host in &self.hosts {
            host_list = host_list.add(
                widget::list::button(widget::text(host.clone()))
                    .on_press(Message::Connect(host.clone())),
            );
        }

        widget::container(
            widget::column::with_capacity(2)
                .push(header)
                .push(host_list)
                .spacing(8),
        )
        .padding(12)
        .into()
    }
}

impl cosmic::Application for AppModel {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Message;

    const APP_ID: &'static str = "com.github.crayonchimp.CosmicSshApplet";

    fn core(&self) -> &cosmic::Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut cosmic::Core {
        &mut self.core
    }

    fn init(
        core: cosmic::Core,
        _flags: Self::Flags,
    ) -> (Self, Task<cosmic::Action<Self::Message>>) {
        let hosts = ssh::load_hosts().unwrap_or_default();

        let app = AppModel {
            core,
            hosts,
            config: cosmic_config::Config::new(Self::APP_ID, Config::VERSION)
                .map(|context| match Config::get_entry(&context) {
                    Ok(config) => config,
                    Err((_errors, config)) => config,
                })
                .unwrap_or_default(),
            ..Default::default()
        };

        (app, Task::none())
    }

    fn on_close_requested(&self, id: Id) -> Option<Message> {
        Some(Message::PopupClosed(id))
    }

    fn view(&self) -> Element<'_, Self::Message> {
        let popup = self.popup;

        self.core
            .applet
            .icon_button(Self::APP_ID)
            .on_press_with_rectangle(move |offset, bounds| {
                if let Some(id) = popup {
                    Message::Surface(destroy_popup(id))
                } else {
                    Message::OpenPopup { offset, bounds }
                }
            })
            .into()
    }

    fn view_window(&self, _id: Id) -> Element<'_, Self::Message> {
        self.core
            .applet
            .popup_container(self.popup_content())
            .into()
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        self.core()
            .watch_config::<Config>(Self::APP_ID)
            .map(|update| Message::UpdateConfig(update.config))
    }

    fn update(&mut self, message: Self::Message) -> Task<cosmic::Action<Self::Message>> {
        match message {
            Message::UpdateConfig(config) => {
                self.config = config;
            }

            Message::OpenPopup { offset, bounds } => {
                let new_id = Id::unique();
                self.popup = Some(new_id);

                let action = app_popup::<AppModel>(
                    |_| Default::default(),
                    move |state: &mut AppModel| {
                        let mut popup_settings = state.core.applet.get_popup_settings(
                            state.core.main_window_id().unwrap(),
                            new_id,
                            None,
                            None,
                            None,
                        );

                        popup_settings.positioner.anchor_rect = Rectangle {
                            x: (bounds.x - offset.x) as i32,
                            y: (bounds.y - offset.y) as i32,
                            width: bounds.width as i32,
                            height: bounds.height as i32,
                        };

                        popup_settings.positioner.size_limits = Limits::NONE
                            .min_width(180.0)
                            .max_width(180.0)
                            .min_height(100.0)
                            .max_height(1080.0);

                        popup_settings
                    },
                    Some(Box::new(|state: &AppModel| {
                        Element::from(
                            state
                                .core
                                .applet
                                .popup_container(state.popup_content())
                                .limits(
                                    Limits::NONE
                                        .min_width(180.0)
                                        .max_width(180.0)
                                        .min_height(1.0)
                                        .max_height(1080.0),
                                ),
                        )
                        .map(cosmic::Action::App)
                    })),
                );

                return cosmic::task::message(cosmic::Action::Surface(action));
            }

            Message::Surface(action) => {
                return cosmic::task::message(cosmic::Action::Surface(action));
            }

            Message::PopupClosed(id) => {
                if self.popup == Some(id) {
                    self.popup = None;
                }
            }

            Message::RefreshHosts => {
                if let Ok(hosts) = ssh::load_hosts() {
                    self.hosts = hosts;
                }
            }

            Message::Connect(host) => {
                let _ = ssh::connect(&host);
            }
        }

        Task::none()
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}
