//! Settings ▸ Reminders. For now the missed reminders (FEAT-0045) and the
//! Snooze section — what one press of the toast's Snooze does, how many times
//! one fire may be snoozed, and how far back a missed reminder is still
//! listed (`docs/specs/reminders.md` §5, §6). The reminder list and its
//! editor join them with FEAT-0046.

use ot_core::Reminders;
use ot_core::settings::{MISSED_WINDOW_HOURS, SNOOZE_LIMIT, SNOOZE_MINUTES, SNOOZE_PRESETS};

use crate::layout::{self, Columns};
use crate::theme::Tokens;

/// A custom length to start from when Custom is picked, so the choice reads
/// as Custom rather than snapping back to a preset.
const CUSTOM_START: u32 = 30;

/// The Fluent key naming a preset length.
fn preset_key(minutes: u32) -> &'static str {
    match minutes {
        5 => "settings-snooze-5-minutes",
        15 => "settings-snooze-15-minutes",
        60 => "settings-snooze-1-hour",
        _ => "settings-snooze-1-day",
    }
}

/// The Snooze controls. Returns whether anything changed.
pub fn snooze_controls(
    ui: &mut egui::Ui,
    columns: Columns,
    reminders: &mut Reminders,
    tokens: Tokens,
) -> bool {
    let mut changed = false;
    let custom = !SNOOZE_PRESETS.contains(&reminders.snooze_minutes);

    layout::labelled_row(
        ui,
        columns,
        &ot_i18n::text("settings-snooze-length"),
        |ui| {
            let selected = if custom {
                ot_i18n::text("settings-snooze-custom")
            } else {
                ot_i18n::text(preset_key(reminders.snooze_minutes))
            };
            egui::ComboBox::from_id_salt("snooze-length")
                .width(columns.field)
                .height(layout::field_height(ui))
                .selected_text(selected)
                .show_ui(ui, |ui| {
                    for minutes in SNOOZE_PRESETS {
                        changed |= ui
                            .selectable_value(
                                &mut reminders.snooze_minutes,
                                minutes,
                                ot_i18n::text(preset_key(minutes)),
                            )
                            .changed();
                    }
                    if ui
                        .selectable_label(custom, ot_i18n::text("settings-snooze-custom"))
                        .clicked()
                        && !custom
                    {
                        reminders.snooze_minutes = CUSTOM_START;
                        changed = true;
                    }
                });
        },
    );
    layout::field_hint(
        ui,
        columns,
        &ot_i18n::text("settings-snooze-length-hint"),
        tokens.text_dim,
    );
    ui.add_space(layout::ROW_GAP);

    if !SNOOZE_PRESETS.contains(&reminders.snooze_minutes) {
        layout::labelled_row(
            ui,
            columns,
            &ot_i18n::text("settings-snooze-custom-length"),
            |ui| {
                changed |= ui
                    .add(
                        // The unit is in the label, "(Minutes)": a suffix
                        // after the number would read "1 minutes".
                        egui::DragValue::new(&mut reminders.snooze_minutes)
                            .range(SNOOZE_MINUTES)
                            .speed(1.0),
                    )
                    .changed();
            },
        );
        ui.add_space(layout::ROW_GAP);
    }

    layout::labelled_row(ui, columns, &ot_i18n::text("settings-snooze-limit"), |ui| {
        ui.spacing_mut().slider_width = (columns.field - 60.0).max(80.0);
        changed |= ui
            .add(egui::Slider::new(&mut reminders.snooze_limit, SNOOZE_LIMIT))
            .changed();
    });
    layout::field_hint(
        ui,
        columns,
        &ot_i18n::text("settings-snooze-limit-hint"),
        tokens.text_dim,
    );
    ui.add_space(layout::ROW_GAP);

    layout::labelled_row(
        ui,
        columns,
        &ot_i18n::text("settings-missed-window"),
        |ui| {
            // The unit is in the label, "(Hours)", as for the custom length.
            ui.spacing_mut().slider_width = (columns.field - 60.0).max(80.0);
            changed |= ui
                .add(egui::Slider::new(
                    &mut reminders.missed_window_hours,
                    MISSED_WINDOW_HOURS,
                ))
                .changed();
        },
    );
    layout::field_hint(
        ui,
        columns,
        &ot_i18n::text("settings-missed-window-hint"),
        tokens.text_dim,
    );
    ui.add_space(layout::ROW_GAP);

    changed
}

/// One missed reminder as the list shows it: text already in the user's
/// language and already formatted, so nothing is formatted per frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissedRow {
    /// The reminder's own title as typed, or its type's name.
    pub title: String,
    /// "Due …", through the one formatter.
    pub due: String,
    /// False once the fire has been snoozed as often as allowed.
    pub can_snooze: bool,
}

/// What a button in the missed list asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MissedAction {
    Snooze,
    Dismiss,
}

/// The missed reminders, each with Snooze and Dismiss, or a sentence saying
/// there are none (`docs/specs/reminders.md` §6). Returns the row whose button
/// was pressed, and which.
pub fn missed_list(
    ui: &mut egui::Ui,
    rows: &[MissedRow],
    tokens: Tokens,
) -> Option<(usize, MissedAction)> {
    ui.label(egui::RichText::new(ot_i18n::text("settings-missed-heading")).strong());
    ui.add_space(layout::ROW_GAP);
    if rows.is_empty() {
        ui.label(
            egui::RichText::new(ot_i18n::text("settings-missed-empty")).color(tokens.text_dim),
        );
        return None;
    }
    let mut pressed = None;
    for (index, row) in rows.iter().enumerate() {
        // The title is the user's, any length: it truncates rather than
        // pushing the buttons off the pane.
        ui.add(egui::Label::new(&row.title).truncate());
        // The due line on its own row, under the title, and the buttons on
        // the next: a text beside taller buttons would not share their middle
        // line (ui.md). The buttons wrap on a narrow pane.
        ui.label(egui::RichText::new(&row.due).color(tokens.text_dim));
        let height = layout::field_height(ui);
        ui.horizontal_wrapped(|ui| {
            let snooze = egui::Button::new(ot_i18n::text("toast-action-snooze"))
                .min_size(egui::vec2(0.0, height));
            if ui.add_enabled(row.can_snooze, snooze).clicked() {
                pressed = Some((index, MissedAction::Snooze));
            }
            let dismiss = egui::Button::new(ot_i18n::text("toast-action-dismiss"))
                .min_size(egui::vec2(0.0, height));
            if ui.add(dismiss).clicked() {
                pressed = Some((index, MissedAction::Dismiss));
            }
        });
        ui.add_space(layout::ROW_GAP);
    }
    pressed
}

/// One reminder as the list shows it, built once when the list arrives —
/// never formatted per frame (`.claude/rules/ui.md`, "Per-frame cost").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListRow {
    pub id: i64,
    /// The reminder's own title, as typed.
    pub title: String,
    /// Its type and when it next fires, or that it is done.
    pub detail: String,
}

/// What the reminder list asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListAction {
    New,
    Select(i64),
}

/// How tall the list may grow before it scrolls, in cards, when it sits above
/// the form in a narrow window.
const LIST_ROWS: usize = 5;

/// And when it has a column of its own, beside the form.
const COLUMN_LIST_ROWS: usize = 12;

/// A card's inner margin, top and bottom, in points.
const CARD_PAD: f32 = 7.0;
/// Its corner radius, so a card reads as a card and not as a flat row.
const CARD_ROUNDING: u8 = 8;
/// The gap between one card and the next, so the list reads as separate cards
/// and not as a stack of rows.
const CARD_GAP: f32 = 10.0;
/// The smaller gap between a card's title and its detail line.
const CARD_TEXT_GAP: f32 = 2.0;

/// A pane at least this wide puts the list and the form side by side; narrower,
/// the list sits above the form, which keeps both usable at the narrowest window
/// the layout rules require (`.claude/rules/ui.md`).
pub const TWO_COLUMN_MIN: f32 = 640.0;

/// The list column's width: about a third of the pane, within what a long Malay
/// title can be read in and what leaves the form its room.
fn list_width(available: f32) -> f32 {
    (available * 0.42).clamp(240.0, 360.0)
}

/// The reminders, newest last, with New Reminder above them. `rows` is
/// `None` while they load. Only the rows in view are laid out, so a list of
/// a thousand costs what a list of six does.
pub fn reminder_list(
    ui: &mut egui::Ui,
    rows: Option<&[ListRow]>,
    selected: Option<i64>,
    tokens: Tokens,
    max_rows: usize,
) -> Option<ListAction> {
    let mut action = None;
    // The heading and its button on one middle line (ui.md): the row's
    // height is set before it opens, or the label centres on a shorter row
    // than the button makes.
    let height = layout::field_height(ui);
    let row = egui::vec2(ui.available_width(), height);
    ui.allocate_ui_with_layout(
        row,
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.label(egui::RichText::new(ot_i18n::text("settings-reminders-heading")).strong());
            if ui
                .add(
                    egui::Button::new(ot_i18n::text("settings-reminders-new"))
                        .min_size(egui::vec2(0.0, height)),
                )
                .clicked()
            {
                action = Some(ListAction::New);
            }
        },
    );
    ui.add_space(layout::ROW_GAP);
    let Some(rows) = rows else {
        ui.label(
            egui::RichText::new(ot_i18n::text("settings-reminders-loading")).color(tokens.text_dim),
        );
        return action;
    };
    if rows.is_empty() {
        ui.label(
            egui::RichText::new(ot_i18n::text("settings-reminders-empty")).color(tokens.text_dim),
        );
        return action;
    }
    // Each reminder is a card, two lines of text in a raised rounded box, which
    // the owner chose over plain rows (FEAT-0085). Its height is fixed, so the
    // scroll area can lay out only the cards in view, as before.
    let line = ui.text_style_height(&egui::TextStyle::Body);
    let row_height = 2.0 * line + CARD_TEXT_GAP + 2.0 * CARD_PAD;
    // The scroll area adds its item spacing between rows, so setting it here is the
    // gap between the cards; the card's own two lines get the smaller gap back.
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = CARD_GAP;
        egui::ScrollArea::vertical()
            .id_salt("reminder-list")
            .max_height((row_height + CARD_GAP) * max_rows as f32)
            .auto_shrink([false, true])
            .show_rows(ui, row_height, rows.len(), |ui, range| {
                for row in &rows[range] {
                    let chosen = selected == Some(row.id);
                    ui.push_id(row.id, |ui| {
                        let fill = if chosen {
                            ui.visuals().selection.bg_fill
                        } else {
                            tokens.surface_raised
                        };
                        let frame = egui::Frame::new()
                            .fill(fill)
                            .stroke(egui::Stroke::new(1.0_f32, tokens.border))
                            .corner_radius(egui::CornerRadius::same(CARD_ROUNDING))
                            .inner_margin(egui::Margin::symmetric(10, CARD_PAD as i8));
                        let card = frame.show(ui, |ui| {
                            // The card fills the column: a short title does not make a
                            // narrow card beside a long one, and the two lines truncate
                            // rather than wrap, so every card is the same height.
                            ui.spacing_mut().item_spacing.y = CARD_TEXT_GAP;
                            ui.set_width(ui.available_width());
                            ui.add(
                                egui::Label::new(egui::RichText::new(&row.title).strong())
                                    .truncate(),
                            );
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(&row.detail).color(tokens.text_dim),
                                )
                                .truncate(),
                            );
                        });
                        let response = ui.interact(
                            card.response.rect,
                            ui.id().with("card"),
                            egui::Sense::click(),
                        );
                        if response.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            ui.painter().rect_stroke(
                                card.response.rect.shrink(0.5),
                                egui::CornerRadius::same(CARD_ROUNDING),
                                egui::Stroke::new(1.0_f32, tokens.accent),
                                egui::StrokeKind::Inside,
                            );
                        }
                        if response.clicked() {
                            action = Some(ListAction::Select(row.id));
                        }
                    });
                }
            });
    });
    action
}

/// What the list and the form beside it asked for in a frame.
#[derive(Debug, Default)]
pub struct Master {
    pub listed: Option<ListAction>,
    pub edited: Option<crate::reminder_editor::EditorAction>,
    /// "Upload a New ..." was chosen in the editor: the window opens the dialog.
    pub upload: Option<crate::prayer_pane::Upload>,
    /// Clear History was confirmed.
    pub cleared: bool,
}

/// The reminders and the one being edited (FEAT-0073): the titles in a column on
/// the left and the form with its history on the right; New Reminder empties the
/// same form rather than opening another. In a window too narrow for two columns
/// the list sits above the form. `editor` is always a form — a blank one when
/// nothing is chosen — so there is one form to reuse.
#[allow(
    clippy::too_many_arguments,
    reason = "one pane, each argument a distinct input"
)]
pub fn list_and_details(
    ui: &mut egui::Ui,
    rows: Option<&[ListRow]>,
    editor: &mut crate::reminder_editor::Editor,
    pictures: &[crate::prayer_pane::PictureChoice],
    sounds: &[crate::prayer_pane::SoundChoice],
    problems: &[(crate::reminder_editor::Field, &'static str)],
    history_rows: &[String],
    confirming: &mut bool,
    tokens: Tokens,
) -> Master {
    let mut out = Master::default();
    let selected = editor.id;
    let mut details = |ui: &mut egui::Ui, out: &mut Master| {
        let columns = layout::columns(ui);
        let outcome =
            crate::reminder_editor::editor(ui, columns, editor, pictures, sounds, problems, tokens);
        out.edited = outcome.action;
        out.upload = outcome.upload;
        if editor.id.is_some() {
            ui.add_space(layout::ROW_GAP);
            out.cleared = history(ui, history_rows, confirming, tokens);
        }
    };
    if ui.available_width() < TWO_COLUMN_MIN {
        out.listed = reminder_list(ui, rows, selected, tokens, LIST_ROWS);
        ui.add_space(layout::ROW_GAP);
        ui.separator();
        ui.add_space(layout::ROW_GAP);
        details(ui, &mut out);
        return out;
    }
    let left = list_width(ui.available_width());
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.set_width(left);
            out.listed = reminder_list(ui, rows, selected, tokens, COLUMN_LIST_ROWS);
        });
        ui.separator();
        ui.vertical(|ui| {
            details(ui, &mut out);
        });
    });
    out
}

/// A reminder's history, newest last, already formatted, with Clear
/// History behind a confirmation. Returns true when the clearing was
/// confirmed.
pub fn history(ui: &mut egui::Ui, rows: &[String], confirming: &mut bool, tokens: Tokens) -> bool {
    let mut cleared = false;
    ui.label(egui::RichText::new(ot_i18n::text("settings-reminder-history")).strong());
    ui.add_space(layout::ROW_GAP);
    if rows.is_empty() {
        ui.label(
            egui::RichText::new(ot_i18n::text("settings-reminder-history-empty"))
                .color(tokens.text_dim),
        );
        return false;
    }
    // The last twenty: the list is for "did it fire?", not an archive.
    for row in rows.iter().rev().take(20).rev() {
        ui.add(egui::Label::new(egui::RichText::new(row).color(tokens.text_dim)).truncate());
    }
    ui.add_space(layout::ROW_GAP);
    ui.horizontal_wrapped(|ui| {
        let height = layout::field_height(ui);
        let button = |text: String| egui::Button::new(text).min_size(egui::vec2(0.0, height));
        if *confirming {
            ui.label(ot_i18n::text("settings-reminder-history-clear-confirm"));
            if ui
                .add(button(ot_i18n::text("settings-reminder-history-clear")))
                .clicked()
            {
                cleared = true;
                *confirming = false;
            }
            if ui
                .add(button(ot_i18n::text("settings-reminder-keep")))
                .clicked()
            {
                *confirming = false;
            }
        } else if ui
            .add(button(ot_i18n::text("settings-reminder-history-clear")))
            .clicked()
        {
            *confirming = true;
        }
    });
    cleared
}

/// One fatigue kind as Settings ▸ Reminders shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FatigueRow {
    pub type_key: &'static str,
    /// Every so many minutes (true), or once after so many hours (false).
    pub repeats: bool,
    pub on: bool,
    /// Minutes apart, or minutes of work before the limit.
    pub minutes: u32,
    /// The unit's words for the shown number, and the number and language
    /// they were built for, so they are not formatted every frame.
    pub unit: Option<(u32, Option<ot_i18n::Language>, String)>,
}

/// An interval's range, in minutes, and the work-hour limit's, in hours.
pub const FATIGUE_MINUTES: std::ops::RangeInclusive<u32> = 1..=240;
pub const FATIGUE_HOURS: std::ops::RangeInclusive<u32> = 1..=16;

impl FatigueRow {
    /// The number the row shows: minutes, or whole hours for the limit.
    pub fn shown(&self) -> u32 {
        if self.repeats {
            self.minutes
        } else {
            self.minutes.div_ceil(60).max(1)
        }
    }

    fn unit_text(&mut self) -> String {
        let shown = self.shown();
        let language = ot_i18n::current_language();
        if self.unit.as_ref().map(|(n, l, _)| (*n, *l)) != Some((shown, language)) {
            let key = if self.repeats {
                "settings-fatigue-minutes-apart"
            } else {
                "settings-fatigue-hours-of-work"
            };
            self.unit = Some((shown, language, ot_i18n::text_with_count(key, shown, &[])));
        }
        self.unit
            .as_ref()
            .map(|(_, _, text)| text.clone())
            .unwrap_or_default()
    }
}

/// The fatigue reminders: each kind switched on or off, with its interval
/// (`docs/specs/reminders.md` §3). Returns whether anything changed.
pub fn fatigue_controls(
    ui: &mut egui::Ui,
    columns: Columns,
    rows: &mut [FatigueRow],
    tokens: Tokens,
) -> bool {
    let mut changed = false;
    ui.label(egui::RichText::new(ot_i18n::text("settings-fatigue-heading")).strong());
    ui.add_space(layout::ROW_GAP);
    for row in rows.iter_mut() {
        let unit = row.unit_text();
        layout::labelled_row(ui, columns, &ot_i18n::text(row.type_key), |ui| {
            changed |= ui.checkbox(&mut row.on, "").changed();
            let mut shown = row.shown();
            let range = if row.repeats {
                FATIGUE_MINUTES
            } else {
                FATIGUE_HOURS
            };
            if ui
                .add_enabled(row.on, egui::DragValue::new(&mut shown).range(range))
                .changed()
            {
                row.minutes = if row.repeats { shown } else { shown * 60 };
                changed = true;
            }
            ui.label(egui::RichText::new(unit).color(tokens.text_dim));
        });
        ui.add_space(layout::ROW_GAP);
    }
    layout::field_hint(
        ui,
        columns,
        &ot_i18n::text("settings-fatigue-hint"),
        tokens.text_dim,
    );
    changed
}
