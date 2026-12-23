mod types;

use gpui::prelude::FluentBuilder;
use gpui::*;
use std::borrow::Cow;
use types::DemoApp;

static FONT_JETBRAINS_MONO_REGULAR: &[u8] =
    include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf");

actions!(
    demo,
    [
        OpenFile,
        Quit,
        ToggleWrap,
        ToggleDiff,
        ToggleFont,
        ToggleCommentGutter,
        SaveAs
    ]
);

const INITIAL_SAMPLE: &str = r#"// Click in and type. Cmd+Z undoes, Cmd+S saves (asks where the first time).
// Press Cmd+O (or Ctrl+O) to open any file in Finder / file dialog!
// Syntax highlighting is powered by Tree-sitter & Lumis across all languages.

fn main() {
    let greeting = "Hello, GPUI Editor!";
    let answer = 42;
    println!("{greeting} - The answer is {answer}");
}

pub struct State {
    pub loaded: bool,
}
"#;

impl Render for DemoApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let path_text = self
            .file_path
            .as_ref()
            .and_then(|p| p.to_str())
            .unwrap_or("Demo buffer (Press Cmd+O to open file)");

        let lang_name = self
            .state
            .read(cx)
            .language()
            .map(|l| l.name)
            .unwrap_or("plain text");

        // Save status. The demo buffer starts with no file behind it; the
        // first Cmd+S asks where to put it.
        let dirty = self.state.read(cx).is_dirty();
        let (status_text, status_color) = match (&self.save_error, self.file_path.is_some(), dirty) {
            (Some(error), _, _) => (format!("Save failed: {error}"), rgb(0xf38ba8)),
            (None, _, true) => ("● Modified — Cmd+S to save".to_string(), rgb(0xf9e2af)),
            (None, true, false) => ("Saved".to_string(), rgb(0xa6e3a1)),
            (None, false, false) => ("✏️ Editable — click in and type".to_string(), rgb(0xa6e3a1)),
        };
        let line_ending = match self.state.read(cx).line_ending() {
            editor_ui::LineEnding::Lf => "LF",
            editor_ui::LineEnding::CrLf => "CRLF",
            editor_ui::LineEnding::Cr => "CR",
        };

        let wrap_enabled = self.state.read(cx).wrap_enabled();
        let showing_diff = self.showing_diff;
        let using_custom_font = self.using_custom_font;
        let comment_gutter = self.comment_gutter;
        let comment_target = *self.comment_target.borrow();
        let diff = self.diff_state.read(cx);
        let diff_label = if diff.is_empty() {
            "Diff (no changes)".to_string()
        } else {
            format!("Diff (+{} -{})", diff.added(), diff.removed())
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0x1e1e2e))
            .track_focus(&self.focus_handle)
            .key_context("DemoApp")
            .on_action(cx.listener(|this, _: &OpenFile, window, cx| {
                this.open_file(window, cx);
            }))
            .on_action(cx.listener(|_this, _: &Quit, _window, cx| {
                cx.quit();
            }))
            .on_action(cx.listener(|this, _: &ToggleWrap, _window, cx| {
                this.toggle_wrap(cx);
            }))
            .on_action(cx.listener(|this, _: &ToggleDiff, _window, cx| {
                this.toggle_diff(cx);
            }))
            .on_action(cx.listener(|this, _: &ToggleFont, _window, cx| {
                this.toggle_font(cx);
            }))
            .on_action(cx.listener(|this, _: &ToggleCommentGutter, _window, cx| {
                this.toggle_comment_gutter(cx);
            }))
            // The editor consumes `Save` itself when it has a path; it
            // reaches here otherwise (see `DemoApp::save`).
            .on_action(cx.listener(|this, _: &editor_ui::Save, _window, cx| {
                this.save(cx);
            }))
            .on_action(cx.listener(|this, _: &SaveAs, _window, cx| {
                this.save_as(cx);
            }))
            // Top toolbar / status bar with Open button
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .px_3()
                    .py_2()
                    .bg(rgb(0x181825))
                    .border_b_1()
                    .border_color(rgb(0x313244))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_3()
                            .child(
                                div()
                                    .id("open-button")
                                    .px_3()
                                    .py_1()
                                    .rounded_md()
                                    .bg(rgb(0x313244))
                                    .hover(|s| s.bg(rgb(0x45475a)))
                                    .cursor_pointer()
                                    .text_xs()
                                    .text_color(rgb(0xcdd6f4))
                                    .child("📁 Open File (Cmd+O)")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.open_file(window, cx);
                                    })),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(0xa6adc8))
                                    .child(path_text.to_string()),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .id("wrap-toggle")
                                    .px_2()
                                    .py_0p5()
                                    .rounded_md()
                                    .bg(if wrap_enabled {
                                        rgb(0x89b4fa)
                                    } else {
                                        rgb(0x313244)
                                    })
                                    .hover(|s| s.bg(rgb(0x45475a)))
                                    .cursor_pointer()
                                    .text_xs()
                                    .text_color(if wrap_enabled {
                                        rgb(0x1e1e2e)
                                    } else {
                                        rgb(0xcdd6f4)
                                    })
                                    .child("Wrap")
                                    .on_click(cx.listener(|this, _, _window, cx| {
                                        this.toggle_wrap(cx);
                                    })),
                            )
                            .child(
                                div()
                                    .id("diff-toggle")
                                    .px_2()
                                    .py_0p5()
                                    .rounded_md()
                                    .bg(if showing_diff {
                                        rgb(0x89b4fa)
                                    } else {
                                        rgb(0x313244)
                                    })
                                    .hover(|s| s.bg(rgb(0x45475a)))
                                    .cursor_pointer()
                                    .text_xs()
                                    .text_color(if showing_diff {
                                        rgb(0x1e1e2e)
                                    } else {
                                        rgb(0xcdd6f4)
                                    })
                                    .child(diff_label)
                                    .on_click(cx.listener(|this, _, _window, cx| {
                                        this.toggle_diff(cx);
                                    })),
                            )
                            .child(
                                div()
                                    .id("font-toggle")
                                    .px_2()
                                    .py_0p5()
                                    .rounded_md()
                                    .bg(if using_custom_font {
                                        rgb(0x89b4fa)
                                    } else {
                                        rgb(0x313244)
                                    })
                                    .hover(|s| s.bg(rgb(0x45475a)))
                                    .cursor_pointer()
                                    .text_xs()
                                    .text_color(if using_custom_font {
                                        rgb(0x1e1e2e)
                                    } else {
                                        rgb(0xcdd6f4)
                                    })
                                    .child(if using_custom_font {
                                        "Font: Menlo"
                                    } else {
                                        "Font: JetBrains Mono"
                                    })
                                    .on_click(cx.listener(|this, _, _window, cx| {
                                        this.toggle_font(cx);
                                    })),
                            )
                            .child(
                                div()
                                    .id("comment-toggle")
                                    .px_2()
                                    .py_0p5()
                                    .rounded_md()
                                    .bg(if comment_gutter {
                                        rgb(0x89b4fa)
                                    } else {
                                        rgb(0x313244)
                                    })
                                    .text_color(if comment_gutter {
                                        rgb(0x1e1e2e)
                                    } else {
                                        rgb(0xcdd6f4)
                                    })
                                    .child("Comments")
                                    .on_click(cx.listener(|this, _, _window, cx| {
                                        this.toggle_comment_gutter(cx)
                                    })),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .px_2()
                                    .py_0p5()
                                    .rounded_md()
                                    .bg(rgb(0x313244))
                                    .text_color(status_color)
                                    .child(status_text),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .px_2()
                                    .py_0p5()
                                    .rounded_md()
                                    .bg(rgb(0x313244))
                                    .text_color(rgb(0x89b4fa))
                                    .child(format!("Language: {lang_name}")),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .px_2()
                                    .py_0p5()
                                    .rounded_md()
                                    .bg(rgb(0x313244))
                                    .text_color(rgb(0xa6adc8))
                                    .child(line_ending),
                            ),
                    ),
            )
            // Editor main area — swaps to the diff view while toggled on.
            .child(div().flex_1().size_full().map(|el| {
                if showing_diff {
                    el.child(self.diff_view.clone())
                } else {
                    el.child(self.view.clone())
                }
            }))
            .when(comment_target.is_some(), |el| {
                let target = comment_target.expect("checked above");
                el.child(
                    div()
                        .id("comment-composer")
                        .absolute()
                        .left(px(72.0))
                        .bottom(px(24.0))
                        .w(px(420.0))
                        .p_3()
                        .rounded_md()
                        .bg(rgb(0x313244))
                        .border_1()
                        .border_color(rgb(0x89b4fa))
                        .text_color(rgb(0xcdd6f4))
                        .child(if target.start_line == target.end_line {
                            format!("Comment on line {}", target.start_line)
                        } else {
                            format!("Comment on lines {}–{}", target.start_line, target.end_line)
                        })
                        .child(
                            div()
                                .mt_2()
                                .text_sm()
                                .child("Demo composer: add your comment here"),
                        ),
                )
            })
    }
}

fn main() {
    let platform = gpui_platform::current_platform(false);
    Application::with_platform(platform).run(|cx: &mut App| {
        if let Err(error) = cx
            .text_system()
            .add_fonts(vec![Cow::Borrowed(FONT_JETBRAINS_MONO_REGULAR)])
        {
            eprintln!("Failed to register bundled fonts: {error}");
        }

        // Configure macOS Application Menus so the app name and menus appear in the menu bar
        cx.set_menus(vec![
            Menu {
                name: "GPUI Editor".into(),
                items: vec![MenuItem::action("Quit GPUI Editor", Quit)],
                disabled: false,
            },
            Menu {
                name: "File".into(),
                items: vec![
                    MenuItem::action("Open File…", OpenFile),
                    MenuItem::action("Save", editor_ui::Save),
                    MenuItem::action("Save As…", SaveAs),
                ],
                disabled: false,
            },
            Menu {
                name: "View".into(),
                items: vec![
                    MenuItem::action("Toggle Word Wrap", ToggleWrap),
                    MenuItem::action("Toggle Diff View", ToggleDiff),
                    MenuItem::action("Toggle Font (Menlo)", ToggleFont),
                    MenuItem::action("Toggle Comment Gutter", ToggleCommentGutter),
                ],
                disabled: false,
            },
        ]);

        cx.bind_keys([
            KeyBinding::new("cmd-o", OpenFile, Some("DemoApp")),
            KeyBinding::new("ctrl-o", OpenFile, Some("DemoApp")),
            KeyBinding::new("cmd-q", Quit, None),
            // Also bound in the editor's own context by `editor_ui::init`;
            // these cover the window when the editor isn't focused.
            KeyBinding::new("cmd-s", editor_ui::Save, Some("DemoApp")),
            KeyBinding::new("ctrl-s", editor_ui::Save, Some("DemoApp")),
            KeyBinding::new("cmd-shift-s", SaveAs, Some("DemoApp")),
            KeyBinding::new("ctrl-shift-s", SaveAs, Some("DemoApp")),
            KeyBinding::new("cmd-alt-z", ToggleWrap, Some("DemoApp")),
            KeyBinding::new("ctrl-alt-z", ToggleWrap, Some("DemoApp")),
            KeyBinding::new("cmd-alt-d", ToggleDiff, Some("DemoApp")),
            KeyBinding::new("ctrl-alt-d", ToggleDiff, Some("DemoApp")),
            KeyBinding::new("cmd-alt-f", ToggleFont, Some("DemoApp")),
            KeyBinding::new("ctrl-alt-f", ToggleFont, Some("DemoApp")),
            KeyBinding::new("cmd-alt-c", ToggleCommentGutter, Some("DemoApp")),
            KeyBinding::new("ctrl-alt-c", ToggleCommentGutter, Some("DemoApp")),
        ]);
        editor_ui::init(cx);

        let window = cx.open_window(
            WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some("GPUI Editor".into()),
                    appears_transparent: false,
                    traffic_light_position: None,
                }),
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(1000.0), px(700.0)),
                    cx,
                ))),
                ..Default::default()
            },
            |window, cx| {
                let app = cx.new(DemoApp::new);
                // Start with the editor focused so typing works immediately,
                // before the first click.
                let view = app.read(cx).view.clone();
                let handle = view.read(cx).focus_handle();
                window.focus(&handle, cx);
                app
            },
        );
        cx.spawn(async move |_| {
            window.await.expect("failed to open window");
        })
        .detach();

        cx.activate(true);
    });
}
