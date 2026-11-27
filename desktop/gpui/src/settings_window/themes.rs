// Appearance's Themes: the gallery of cards, the editor sheet and the Import
// sheet (docs/specs/themes.md). The theme itself, its colours and its checks
// are in `threadbear_core::theme`; the app holds them (`Threadbear::themes`).
use super::{row_with, tile_toward_text, SettingsWindow, ROW_INSET};
use crate::a11y::A11yRole as _;
use crate::app::Threadbear;
use crate::tips::Tip as _;
use crate::{icons, style};
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::color_picker::{ColorPicker, ColorPickerEvent, ColorPickerState};
use gpui_kit::component::dialog::Dialog;
use gpui_kit::component::input::{Input, InputEvent, InputState, Textarea, TextareaState};
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenu, PopupMenuItem};
use gpui_kit::component::{
    h_flex, v_flex, ActiveTheme as _, Colorize as _, Icon, Sizable as _, StyledExt as _,
    WindowExt as _,
};
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::style::px;
use threadbear_core::accent::{format_hex, parse_hex};
use threadbear_core::theme::{
    check_name, check_readable, contrast_line, parse_share_json, text_hard_to_read, to_share_json,
    unique_name, Half, NameProblem, Theme, BEAR_COLOURS,
};

/// A filled dot, drawn in the text colour it is given.
const DOT: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><circle cx="12" cy="12" r="11" fill="black"/></svg>"#;

const HARD_TO_READ: &str = "Text would be hard to read";

// What the editor decides, as plain functions.

/// The name a new theme starts under: "<name> copy", or " copy 2" and on
/// while that is taken.
pub(super) fn copy_name(base: &str, user_names: &[&str]) -> String {
    unique_name(&format!("{base} copy"), user_names)
}

/// The colours a half draws: its own, or the system's.
pub(super) fn effective(half: Half, system: (u32, u32)) -> (u32, u32) {
    (
        half.background.unwrap_or(system.0),
        half.accent.unwrap_or(system.1),
    )
}

/// The line under an editor column: the accent's contrast, or the warning
/// that blocks Save when the text would be hard to read.
pub(super) fn column_line(background: u32, accent: u32, dark: bool) -> String {
    if text_hard_to_read(background, dark) {
        HARD_TO_READ.to_owned()
    } else {
        contrast_line(accent, background)
    }
}

/// What stops Save, in words: the name first, then the text colour.
pub(super) fn problem(
    name: &Result<String, NameProblem>,
    light_hard: bool,
    dark_hard: bool,
) -> Option<String> {
    match name {
        Err(problem) => Some(problem.to_string()),
        Ok(_) if light_hard || dark_hard => Some(HARD_TO_READ.to_owned()),
        Ok(_) => None,
    }
}

/// How many circles blend an orb.
const ORB_STEPS: usize = 28;

/// An orb's blend of accent into background, as stacked circles of the
/// accent, widest first: (radius, how far its centre sits toward the top left
/// of the orb's centre, opacity), the first two as shares of the orb's radius.
/// Every circle stays inside the orb, touching its edge at most, so nothing
/// needs clipping, and the smaller they get the nearer the bright spot.
fn orb_layers() -> Vec<(f32, f32, f32)> {
    (0..ORB_STEPS)
        .map(|i| {
            let t = i as f32 / (ORB_STEPS - 1) as f32;
            let radius = 1. - 0.92 * t;
            (radius, 0.8 * (1. - radius), 0.05 + 0.05 * t)
        })
        .collect()
}

fn hsla_of(rgb_value: u32) -> Hsla {
    Hsla::from(rgb(rgb_value))
}

/// A colour the way the picker gives it back, as 0xrrggbb: as the hex it
/// writes in its text field, which can come out one off in a channel, and as
/// the colour it reports.
fn picker_copies(colour: u32) -> [u32; 2] {
    let hsla = hsla_of(colour);
    [
        parse_hex(&hsla.to_hex()).unwrap_or(colour),
        style::rgba_u32(Rgba::from(hsla)),
    ]
}

/// What a colour the picker reports means for a field that holds `current`.
/// The picker reports its own copy of a colour whenever it is given one
/// (opening, and the hex field being filled in), and that copy can differ by
/// one in a channel: it is not a change, so the exact colour stays.
fn from_picker(current: Option<u32>, picked: u32) -> Option<u32> {
    match current {
        Some(now) if picker_copies(now).contains(&picked) => None,
        _ => Some(picked),
    }
}

/// A sheet's fill: opaque, so nothing behind it shows through.
fn sheet_fill(cx: &App) -> Hsla {
    let mut fill = cx.theme().popover;
    fill.a = 1.;
    fill
}

/// A holder with the tip helper's anchor round a kit control, which has no
/// anchor of its own for scripts to find by tooltip.
fn held(
    id: impl Into<ElementId>,
    tip: impl Into<SharedString>,
    child: impl IntoElement,
) -> AnyElement {
    crate::highlights::tipped_as(div().id(id).flex_none(), tip, Role::GenericContainer)
        .child(child)
        .into_any_element()
}

/// One of a card's two circles, with its sun or moon badge. `ring` outlines
/// it in the accent while its card is the selected one.
fn orb(background: u32, accent: u32, dark: bool, ring: Option<Hsla>) -> AnyElement {
    const OUTER: f32 = 80.;
    const INNER: f32 = 72.;
    let radius = INNER / 2.;
    let layers = orb_layers().into_iter().map(|(share, shift, alpha)| {
        let r = radius * share;
        // Toward the top left, along the diagonal.
        let centre = radius - radius * shift * std::f32::consts::FRAC_1_SQRT_2;
        div()
            .absolute()
            .left(px(centre - r))
            .top(px(centre - r))
            .size(px(r * 2.))
            .rounded_full()
            .bg(hsla_of(accent).opacity(alpha))
    });
    // The ring is a sibling drawn before the badge, not the holder's own
    // border: a border paints over its children, and cut through the badge.
    div()
        .relative()
        .size(px(OUTER))
        .flex_none()
        .p(px(4.))
        .child(
            div()
                .absolute()
                .inset_0()
                .rounded_full()
                .border(px(2.))
                .border_color(ring.unwrap_or_else(gpui_kit::transparent_black)),
        )
        .child(
            div()
                .relative()
                .size_full()
                .rounded_full()
                .bg(hsla_of(background))
                .children(layers),
        )
        .child(
            div()
                .absolute()
                .right(px(-2.))
                .bottom(px(0.))
                .size(px(22.))
                .rounded_full()
                .bg(hsla_of(0x1c1c1c))
                .border_1()
                .border_color(hsla_of(0x3a3a3a))
                .flex()
                .items_center()
                .justify_center()
                .text_color(hsla_of(0xffffff))
                .child(
                    icons::symbol(if dark { "moon" } else { "sun.max" })
                        .with_size(px(12.))
                        .text_color(hsla_of(0xffffff)),
                ),
        )
        .into_any_element()
}

/// A small square button with an icon, for a card's actions.
fn icon_button(
    id: SharedString,
    symbol: &'static str,
    tip: &'static str,
    cx: &App,
    click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    div()
        .id(id)
        .test_support()
        .a11y_role(Role::Button)
        .aria_label(tip)
        .tip(tip)
        .cursor_pointer()
        .size(px(24.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .justify_center()
        .text_color(style::secondary_text(cx))
        .hover(|s| s.bg(style::primary_opacity(cx, 0.08)))
        .child(icons::symbol(symbol).with_size(px(14.)))
        .on_click(click)
        .into_any_element()
}

/// A filled button for a sheet: the accent for the main answer.
fn filled_button(
    id: &'static str,
    label: &'static str,
    tip: &'static str,
    (fill, text): (Hsla, Hsla),
    enabled: bool,
    click: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    let button = div()
        .id(id)
        .test_support()
        .a11y_role(Role::Button)
        .aria_label(tip)
        .tip(tip)
        .flex_none()
        .h(px(26.))
        .px(px(14.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .justify_center()
        .bg(fill)
        .text_size(px(13.))
        .whitespace_nowrap()
        .text_color(text);
    if enabled {
        button
            .cursor_pointer()
            .active(move |s| s.bg(fill.opacity(0.8)))
            .on_click(move |_, window, cx| click(window, cx))
    } else {
        button.opacity(0.4)
    }
    .child(label)
    .into_any_element()
}

fn cancel_button(
    id: &'static str,
    tip: &'static str,
    click: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    held(
        SharedString::from(format!("{id}-holder")),
        tip,
        Button::new(id)
            .label("Cancel")
            .secondary()
            .on_click(move |_, window, cx| click(window, cx)),
    )
}

/// The names of the user's themes other than `except` (an id; "" for none).
fn other_names(app: &Threadbear, except: &str) -> Vec<String> {
    app.themes()
        .into_iter()
        .filter(|t| !t.is_builtin() && t.id != except)
        .map(|t| t.name)
        .collect()
}

impl SettingsWindow {
    /// The Themes row and its cards, one of Appearance's rows.
    pub(super) fn themes_gallery(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let (themes, selected) = match self.app.upgrade() {
            Some(app) => {
                let app = app.read(cx);
                (app.themes(), app.selected_theme_id())
            }
            None => (Vec::new(), String::new()),
        };
        let me = cx.entity().downgrade();
        let buttons = {
            let (create, import) = (me.clone(), me.clone());
            let base = themes.iter().find(|t| t.id == selected).cloned();
            h_flex()
                .gap(px(8.))
                .child(held(
                    "settings-theme-create-holder",
                    "Make a new theme, starting from the one in use",
                    Button::new("settings-theme-create")
                        .icon(icons::symbol("plus"))
                        .label("Create theme")
                        .small()
                        .outline()
                        .on_click(move |_, window, cx| {
                            if let Some(base) = base.clone() {
                                create
                                    .update(cx, |this, cx| {
                                        this.open_theme_editor(base, true, window, cx)
                                    })
                                    .ok();
                            }
                        }),
                ))
                .child(held(
                    "settings-theme-import-holder",
                    "Add a theme someone copied for you",
                    Button::new("settings-theme-import")
                        .icon(icons::symbol("arrow.down"))
                        .label("Import")
                        .small()
                        .outline()
                        .on_click(move |_, window, cx| {
                            import
                                .update(cx, |this, cx| this.open_import_sheet(window, cx))
                                .ok();
                        }),
                ))
        };
        let header = h_flex()
            .items_center()
            .child(div().flex_1().font_semibold().child("Themes"))
            .child(buttons);
        let mut grid = v_flex().gap(px(10.));
        for chunk in themes.chunks(3) {
            let mut line = h_flex().gap(px(10.)).items_stretch();
            for theme in chunk {
                line = line.child(self.theme_card(theme, theme.id == selected, &me, cx));
            }
            for _ in chunk.len()..3 {
                line = line.child(div().flex_1().min_w_0());
            }
            grid = grid.child(line);
        }
        v_flex()
            .px(px(ROW_INSET))
            .py(px(12.))
            .gap(px(12.))
            .text_size(px(13.))
            .child(header)
            .child(grid)
            .into_any_element()
    }

    fn theme_card(
        &self,
        theme: &Theme,
        selected: bool,
        me: &WeakEntity<SettingsWindow>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let accent = style::control_accent(cx);
        let (system_bg, system_accent) = (style::system_backgrounds(), style::system_accents());
        let (light_bg, light_accent) = effective(theme.light, (system_bg.0, system_accent.0));
        let (dark_bg, dark_accent) = effective(theme.dark, (system_bg.1, system_accent.1));
        let ring = selected.then_some(accent);
        let use_tip = format!("Use {}", theme.name);
        let (app, id) = (self.app.clone(), theme.id.clone());
        let pick = div()
            .id(SharedString::from(format!(
                "settings-theme-use-{}",
                theme.id
            )))
            .test_support()
            .a11y_role(Role::Button)
            .aria_label(use_tip.clone())
            .tip(use_tip)
            .cursor_pointer()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .rounded(px(10.))
            .hover(|s| s.bg(style::primary_opacity(cx, 0.04)))
            .on_click(move |_, window, cx| {
                if let Some(app) = app.upgrade() {
                    app.update(cx, |app, cx| app.select_theme(&id, window, cx));
                }
            });

        let duplicate = {
            let (me, base) = (me.clone(), theme.clone());
            icon_button(
                SharedString::from(format!("settings-theme-duplicate-{}", theme.id)),
                "square.on.square",
                "Make an editable copy of this theme",
                cx,
                move |_, window, cx| {
                    let base = base.clone();
                    me.update(cx, |this, cx| {
                        this.open_theme_editor(base, true, window, cx)
                    })
                    .ok();
                },
            )
        };
        let mut actions = h_flex().gap(px(2.)).items_center().occlude();
        if !theme.is_builtin() {
            let (me, base) = (me.clone(), theme.clone());
            actions = actions.child(icon_button(
                SharedString::from(format!("settings-theme-edit-{}", theme.id)),
                "pencil",
                "Change this theme's name and colours",
                cx,
                move |_, window, cx| {
                    let base = base.clone();
                    me.update(cx, |this, cx| {
                        this.open_theme_editor(base, false, window, cx)
                    })
                    .ok();
                },
            ));
        }
        actions = actions.child(duplicate);
        if !theme.is_builtin() {
            actions = actions.child(self.theme_menu(theme));
        }

        v_flex()
            .id(SharedString::from(format!("settings-theme-{}", theme.id)))
            .relative()
            .flex_1()
            .min_w_0()
            .p(px(12.))
            .gap(px(10.))
            .rounded(px(10.))
            .border(px(if selected { 2. } else { 1. }))
            .border_color(if selected {
                accent
            } else {
                style::primary_opacity(cx, 0.12)
            })
            .bg(style::primary_opacity(cx, 0.03))
            .child(pick)
            .child(
                h_flex()
                    .justify_center()
                    .gap(px(14.))
                    .child(orb(light_bg, light_accent, false, ring))
                    .child(orb(dark_bg, dark_accent, true, ring)),
            )
            .child(
                h_flex()
                    .items_end()
                    .gap(px(6.))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .text_ellipsis()
                                    .child(theme.name.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(style::secondary_text(cx))
                                    .child(if theme.is_builtin() {
                                        "Built in"
                                    } else {
                                        "Yours, this Mac"
                                    }),
                            ),
                    )
                    .child(actions),
            )
            .into_any_element()
    }

    /// The card's ⋯ menu: Copy theme and Delete.
    fn theme_menu(&self, theme: &Theme) -> AnyElement {
        let app = self.app.clone();
        let theme = theme.clone();
        let id = theme.id.clone();
        let button = Button::new(SharedString::from(format!(
            "settings-theme-more-{}",
            theme.id
        )))
        .icon(icons::symbol("ellipsis"))
        .ghost()
        .small()
        .dropdown_menu(move |menu: PopupMenu, _, _| {
            let (copy_theme, delete_theme, app) = (theme.clone(), theme.clone(), app.clone());
            menu.item(
                PopupMenuItem::new("Copy theme")
                    .icon(icons::symbol("doc.on.doc"))
                    .on_click(move |_, _, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(to_share_json(
                            &copy_theme,
                        )));
                    }),
            )
            .item(
                PopupMenuItem::new("Delete")
                    .icon(icons::symbol("trash"))
                    .on_click(move |_, window, cx| {
                        confirm_delete(&app, &delete_theme, window, cx);
                    }),
            )
        });
        held(
            SharedString::from(format!("settings-theme-more-holder-{id}")),
            "More for this theme",
            button,
        )
    }

    /// The editor sheet over Settings: a new theme, or one of the user's own.
    pub(super) fn open_theme_editor(
        &mut self,
        base: Theme,
        new: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(app) = self.app.upgrade() else {
            return;
        };
        let others = other_names(app.read(cx), if new { "" } else { &base.id });
        let me = cx.entity().downgrade();
        let editor =
            cx.new(|cx| ThemeEditor::new(me, self.app.clone(), base, new, others, window, cx));
        self.theme_editor = Some(editor.clone());
        cx.notify();
        let closed = cx.entity().downgrade();
        let name = editor.read(cx).name.clone();
        window.open_dialog(cx, move |dialog: Dialog, _, cx| {
            let closed = closed.clone();
            dialog
                .w(px(680.))
                .p(px(24.))
                .bg(sheet_fill(cx))
                .rounded(px(16.))
                .close_button(false)
                .overlay_closable(false)
                .footer(div())
                .child(editor.clone())
                .on_close(move |_, _, cx| {
                    closed
                        .update(cx, |this, cx| {
                            this.theme_editor = None;
                            cx.notify();
                        })
                        .ok();
                })
        });
        window.defer(cx, move |window, cx| {
            name.update(cx, |name, cx| name.focus(window, cx));
            crate::web_panels::keyboard_to_app(window);
        });
    }

    /// The Import sheet, with the clipboard's theme already in it.
    pub(super) fn open_import_sheet(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let app = self.app.clone();
        let sheet = cx.new(|cx| ImportSheet::new(app, window, cx));
        window.open_dialog(cx, move |dialog: Dialog, _, cx| {
            dialog
                .w(px(480.))
                .p(px(24.))
                .bg(sheet_fill(cx))
                .rounded(px(16.))
                .close_button(false)
                .overlay_closable(false)
                .footer(div())
                .child(sheet.clone())
        });
    }
}

/// Delete asks once, naming the theme.
fn confirm_delete(app: &WeakEntity<Threadbear>, theme: &Theme, window: &mut Window, cx: &mut App) {
    let (app, theme) = (app.clone(), theme.clone());
    window.open_dialog(cx, move |dialog: Dialog, _, cx| {
        let (app, id) = (app.clone(), theme.id.clone());
        let buttons = h_flex()
            .justify_end()
            .gap(px(8.))
            .child(cancel_button(
                "settings-theme-delete-cancel",
                "Keep this theme",
                |window, cx| window.close_dialog(cx),
            ))
            .child(filled_button(
                "settings-theme-delete-confirm",
                "Delete",
                "Delete this theme for good",
                (style::failed(cx), hsla_of(0xffffff)),
                true,
                move |window, cx| {
                    if let Some(app) = app.upgrade() {
                        app.update(cx, |app, cx| app.delete_theme(&id, window, cx));
                    }
                    window.close_dialog(cx);
                },
            ));
        dialog
            .w(px(380.))
            .p(px(24.))
            .bg(sheet_fill(cx))
            .rounded(px(16.))
            .close_button(false)
            .overlay_closable(false)
            .footer(div())
            .child(
                v_flex()
                    .gap(px(16.))
                    .child(
                        v_flex()
                            .gap(px(6.))
                            .child(
                                div()
                                    .text_size(px(17.))
                                    .font_semibold()
                                    .child(format!("Delete {}?", theme.name)),
                            )
                            .child(div().text_color(style::secondary_text(cx)).child(
                                "It goes from this Mac. If it is in use, Default takes its place.",
                            )),
                    )
                    .child(buttons),
            )
    });
}

/// The editor sheet's content and state.
pub(crate) struct ThemeEditor {
    settings: WeakEntity<SettingsWindow>,
    app: WeakEntity<Threadbear>,
    /// The saved theme's id; empty for a new one.
    id: String,
    title: &'static str,
    starts_as: Option<String>,
    /// The user's other themes' names, which this one's can't be.
    others: Vec<String>,
    name: Entity<InputState>,
    /// Light, then dark.
    halves: [Half; 2],
    /// Light then dark, each Background then Accent.
    pickers: [[Entity<ColorPickerState>; 2]; 2],
    _subs: Vec<Subscription>,
}

fn field_of(half: &Half, field: usize) -> Option<u32> {
    if field == 0 {
        half.background
    } else {
        half.accent
    }
}

fn set_field_of(half: &mut Half, field: usize, value: Option<u32>) {
    if field == 0 {
        half.background = value;
    } else {
        half.accent = value;
    }
}

impl ThemeEditor {
    fn new(
        settings: WeakEntity<SettingsWindow>,
        app: WeakEntity<Threadbear>,
        base: Theme,
        new: bool,
        others: Vec<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let other_refs: Vec<&str> = others.iter().map(String::as_str).collect();
        let name_text = if new {
            copy_name(&base.name, &other_refs)
        } else {
            base.name.clone()
        };
        let name = cx.new(|cx| InputState::new(window, cx).default_value(name_text));
        let halves = [base.light, base.dark];
        let mut subs = vec![
            cx.subscribe_in(&name, window, |_, _, ev: &InputEvent, _, cx| {
                if matches!(ev, InputEvent::Change) {
                    cx.notify();
                }
            }),
        ];
        let mut make = |half: usize, field: usize, window: &mut Window, cx: &mut Context<Self>| {
            let start = field_of(&halves[half], field);
            let picker = cx.new(|cx| {
                let state = ColorPickerState::new(window, cx);
                match start {
                    Some(colour) => state.default_value(hsla_of(colour)),
                    None => state,
                }
            });
            // Every valid colour, from the palette, the sliders or the hex
            // field, lands in the draft as it comes; anything else changes
            // nothing.
            subs.push(cx.subscribe_in(
                &picker,
                window,
                move |this, _, ev: &ColorPickerEvent, _, cx| {
                    if let ColorPickerEvent::Change(Some(colour)) = ev {
                        this.picked(half, field, style::rgba_u32(Rgba::from(*colour)), cx);
                    }
                },
            ));
            let hex = picker.read(cx).hex_input().clone();
            subs.push(
                cx.subscribe_in(&hex, window, move |this, input, ev: &InputEvent, _, cx| {
                    if matches!(ev, InputEvent::Change) {
                        if let Some(colour) = parse_hex(input.read(cx).value().as_str()) {
                            this.picked(half, field, colour, cx);
                        }
                    }
                }),
            );
            picker
        };
        let pickers = [
            [make(0, 0, window, cx), make(0, 1, window, cx)],
            [make(1, 0, window, cx), make(1, 1, window, cx)],
        ];
        ThemeEditor {
            settings,
            app,
            id: if new { String::new() } else { base.id },
            title: if new { "New theme" } else { "Edit theme" },
            starts_as: new.then_some(base.name),
            others,
            name,
            halves,
            pickers,
            _subs: subs,
        }
    }

    /// A colour the picker reports, which is a change only when it is not
    /// the picker's own copy of what the field already holds.
    fn picked(&mut self, half: usize, field: usize, colour: u32, cx: &mut Context<Self>) {
        if let Some(colour) = from_picker(field_of(&self.halves[half], field), colour) {
            self.apply(half, field, Some(colour), cx);
        }
    }

    fn apply(&mut self, half: usize, field: usize, value: Option<u32>, cx: &mut Context<Self>) {
        set_field_of(&mut self.halves[half], field, value);
        cx.notify();
    }

    /// The background and accent a half draws now.
    fn drawn(&self, half: usize) -> (u32, u32) {
        let (backgrounds, accents) = (style::system_backgrounds(), style::system_accents());
        let system = if half == 0 {
            (backgrounds.0, accents.0)
        } else {
            (backgrounds.1, accents.1)
        };
        effective(self.halves[half], system)
    }

    fn name_check(&self, cx: &App) -> Result<String, NameProblem> {
        let others: Vec<&str> = self.others.iter().map(String::as_str).collect();
        check_name(self.name.read(cx).value().as_str(), &others)
    }

    fn lines(&self) -> [String; 2] {
        [0, 1].map(|half| {
            let (background, accent) = self.drawn(half);
            column_line(background, accent, half == 1)
        })
    }

    fn problem(&self, cx: &App) -> Option<String> {
        let hard = |half: usize| text_hard_to_read(self.drawn(half).0, half == 1);
        problem(&self.name_check(cx), hard(0), hard(1))
    }

    /// Sets one colour, or the name, as a script would: `field` is `name`,
    /// `light.background`, `light.accent`, `dark.background` or `dark.accent`,
    /// and a colour's `value` is a hex or "" for System.
    #[cfg(feature = "automation")]
    pub(crate) fn set_field(
        &mut self,
        field: &str,
        value: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), String> {
        if field == "name" {
            self.name
                .update(cx, |name, cx| name.set_value(value.to_owned(), window, cx));
            cx.notify();
            return Ok(());
        }
        let (half, rest) = field.split_once('.').ok_or(
            "field must be name, light.background, light.accent, dark.background or dark.accent",
        )?;
        let half = match half {
            "light" => 0,
            "dark" => 1,
            _ => return Err(format!("{half} is not light or dark")),
        };
        let index = match rest {
            "background" => 0,
            "accent" => 1,
            _ => return Err(format!("{rest} is not background or accent")),
        };
        let picker = self.pickers[half][index].clone();
        if value.is_empty() {
            picker.update(cx, |p, cx| p.clear_value(window, cx));
            self.apply(half, index, None, cx);
        } else {
            let colour = parse_hex(value).ok_or_else(|| format!("{value} is not a hex colour"))?;
            picker.update(cx, |p, cx| p.set_value(hsla_of(colour), window, cx));
            self.apply(half, index, Some(colour), cx);
        }
        Ok(())
    }

    /// The editor as the Settings dump shows it.
    #[cfg(feature = "automation")]
    pub(crate) fn dump(&self, cx: &App) -> serde_json::Value {
        let [light, dark] = self.lines();
        let problem = self.problem(cx);
        serde_json::json!({
            "title": self.title,
            "name": self.name.read(cx).value().to_string(),
            "canSave": problem.is_none(),
            "problem": problem,
            "lightLine": light,
            "darkLine": dark,
        })
    }

    fn close(&self, window: &mut Window, cx: &mut App) {
        window.close_dialog(cx);
        self.settings
            .update(cx, |this, cx| {
                this.theme_editor = None;
                cx.notify();
            })
            .ok();
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Ok(name) = self.name_check(cx) else {
            return;
        };
        if self.problem(cx).is_some() {
            return;
        }
        let theme = Theme {
            id: self.id.clone(),
            name,
            light: self.halves[0],
            dark: self.halves[1],
        };
        if let Some(app) = self.app.upgrade() {
            app.update(cx, |app, cx| app.save_theme(theme, window, cx));
        }
        self.close(window, cx);
    }

    /// A small picture of the app in one half.
    fn preview(&self, half: usize) -> AnyElement {
        let (background, accent) = self.drawn(half);
        let dark = half == 1;
        let toward = |by: f32| hsla_of(tile_toward_text(background, dark, by));
        let tint = |alpha: f32| hsla_of(accent).opacity(alpha);
        let line = |width: f32| div().h(px(5.)).w(px(width)).rounded_full().bg(toward(0.22));
        h_flex()
            .id(SharedString::from(format!("theme-editor-preview-{half}")))
            .h(px(112.))
            .w_full()
            .rounded(px(10.))
            .overflow_hidden()
            .border_1()
            .border_color(toward(0.2))
            .child(
                v_flex()
                    .w(px(78.))
                    .h_full()
                    .p(px(8.))
                    .gap(px(6.))
                    .bg(toward(0.06))
                    .child(div().h(px(14.)).w_full().rounded(px(5.)).bg(tint(0.35)))
                    .child(line(50.))
                    .child(line(34.)),
            )
            .child(
                v_flex()
                    .flex_1()
                    .h_full()
                    .p(px(10.))
                    .gap(px(6.))
                    .bg(hsla_of(background))
                    .child(
                        h_flex()
                            .justify_end()
                            .child(div().h(px(16.)).w(px(86.)).rounded(px(8.)).bg(tint(0.25))),
                    )
                    .child(line(130.))
                    .child(line(96.))
                    .child(div().flex_1())
                    .child(
                        h_flex()
                            .h(px(22.))
                            .w_full()
                            .px(px(5.))
                            .justify_end()
                            .items_center()
                            .rounded(px(8.))
                            .bg(toward(0.06))
                            .border_1()
                            .border_color(toward(0.1))
                            .child(div().size(px(12.)).rounded_full().bg(hsla_of(accent))),
                    ),
            )
            .into_any_element()
    }

    /// A row: its name on the left, the System chip and the colour's field on
    /// the right.
    fn colour_row(&self, half: usize, field: usize, cx: &mut Context<Self>) -> AnyElement {
        let look = if half == 0 { "light" } else { "dark" };
        let (label, noun) = if field == 0 {
            ("Background", "background")
        } else {
            ("Accent", "accent")
        };
        let picker = self.pickers[half][field].clone();
        let is_system = field_of(&self.halves[half], field).is_none();
        let chip_tip = format!("Use the system's {noun} in the {look} look");
        let chip = {
            let picker = picker.clone();
            div()
                .id(SharedString::from(format!(
                    "theme-editor-{look}-{noun}-system"
                )))
                .test_support()
                .a11y_role(Role::Button)
                .aria_label(chip_tip.clone())
                .tip(chip_tip)
                .cursor_pointer()
                .flex_none()
                .h(px(24.))
                .px(px(8.))
                .rounded(px(6.))
                .flex()
                .items_center()
                .text_size(px(12.))
                .border_1()
                .border_color(style::primary_opacity(
                    cx,
                    if is_system { 0.5 } else { 0.12 },
                ))
                .text_color(if is_system {
                    cx.theme().foreground
                } else {
                    style::secondary_text(cx)
                })
                .child("System")
                .on_click(cx.listener(move |this, _, window, cx| {
                    picker.update(cx, |p, cx| p.clear_value(window, cx));
                    this.apply(half, field, None, cx);
                }))
        };
        let pick_tip = format!("Pick the {look} look's {noun}");
        // The trigger is the picker's own, with the hex drawn from the exact
        // colour kept here, not from the picker's copy of it.
        let (background, accent) = self.drawn(half);
        let drawn = if field == 0 { background } else { accent };
        let swatch = Icon::default()
            .data(DOT)
            .with_size(px(14.))
            .text_color(hsla_of(drawn));
        let words = match field_of(&self.halves[half], field) {
            Some(colour) => format_hex(colour),
            None => "System".to_owned(),
        };
        let select = held(
            SharedString::from(format!("theme-editor-{look}-{noun}")),
            pick_tip.clone(),
            ColorPicker::new(&picker)
                .icon(swatch)
                .label(words)
                .accessibility_label(pick_tip)
                .w(px(122.))
                .h(px(24.))
                .px(px(8.))
                .items_center()
                .rounded(px(6.))
                .border_1()
                .border_color(style::primary_opacity(cx, 0.12))
                .bg(style::primary_opacity(cx, 0.05))
                .text_size(px(12.)),
        );
        v_flex()
            .child(row_with(
                div().child(label).into_any_element(),
                h_flex()
                    .gap(px(6.))
                    .items_center()
                    .child(chip)
                    .child(select)
                    .into_any_element(),
                cx,
            ))
            .when(field == 1, |this| this.child(self.bear_dots(half, cx)))
            .into_any_element()
    }

    /// The bear colours as dots under Accent, as the picker's popover has no
    /// room for named swatches.
    fn bear_dots(&self, half: usize, cx: &mut Context<Self>) -> AnyElement {
        let look = if half == 0 { "light" } else { "dark" };
        let now = self.halves[half].accent;
        h_flex()
            .px(px(ROW_INSET))
            .pb(px(6.))
            .gap(px(6.))
            .justify_end()
            .children(BEAR_COLOURS.iter().map(|&(name, value)| {
                let picker = self.pickers[half][1].clone();
                let tip = format!("Use {name}");
                div()
                    .id(SharedString::from(format!(
                        "theme-editor-{look}-bear-{name}"
                    )))
                    .test_support()
                    .a11y_role(Role::Button)
                    .aria_label(tip.clone())
                    .tip(tip)
                    .cursor_pointer()
                    .size(px(20.))
                    .rounded_full()
                    .border(px(2.))
                    .border_color(if now == Some(value) {
                        cx.theme().foreground
                    } else {
                        gpui_kit::transparent_black()
                    })
                    .p(px(2.))
                    .child(div().size_full().rounded_full().bg(hsla_of(value)))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        picker.update(cx, |p, cx| p.set_value(hsla_of(value), window, cx));
                        this.apply(half, 1, Some(value), cx);
                    }))
            }))
            .into_any_element()
    }

    fn column(&self, half: usize, cx: &mut Context<Self>) -> AnyElement {
        let (heading, dark) = if half == 0 {
            ("Light", false)
        } else {
            ("Dark", true)
        };
        let (background, _) = self.drawn(half);
        let line = self.lines()[half].clone();
        let hard = text_hard_to_read(background, dark);
        v_flex()
            .flex_1()
            .min_w_0()
            .gap(px(8.))
            .child(div().font_semibold().child(heading))
            .child(self.preview(half))
            .child(self.colour_row(half, 0, cx))
            .child(self.colour_row(half, 1, cx))
            .child(
                div()
                    .id(SharedString::from(format!("theme-editor-line-{half}")))
                    .text_size(px(12.))
                    .text_color(if hard {
                        style::needs_you_text(cx)
                    } else {
                        style::secondary_text(cx)
                    })
                    .child(line),
            )
            .into_any_element()
    }
}

impl Render for ThemeEditor {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let secondary = style::secondary_text(cx);
        let name_problem = self.name_check(cx).err();
        let can_save = self.problem(cx).is_none();
        let me = cx.entity().downgrade();
        let (cancel_me, save_me) = (me.clone(), me);
        let name_row = row_with(
            div().child("Name").into_any_element(),
            div()
                .id("theme-editor-name")
                .tip("What this theme is called in the gallery")
                .w(px(300.))
                .child(Input::new(&self.name).small())
                .into_any_element(),
            cx,
        );
        v_flex()
            .id("theme-editor")
            .w_full()
            .bg(sheet_fill(cx))
            .gap(px(14.))
            .text_size(px(13.))
            .child(
                h_flex()
                    .items_baseline()
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(20.))
                            .font_semibold()
                            .child(self.title),
                    )
                    .children(self.starts_as.as_ref().map(|name| {
                        div()
                            .text_color(secondary)
                            .child(format!("Starts as a copy of {name}"))
                    })),
            )
            .child(name_row)
            .children(name_problem.map(|p| {
                div()
                    .text_size(px(12.))
                    .text_color(style::needs_you_text(cx))
                    .child(p.to_string())
            }))
            .child(
                h_flex()
                    .gap(px(28.))
                    .items_start()
                    .child(self.column(0, cx))
                    .child(self.column(1, cx)),
            )
            .child(
                h_flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex_1()
                            .text_color(secondary)
                            .child("Saved on this Mac only"),
                    )
                    .child(cancel_button(
                        "theme-editor-cancel",
                        "Close without saving",
                        move |window, cx| {
                            cancel_me.update(cx, |this, cx| this.close(window, cx)).ok();
                        },
                    ))
                    .child(filled_button(
                        "theme-editor-save",
                        "Save theme",
                        "Save this theme and use it",
                        (style::control_accent(cx), style::on_accent_text(cx)),
                        can_save,
                        move |window, cx| {
                            save_me.update(cx, |this, cx| this.save(window, cx)).ok();
                        },
                    )),
            )
    }
}

/// The Import sheet's content and state.
struct ImportSheet {
    app: WeakEntity<Threadbear>,
    text: Entity<TextareaState>,
    _sub: Subscription,
}

/// What Import needs: a theme that parses and whose text is readable.
fn import_check(text: &str) -> Result<(), threadbear_core::theme::ImportError> {
    check_readable(&parse_share_json(text)?)
}

impl ImportSheet {
    fn new(app: WeakEntity<Threadbear>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        // A theme on the clipboard is already in the box.
        let copied = cx
            .read_from_clipboard()
            .and_then(|item| item.text())
            .filter(|text| parse_share_json(text).is_ok())
            .unwrap_or_default();
        let text = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder("Paste a theme here")
                .default_value(copied)
        });
        let sub = cx.subscribe_in(&text, window, |_, _, ev: &InputEvent, _, cx| {
            if matches!(ev, InputEvent::Change) {
                cx.notify();
            }
        });
        ImportSheet {
            app,
            text,
            _sub: sub,
        }
    }

    fn import(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.text.read(cx).value().to_string();
        if import_check(&text).is_err() {
            return;
        }
        if let Some(app) = self.app.upgrade() {
            app.update(cx, |app, cx| app.import_theme(&text, window, cx))
                .ok();
        }
        window.close_dialog(cx);
    }
}

impl Render for ImportSheet {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let text = self.text.read(cx).value().to_string();
        let parsed = import_check(&text);
        let words = if text.trim().is_empty() {
            None
        } else {
            parsed.as_ref().err().map(ToString::to_string)
        };
        let me = cx.entity().downgrade();
        v_flex()
            .id("theme-import")
            .w_full()
            .bg(sheet_fill(cx))
            .gap(px(12.))
            .text_size(px(13.))
            .child(
                v_flex()
                    .gap(px(4.))
                    .child(
                        div()
                            .text_size(px(20.))
                            .font_semibold()
                            .child("Import a theme"),
                    )
                    .child(
                        div()
                            .text_color(style::secondary_text(cx))
                            .child("Paste a theme someone copied for you."),
                    ),
            )
            .child(
                div()
                    .id("theme-import-text")
                    .tip("The copied theme")
                    .h(px(140.))
                    .rounded(px(6.))
                    .border(px(0.5))
                    .border_color(style::hairline(cx))
                    .bg(style::primary_opacity(cx, 0.035))
                    .child(Textarea::new(&self.text).h(px(140.)).appearance(false)),
            )
            .child(
                div()
                    .id("theme-import-problem")
                    .min_h(px(16.))
                    .text_size(px(12.))
                    .text_color(style::needs_you_text(cx))
                    .children(words),
            )
            .child(
                h_flex()
                    .justify_end()
                    .gap(px(8.))
                    .child(cancel_button(
                        "theme-import-cancel",
                        "Close without adding a theme",
                        |window, cx| window.close_dialog(cx),
                    ))
                    .child(filled_button(
                        "theme-import-confirm",
                        "Import",
                        "Add this theme and use it",
                        (style::control_accent(cx), style::on_accent_text(cx)),
                        parsed.is_ok(),
                        move |window, cx| {
                            me.update(cx, |this, cx| this.import(window, cx)).ok();
                        },
                    )),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::{
        column_line, copy_name, effective, from_picker, orb_layers, picker_copies, problem,
        HARD_TO_READ,
    };
    use threadbear_core::theme::{Half, NameProblem};

    #[test]
    fn a_copy_is_named_after_its_base_and_stays_unique() {
        assert_eq!(copy_name("cs-dev", &[]), "cs-dev copy");
        assert_eq!(copy_name("cs-dev", &["cs-dev copy"]), "cs-dev copy 2");
        assert_eq!(copy_name("Default", &[]), "Default copy");
    }

    #[test]
    fn a_half_without_colours_draws_the_systems() {
        let half = Half {
            background: None,
            accent: Some(0xe8006a),
        };
        assert_eq!(effective(half, (0xffffff, 0x007aff)), (0xffffff, 0xe8006a));
    }

    #[test]
    fn a_column_warns_when_text_would_be_hard_to_read() {
        assert_eq!(column_line(0x202020, 0xe8006a, false), HARD_TO_READ);
        assert_eq!(column_line(0xffffff, 0xe8006a, true), HARD_TO_READ);
        assert!(column_line(0xffffff, 0xf5f5f5, false).contains("hard to see"));
        assert!(column_line(0x000000, 0xe8006a, true).contains("easy to see"));
    }

    #[test]
    fn the_name_problem_comes_before_the_text_one() {
        let bad = Err(NameProblem::Empty);
        let good = Ok("cs-dev".to_owned());
        assert_eq!(
            problem(&bad, true, false),
            Some("Give the theme a name.".into())
        );
        assert_eq!(problem(&good, true, false), Some(HARD_TO_READ.into()));
        assert_eq!(problem(&good, false, true), Some(HARD_TO_READ.into()));
        assert_eq!(problem(&good, false, false), None);
    }

    #[test]
    fn an_orb_blends_from_wide_and_faint_to_small_and_strong() {
        let layers = orb_layers();
        assert!(layers
            .windows(2)
            .all(|w| w[0].0 > w[1].0 && w[0].2 < w[1].2));
        // Each circle stays inside the orb, so none pokes out as a square.
        assert!(layers
            .iter()
            .all(|&(radius, shift, _)| radius + shift <= 1.0 + 1e-6));
    }

    #[test]
    fn the_pickers_copy_of_a_colour_is_not_a_change() {
        // #fff4f8 comes back from the picker as #fef3f7.
        let exact = 0xfff4f8;
        let copy = picker_copies(exact)[0];
        assert_ne!(copy, exact);
        assert_eq!(from_picker(Some(exact), copy), None);
        // A colour the user picks is one, and so is the first for System.
        assert_eq!(from_picker(Some(exact), 0x123456), Some(0x123456));
        assert_eq!(from_picker(None, copy), Some(copy));
    }
}
