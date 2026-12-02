use crate::PlaySoundParams;

use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub use crate::mixer::Playback;

// Slightly reduced OpenSLES implementation
// from an amazing "audir" library: https://github.com/norse-rs/audir/
// and a little bit of glue code to make it work with macroquad
//
// Version corrigée, reprise de Bouchon ! (voir NOTOCA.md). Chaque appel OpenSL ES est vérifié ; si la sortie
// audio ne s'ouvre pas, le thread audio continue sans son au lieu de déréférencer un pointeur nul, et
// il s'arrête proprement quand l'AudioContext disparaît au lieu de paniquer.
mod opensles {
    use audir_sles as sles;
    use std::os::raw::{c_char, c_int, c_void};
    use std::ptr;

    pub mod api {
        pub mod channel_mask {
            pub const FRONT_LEFT: u32 = 0b0001;
            pub const FRONT_RIGHT: u32 = 0b0010;
            pub const FRONT_CENTER: u32 = 0b0100;
        }

        pub type ChannelMask = u32;

        #[allow(dead_code)]
        #[derive(Debug, Copy, Clone, PartialEq, Eq)]
        pub enum Format {
            F32,
            U32,
        }

        /// Sample description.
        #[derive(Debug, Copy, Clone, PartialEq, Eq)]
        pub struct SampleDesc {
            /// Sample Format.
            pub format: Format,
            /// Sample Rate.
            pub sample_rate: usize,
        }

        /// Frame description.
        ///
        /// Consists of a channel mask and a sample description.
        /// A frame is composed of one samples per channel.
        #[derive(Debug, Copy, Clone)]
        pub struct FrameDesc {
            /// Sample Format.
            pub format: Format,
            /// Sample Rate.
            pub sample_rate: usize,
            /// Channel Mask.
            pub channels: ChannelMask,
        }

        #[derive(Debug, Clone)]
        pub struct DeviceDesc {
            pub sample_desc: SampleDesc,
        }

        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct Channels {
            pub input: ChannelMask,
            pub output: ChannelMask,
        }

        /// Device Stream properties.
        #[derive(Debug, Clone, Copy)]
        pub struct StreamProperties {
            pub channels: ChannelMask,
            pub sample_rate: usize,
            pub buffer_size: usize,
        }

        impl StreamProperties {
            pub fn num_channels(&self) -> usize {
                ((self.channels & channel_mask::FRONT_LEFT) != 0) as usize
                    + ((self.channels & channel_mask::FRONT_RIGHT) != 0) as usize
                    + ((self.channels & channel_mask::FRONT_CENTER) != 0) as usize
            }
        }

        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct StreamBuffers {
            /// Number of frames per buffer.
            pub frames: usize,

            /// Input frame buffer.
            ///
            /// For streams with empty input channels the pointer will be null.
            /// The buffer pointer is aligned according to the stream format requirements.
            pub input: *const (),

            /// Input frame buffer.
            ///
            /// For streams with empty output channels the pointer will be null.
            /// The buffer pointer is aligned according to the stream format requirements.
            pub output: *mut (),
        }

        pub struct Stream {
            pub properties: StreamProperties,
            pub buffers: StreamBuffers,
        }

        pub type StreamCallback = Box<dyn FnMut(Stream) + Send>;
    }

    const BUFFER_NUM_FRAMES: usize = 1024; // TODO: random
    const BUFFER_CHAIN_SIZE: usize = 3; // TODO

    #[link(name = "log")]
    extern "C" {
        fn __android_log_write(prio: c_int, tag: *const c_char, text: *const c_char) -> c_int;
    }

    /// Avertissement dans le journal Android (logcat, étiquette « quad-snd »).
    pub fn log(message: &str) {
        const ANDROID_LOG_WARN: c_int = 5;
        let text = std::ffi::CString::new(message.replace('\0', " ")).unwrap_or_default();
        unsafe {
            __android_log_write(ANDROID_LOG_WARN, b"quad-snd\0".as_ptr() as _, text.as_ptr());
        }
    }

    /// Appelle une méthode d'une interface OpenSL ES. Une méthode absente de la table compte comme
    /// une fonction non prise en charge, au lieu d'un `unwrap()` qui paniquerait.
    macro_rules! sl {
        ($itf:expr, $method:ident $(, $arg:expr)* $(,)?) => {{
            let itf = $itf;
            match (**itf).$method {
                Some(f) => f(itf $(, $arg)*),
                None => sles::SL_RESULT_FEATURE_UNSUPPORTED as sles::SLresult,
            }
        }};
    }

    fn check(result: sles::SLresult, what: &str) -> Result<(), String> {
        if result == sles::SL_RESULT_SUCCESS as sles::SLresult {
            Ok(())
        } else {
            Err(format!("{what} : SLresult {result}"))
        }
    }

    fn non_null<T>(p: *const T, what: &str) -> Result<(), String> {
        if p.is_null() {
            Err(format!("{what} : pointeur nul"))
        } else {
            Ok(())
        }
    }

    unsafe fn destroy(object: sles::SLObjectItf) {
        if !object.is_null() {
            if let Some(destroy) = (**object).Destroy {
                destroy(object);
            }
        }
    }

    fn map_channel_mask(mask: api::ChannelMask) -> sles::SLuint32 {
        let mut channels = 0;
        if mask & api::channel_mask::FRONT_LEFT != 0 {
            channels |= sles::SL_SPEAKER_FRONT_LEFT;
        }
        if mask & api::channel_mask::FRONT_RIGHT != 0 {
            channels |= sles::SL_SPEAKER_FRONT_RIGHT;
        }
        channels
    }

    struct CallbackData {
        buffers: Vec<Vec<u32>>,
        cur_buffer: usize,
        callback: api::StreamCallback,
        frame_desc: api::FrameDesc,
    }

    /// Le moteur OpenSL ES. Détruit à la fin de vie de la valeur, donc après les `Device` créés avec
    /// lui s'ils sont déclarés après lui.
    pub struct Instance {
        object: sles::SLObjectItf,
        engine: sles::SLEngineItf,
    }

    impl Drop for Instance {
        fn drop(&mut self) {
            unsafe { destroy(self.object) }
        }
    }

    impl Instance {
        pub unsafe fn new() -> Result<Self, String> {
            let mut object: sles::SLObjectItf = ptr::null();
            check(
                sles::slCreateEngine(
                    &mut object,
                    0,
                    ptr::null(),
                    0,
                    ptr::null(),
                    ptr::null_mut(),
                ),
                "slCreateEngine",
            )?;
            non_null(object, "slCreateEngine")?;
            // À partir d'ici, une erreur détruit l'objet moteur (Drop).
            let mut instance = Instance {
                object,
                engine: ptr::null(),
            };

            check(sl!(object, Realize, sles::SL_BOOLEAN_FALSE as _), "Realize (moteur)")?;
            let mut engine: sles::SLEngineItf = ptr::null();
            check(
                sl!(
                    object,
                    GetInterface,
                    sles::SL_IID_ENGINE,
                    &mut engine as *mut _ as _
                ),
                "GetInterface (moteur)",
            )?;
            non_null(engine, "GetInterface (moteur)")?;
            instance.engine = engine;
            Ok(instance)
        }

        pub unsafe fn create_device(
            &self,
            desc: api::DeviceDesc,
            channels: api::Channels,
            callback: api::StreamCallback,
        ) -> Result<Device, String> {
            let mut mix: sles::SLObjectItf = ptr::null();
            check(
                sl!(
                    self.engine,
                    CreateOutputMix,
                    &mut mix,
                    0,
                    ptr::null(),
                    ptr::null()
                ),
                "CreateOutputMix",
            )?;
            non_null(mix, "CreateOutputMix")?;
            // À partir d'ici, une erreur libère ce qui existe déjà (Drop de Device).
            let mut device = Device {
                mix,
                player: ptr::null(),
                state: ptr::null(),
                queue: ptr::null(),
                data: ptr::null_mut(),
            };
            check(sl!(mix, Realize, sles::SL_BOOLEAN_FALSE as _), "Realize (mixage)")?;

            let mut audio_player: sles::SLObjectItf = ptr::null();
            let mut locator_source = sles::SLDataLocator_AndroidSimpleBufferQueue {
                locatorType: sles::SL_DATALOCATOR_ANDROIDSIMPLEBUFFERQUEUE as _,
                numBuffers: BUFFER_CHAIN_SIZE as _,
            };

            let mut create_player = |format| {
                let mut source = sles::SLDataSource {
                    pLocator: &mut locator_source as *mut _ as _,
                    pFormat: format,
                };
                let mut locator_sink = sles::SLDataLocator_OutputMix {
                    locatorType: sles::SL_DATALOCATOR_OUTPUTMIX as _,
                    outputMix: mix,
                };
                let mut sink = sles::SLDataSink {
                    pLocator: &mut locator_sink as *mut _ as _,
                    pFormat: ptr::null_mut(),
                };
                let ids = [sles::SL_IID_BUFFERQUEUE];
                let requirements = [sles::SL_BOOLEAN_TRUE];

                sl!(
                    self.engine,
                    CreateAudioPlayer,
                    &mut audio_player,
                    &mut source,
                    &mut sink,
                    1,
                    ids.as_ptr(),
                    requirements.as_ptr() as _
                )
            };

            let sles_channels = map_channel_mask(channels.output);
            let num_channels = sles_channels.count_ones();

            let result = match desc.sample_desc.format {
                api::Format::F32 => {
                    let mut format_source = sles::SLAndroidDataFormat_PCM_EX {
                        formatType: sles::SL_ANDROID_DATAFORMAT_PCM_EX as _,
                        numChannels: num_channels as _,
                        sampleRate: (desc.sample_desc.sample_rate * 1000) as _,
                        bitsPerSample: sles::SL_PCMSAMPLEFORMAT_FIXED_32 as _,
                        containerSize: sles::SL_PCMSAMPLEFORMAT_FIXED_32 as _,
                        channelMask: sles_channels,
                        endianness: sles::SL_BYTEORDER_LITTLEENDIAN as _, // TODO
                        representation: sles::SL_ANDROID_PCM_REPRESENTATION_FLOAT as _,
                    };

                    create_player(&mut format_source as *mut _ as _)
                }
                api::Format::U32 => {
                    let mut format_source = sles::SLDataFormat_PCM {
                        formatType: sles::SL_DATAFORMAT_PCM as _,
                        numChannels: num_channels as _,
                        samplesPerSec: (desc.sample_desc.sample_rate * 1000) as _,
                        bitsPerSample: sles::SL_PCMSAMPLEFORMAT_FIXED_32 as _,
                        containerSize: sles::SL_PCMSAMPLEFORMAT_FIXED_32 as _,
                        channelMask: sles_channels,
                        endianness: sles::SL_BYTEORDER_LITTLEENDIAN as _, // TODO
                    };

                    create_player(&mut format_source as *mut _ as _)
                }
            };
            check(result, "CreateAudioPlayer")?;
            non_null(audio_player, "CreateAudioPlayer")?;
            device.player = audio_player;

            check(
                sl!(audio_player, Realize, sles::SL_BOOLEAN_FALSE as _),
                "Realize (lecteur)",
            )?;

            let mut queue: sles::SLAndroidSimpleBufferQueueItf = ptr::null();
            check(
                sl!(
                    audio_player,
                    GetInterface,
                    sles::SL_IID_BUFFERQUEUE,
                    &mut queue as *mut _ as _
                ),
                "GetInterface (file de tampons)",
            )?;
            non_null(queue, "GetInterface (file de tampons)")?;
            device.queue = queue;

            let mut state: sles::SLPlayItf = ptr::null();
            check(
                sl!(
                    audio_player,
                    GetInterface,
                    sles::SL_IID_PLAY,
                    &mut state as *mut _ as _
                ),
                "GetInterface (lecture)",
            )?;
            non_null(state, "GetInterface (lecture)")?;
            device.state = state;

            let buffers = (0..BUFFER_CHAIN_SIZE)
                .map(|_| vec![0u32; num_channels as usize * BUFFER_NUM_FRAMES])
                .collect();

            let frame_desc = api::FrameDesc {
                format: desc.sample_desc.format,
                channels: channels.output,
                sample_rate: desc.sample_desc.sample_rate,
            };

            // Libéré par Drop de Device, après la destruction du lecteur (plus aucun rappel ensuite).
            device.data = Box::into_raw(Box::new(CallbackData {
                buffers,
                cur_buffer: 0,
                callback,
                frame_desc,
            }));

            extern "C" fn write_cb(queue: sles::SLAndroidSimpleBufferQueueItf, user: *mut c_void) {
                unsafe {
                    let data = &mut *(user as *mut CallbackData);
                    data.cur_buffer = (data.cur_buffer + 1) % data.buffers.len();
                    let buffer = &mut data.buffers[data.cur_buffer];

                    let stream = api::Stream {
                        properties: api::StreamProperties {
                            channels: data.frame_desc.channels,
                            sample_rate: data.frame_desc.sample_rate,
                            buffer_size: BUFFER_NUM_FRAMES,
                        },
                        buffers: api::StreamBuffers {
                            output: buffer.as_mut_ptr() as _,
                            input: ptr::null(),
                            frames: buffer.len() / 2, // TODO: data.frame_desc_channels_count(), but always 2 now
                        },
                    };

                    (data.callback)(stream); // TODO: sizeof u32
                    if let Some(enqueue) = (**queue).Enqueue {
                        enqueue(queue, buffer.as_mut_ptr() as _, (buffer.len() * 4) as _);
                    }
                }
            }

            check(
                sl!(queue, RegisterCallback, Some(write_cb), device.data as _),
                "RegisterCallback",
            )?;

            // Enqueue one frame to get the ball rolling
            write_cb(queue, device.data as _);

            Ok(device)
        }
    }

    /// Le lecteur et son mixage. Drop les arrête et les détruit, puis libère les tampons du rappel.
    pub struct Device {
        mix: sles::SLObjectItf,
        player: sles::SLObjectItf,
        state: sles::SLPlayItf,
        queue: sles::SLAndroidSimpleBufferQueueItf,
        data: *mut CallbackData,
    }

    impl Device {
        unsafe fn set_play_state(&self, play_state: u32) {
            if !self.state.is_null() {
                sl!(self.state, SetPlayState, play_state as _);
            }
        }

        pub unsafe fn start(&self) {
            self.set_play_state(sles::SL_PLAYSTATE_PLAYING);
        }

        #[allow(dead_code)]
        pub unsafe fn pause(&self) {
            self.set_play_state(sles::SL_PLAYSTATE_PAUSED);
        }

        #[allow(dead_code)]
        pub unsafe fn stop(&self) {
            self.set_play_state(sles::SL_PLAYSTATE_STOPPED);
        }
    }

    impl Drop for Device {
        fn drop(&mut self) {
            unsafe {
                self.stop();
                // Destroy attend la fin d'un rappel en cours : les tampons peuvent être libérés après.
                destroy(self.player);
                if !self.data.is_null() {
                    drop(Box::from_raw(self.data));
                }
                destroy(self.mix);
            }
        }
    }
}

/// Ouvre le moteur et le lecteur OpenSL ES. Le couple se détruit dans l'ordre de ses champs : le
/// lecteur, puis le moteur.
unsafe fn open_device(
    mixer: &Arc<Mutex<crate::mixer::Mixer>>,
) -> Result<(opensles::Device, opensles::Instance), String> {
    use opensles::api::*;

    let instance = opensles::Instance::new()?;
    let mixer = mixer.clone();
    let device = instance.create_device(
        DeviceDesc {
            sample_desc: SampleDesc {
                format: Format::F32,
                sample_rate: 44100,
            },
        },
        Channels {
            input: 0,
            output: channel_mask::FRONT_LEFT | channel_mask::FRONT_RIGHT,
        },
        Box::new(move |stream| {
            let properties = stream.properties;
            let num_channels = properties.num_channels();

            let buffer = std::slice::from_raw_parts_mut(
                stream.buffers.output as *mut f32,
                stream.buffers.frames as usize * num_channels,
            );

            let mut mixer = mixer.lock().unwrap_or_else(|e| e.into_inner());
            mixer.fill_audio_buffer(buffer, stream.buffers.frames as usize);
        }),
    )?;
    Ok((device, instance))
}

unsafe fn audio_thread(mixer: crate::mixer::Mixer, rx1: mpsc::Receiver<ControlMessage>) {
    let mixer = Arc::new(Mutex::new(mixer));
    let mut failures = 0u32;

    // Ouvre la sortie audio. En cas d'échec (pas de sortie, AudioTrack refusé…), le jeu continue sans
    // son ; on retentera à la prochaine reprise de l'application.
    let mut try_open = |failures: &mut u32| match open_device(&mixer) {
        Ok(audio) => {
            audio.0.start();
            if *failures > 0 {
                opensles::log("sortie audio ouverte");
            }
            Some(audio)
        }
        Err(e) => {
            *failures += 1;
            if *failures <= 3 {
                opensles::log(&format!(
                    "sortie audio indisponible ({e}) : le jeu continue sans son"
                ));
            }
            None
        }
    };

    let mut audio = try_open(&mut failures);

    loop {
        let message = if audio.is_some() {
            rx1.recv()
                .map_err(|_| mpsc::RecvTimeoutError::Disconnected)
        } else {
            rx1.recv_timeout(Duration::from_millis(500))
        };
        match message {
            Ok(ControlMessage::Pause) => {
                if let Some((device, _)) = &audio {
                    device.pause();
                }
            }
            Ok(ControlMessage::Resume) => match &audio {
                Some((device, _)) => device.start(),
                None => audio = try_open(&mut failures),
            },
            // Sans son : on vide la file du mixeur (les sons chargés sont gardés, rien ne se joue).
            Err(mpsc::RecvTimeoutError::Timeout) => {
                mixer
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .discard_pending();
            }
            // L'AudioContext n'existe plus (activité Android recréée, fin du jeu) : on s'arrête.
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }

    drop(audio);
}

pub enum ControlMessage {
    Pause,
    Resume,
}

pub struct AudioContext {
    pub(crate) mixer_ctrl: crate::mixer::MixerControl,
    tx1: mpsc::Sender<ControlMessage>,
}

impl AudioContext {
    pub fn new() -> AudioContext {
        use crate::mixer::Mixer;

        let (tx1, rx1) = mpsc::channel();

        let (mixer_builder, mixer_ctrl) = Mixer::new();
        std::thread::spawn(move || unsafe {
            audio_thread(mixer_builder.build(), rx1);
        });

        AudioContext { mixer_ctrl, tx1 }
    }

    // Un thread audio arrêté ne doit pas faire planter le jeu : on ignore l'échec de l'envoi.
    pub fn pause(&mut self) {
        let _ = self.tx1.send(ControlMessage::Pause);
    }

    pub fn resume(&mut self) {
        let _ = self.tx1.send(ControlMessage::Resume);
    }
}

pub struct Sound {
    sound_id: u32,
}

impl Sound {
    pub fn load(ctx: &AudioContext, data: &[u8]) -> Sound {
        let sound_id = ctx.mixer_ctrl.load(data);

        Sound { sound_id }
    }

    pub fn play(&self, ctx: &AudioContext, params: PlaySoundParams) -> Playback {
        ctx.mixer_ctrl.play(self.sound_id, params)
    }

    pub fn stop(&self, ctx: &AudioContext) {
        ctx.mixer_ctrl.stop_all(self.sound_id);
    }

    pub fn set_volume(&self, ctx: &AudioContext, volume: f32) {
        ctx.mixer_ctrl.set_volume_all(self.sound_id, volume);
    }

    pub fn delete(&self, ctx: &AudioContext) {
        ctx.mixer_ctrl.delete(self.sound_id);
    }
}
