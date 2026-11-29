//! Windows' own speech synthesis, through the WinRT SpeechSynthesizer (Phase 7,
//! docs/specs/announcements.md §5 and §7).
//!
//! The voices are discovered from SpeechSynthesizer.AllVoices, never by a
//! hard-coded name, and the text is synthesised to a stream that is read back as
//! the bytes of a WAV clip: the bytes then go through ot_media's one audio
//! stream, so a spoken announcement and an Azan cannot fight over the device.
//! Choosing *which* voice is the caller's job, from voices(); this module says
//! only what Windows has and how to speak with one of them.

/// A voice Windows has installed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Voice {
    /// Stable across restarts: what the settings file keeps.
    pub id: String,
    /// What the user sees, e.g. Microsoft Zira Desktop.
    pub display_name: String,
    /// The BCP-47 tag, e.g. en-US or ms-MY.
    pub language: String,
}

/// Why speech could not be had. No voice is not an error: that is an empty
/// voices() list, and the caller's fallbacks deal with it, logged.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SpeechError {
    #[error("Windows' speech engine could not be started: {0}")]
    Unavailable(String),
    #[error("the text could not be spoken: {0}")]
    Synthesis(String),
    /// This build is not on Windows, where the engine lives.
    #[error("speech needs Windows")]
    NotWindows,
}

#[cfg(windows)]
mod windows_impl {
    use super::{SpeechError, Voice};

    use windows::Media::SpeechSynthesis::SpeechSynthesizer;
    use windows::Storage::Streams::DataReader;
    use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize};
    use windows::core::HSTRING;

    /// The most a synthesised clip may be: a minute of speech is far inside it.
    const MAX_CLIP: u64 = 5 * 1024 * 1024;

    /// Start Windows' WinRT machinery on this thread. Already started is fine.
    #[allow(
        unsafe_code,
        reason = "a WinRT call; the contract is argued at the call"
    )]
    fn ready() -> Result<(), SpeechError> {
        // SAFETY: RoInitialize takes no pointers; it starts the apartment for
        // this thread, and an error from it (already initialised) is logged and
        // harmless to speech.
        if let Err(error) = unsafe { RoInitialize(RO_INIT_MULTITHREADED) } {
            tracing::debug!(%error, "WinRT was already initialised for this thread");
        }
        Ok(())
    }

    pub fn voices() -> Result<Vec<Voice>, SpeechError> {
        ready()?;
        let list = SpeechSynthesizer::AllVoices()
            .map_err(|error| SpeechError::Unavailable(error.to_string()))?;
        let size = list
            .Size()
            .map_err(|error| SpeechError::Unavailable(error.to_string()))?;
        let mut voices = Vec::new();
        for index in 0..size {
            let Ok(info) = list.GetAt(index) else {
                continue;
            };
            let id = info.Id().map(|text| text.to_string()).unwrap_or_default();
            let display_name = info
                .DisplayName()
                .map(|text| text.to_string())
                .unwrap_or_default();
            let language = info
                .Language()
                .map(|text| text.to_string())
                .unwrap_or_default();
            if id.is_empty() || display_name.is_empty() {
                continue;
            }
            voices.push(Voice {
                id,
                display_name,
                language,
            });
        }
        Ok(voices)
    }

    pub fn synthesize(text: &str, voice_id: Option<&str>) -> Result<Vec<u8>, SpeechError> {
        ready()?;
        let synthesizer = SpeechSynthesizer::new()
            .map_err(|error| SpeechError::Unavailable(error.to_string()))?;
        if let Some(wanted) = voice_id {
            let list = SpeechSynthesizer::AllVoices()
                .map_err(|error| SpeechError::Unavailable(error.to_string()))?;
            let size = list
                .Size()
                .map_err(|error| SpeechError::Unavailable(error.to_string()))?;
            for index in 0..size {
                let Ok(info) = list.GetAt(index) else {
                    continue;
                };
                let matches = info.Id().ok().map(|id| id.to_string());
                if matches.as_deref() == Some(wanted) {
                    synthesizer
                        .SetVoice(&info)
                        .map_err(|error| SpeechError::Synthesis(error.to_string()))?;
                    break;
                }
            }
        }
        let stream = synthesizer
            .SynthesizeTextToStreamAsync(&HSTRING::from(text))
            .map_err(|error| SpeechError::Synthesis(error.to_string()))?
            .join()
            .map_err(|error| SpeechError::Synthesis(error.to_string()))?;
        let content = stream
            .ContentType()
            .map(|text| text.to_string())
            .unwrap_or_default();
        if !content.starts_with("audio/") {
            return Err(SpeechError::Synthesis(format!(
                "the engine answered {content}, not audio"
            )));
        }
        let size = stream
            .Size()
            .map_err(|error| SpeechError::Synthesis(error.to_string()))?;
        if size == 0 || size > MAX_CLIP {
            return Err(SpeechError::Synthesis(format!(
                "the clip is {size} bytes, which is not a sentence"
            )));
        }
        let input = stream
            .GetInputStreamAt(0)
            .map_err(|error| SpeechError::Synthesis(error.to_string()))?;
        let reader = DataReader::CreateDataReader(&input)
            .map_err(|error| SpeechError::Synthesis(error.to_string()))?;
        let wanted = u32::try_from(size).map_err(|_| SpeechError::Synthesis("too long".into()))?;
        let mut loaded = 0u32;
        while loaded < wanted {
            let step = reader
                .LoadAsync(wanted - loaded)
                .map_err(|error| SpeechError::Synthesis(error.to_string()))?
                .join()
                .map_err(|error| SpeechError::Synthesis(error.to_string()))?;
            if step == 0 {
                return Err(SpeechError::Synthesis("the stream ended early".into()));
            }
            loaded += step;
        }
        let mut bytes = vec![0u8; wanted as usize];
        reader
            .ReadBytes(&mut bytes)
            .map_err(|error| SpeechError::Synthesis(error.to_string()))?;
        Ok(bytes)
    }
}

#[cfg(windows)]
pub use windows_impl::{synthesize, voices};

#[cfg(not(windows))]
pub fn voices() -> Result<Vec<Voice>, SpeechError> {
    Err(SpeechError::NotWindows)
}

#[cfg(not(windows))]
pub fn synthesize(_text: &str, _voice_id: Option<&str>) -> Result<Vec<u8>, SpeechError> {
    Err(SpeechError::NotWindows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_engine_speaks_a_short_sentence_to_bytes() {
        let (sender, receiver) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = sender.send(synthesize("It is nine o'clock.", None));
        });
        match receiver.recv_timeout(std::time::Duration::from_secs(25)) {
            Ok(Ok(bytes)) => assert!(bytes.len() > 44, "a WAV has a header and then some"),
            Ok(Err(error)) => panic!("{error}"),
            Err(_) => panic!("Windows' speech engine did not answer in 25 s"),
        }
    }

    #[test]
    fn the_engine_answers_with_voices_on_windows_and_says_so_elsewhere() {
        // A Windows runner has at least one voice; the test only asks that the
        // call is a call and not a panic.
        match voices() {
            Ok(list) => {
                assert!(!list.is_empty(), "Windows always ships a voice");
                assert!(list.iter().all(|voice| !voice.language.is_empty()));
            }
            Err(SpeechError::NotWindows) => {}
            Err(other) => panic!("{other}"),
        }
    }
}
