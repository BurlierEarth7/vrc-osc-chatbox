use crate::gui::views::config_view::ConfigView;
use gpui_kit::{
    component::{Theme, ThemeRegistry},
    *,
};

const WIDTH_PX: f32 = 1200.0;
const HEIGHT_PX: f32 = 980.0;
const TITLE: &str = "VRChat OSC Chatbox Config Editor";

pub fn run() {
    application().with_assets(assets::Assets).run(|cx| {
        init(cx);

        // let theme_name = SharedString::from("Default Dark");

        // let theme = ThemeRegistry::global(cx).themes().get(&theme_name).cloned();

        // match theme {
        //     Some(theme) => {
        //         Theme::update(cx, |current| {
        //             current.apply_config(&theme);
        //         });

        //         println!("Applied theme: {}", theme_name);
        //     }
        //     None => {
        //         println!("Theme not found: {}", theme_name);

        //         for name in ThemeRegistry::global(cx).themes().keys() {
        //             println!("Available theme: {}", name);
        //         }
        //     }
        // }

        let window_options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds {
                origin: Point::default(),
                size: Size {
                    width: px(WIDTH_PX),
                    height: px(HEIGHT_PX),
                },
            })),
            titlebar: Some(TitlebarOptions {
                title: Some(TITLE.into()),
                ..Default::default()
            }),
            ..Default::default()
        };

        open_window(window_options, cx, |window, cx| {
            // Initial synchronization.
            Theme::sync_system_appearance(Some(window), cx);

            // Watch for system appearance changes.
            window
                .observe_window_appearance(|window, cx| {
                    println!("System appearance changed: {:?}", window.appearance());

                    Theme::sync_system_appearance(Some(window), cx);
                })
                .detach();
            cx.new(|cx| ConfigView::new(window, cx))
        })
        .detach_and_log_err(cx);

        cx.activate(true);
    });
}
