use rodio::{
    source::{SineWave, Source}, Decoder, OutputStream, OutputStreamHandle, Sink
};
use std::{fs::File, io::BufReader, time::Duration};

use crate::settings::Language;

use crate::backup_process::backup::BackupOutcome;

enum Step {
    Activation,
    Confirmation,
    Cancellation,
    LogError,
    NewUSB,
    Completion(BackupOutcome),
}

pub struct AudioPlayer {
    sink: Sink,
    _stream: (OutputStream, OutputStreamHandle)     // unused but needed to make the sink work
}

impl AudioPlayer {
    pub fn new() -> Self {
        let _stream = OutputStream::try_default().unwrap();
        AudioPlayer { sink: Sink::try_new(&_stream.1).unwrap(), _stream }
    }

    /// Play the error sound to signal the program has crashed
    ///
    pub fn error_audio(&self) {
    
        // Decode the sound file into a source
        let f = BufReader::new(File::open("./voice_audios/Error.mp3").expect("Missing error audio"));
        let voice = Decoder::new(f).unwrap().delay(Duration::from_secs_f32(0.2));
    
        self.sink.append(voice);
    
        self.sink.sleep_until_end();
    }
    
    /// Play the activation sound to signal the back-up is starting
    ///
    pub fn activation_audio(&self, language: Language) {
    
        // Decode the sound file into a source
        let f = select_voice(language, Step::Activation);
        let voice = Decoder::new(f).unwrap().delay(Duration::from_secs_f32(0.2));
    
        // Sinewaves for alert tone
        let sources = [
            SineWave::new(550.0).take_duration(Duration::from_secs_f32(0.15)),
            SineWave::new(750.0).take_duration(Duration::from_secs_f32(0.1)),
            SineWave::new(900.0).take_duration(Duration::from_secs_f32(0.15)),
        ];
    
        for source in sources {
            self.sink.append(source);
        }
        self.sink.append(voice);
    
        self.sink.sleep_until_end();
    }
    
    /// Play the cancellation sound to signal the procedure has been cancelled
    ///
    pub fn cancellation_audio(&self, language: Language) {
    
        // Decode the sound file into a source
        let f = select_voice(language, Step::Cancellation);
        let voice = Decoder::new(f).unwrap().delay(Duration::from_secs_f32(0.2));
    
        // Sinewaves for alert tone
        let sources = [
            SineWave::new(700.0).take_duration(Duration::from_secs_f32(0.15)),
            SineWave::new(650.0).take_duration(Duration::from_secs_f32(0.1)),
            SineWave::new(500.0).take_duration(Duration::from_secs_f32(0.15)),
        ];
    
        for source in sources {
            self.sink.append(source);
        }
        self.sink.append(voice);
    
        // Need this or Sink will be destroyed out of the scope, before playing the sound
        self.sink.sleep_until_end();
    }
    
    /// Play the confirmation sound to warn that a confirmation is needed to proceed
    ///
    pub fn confirmation_audio(&self, language: Language) {
    
        // Decode the sound file into a source
        let f = select_voice(language, Step::Confirmation);
        let voice = Decoder::new(f).unwrap().delay(Duration::from_secs_f32(0.2));
    
        // Sinewaves for alert tone
        let sources = [
            SineWave::new(700.0)
                .take_duration(Duration::from_secs_f32(0.15))
                .delay(Duration::from_millis(0)),
            SineWave::new(700.0)
                .take_duration(Duration::from_secs_f32(0.15))
                .delay(Duration::from_millis(100)),
            SineWave::new(700.0)
                .take_duration(Duration::from_secs_f32(0.15))
                .delay(Duration::from_millis(100)),
        ];
    
        for source in sources {
            self.sink.append(source);
        }
        self.sink.append(voice);
    
        // Need this or Sink will be destroyed out of the scope, before playing the sound
        self.sink.sleep_until_end();
    }
    
    /// Play the completion sound to announce the back-up has been interrupted, completed or completed with errors
    ///
    pub fn completion_audio(&self, outcome: BackupOutcome, language: Language) {
    
        // Decode the sound file into a source
        let f = select_voice(language, Step::Completion(outcome));
        let voice = Decoder::new(f).unwrap().delay(Duration::from_secs_f32(0.2));
    
        // Sinewave for alert tone
        let source = SineWave::new(700.0).take_duration(Duration::from_secs_f32(0.75));
    
        self.sink.append(source);
        self.sink.append(voice);
    
        // Need this or Sink will be destroyed out of the scope, before playing the sound
        self.sink.sleep_until_end();
    }

    /// Play the log error sound to inform the user that writing the logs was not possible
    ///
    pub fn log_error_audio(&self, language: Language) {
    
        // Decode the sound file into a source
        let f = select_voice(language, Step::LogError);
        let voice = Decoder::new(f).unwrap().delay(Duration::from_secs_f32(0.2));
    
        self.sink.append(voice);
    
        // Need this or Sink will be destroyed out of the scope, before playing the sound
        self.sink.sleep_until_end();
    }

    /// Play the new usb sound to inform the user that a new usb drive was detected
    ///
    pub fn new_usb_audio(&self, language: Language) {
    
        // Decode the sound file into a source
        let f = select_voice(language, Step::NewUSB);
        let voice = Decoder::new(f).unwrap().delay(Duration::from_secs_f32(0.2));
    
        self.sink.append(voice);
    
        // Need this or Sink will be destroyed out of the scope, before playing the sound
        self.sink.sleep_until_end();
    }
}

fn select_voice(lang: Language, step: Step) -> BufReader<File> {
    let audio_dir = String::from("./voice_audios/")
        + match lang {
            Language::EN => "en/",
            Language::IT => "it/",
        };
    let f = match step {
        Step::Activation => BufReader::new(File::open(audio_dir + "Activation.mp3").unwrap()),
        Step::Confirmation => BufReader::new(File::open(audio_dir + "Detect_Confirm.mp3").unwrap()),
        Step::Cancellation => BufReader::new(File::open(audio_dir + "Cancelled.mp3").unwrap()),
        Step::LogError => BufReader::new(File::open(audio_dir + "LogError.mp3").unwrap()),
        Step::NewUSB => BufReader::new(File::open(audio_dir + "NewUSB.mp3").unwrap()),
        Step::Completion(outcome) => match outcome {
            BackupOutcome::Success => {
                BufReader::new(File::open(audio_dir + "Completed_NoErr.mp3").unwrap())
            }
            BackupOutcome::DestNotFound => {
                BufReader::new(File::open(audio_dir + "DestinationNotFound.mp3").unwrap())
            }
            BackupOutcome::SomeErrors => {
                BufReader::new(File::open(audio_dir + "Completed_Err.mp3").unwrap())
            }
            BackupOutcome::FatalError(_) => {
                BufReader::new(File::open(audio_dir + "Stopped.mp3").unwrap())
            },
            BackupOutcome::StorageFull(_) => {
                BufReader::new(File::open(audio_dir + "FullStorage.mp3").unwrap())
            },
            _ => panic!("Unexpected backup overall outcome"),
        },
    };
    f
}

