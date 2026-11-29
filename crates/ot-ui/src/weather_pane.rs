//! Settings ▸ Weather (FEAT-0070, `docs/specs/weather.md` §6 and §9).
//!
//! The switch, the place it uses (its own, searched or typed here, FEAT-0072), how often to look,
//! which kinds of weather and which sudden temperature moves to tell about, and a
//! template for each condition: its title, message, accent, header icon, picture and
//! sound, each empty meaning the built-in, the icon and picture from the Icons and
//! Images libraries and the sound from the Audio one (FEAT-0089). The pane draws and
//! nothing in it blocks: the
//! place and the templates are read and written on short-lived threads and
//! drained each frame by [`State::tick`], like the Prayer pane's.
//!
//! The templates reuse the generic words of the Prayer ones (`prayer-template-*`,
//! `prayer-sound-*`) rather than a second copy of each.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};

use ot_core::WeatherSettings;
use ot_prayer::location::{Located, Lookup};
use ot_store::Store;
use ot_store::location::{Origin, StoredLocation};
use ot_store::reminders::{PrayerTemplateEdit, Template};
use ot_weather::condition::Condition;

use crate::weather_service::Snapshot;

use crate::layout::{self, Columns};
use crate::library_picker::{self, Menu, Picked};
use crate::place_picker::Picker;
use crate::prayer_pane::{
    PictureChoice, SoundChoice, Upload, button, ellipsize, hex, icon_entries, image_entries, note,
    parse_hex, picture_row, rule, sound_entries, sound_name, subheading, wrapped_checkbox,
};
use crate::theme::Tokens;

/// What a thread read or wrote.
enum Reply {
    Place(Option<StoredLocation>),
    /// The weather place was saved: its name, which is what the pane shows.
    PlaceSaved(Option<StoredLocation>),
    /// A city search came back; `generation` says which, so an older one is dropped.
    Search {
        generation: u64,
        found: Result<Vec<Located>, &'static str>,
    },
    Template {
        condition: String,
        template: Option<Box<Template>>,
    },
    Failed(String),
}

/// What the user is writing for the chosen condition.
#[derive(Debug, Clone)]
struct TemplateEdit {
    title: String,
    message: String,
    accent_on: bool,
    accent: egui::Color32,
    /// The picture's path under the data folder, or `None` for the built-in.
    picture: Option<String>,
    /// The header icon's path under the data folder, or `None` for the app's own.
    icon: Option<String>,
    sound_mode: WeatherSound,
    /// The chosen clip's path under the data folder.
    sound_file: Option<String>,
}

impl Default for TemplateEdit {
    fn default() -> Self {
        Self {
            title: String::new(),
            message: String::new(),
            accent_on: false,
            accent: egui::Color32::from_rgb(0x3b, 0x9e, 0xff),
            picture: None,
            icon: None,
            sound_mode: WeatherSound::Silent,
            sound_file: None,
        }
    }
}

/// Which sound a weather template plays: silence (the default - a change of weather
/// is not an Azan), the short chime, or the user's own clip from the Audio library.
/// The Azan stays the Prayer's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum WeatherSound {
    #[default]
    Silent,
    Chime,
    File,
}

impl WeatherSound {
    const ALL: [Self; 3] = [Self::Silent, Self::Chime, Self::File];

    fn as_str(self) -> &'static str {
        match self {
            Self::Silent => "none",
            Self::Chime => "chime",
            Self::File => "file",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Silent => "prayer-sound-none",
            Self::Chime => "prayer-sound-chime",
            Self::File => "prayer-sound-file",
        }
    }

    /// The mode a template stores: nothing stored is silence, and a mode this build
    /// does not know is silence too - a change of weather must not suddenly speak.
    fn parse(text: Option<&str>) -> Self {
        Self::ALL
            .into_iter()
            .find(|mode| mode.as_str() == text.unwrap_or("none"))
            .unwrap_or(Self::Silent)
    }
}

/// Which clip a weather template plays: silence (the default, and a mode nobody
/// knows), the short chime, or the user's own clip from the data folder. A `file`
/// mode with no clip plays the chime rather than silence, so a sound that has gone
/// missing is heard as one.
pub fn clip_for(mode: Option<&str>, sound: Option<&str>, root: &Path) -> Option<ot_media::Clip> {
    use ot_media::Clip;
    match mode.unwrap_or("none") {
        "none" => None,
        "file" => Some(sound.map_or(Clip::Chime, |path| Clip::File(root.join(path)))),
        _ => Some(Clip::Chime),
    }
}

/// What a frame of the pane changed.
#[derive(Debug, Default, Clone)]
pub struct Outcome {
    /// `settings.toml` should be saved, and the weather service told.
    pub settings_changed: bool,
    /// Show a toast for this condition with this template: the editor's Preview.
    pub preview: Option<(Condition, Template)>,
    /// Play what this template's sound does: the Play Sound button.
    pub play_sound: Option<Template>,
    /// "Upload a New ..." was chosen in a dropdown: the window opens the dialog, and
    /// when the entry arrives it is chosen there.
    pub upload: Option<Upload>,
    /// Stop the sound.
    pub stop_sound: bool,
}

/// The pane's own state and its threads' door.
pub struct State {
    root: PathBuf,
    sender: SyncSender<Reply>,
    receiver: Receiver<Reply>,
    pending: u32,
    /// Which condition's template is being edited (an index into
    /// [`Condition::ALL`]).
    condition: usize,
    edit: TemplateEdit,
    saved: bool,
    /// The saved place's name once read; `None` inside means there is none.
    place: Option<Option<String>>,
    /// What a toast says about it: the name, and the coordinates on a row of their own.
    place_label: Option<String>,
    /// The city search and typed coordinates, shared with Settings ▸ Prayer.
    picker: Picker,
    /// Whether the place entry controls are open.
    editing: bool,
    /// The newest search, so an older answer that arrives late is dropped.
    search_generation: u64,
    /// The weather place was saved since the window last asked: the service is told
    /// once and the old place's weather is forgotten.
    place_saved: bool,
    /// The last error, as text for the status note.
    error: Option<String>,
    /// The weather as the service last found it, with how old it is.
    snapshot: Option<Snapshot>,
}

impl State {
    pub fn new(root: &Path) -> Self {
        let state = Self::idle(root);
        state.spawn("weather-place", |root, out| {
            let reply = match Store::open(root).and_then(|store| store.weather_location()) {
                Ok(place) => Reply::Place(place),
                Err(error) => Reply::Failed(error.to_string()),
            };
            let _ = out.send(reply);
        });
        state.load_template(Condition::ALL[0]);
        let mut state = state;
        state.pending = 2;
        state
    }

    fn idle(root: &Path) -> Self {
        let (sender, receiver) = sync_channel(16);
        Self {
            root: root.to_path_buf(),
            sender,
            receiver,
            pending: 0,
            condition: 0,
            edit: TemplateEdit::default(),
            saved: false,
            place: None,
            place_label: None,
            picker: Picker::new(),
            editing: false,
            search_generation: 0,
            place_saved: false,
            error: None,
            snapshot: None,
        }
    }

    /// A state with nothing loaded and the longest sample text in every field,
    /// for the layout test.
    pub fn for_layout_test(root: &Path, results: Vec<Located>) -> Self {
        let mut state = Self::idle(root);
        // The place entry controls open, with long results and a coordinates error.
        state.editing = true;
        state.picker.city = "Kuching".to_string();
        state.picker.search = crate::place_picker::Search::Results(results);
        state.picker.coords = "1.55, 110.35".to_string();
        state.picker.coords_error = Some("prayer-coords-error-range");
        state.place = Some(Some(
            "Kuala Lumpur, Wilayah Persekutuan Kuala Lumpur".to_string(),
        ));
        state.condition = 3;
        state.edit = TemplateEdit {
            title: "Ribut petir di sini, berhati-hati".to_string(),
            message: "Hujan lebat dan petir dijangka, simpan barang jemuran".to_string(),
            accent_on: true,
            picture: Some("assets/long-label.png".to_string()),
            icon: Some("assets/long-label.png".to_string()),
            sound_mode: WeatherSound::File,
            sound_file: Some(
                "assets/0123456789abcdef0123456789abcdef0123456789abcdef.mp3".to_string(),
            ),
            ..TemplateEdit::default()
        };
        state.saved = true;
        state.error = Some("the database is locked".to_string());
        // The stale marker at its longest: days old.
        state.snapshot = Some(Snapshot {
            condition: Condition::Storm,
            temperature_c: 24.6,
            fetched_at: jiff::Timestamp::UNIX_EPOCH,
            stale: true,
            ttl: jiff::SignedDuration::from_hours(2),
        });
        state
    }

    fn spawn(&self, name: &str, work: impl FnOnce(&Path, &SyncSender<Reply>) + Send + 'static) {
        let root = self.root.clone();
        let sender = self.sender.clone();
        if let Err(error) = std::thread::Builder::new()
            .name(name.to_string())
            .spawn(move || work(&root, &sender))
        {
            tracing::error!(%error, thread = name, "a weather pane thread could not be started");
        }
    }

    fn load_template(&self, condition: Condition) {
        let Some(name) = condition.name() else {
            return;
        };
        self.spawn("weather-template", move |root, out| {
            let reply = match Store::open(root).and_then(|store| store.template_for_weather(name)) {
                Ok(template) => Reply::Template {
                    condition: name.to_owned(),
                    template: template.map(Box::new),
                },
                Err(error) => Reply::Failed(error.to_string()),
            };
            let _ = out.send(reply);
        });
    }

    fn save_template(&self, condition: Condition, edit: PrayerTemplateEdit) {
        let Some(name) = condition.name() else {
            return;
        };
        self.spawn("weather-template-save", move |root, out| {
            let saved = Store::open(root).and_then(|store| {
                store.set_weather_template(name, &edit)?;
                store.template_for_weather(name)
            });
            let reply = match saved {
                Ok(template) => Reply::Template {
                    condition: name.to_owned(),
                    template: template.map(Box::new),
                },
                Err(error) => Reply::Failed(error.to_string()),
            };
            let _ = out.send(reply);
        });
    }

    /// An entry the user just uploaded from a dropdown is chosen in it. Dropped if
    /// the editor has moved to another condition since: the upload was for the one it
    /// was started from.
    pub fn template_picked(&mut self, what: Upload, condition: &str, relative_path: String) {
        if Condition::ALL[self.condition].name() != Some(condition) {
            return;
        }
        match what {
            Upload::Icon => self.edit.icon = Some(relative_path),
            Upload::Image => self.edit.picture = Some(relative_path),
            Upload::Sound => {
                self.edit.sound_file = Some(relative_path);
                self.edit.sound_mode = WeatherSound::File;
            }
        }
        self.saved = false;
    }

    /// The condition whose template is being edited, for an upload to be matched with.
    pub fn template_condition_key(&self) -> Option<&'static str> {
        Condition::ALL[self.condition].name()
    }

    /// Search for a city. An answer older than the newest search is dropped.
    fn search(&mut self, text: String) {
        self.search_generation += 1;
        let generation = self.search_generation;
        self.pending += 1;
        let language = if ot_i18n::current_language() == Some(ot_i18n::Language::Malay) {
            "ms"
        } else {
            "en"
        };
        self.spawn("weather-search", move |_, out| {
            let found = Lookup::new()
                .search(&text, language)
                .map_err(|error| crate::prayer_pane::error_key(&error));
            let _ = out.send(Reply::Search { generation, found });
        });
    }

    /// Save the place the user chose as the weather's own.
    fn save_place(&mut self, place: &Located) {
        let stored = crate::prayer::stored(place, Origin::Manual, jiff::Timestamp::now());
        self.pending += 1;
        self.spawn("weather-save-place", move |root, out| {
            let saved = Store::open(root).and_then(|store| {
                store.save_weather_location(&stored)?;
                store.weather_location()
            });
            let reply = match saved {
                Ok(place) => Reply::PlaceSaved(place),
                Err(error) => Reply::Failed(error.to_string()),
            };
            let _ = out.send(reply);
        });
    }

    /// Whether the weather place was saved since this was last asked, so the service
    /// can be told. Asking clears it.
    pub fn take_place_saved(&mut self) -> bool {
        std::mem::take(&mut self.place_saved)
    }

    /// The service found the weather: show it.
    pub fn set_snapshot(&mut self, snapshot: Snapshot) {
        self.snapshot = Some(snapshot);
    }

    /// The weather place as it was read: its name for the pane, and what a toast says
    /// about it (its name and coordinates) for the preview.
    fn set_place(&mut self, place: Option<StoredLocation>) {
        self.place_label = place.as_ref().and_then(crate::weather_service::place_label);
        self.place = Some(place.map(|place| place.name));
    }

    /// The saved place's name once read.
    pub fn place_name(&self) -> Option<&str> {
        self.place.as_ref()?.as_deref()
    }

    /// What a toast says about the place, for the preview toast (FEAT-0083).
    pub fn place_label(&self) -> Option<&str> {
        self.place_label.as_deref()
    }

    /// Whether there is weather to show, so its age can be kept current.
    pub fn has_snapshot(&self) -> bool {
        self.snapshot.is_some()
    }

    /// Whether a thread's answer is still awaited, so the pane asks to be drawn
    /// again soon.
    pub fn busy(&self) -> bool {
        self.pending > 0 || self.picker.searching()
    }

    /// Take what the threads have answered since the last frame.
    pub fn tick(&mut self) {
        while let Ok(reply) = self.receiver.try_recv() {
            self.pending = self.pending.saturating_sub(1);
            match reply {
                Reply::Place(place) => self.set_place(place),
                Reply::PlaceSaved(place) => {
                    self.set_place(place);
                    // The weather shown was another place's: it is gone until the
                    // service has looked at this one.
                    self.snapshot = None;
                    self.place_saved = true;
                    self.editing = false;
                }
                Reply::Search { generation, found } => {
                    if generation == self.search_generation {
                        self.picker.set_results(found);
                    }
                }
                Reply::Template {
                    condition,
                    template,
                } => {
                    if Some(condition.as_str()) == Condition::ALL[self.condition].name() {
                        let template = template.map(|boxed| *boxed).unwrap_or_default();
                        self.edit = TemplateEdit {
                            title: template.custom_title.unwrap_or_default(),
                            message: template.custom_body.unwrap_or_default(),
                            accent_on: template.accent_color.is_some(),
                            accent: template
                                .accent_color
                                .as_deref()
                                .and_then(parse_hex)
                                .unwrap_or(TemplateEdit::default().accent),
                            picture: template.image,
                            icon: template.icon,
                            sound_mode: WeatherSound::parse(template.sound_mode.as_deref()),
                            sound_file: template.sound,
                        };
                        self.error = None;
                    }
                }
                Reply::Failed(error) => {
                    tracing::warn!(%error, "a weather pane thread failed");
                    self.error = Some(error);
                }
            }
        }
    }

    /// The place was changed under Prayer: read the weather place again, which only
    /// changes if this was the first place there was (it starts as a copy of it).
    pub fn place_changed(&mut self) {
        self.pending += 1;
        self.spawn("weather-place", |root, out| {
            let reply = match Store::open(root).and_then(|store| store.weather_location()) {
                Ok(place) => Reply::Place(place),
                Err(error) => Reply::Failed(error.to_string()),
            };
            let _ = out.send(reply);
        });
    }
}

/// Draw the pane. The window owns the settings and saves them when
/// [`Outcome::settings_changed`] is set.
pub fn show(
    ui: &mut egui::Ui,
    state: &mut State,
    settings: &mut WeatherSettings,
    pictures: &[PictureChoice],
    sounds: &[SoundChoice],
    tokens: Tokens,
    now: jiff::Timestamp,
) -> Outcome {
    let mut outcome = Outcome::default();
    let columns = layout::columns(ui);
    switch_block(ui, columns, state, settings, tokens, &mut outcome);
    rule(ui);
    now_block(ui, columns, state, settings.enabled, tokens, now);
    rule(ui);
    classes_block(ui, columns, settings, tokens, &mut outcome);
    rule(ui);
    temperature_block(ui, columns, settings, tokens, &mut outcome);
    rule(ui);
    template_block(ui, columns, state, pictures, sounds, tokens, &mut outcome);
    rule(ui);
    ui.horizontal_wrapped(|ui| {
        note(ui, &ot_i18n::text("weather-credit"), tokens.text_dim);
    });
    outcome
}

/// How long ago, in words: "just now", "5 minutes ago", "3 hours ago", "2 days
/// ago", from `ot-i18n`'s Fluent plurals so both languages say it their own way.
pub fn age_text(age: jiff::SignedDuration) -> String {
    let minutes = age.as_mins().max(0);
    let count = |key: &str, n: i64| {
        ot_i18n::text_with_count(key, u32::try_from(n).unwrap_or(u32::MAX), &[])
    };
    match minutes {
        0 => ot_i18n::text("weather-age-now"),
        1..=59 => count("weather-age-minutes", minutes),
        60..=1439 => count("weather-age-hours", minutes / 60),
        _ => count("weather-age-days", minutes / 1440),
    }
}

/// The weather as it stands, and when it is stale, which says so and how old it
/// is (`docs/specs/weather.md` §7): never old data shown as if it were current.
fn now_block(
    ui: &mut egui::Ui,
    columns: Columns,
    state: &State,
    enabled: bool,
    tokens: Tokens,
    now: jiff::Timestamp,
) {
    subheading(ui, "weather-now-heading");
    let Some(snapshot) = &state.snapshot else {
        let key = if enabled {
            "weather-now-none"
        } else {
            "weather-now-off"
        };
        layout::field_hint(ui, columns, &ot_i18n::text(key), tokens.text_dim);
        return;
    };
    let age = age_text(now.duration_since(snapshot.fetched_at));
    layout::labelled_row(ui, columns, &ot_i18n::text("weather-now-label"), |ui| {
        ui.label(ot_i18n::text_with(
            "weather-now",
            &[
                ("condition", ot_i18n::text(snapshot.condition.key()).into()),
                (
                    "temperature",
                    format!("{}", snapshot.temperature_c.round() as i64).into(),
                ),
            ],
        ));
    });
    if snapshot.is_stale(now) {
        ui.horizontal_wrapped(|ui| {
            ui.add_space(columns.label);
            ui.colored_label(
                tokens.accent,
                ot_i18n::text_with("weather-stale", &[("age", age.into())]),
            );
        });
    } else {
        layout::field_hint(
            ui,
            columns,
            &ot_i18n::text_with("weather-updated", &[("age", age.into())]),
            tokens.text_dim,
        );
    }
}

/// The switch, the place and how often to look.
fn switch_block(
    ui: &mut egui::Ui,
    columns: Columns,
    state: &mut State,
    settings: &mut WeatherSettings,
    tokens: Tokens,
    outcome: &mut Outcome,
) {
    subheading(ui, "weather-heading");
    let mut enabled = settings.enabled;
    if wrapped_checkbox(
        ui,
        columns.label,
        &mut enabled,
        &ot_i18n::text("weather-enable"),
    ) {
        settings.enabled = enabled;
        outcome.settings_changed = true;
    }
    layout::field_hint(
        ui,
        columns,
        &ot_i18n::text("weather-enable-hint"),
        tokens.text_dim,
    );
    ui.add_space(layout::ROW_GAP);

    layout::labelled_row(
        ui,
        columns,
        &ot_i18n::text("weather-place-label"),
        |ui| match &state.place {
            None => {
                ui.label(ot_i18n::text("prayer-location-looking"));
            }
            Some(Some(name)) => {
                ui.label(ellipsize(name, (columns.field / 8.0) as usize));
            }
            Some(None) => {
                ui.label(ot_i18n::text("weather-place-none"));
            }
        },
    );
    layout::field_hint(
        ui,
        columns,
        &ot_i18n::text("weather-place-hint"),
        tokens.text_dim,
    );
    ui.add_space(layout::ROW_GAP);
    if state.editing {
        let action = state.picker.show(ui, columns, tokens);
        if let Some(text) = action.search {
            state.search(text);
        }
        if let Some(chosen) = action.chosen {
            state.save_place(&chosen.place);
        }
        if action.close {
            state.editing = false;
        }
    } else if button(ui, ot_i18n::text("prayer-location-change")).clicked() {
        state.editing = true;
    }
    ui.add_space(layout::ROW_GAP);

    let mut minutes = settings.poll_minutes();
    layout::labelled_row(ui, columns, &ot_i18n::text("weather-poll-label"), |ui| {
        ui.add(
            egui::DragValue::new(&mut minutes)
                .range(ot_core::WEATHER_POLL_MINUTES)
                .speed(1.0),
        );
    });
    if minutes != settings.poll_minutes() {
        settings.poll_minutes = minutes;
        outcome.settings_changed = true;
    }
    layout::field_hint(
        ui,
        columns,
        &ot_i18n::text("weather-poll-hint"),
        tokens.text_dim,
    );
}

/// Which kinds of weather a change **to** is worth telling about.
fn classes_block(
    ui: &mut egui::Ui,
    columns: Columns,
    settings: &mut WeatherSettings,
    tokens: Tokens,
    outcome: &mut Outcome,
) {
    subheading(ui, "weather-notify-heading");
    for condition in Condition::ALL {
        let Some(name) = condition.name() else {
            continue;
        };
        let mut on = settings.notifies(name);
        if wrapped_checkbox(ui, columns.label, &mut on, &ot_i18n::text(condition.key())) {
            settings.notify_classes.retain(|chosen| chosen != name);
            if on {
                settings.notify_classes.push(name.to_owned());
            }
            outcome.settings_changed = true;
        }
    }
    layout::field_hint(
        ui,
        columns,
        &ot_i18n::text("weather-notify-hint"),
        tokens.text_dim,
    );
}

/// The two sudden-change thresholds.
fn temperature_block(
    ui: &mut egui::Ui,
    columns: Columns,
    settings: &mut WeatherSettings,
    tokens: Tokens,
    outcome: &mut Outcome,
) {
    subheading(ui, "weather-temperature-heading");
    let mut changed = false;
    threshold(
        ui,
        columns,
        "weather-fall-enable",
        (
            &mut settings.fall_enabled,
            &mut settings.fall_delta_c,
            &mut settings.fall_window_hours,
        ),
        &mut changed,
    );
    ui.add_space(layout::ROW_GAP);
    threshold(
        ui,
        columns,
        "weather-rise-enable",
        (
            &mut settings.rise_enabled,
            &mut settings.rise_delta_c,
            &mut settings.rise_window_hours,
        ),
        &mut changed,
    );
    layout::field_hint(
        ui,
        columns,
        &ot_i18n::text("weather-temperature-hint"),
        tokens.text_dim,
    );
    outcome.settings_changed |= changed;
}

fn threshold(
    ui: &mut egui::Ui,
    columns: Columns,
    label_key: &str,
    (on, delta, hours): (&mut bool, &mut u32, &mut u32),
    changed: &mut bool,
) {
    let mut now = *on;
    if wrapped_checkbox(ui, columns.label, &mut now, &ot_i18n::text(label_key)) {
        *on = now;
        *changed = true;
    }
    let (mut by, mut within) = (*delta, *hours);
    layout::labelled_row(ui, columns, &ot_i18n::text("weather-delta-label"), |ui| {
        ui.add_enabled(
            *on,
            egui::DragValue::new(&mut by).range(ot_core::WEATHER_DELTA_C),
        );
    });
    layout::labelled_row(ui, columns, &ot_i18n::text("weather-window-label"), |ui| {
        ui.add_enabled(
            *on,
            egui::DragValue::new(&mut within).range(ot_core::WEATHER_WINDOW_HOURS),
        );
    });
    if (by, within) != (*delta, *hours) {
        (*delta, *hours) = (by, within);
        *changed = true;
    }
}

/// A different condition to put before `condition` in a sample sentence, for the
/// hint and the preview: "from Clear to Rain", never "from Clear to Clear".
pub fn sample_before(condition: Condition) -> Condition {
    if condition == Condition::Clear {
        Condition::Cloudy
    } else {
        Condition::Clear
    }
}

/// What a condition's notification says and shows: its title, message, accent,
/// picture and sound, each empty meaning the built-in (spec toast.md §8).
fn template_block(
    ui: &mut egui::Ui,
    columns: Columns,
    state: &mut State,
    pictures: &[PictureChoice],
    sounds: &[SoundChoice],
    tokens: Tokens,
    outcome: &mut Outcome,
) {
    subheading(ui, "weather-template-heading");

    let mut chosen = state.condition;
    layout::labelled_row(
        ui,
        columns,
        &ot_i18n::text("weather-template-condition"),
        |ui| {
            egui::ComboBox::from_id_salt("weather-template-condition")
                .width(columns.field)
                .height(layout::field_height(ui) * 6.0)
                .selected_text(ot_i18n::text(Condition::ALL[chosen].key()))
                .show_ui(ui, |ui| {
                    for (index, condition) in Condition::ALL.iter().enumerate() {
                        ui.selectable_value(&mut chosen, index, ot_i18n::text(condition.key()));
                    }
                });
        },
    );
    if chosen != state.condition {
        state.condition = chosen;
        state.saved = false;
        state.pending += 1;
        state.load_template(Condition::ALL[chosen]);
    }
    ui.add_space(layout::ROW_GAP);

    let condition = Condition::ALL[state.condition];
    let name = ot_i18n::text(condition.key());
    let field = columns.field;

    layout::labelled_row(ui, columns, &ot_i18n::text("prayer-template-title"), |ui| {
        ui.add_sized(
            [field, layout::field_height(ui)],
            egui::TextEdit::singleline(&mut state.edit.title)
                .desired_width(field)
                .clip_text(true)
                .hint_text(name.clone()),
        );
    });
    ui.add_space(layout::ROW_GAP);
    layout::labelled_row(
        ui,
        columns,
        &ot_i18n::text("prayer-template-message"),
        |ui| {
            ui.add_sized(
                [field, layout::field_height(ui)],
                egui::TextEdit::singleline(&mut state.edit.message)
                    .desired_width(field)
                    .clip_text(true)
                    .hint_text(ot_i18n::text_with(
                        "weather-toast-condition-body",
                        &[
                            ("from", ot_i18n::text(sample_before(condition).key()).into()),
                            ("to", name.clone().into()),
                        ],
                    )),
            );
        },
    );
    ui.add_space(layout::ROW_GAP);

    wrapped_checkbox(
        ui,
        columns.label,
        &mut state.edit.accent_on,
        &ot_i18n::text("prayer-template-accent-use"),
    );
    if state.edit.accent_on {
        ui.horizontal(|ui| {
            ui.add_space(columns.label);
            egui::color_picker::color_edit_button_srgba(
                ui,
                &mut state.edit.accent,
                egui::color_picker::Alpha::Opaque,
            );
        });
    }
    ui.add_space(layout::ROW_GAP);

    // The icon: the app's own, or one from the libraries. A header takes an icon or an
    // image, so both are listed.
    let icons = icon_entries(pictures);
    if let Some(upload) = picture_row(
        ui,
        columns,
        "prayer-template-icon",
        "weather-template-icon",
        "settings-library-none-icon",
        "prayer-upload-new-icon",
        &mut state.edit.icon,
        &icons,
        pictures,
        Upload::Icon,
    ) {
        outcome.upload = Some(upload);
    }
    ui.add_space(layout::ROW_GAP);

    // The picture: the condition's built-in one, or one from the Images library.
    let images = image_entries(pictures);
    if let Some(upload) = picture_row(
        ui,
        columns,
        "prayer-template-picture",
        "weather-template-picture",
        "prayer-template-picture-builtin",
        "settings-library-upload-new",
        &mut state.edit.picture,
        &images,
        pictures,
        Upload::Image,
    ) {
        outcome.upload = Some(upload);
    }
    layout::field_hint(
        ui,
        columns,
        &ot_i18n::text("prayer-template-hint"),
        tokens.text_dim,
    );
    ui.add_space(layout::ROW_GAP);

    // The sound: silent by default (a change of weather is not an Azan), the short
    // chime, then the user's own from the Audio library, then "Upload a New Sound". A
    // clip that is no longer in the library plays the chime.
    let in_library = state
        .edit
        .sound_file
        .as_deref()
        .filter(|_| state.edit.sound_mode == WeatherSound::File)
        .and_then(|path| sounds.iter().find(|s| s.relative_path == path));
    let playing = if state.edit.sound_mode == WeatherSound::File && in_library.is_none() {
        WeatherSound::Chime
    } else {
        state.edit.sound_mode
    };
    let built_in_sounds = [WeatherSound::Silent, WeatherSound::Chime];
    let sound_builtins: Vec<(String, bool)> = built_in_sounds
        .iter()
        .map(|mode| {
            (
                ot_i18n::text(mode.key()),
                in_library.is_none() && playing == *mode,
            )
        })
        .collect();
    let sound_choices = sound_entries(sounds);
    let sound_shown = in_library.map_or_else(
        || ot_i18n::text(playing.key()),
        |sound| ellipsize(&sound_name(sound), (columns.field / 9.0) as usize),
    );
    layout::labelled_row(ui, columns, &ot_i18n::text("prayer-sound-label"), |ui| {
        let picked = library_picker::show(
            ui,
            &Menu {
                id: "weather-sound-picker",
                width: columns.field,
                shown: sound_shown,
                builtins: &sound_builtins,
                entries: &sound_choices,
                current: in_library.map(|sound| sound.relative_path.as_str()),
                upload: Some(ot_i18n::text("prayer-upload-new-sound")),
            },
        );
        match picked {
            Some(Picked::Builtin(index)) => {
                state.edit.sound_mode = built_in_sounds[index];
                state.edit.sound_file = None;
            }
            Some(Picked::Entry(path)) => {
                state.edit.sound_mode = WeatherSound::File;
                state.edit.sound_file = Some(path);
            }
            Some(Picked::Upload) => outcome.upload = Some(Upload::Sound),
            None => {}
        }
    });
    ui.add_space(layout::ROW_GAP);

    let template = |state: &State| Template {
        weather_key: condition.name().map(str::to_owned),
        custom_title: Some(state.edit.title.trim().to_owned()).filter(|t| !t.is_empty()),
        custom_body: Some(state.edit.message.trim().to_owned()).filter(|t| !t.is_empty()),
        accent_color: state.edit.accent_on.then(|| hex(state.edit.accent)),
        image: state.edit.picture.clone(),
        icon: state.edit.icon.clone(),
        sound_mode: (state.edit.sound_mode != WeatherSound::Silent)
            .then(|| state.edit.sound_mode.as_str().to_owned()),
        sound: state.edit.sound_file.clone(),
        ..Template::default()
    };
    let save = |state: &mut State| {
        let sha = |chosen: &Option<String>| {
            chosen.as_deref().and_then(|path| {
                pictures
                    .iter()
                    .find(|p| p.relative_path == path)
                    .map(|p| p.sha256.clone())
            })
        };
        let language = if ot_i18n::current_language() == Some(ot_i18n::Language::Malay) {
            "ms-MY"
        } else {
            "en-US"
        };
        let saved = template(state);
        let mode = state.edit.sound_mode;
        state.pending += 1;
        state.save_template(
            condition,
            PrayerTemplateEdit {
                title: saved.custom_title,
                body: saved.custom_body,
                accent: saved.accent_color,
                image: sha(&state.edit.picture),
                icon: sha(&state.edit.icon),
                authored_lang: language,
                // Silence is the default, stored as nothing, the same way the Prayer
                // stores its own default.
                sound_mode: (mode != WeatherSound::Silent).then(|| mode.as_str().to_owned()),
                // The clip's name is its hash: assets/<sha256>.<ext>.
                sound: (mode == WeatherSound::File)
                    .then(|| {
                        state.edit.sound_file.as_deref().and_then(|path| {
                            std::path::Path::new(path)
                                .file_stem()
                                .map(|stem| stem.to_string_lossy().into_owned())
                        })
                    })
                    .flatten(),
            },
        );
        state.saved = true;
    };
    ui.horizontal_wrapped(|ui| {
        if button(ui, ot_i18n::text("prayer-template-save")).clicked() {
            save(state);
        }
        ui.add_space(layout::OPTION_GAP - ui.spacing().item_spacing.x);
        if button(ui, ot_i18n::text("prayer-template-default")).clicked() {
            state.edit.title.clear();
            state.edit.message.clear();
            save(state);
        }
        ui.add_space(layout::OPTION_GAP - ui.spacing().item_spacing.x);
        if button(ui, ot_i18n::text("prayer-template-preview")).clicked() {
            outcome.preview = Some((condition, template(state)));
        }
        ui.add_space(layout::OPTION_GAP - ui.spacing().item_spacing.x);
        if button(ui, ot_i18n::text("prayer-sound-play")).clicked() {
            outcome.play_sound = Some(template(state));
        }
        ui.add_space(layout::OPTION_GAP - ui.spacing().item_spacing.x);
        if button(ui, ot_i18n::text("prayer-sound-stop")).clicked() {
            outcome.stop_sound = true;
        }
    });
    if state.saved {
        ui.add_space(layout::ROW_GAP / 2.0);
        note(ui, &ot_i18n::text("prayer-template-saved"), tokens.text_dim);
    }
    if state.error.is_some() {
        // The cause is in the log; the pane says it in the user's language.
        ui.add_space(layout::ROW_GAP / 2.0);
        note(ui, &ot_i18n::text("weather-error"), tokens.danger);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ot_core::DataRoot;
    use ot_store::location::{Origin, StoredLocation};
    use std::time::{Duration, Instant};

    #[test]
    fn the_pane_reads_the_place_and_the_first_template_off_the_calling_thread() {
        let dir = tempfile::tempdir().expect("a scratch folder");
        DataRoot::resolve(Some(dir.path())).expect("resolves");
        {
            let store = Store::open(dir.path()).expect("created");
            store
                .save_manual_location(&StoredLocation {
                    name: "Kuala Lumpur".into(),
                    latitude: 3.15,
                    longitude: 101.69,
                    tz: "Asia/Kuala_Lumpur".into(),
                    country_code: Some("MY".into()),
                    origin: Origin::Manual,
                    updated_at: "2026-11-26T00:00:00Z".parse().expect("t"),
                })
                .expect("saved");
            store
                .set_weather_template(
                    "clear",
                    &PrayerTemplateEdit {
                        title: Some("Fine day".into()),
                        body: None,
                        accent: Some("#336699".into()),
                        image: None,
                        icon: None,
                        authored_lang: "en-US",
                        sound_mode: Some("chime".into()),
                        sound: None,
                    },
                )
                .expect("saved");
        }
        let mut state = State::new(dir.path());
        let deadline = Instant::now() + Duration::from_secs(10);
        while state.busy() && Instant::now() < deadline {
            state.tick();
            std::thread::sleep(Duration::from_millis(10));
        }
        state.tick();
        assert!(!state.busy(), "the threads answered");
        assert_eq!(state.place, Some(Some("Kuala Lumpur".to_owned())));
        assert_eq!(state.edit.title, "Fine day");
        assert!(state.edit.sound_mode == WeatherSound::Chime && state.edit.accent_on);
        assert_eq!(state.edit.accent, parse_hex("#336699").expect("a colour"));
    }

    #[test]
    fn a_saved_template_reads_its_icon_and_library_sound_back() {
        use crate::prayer_pane::Upload;
        use ot_store::library::Kind;

        let dir = tempfile::tempdir().expect("a scratch folder");
        DataRoot::resolve(Some(dir.path())).expect("resolves");
        {
            let store = Store::open(dir.path()).expect("created");
            store
                .add_entry(Kind::Icon, "icon-sha", "assets/mark.png", 10, "Mark")
                .expect("the icon");
            store
                .add_entry(
                    Kind::Audio,
                    "audio-sha",
                    "assets/thunder.wav",
                    12,
                    "Thunder",
                )
                .expect("the sound");
            store
                .set_weather_template(
                    "clear",
                    &PrayerTemplateEdit {
                        title: None,
                        body: None,
                        accent: None,
                        image: None,
                        icon: Some("icon-sha".into()),
                        authored_lang: "en-US",
                        sound_mode: Some("file".into()),
                        sound: Some("audio-sha".into()),
                    },
                )
                .expect("saved");
        }
        let mut state = State::new(dir.path());
        tick_until(&mut state, |state| !state.busy());
        assert_eq!(state.edit.icon.as_deref(), Some("assets/mark.png"));
        assert_eq!(state.edit.sound_mode, WeatherSound::File);
        assert_eq!(state.edit.sound_file.as_deref(), Some("assets/thunder.wav"));
        // The same fields an upload writes, so what the editor shows is what a fire plays.
        state.template_picked(Upload::Sound, "clear", "assets/other.wav".to_owned());
        assert_eq!(state.edit.sound_file.as_deref(), Some("assets/other.wav"));
    }

    #[test]
    fn an_upload_is_chosen_in_the_dropdown_it_came_from_and_dropped_for_another_condition() {
        use crate::prayer_pane::Upload;
        let dir = tempfile::tempdir().expect("a scratch folder");
        let mut state = State::idle(dir.path());
        let rain = Condition::ALL
            .iter()
            .position(|condition| condition.name() == Some("rain"))
            .expect("rain");
        state.condition = rain;
        state.template_picked(Upload::Icon, "rain", "assets/mark.png".to_owned());
        state.template_picked(Upload::Image, "rain", "assets/rain.png".to_owned());
        state.template_picked(Upload::Sound, "rain", "assets/thunder.wav".to_owned());
        assert_eq!(state.edit.icon.as_deref(), Some("assets/mark.png"));
        assert_eq!(state.edit.picture.as_deref(), Some("assets/rain.png"));
        assert_eq!(state.edit.sound_mode, WeatherSound::File);
        assert_eq!(state.edit.sound_file.as_deref(), Some("assets/thunder.wav"));
        // A file that arrived after the editor moved on is dropped, not chosen here.
        state.template_picked(Upload::Icon, "storm", "assets/other.png".to_owned());
        assert_eq!(state.edit.icon.as_deref(), Some("assets/mark.png"));
    }

    #[test]
    fn a_weather_template_plays_silence_the_chime_or_its_own_clip() {
        use ot_media::Clip;
        let root = Path::new("D:/data");
        assert_eq!(clip_for(None, None, root), None, "silence is the default");
        assert_eq!(clip_for(Some("none"), Some("assets/x.wav"), root), None);
        assert_eq!(clip_for(Some("chime"), None, root), Some(Clip::Chime));
        assert_eq!(
            clip_for(Some("file"), Some("assets/thunder.wav"), root),
            Some(Clip::File(root.join("assets/thunder.wav")))
        );
        // A file whose clip has gone plays the chime rather than silence.
        assert_eq!(clip_for(Some("file"), None, root), Some(Clip::Chime));
        // A mode this build does not know is the chime, not a panic.
        assert_eq!(clip_for(Some("azan"), None, root), Some(Clip::Chime));
    }

    fn located(name: &str, latitude: f64, longitude: f64) -> Located {
        Located {
            name: name.to_owned(),
            latitude,
            longitude,
            tz: "Asia/Kuching".to_owned(),
            country_code: Some("MY".to_owned()),
        }
    }

    /// Tick until `done` holds or ten seconds pass.
    fn tick_until(state: &mut State, done: impl Fn(&State) -> bool) {
        let deadline = Instant::now() + Duration::from_secs(10);
        while Instant::now() < deadline {
            state.tick();
            if done(state) {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("the thread did not answer in time");
    }

    #[test]
    fn a_chosen_place_is_the_weathers_own_and_prayer_keeps_its_place() {
        let dir = tempfile::tempdir().expect("a scratch folder");
        DataRoot::resolve(Some(dir.path())).expect("resolves");
        {
            let store = Store::open(dir.path()).expect("created");
            store
                .save_manual_location(&ot_store::location::StoredLocation {
                    name: "Kuala Lumpur".into(),
                    latitude: 3.15,
                    longitude: 101.69,
                    tz: "Asia/Kuala_Lumpur".into(),
                    country_code: Some("MY".into()),
                    origin: Origin::Manual,
                    updated_at: "2026-11-26T01:00:00Z".parse().expect("instant"),
                })
                .expect("saved");
        }
        let mut state = State::new(dir.path());
        tick_until(&mut state, |state| state.place.is_some());
        assert_eq!(
            state.place_name(),
            Some("Kuala Lumpur"),
            "it starts as a copy"
        );

        state.save_place(&located("Kuching, Sarawak", 1.55, 110.35));
        tick_until(&mut state, |state| state.place_saved);
        assert_eq!(state.place_name(), Some("Kuching, Sarawak"));
        assert!(state.take_place_saved(), "the service is told");
        assert!(!state.take_place_saved(), "once");
        assert_eq!(state.snapshot, None, "the old place's weather is forgotten");

        let store = Store::open(dir.path()).expect("opens");
        assert_eq!(
            store.location().expect("reads").expect("a place").name,
            "Kuala Lumpur",
            "Prayer keeps its own"
        );
        let weather = store.weather_location().expect("reads").expect("a place");
        assert_eq!(
            (weather.name.as_str(), weather.origin),
            ("Kuching, Sarawak", Origin::Manual)
        );
    }

    #[test]
    fn an_older_search_answer_that_arrives_late_is_dropped() {
        let dir = tempfile::tempdir().expect("a scratch folder");
        let mut state = State::idle(dir.path());
        state.search_generation = 2;
        state
            .sender
            .send(Reply::Search {
                generation: 1,
                found: Ok(vec![located("Old answer", 1.0, 1.0)]),
            })
            .expect("sent");
        state
            .sender
            .send(Reply::Search {
                generation: 2,
                found: Ok(vec![located("New answer", 2.0, 2.0)]),
            })
            .expect("sent");
        state.pending = 2;
        state.tick();
        match &state.picker.search {
            crate::place_picker::Search::Results(found) => {
                assert_eq!(found.len(), 1);
                assert_eq!(found[0].name, "New answer");
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn saving_through_the_pane_reaches_the_store_and_a_clear_condition_reads_back() {
        let dir = tempfile::tempdir().expect("a scratch folder");
        DataRoot::resolve(Some(dir.path())).expect("resolves");
        drop(Store::open(dir.path()).expect("created"));
        let mut state = State::new(dir.path());
        state.save_template(
            Condition::Rain,
            PrayerTemplateEdit {
                title: Some("Umbrella!".into()),
                body: None,
                accent: None,
                image: None,
                icon: None,
                authored_lang: "en-US",
                sound_mode: None,
                sound: None,
            },
        );
        let deadline = Instant::now() + Duration::from_secs(10);
        let store = Store::open(dir.path()).expect("opens");
        while Instant::now() < deadline {
            let saved = store
                .template_for_weather("rain")
                .expect("reads")
                .expect("row");
            if saved.custom_title.as_deref() == Some("Umbrella!") {
                state.tick();
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("the template was not saved in time");
    }
}
