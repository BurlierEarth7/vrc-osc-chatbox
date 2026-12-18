use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::*;
use gpui_kit::{
    base::Disableable,
    component::{
        ActiveTheme,
        button::{Button, ButtonVariants},
        form::{Field, Form},
        input::{Input, InputEvent, InputState, NumberInput},
        radio::RadioGroup,
        switch::Switch,
    },
};

use crate::util::editor::EditorState;
use crate::util::{config::Config, mode::Mode};

pub struct ConfigView {
    editor: EditorState,
    players: Entity<InputState>,
    _subscriptions: Vec<Subscription>,
    sync_message: Entity<InputState>,
    swap_message: Entity<InputState>,
    date_format: Entity<InputState>,
    bind_address: Entity<InputState>,
    host_address: Entity<InputState>,
    refresh_interval: Entity<InputState>,

    save_error: Option<String>,
    bind_address_error: Option<String>,
    host_address_error: Option<String>,
    sync_message_error: Option<String>,
    swap_message_error: Option<String>,
}

impl ConfigView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let editor = EditorState::new(Config::load_or_default());

        let players = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Enter player names")
                .default_value(editor.draft.players.clone())
        });

        let players_subscription =
            cx.subscribe_in(&players, window, |this, state, event, _, cx| {
                if matches!(event, InputEvent::Change) {
                    this.editor.draft.players = state.read(cx).value().to_string();

                    this.editor.update();
                    cx.notify();
                }
            });

        let sync_message = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Sync message template")
                .default_value(editor.draft.sync_message.clone())
        });

        let swap_message = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Swap message template")
                .default_value(editor.draft.swap_message.clone())
        });

        let date_format = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Date format")
                .default_value(editor.draft.date_format.clone())
        });

        let sync_subscription =
            cx.subscribe_in(&sync_message, window, |this, state, event, _, cx| {
                if matches!(event, InputEvent::Change) {
                    let value = state.read(cx).value().to_string();

                    if value.chars().count() > crate::constants::CHARACTER_LIMIT {
                        this.sync_message_error = Some(format!(
                            "Message cannot exceed {} characters",
                            crate::constants::CHARACTER_LIMIT
                        ));
                    } else {
                        this.editor.draft.sync_message = value;
                        this.sync_message_error = None;
                    }

                    this.editor.update();
                    cx.notify();
                }
            });

        let swap_subscription =
            cx.subscribe_in(&swap_message, window, |this, state, event, _, cx| {
                if matches!(event, InputEvent::Change) {
                    let value = state.read(cx).value().to_string();

                    if value.chars().count() > crate::constants::CHARACTER_LIMIT {
                        this.swap_message_error = Some(format!(
                            "Message cannot exceed {} characters",
                            crate::constants::CHARACTER_LIMIT
                        ));
                    } else {
                        this.editor.draft.swap_message = value;
                        this.swap_message_error = None;
                    }

                    this.editor.update();
                    cx.notify();
                }
            });
        let date_subscription =
            cx.subscribe_in(&date_format, window, |this, state, event, _, cx| {
                if matches!(event, InputEvent::Change) {
                    this.editor.draft.date_format = state.read(cx).value().to_string();
                    this.editor.update();
                    cx.notify();
                }
            });

        let bind_address = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("0.0.0.0:0")
                .default_value(editor.draft.bind_address.to_string())
        });

        let host_address = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("127.0.0.1:9000")
                .default_value(editor.draft.host_address.to_string())
        });

        let bind_subscription =
            cx.subscribe_in(&bind_address, window, |this, state, event, _, cx| {
                if matches!(event, InputEvent::Change) {
                    let value = state.read(cx).value().to_string();

                    match value.parse() {
                        Ok(address) => {
                            this.editor.draft.bind_address = address;
                            this.bind_address_error = None;
                        }
                        Err(_) => {
                            this.bind_address_error =
                                Some("Enter a valid socket address (e.g. 0.0.0.0:8080)".into());
                        }
                    }

                    this.editor.update();
                    cx.notify();
                }
            });

        let host_subscription =
            cx.subscribe_in(&host_address, window, |this, state, event, _, cx| {
                if matches!(event, InputEvent::Change) {
                    let value = state.read(cx).value().to_string();

                    match value.parse() {
                        Ok(address) => {
                            this.editor.draft.host_address = address;
                            this.host_address_error = None;
                        }
                        Err(_) => {
                            this.host_address_error =
                                Some("Enter a valid socket address (e.g. 0.0.0.0:8080)".into());
                        }
                    }

                    this.editor.update();
                    cx.notify();
                }
            });

        let refresh_interval = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(editor.draft.sync_refresh_interval_seconds.to_string())
                .step(1.0)
                .min(1.0)
                .max(u64::MAX as f64)
        });

        let refresh_subscription =
            cx.subscribe_in(&refresh_interval, window, |this, state, event, _, cx| {
                if matches!(event, InputEvent::Change) {
                    let value = state.read(cx).value().to_string();

                    if let Ok(value) = value.parse::<u64>() {
                        if value >= 1 {
                            this.editor.draft.sync_refresh_interval_seconds = value;
                            this.editor.update();
                            cx.notify();
                        }
                    }
                }
            });

        Self {
            editor,
            players,
            date_format,
            swap_message,
            sync_message,
            bind_address,
            host_address,
            refresh_interval,
            _subscriptions: vec![
                players_subscription,
                date_subscription,
                swap_subscription,
                sync_subscription,
                bind_subscription,
                host_subscription,
                refresh_subscription,
            ],
            save_error: None,
            host_address_error: None,
            bind_address_error: None,
            swap_message_error: None,
            sync_message_error: None,
        }
    }
}

impl Render for ConfigView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p_4()
            .flex()
            .flex_col()
            .gap_4()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child("VRC OSC Chatbox Configuration")
            .child(
                // Scrollable settings area
                div()
                    .flex_1()
                    .overflow_y_scrollbar()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        // General and Network
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap_4()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .flex_1()
                                    .flex_basis(px(360.))
                                    .p_4()
                                    .gap_3()
                                    .child("General")
                                    .child(
                                        Form::new()
                                            .child(
                                                Field::new()
                                                    .label("Players")
                                                    .child(Input::new(&self.players)),
                                            )
                                            .child(
                                                Field::new().label("Display Mode").child(
                                                    RadioGroup::horizontal("display-mode")
                                                        .children(["Sync", "Swap"])
                                                        .selected_index(Some(
                                                            match self.editor.draft.display_mode {
                                                                Mode::Sync => 0,
                                                                Mode::Swap => 1,
                                                            },
                                                        ))
                                                        .on_change(cx.listener(
                                                            |this, index, _, cx| {
                                                                this.editor.draft.display_mode =
                                                                    match *index {
                                                                        0 => Mode::Sync,
                                                                        1 => Mode::Swap,
                                                                        _ => return,
                                                                    };
                                                                this.editor.update();
                                                                cx.notify();
                                                            },
                                                        )),
                                                ),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .flex_1()
                                    .flex_basis(px(360.))
                                    .p_4()
                                    .gap_3()
                                    .child("Network")
                                    .child(
                                        Form::new()
                                            .child({
                                                let field = Field::new()
                                                    .label("Bind Address")
                                                    .child(Input::new(&self.bind_address));
                                                match &self.bind_address_error {
                                                    Some(error) => field.error(error.clone()),
                                                    None => field,
                                                }
                                            })
                                            .child({
                                                let field = Field::new()
                                                    .label("Host Address")
                                                    .child(Input::new(&self.host_address));
                                                match &self.host_address_error {
                                                    Some(error) => field.error(error.clone()),
                                                    None => field,
                                                }
                                            }),
                                    ),
                            ),
                    )
                    .child(
                        // Messages
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .flex_basis(px(360.))
                            .p_4()
                            .gap_3()
                            .child("Messages")
                            .child(
                                Form::new()
                                    .child({
                                        let field = Field::new()
                                            .label("Sync Message")
                                            .child(Input::new(&self.sync_message));
                                        match &self.sync_message_error {
                                            Some(error) => field.error(error.clone()),
                                            None => field,
                                        }
                                    })
                                    .child({
                                        let field = Field::new()
                                            .label("Swap Message")
                                            .child(Input::new(&self.swap_message));
                                        match &self.swap_message_error {
                                            Some(error) => field.error(error.clone()),
                                            None => field,
                                        }
                                    })
                                    .child(
                                        Field::new()
                                            .label("Date Format")
                                            .child(Input::new(&self.date_format)),
                                    ),
                            ),
                    )
                    .child(
                        // Behavior
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .flex_basis(px(360.))
                            .p_4()
                            .gap_3()
                            .child("Behavior")
                            .child(
                                Form::new()
                                    .child(
                                        Field::new()
                                            .label("Sync Refresh Interval (seconds)")
                                            .child(NumberInput::new(&self.refresh_interval)),
                                    )
                                    .child(
                                        Field::new().label("Send Immediately").child(
                                            Switch::new("send-immediately")
                                                .checked(self.editor.draft.send_immediately)
                                                .on_change(cx.listener(|this, checked, _, cx| {
                                                    this.editor.draft.send_immediately = *checked;
                                                    this.editor.update();
                                                    cx.notify();
                                                })),
                                        ),
                                    )
                                    .child(
                                        Field::new().label("Notify on Send").child(
                                            Switch::new("notify-on-send")
                                                .checked(self.editor.draft.notify_on_send)
                                                .on_change(cx.listener(|this, checked, _, cx| {
                                                    this.editor.draft.notify_on_send = *checked;
                                                    this.editor.update();
                                                    cx.notify();
                                                })),
                                        ),
                                    ),
                            ),
                    ),
            )
            .child(
                // Fixed action row
                div()
                    .flex()
                    .flex_row()
                    .gap_2()
                    .child(
                        Button::new("save-config")
                            .label("Save")
                            .primary()
                            .disabled(
                                !self.editor.has_changes
                                    || self.bind_address_error.is_some()
                                    || self.host_address_error.is_some()
                                    || self.sync_message_error.is_some()
                                    || self.swap_message_error.is_some(),
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                match this.editor.draft.save() {
                                    Ok(()) => {
                                        this.editor.mark_saved();
                                        this.save_error = None;
                                    }
                                    Err(error) => {
                                        this.save_error = Some(error.to_string());
                                    }
                                }

                                cx.notify();
                            }))
                            .child(self.save_error.clone().unwrap_or_default()),
                    )
                    .child(
                        Button::new("discard-config")
                            .label("Discard")
                            .primary()
                            .disabled(!self.editor.has_changes)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.editor.discard();

                                let config = this.editor.draft.clone();

                                this.players.update(cx, |input, cx| {
                                    input.set_value(
                                        SharedString::from(config.players.clone()),
                                        window,
                                        cx,
                                    );
                                });

                                this.sync_message.update(cx, |input, cx| {
                                    input.set_value(
                                        SharedString::from(config.sync_message.clone()),
                                        window,
                                        cx,
                                    );
                                });

                                this.swap_message.update(cx, |input, cx| {
                                    input.set_value(
                                        SharedString::from(config.swap_message.clone()),
                                        window,
                                        cx,
                                    );
                                });

                                this.date_format.update(cx, |input, cx| {
                                    input.set_value(
                                        SharedString::from(config.date_format.clone()),
                                        window,
                                        cx,
                                    );
                                });

                                this.bind_address.update(cx, |input, cx| {
                                    input.set_value(
                                        SharedString::from(config.bind_address.to_string()),
                                        window,
                                        cx,
                                    );
                                });

                                this.host_address.update(cx, |input, cx| {
                                    input.set_value(
                                        SharedString::from(config.host_address.to_string()),
                                        window,
                                        cx,
                                    );
                                });

                                this.refresh_interval.update(cx, |input, cx| {
                                    input.set_value(
                                        SharedString::from(
                                            config.sync_refresh_interval_seconds.to_string(),
                                        ),
                                        window,
                                        cx,
                                    );
                                });

                                this.bind_address_error = None;
                                this.host_address_error = None;
                                this.sync_message_error = None;
                                this.swap_message_error = None;
                                this.save_error = None;

                                cx.notify();
                            })),
                    ),
            )
    }
}
