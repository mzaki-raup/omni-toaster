//! Playing a clip, on a thread of its own (FEAT-0060, ADR-022).
//!
//! One thread owns the sound output, opened for each clip rather than at
//! start or once: a machine with no speakers costs nothing until something
//! plays, every clip goes to the output that is the default *now*, and an
//! output Windows has taken away — another program holding the device, a
//! changed format, an unplugged speaker — costs one clip, not every clip until
//! a restart (BUG-0024).
//! A new clip replaces the one playing: an Azan is not mixed with anything
//! (`docs/specs/announcements.md` §7). Playback never runs past
//! [`crate::audio::MAX_SECONDS`], and a clip that cannot be opened or played is
//! logged and silent, never a panic.

use std::fs::File;
use std::io::{BufReader, Cursor, Read, Seek};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::thread::JoinHandle;
use std::time::Duration;

use rodio::Source as _;

use crate::audio::MAX_SECONDS;

/// The short chime that ships in the exe: the default for a notification. A
/// stand-in whose licence the Phase 9 terms check must clear
/// (`assets/README.md`).
pub const CHIME: &[u8] = include_bytes!("../../../assets/sound/notification.mp3");
/// The full Azan, for every prayer but Subuh.
pub const AZAN: &[u8] = include_bytes!("../../../assets/sound/azan.mp3");
/// The full Azan for Subuh (Fajr).
pub const AZAN_SUBUH: &[u8] = include_bytes!("../../../assets/sound/azan-subuh.mp3");

/// What to play.
#[derive(Clone, PartialEq, Eq)]
pub enum Clip {
    Chime,
    Azan,
    AzanSubuh,
    /// A clip the user imported: a path inside the data folder.
    File(PathBuf),
    /// Speech synthesised by `ot_platform::speech`, as its own bytes: WAV, as
    /// Windows' speech engine makes it (Phase 7, `docs/specs/announcements.md`
    /// §7 — speech and audio share this one output stream).
    Speech(Vec<u8>),
}

/// What the log says of a clip. Not derived: that would print every byte of a
/// spoken announcement as a number — a quarter of a megabyte a line — and the
/// whole path of an imported clip, whose folders are the user's (BUG-0025).
impl std::fmt::Debug for Clip {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Chime => f.write_str("Chime"),
            Self::Azan => f.write_str("Azan"),
            Self::AzanSubuh => f.write_str("AzanSubuh"),
            // The name alone: in the asset store it is the clip's hash.
            Self::File(path) => match path.file_name() {
                Some(name) => write!(f, "File({})", name.to_string_lossy()),
                None => f.write_str("File(?)"),
            },
            Self::Speech(bytes) => write!(f, "Speech({} bytes)", bytes.len()),
        }
    }
}

enum Command {
    Play(Clip),
    Stop,
    Quit,
}

/// What the thread tells the rest of the app, without a channel to drain.
#[derive(Debug, Default)]
struct Shared {
    playing: AtomicBool,
    /// Clips asked for that the thread has not answered yet. A clip counts as
    /// playing from the moment it is asked for, not from the moment its output
    /// has been opened (BUG-0027).
    asked: AtomicU32,
    /// The output device could not be opened: nothing will be heard.
    no_device: AtomicBool,
    /// How many clips found no output to play on, since the start (BUG-0026).
    unheard: AtomicU32,
}

/// The audio thread's handle.
pub struct Player {
    commands: Sender<Command>,
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

impl Player {
    /// Start the thread. Opens no device yet.
    pub fn start() -> Self {
        Self::start_with(Box::new(open_default))
    }

    fn start_with(open_output: Open) -> Self {
        let (commands, incoming) = channel();
        let shared = Arc::new(Shared::default());
        let for_thread = shared.clone();
        let thread = std::thread::Builder::new()
            .name("audio".into())
            .spawn(move || run(&incoming, &for_thread, open_output))
            .map_err(|error| tracing::error!(%error, "the audio thread could not be started"))
            .ok();
        Self {
            commands,
            shared,
            thread,
        }
    }

    /// Play `clip`, replacing whatever is playing. Returns at once.
    pub fn play(&self, clip: Clip) {
        self.shared.asked.fetch_add(1, Ordering::SeqCst);
        if self.commands.send(Command::Play(clip)).is_err() {
            // No thread to answer it.
            self.shared.asked.fetch_sub(1, Ordering::SeqCst);
        }
    }

    /// Stop what is playing, for a notification that was dismissed.
    pub fn stop(&self) {
        let _ = self.commands.send(Command::Stop);
    }

    /// Whether a clip is playing now, or has been asked for and is about to.
    pub fn is_playing(&self) -> bool {
        self.is_starting() || self.shared.playing.load(Ordering::Relaxed)
    }

    /// Whether a clip has been asked for that the thread has not answered yet:
    /// what [`Player::unheard`] will say of it is not known until this is false.
    pub fn is_starting(&self) -> bool {
        self.shared.asked.load(Ordering::SeqCst) > 0
    }

    /// Whether the output device could not be opened.
    pub fn has_no_device(&self) -> bool {
        self.shared.no_device.load(Ordering::Relaxed)
    }

    /// How many clips, since the start, found no sound output to play on. A
    /// caller that remembers the last number it saw learns of each one.
    pub fn unheard(&self) -> u32 {
        self.shared.unheard.load(Ordering::Relaxed)
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        let _ = self.commands.send(Command::Quit);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// An open sound output. Clips are mixed into `mixer`, and are heard for as
/// long as this is kept.
struct Output {
    mixer: rodio::mixer::Mixer,
    /// The device's stream, which ends when dropped.
    _stream: Box<dyn std::any::Any>,
}

/// Opens the output. The flag is set, from the output's own thread, when the
/// output this call opened reports an error — which may be its end, or only a
/// notice (Windows chose another default device) from a stream that plays on.
type Open = Box<dyn FnMut(&Arc<AtomicBool>) -> Result<Output, String> + Send>;

/// The default output as Windows has it now, or failing that any other output
/// that opens — what `rodio`'s `open_default_sink` does, except that the
/// stream's errors are logged and reported instead of printed to a stderr the
/// app does not have.
fn open_default(failed: &Arc<AtomicBool>) -> Result<Output, String> {
    use rodio::cpal::traits::HostTrait as _;
    use rodio::{DeviceSinkBuilder, DeviceTrait as _};

    let failed = failed.clone();
    let on_error = move |error: rodio::CpalError| {
        tracing::warn!(%error, "the audio output reported an error");
        failed.store(true, Ordering::Relaxed);
    };
    let mut sink = DeviceSinkBuilder::from_default_device()
        .and_then(|builder| builder.with_error_callback(on_error.clone()).open_stream())
        .or_else(|first| {
            let devices = match rodio::cpal::default_host().output_devices() {
                Ok(devices) => devices,
                Err(error) => {
                    tracing::warn!(%error, "the audio outputs could not be listed");
                    return Err(first);
                }
            };
            devices
                .filter(|device| {
                    device
                        .description()
                        .is_ok_and(|about| about.driver().is_some_and(|driver| driver != "null"))
                })
                .find_map(|device| {
                    DeviceSinkBuilder::from_device(device)
                        .and_then(|builder| {
                            builder
                                .with_error_callback(on_error.clone())
                                .open_sink_or_fallback()
                        })
                        .ok()
                })
                .ok_or(first)
        })
        .map_err(|error| error.to_string())?;
    sink.log_on_drop(false);
    Ok(Output {
        mixer: sink.mixer().clone(),
        _stream: Box::new(sink),
    })
}

/// Start `reader` on `mixer`, capped at ten minutes.
fn start_reader<R>(mixer: &rodio::mixer::Mixer, reader: R) -> Result<rodio::Player, String>
where
    R: Read + Seek + Send + Sync + 'static,
{
    let decoder = rodio::Decoder::new(reader).map_err(|error| error.to_string())?;
    let player = rodio::Player::connect_new(mixer);
    player.append(decoder.take_duration(Duration::from_secs(MAX_SECONDS)));
    Ok(player)
}

fn open(mixer: &rodio::mixer::Mixer, clip: &Clip) -> Result<rodio::Player, String> {
    match clip {
        Clip::Chime => start_reader(mixer, Cursor::new(CHIME)),
        Clip::Azan => start_reader(mixer, Cursor::new(AZAN)),
        Clip::AzanSubuh => start_reader(mixer, Cursor::new(AZAN_SUBUH)),
        Clip::File(path) => {
            let file = File::open(path).map_err(|error| error.to_string())?;
            start_reader(mixer, BufReader::new(file))
        }
        Clip::Speech(bytes) => start_reader(mixer, Cursor::new(bytes.clone())),
    }
}

fn run(incoming: &Receiver<Command>, shared: &Shared, mut open_output: Open) {
    let mut output: Option<Output> = None;
    let mut current: Option<rodio::Player> = None;
    // Set by the open output when it reports an error; each output has its
    // own, so one that fails late cannot be mistaken for its successor.
    let mut failed = Arc::new(AtomicBool::new(false));
    // Where the clip was when the output reported an error, until the next
    // look shows whether it has moved since.
    let mut suspect: Option<Duration> = None;
    loop {
        let mut answered = false;
        match incoming.recv_timeout(Duration::from_millis(200)) {
            Ok(Command::Play(clip)) => {
                answered = true;
                if let Some(old) = current.take() {
                    old.stop();
                }
                // Opened anew for every clip. An output kept from an earlier
                // clip may have been taken away since, and says so only on a
                // thread that has ended; and it stays on the device that was
                // the default then (BUG-0024).
                drop(output.take());
                failed = Arc::new(AtomicBool::new(false));
                suspect = None;
                match open_output(&failed) {
                    Ok(opened) => {
                        shared.no_device.store(false, Ordering::Relaxed);
                        output = Some(opened);
                    }
                    Err(error) => {
                        shared.no_device.store(true, Ordering::Relaxed);
                        shared.unheard.fetch_add(1, Ordering::Relaxed);
                        tracing::warn!(%error, "no audio output could be opened");
                    }
                }
                if let Some(output) = &output {
                    match open(&output.mixer, &clip) {
                        Ok(player) => {
                            tracing::info!(?clip, "playing a clip");
                            current = Some(player);
                        }
                        Err(error) => tracing::warn!(?clip, %error, "a clip could not be played"),
                    }
                }
            }
            Ok(Command::Stop) => {
                if let Some(old) = current.take() {
                    old.stop();
                    tracing::info!("the clip was stopped");
                }
            }
            Ok(Command::Quit) | Err(RecvTimeoutError::Disconnected) => break,
            Err(RecvTimeoutError::Timeout) => {}
        }
        if output.is_some() && failed.load(Ordering::Relaxed) {
            let position = current
                .as_ref()
                .filter(|player| !player.empty())
                .map(rodio::Player::get_pos);
            match (position, suspect) {
                // A clip is on it. The error is the output's end if the clip
                // stands still; if it moves, the output only said that Windows
                // chose another default device, and plays on where it is.
                (Some(now), None) => suspect = Some(now),
                (Some(now), Some(before)) if now > before => {
                    failed.store(false, Ordering::Relaxed);
                    suspect = None;
                    tracing::info!("the audio output reported an error and plays on");
                }
                // The clip has not moved: nothing more will be heard from this
                // output, and a clip left on it would count as playing for ever.
                (Some(_), Some(_)) => {
                    current = None;
                    output = None;
                    suspect = None;
                    tracing::warn!(
                        "the audio output stopped working; the next clip opens it again"
                    );
                }
                // Nothing is playing; the next clip opens an output anyway.
                (None, _) => {
                    current = None;
                    output = None;
                    suspect = None;
                    tracing::info!("the idle audio output reported an error and was closed");
                }
            }
        }
        shared.playing.store(
            current.as_ref().is_some_and(|player| !player.empty()),
            Ordering::Relaxed,
        );
        // After the flag above, so there is no moment between "asked for" and
        // "playing" when neither says so.
        if answered {
            shared.asked.fetch_sub(1, Ordering::SeqCst);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio;
    use std::num::NonZero;
    use std::sync::Mutex;
    use std::time::Instant;

    fn wait_for(what: impl Fn() -> bool) -> bool {
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline {
            if what() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        what()
    }

    /// The thread has answered the last `play`, and something is playing.
    /// `is_playing` alone says yes from the moment a clip is asked for.
    fn started(player: &Player) -> bool {
        wait_for(|| !player.is_starting()) && player.is_playing()
    }

    /// Each opened output's failure flag, in the order they were opened.
    type Flags = Arc<Mutex<Vec<Arc<AtomicBool>>>>;

    /// Stops the thread that reads a test output when the output is dropped.
    struct Reading(Arc<AtomicBool>);

    impl Drop for Reading {
        fn drop(&mut self) {
            self.0.store(true, Ordering::Relaxed);
        }
    }

    /// A player whose output has no device behind it. Counts the outputs
    /// opened and keeps each one's failure flag for the test to set. With
    /// `read` false nothing reads the mixer, as when Windows has taken the
    /// output away: a clip on it stands still for ever. With `read` true a
    /// thread reads it as a device would, so a clip on it moves.
    fn deviceless(read: bool) -> (Player, Arc<AtomicU32>, Flags) {
        let opened = Arc::new(AtomicU32::new(0));
        let flags = Arc::new(Mutex::new(Vec::new()));
        let (count, kept) = (opened.clone(), flags.clone());
        let player = Player::start_with(Box::new(move |failed| {
            count.fetch_add(1, Ordering::SeqCst);
            kept.lock().expect("lock").push(failed.clone());
            let two = NonZero::new(2).expect("two channels");
            let rate = NonZero::new(48_000).expect("a sample rate");
            let (mixer, mut source) = rodio::mixer::mixer(two, rate);
            if !read {
                return Ok(Output {
                    mixer,
                    _stream: Box::new(source),
                });
            }
            let stop = Arc::new(AtomicBool::new(false));
            let stopped = stop.clone();
            std::thread::spawn(move || {
                while !stopped.load(Ordering::Relaxed) {
                    // A tenth of a second of sound, then a short rest.
                    for _ in 0..9_600 {
                        let _ = source.next();
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
            });
            Ok(Output {
                mixer,
                _stream: Box::new(Reading(stop)),
            })
        }));
        (player, opened, flags)
    }

    #[test]
    fn what_is_logged_of_a_clip_holds_neither_its_bytes_nor_its_folders() {
        // A minute of speech is a quarter of a megabyte when every byte is
        // printed as a number, and that went into the log for each
        // announcement (BUG-0025).
        let speech = format!("{:?}", Clip::Speech(vec![7; 100_000]));
        assert_eq!(speech, "Speech(100000 bytes)");
        // The folders above an imported clip are the user's; its name is the
        // hash the asset store gave it.
        let file = Clip::File(PathBuf::from(
            r"C:\Users\someone\OmniToasterData\assets\0a1b2c.mp3",
        ));
        assert_eq!(format!("{file:?}"), "File(0a1b2c.mp3)");
        assert_eq!(format!("{:?}", Clip::AzanSubuh), "AzanSubuh");
    }

    #[test]
    fn a_clip_counts_as_playing_from_the_moment_it_is_asked_for() {
        // An output takes a moment to open. Until the thread has answered,
        // "is something playing?" must already say yes, or an announcement
        // asked for in the same frame replaces the Azan (BUG-0027).
        let player = Player::start_with(Box::new(|_| {
            std::thread::sleep(Duration::from_millis(400));
            Err("no output".to_owned())
        }));
        player.play(Clip::Azan);
        assert!(player.is_playing(), "asked for, and not yet answered");
        assert!(player.is_starting());
        assert_eq!(player.unheard(), 0, "not known yet");
        // Answered: nothing could be opened, so nothing is playing, and the
        // clip is counted as one nobody heard (BUG-0026).
        assert!(wait_for(|| !player.is_playing()));
        assert!(!player.is_starting());
        assert!(player.has_no_device());
        assert_eq!(player.unheard(), 1);
        player.play(Clip::Chime);
        assert!(wait_for(|| player.unheard() == 2), "each one is counted");
    }

    #[test]
    fn every_clip_opens_the_output_anew() {
        let (player, opened, _) = deviceless(false);
        player.play(Clip::Chime);
        assert!(started(&player));
        assert_eq!(opened.load(Ordering::SeqCst), 1);
        player.stop();
        assert!(wait_for(|| !player.is_playing()));
        // The first output may have been taken away since, or no longer be the
        // default: the second clip does not reuse it (BUG-0024).
        player.play(Clip::Chime);
        assert!(
            wait_for(|| opened.load(Ordering::SeqCst) == 2),
            "the second clip reused the first clip's output"
        );
        assert!(started(&player), "the second clip plays");
    }

    #[test]
    fn an_error_from_an_output_that_plays_on_does_not_stop_the_clip() {
        // Windows chose another default device: the stream says so through
        // the same callback, and goes on playing where it is.
        let (player, opened, flags) = deviceless(true);
        player.play(Clip::Azan);
        assert!(started(&player));
        let flag = flags.lock().expect("lock")[0].clone();
        flag.store(true, Ordering::Relaxed);
        assert!(
            wait_for(|| !flag.load(Ordering::Relaxed)),
            "the error was never judged"
        );
        assert!(player.is_playing(), "a clip that was moving was stopped");
        assert_eq!(opened.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn an_output_that_fails_is_no_longer_playing_and_the_next_clip_opens_another() {
        let (player, opened, flags) = deviceless(false);
        player.play(Clip::Azan);
        assert!(started(&player));
        // Windows takes the output away: its stream reports the error, and
        // the clip on it stands still.
        flags.lock().expect("lock")[0].store(true, Ordering::Relaxed);
        assert!(
            wait_for(|| !player.is_playing()),
            "a clip on a dead output still counts as playing"
        );
        player.play(Clip::Chime);
        assert!(wait_for(|| opened.load(Ordering::SeqCst) == 2));
        assert!(started(&player));
        // The first output's flag is not the second's.
        std::thread::sleep(Duration::from_millis(450));
        assert!(player.is_playing(), "an old failure stopped the new output");
    }

    #[test]
    fn the_clips_in_the_exe_are_real_audio_within_the_cap() {
        for (name, clip) in [("chime", CHIME), ("azan", AZAN), ("azan-subuh", AZAN_SUBUH)] {
            let checked = audio::check(clip).unwrap_or_else(|error| panic!("{name}: {error}"));
            assert_eq!(checked.format, audio::Format::Mp3, "{name}");
            assert!(
                checked.duration.as_secs() >= 1,
                "{name}: {:?}",
                checked.duration
            );
        }
    }

    #[test]
    fn a_clip_that_cannot_be_opened_is_silent_not_a_panic_and_stop_is_safe_at_any_time() {
        let player = Player::start();
        player.stop(); // nothing is playing
        player.play(Clip::File(PathBuf::from("D:/no/such/clip.mp3")));
        // Whatever the machine has — a device or none — this must come back to
        // not playing, with the thread alive to take the next command.
        assert!(
            wait_for(|| !player.is_playing()),
            "a missing file plays nothing"
        );
        player.stop();
    }

    #[test]
    fn a_clip_starts_and_stops_or_the_machine_has_no_output_and_says_so() {
        let player = Player::start();
        player.play(Clip::Chime);
        // Either it plays, or there is no device and the player reports it:
        // never a silent third state.
        assert!(
            wait_for(|| !player.is_starting()),
            "the thread never answered"
        );
        let settled = player.is_playing() || player.has_no_device();
        assert!(settled, "neither playing nor reporting no device");
        if player.is_playing() {
            player.stop();
            assert!(wait_for(|| !player.is_playing()), "stop did not stop it");
        }
    }
}
