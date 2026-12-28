// https://github.com/floooh/sokol/blob/master/sokol_audio.h
// https://github.com/norse-rs/audir/blob/master/audir/src/wasapi/mod.rs

use crate::PlaySoundParams;

pub use crate::mixer::Playback;

use winapi::shared::guiddef::{CLSID, IID};
use winapi::shared::ksmedia;
use winapi::shared::minwindef::*;
use winapi::shared::mmreg::*;
use winapi::um::audioclient::*;
use winapi::um::audiosessiontypes::*;
use winapi::um::combaseapi::*;
use winapi::um::mmdeviceapi::*;
use winapi::um::objbase::*;
use winapi::um::synchapi::*;
use winapi::um::winbase::*;

use std::sync::mpsc;

// thanks sokol_audio!
// https://github.com/floooh/sokol/blob/master/sokol_audio.h#L559
static IID_IAudioClient: IID = IID {
    Data1: 0x1cb9ad4c,
    Data2: 0xdbfa,
    Data3: 0x4c32,
    Data4: [0xb1, 0x78, 0xc2, 0xf5, 0x68, 0xa7, 0x03, 0xb2],
};
static IID_IMMDeviceEnumerator: IID = IID {
    Data1: 0xa95664d2,
    Data2: 0x9614,
    Data3: 0x4f35,
    Data4: [0xa7, 0x46, 0xde, 0x8d, 0xb6, 0x36, 0x17, 0xe6],
};
static CLSID_IMMDeviceEnumerator: CLSID = CLSID {
    Data1: 0xbcde0395,
    Data2: 0xe52f,
    Data3: 0x467c,
    Data4: [0x8e, 0x3d, 0xc4, 0x57, 0x92, 0x91, 0x69, 0x2e],
};
static IID_IAudioRenderClient: IID = IID {
    Data1: 0xf294acfc,
    Data2: 0x3146,
    Data3: 0x4483,
    Data4: [0xa7, 0xbf, 0xad, 0xdc, 0xa7, 0xc2, 0x60, 0xe2],
};
static IID_Devinterface_Audio_Render: IID = IID {
    Data1: 0xe6327cad,
    Data2: 0xdcec,
    Data3: 0x4949,
    Data4: [0xae, 0x8a, 0x99, 0x1e, 0x97, 0x6a, 0x79, 0xd2],
};
static IID_IActivateAudioInterface_Completion_Handler: IID = IID {
    Data1: 0x94ea2b94,
    Data2: 0xe9cc,
    Data3: 0x49e0,
    Data4: [0xc0, 0xff, 0xee, 0x64, 0xca, 0x8f, 0x5b, 0x90],
};

mod consts {
    pub const CHANNELS: u32 = 2;
    pub const SAMPLE_RATE: u32 = 44100;
    pub const BUFFER_FRAMES: u32 = 4096;
}

/// pixcs: everything between Windows and the loudspeaker. Each part is given back when it is dropped, in this order.
struct Line {
    out: Com<IAudioRenderClient>,
    client: Com<IAudioClient>,
    _device: Com<IMMDevice>,
    room: u32,
}
struct Com<T>(*mut T);
impl<T> Drop for Com<T> {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: every COM object begins with IUnknown, and this one is still ours
            unsafe { (*(self.0 as *mut winapi::um::unknwnbase::IUnknown)).Release() };
        }
    }
}

/// pixcs: None if there is no loudspeaker, or it does not want to. The original stopped with a panic.
unsafe fn open(event: winapi::um::winnt::HANDLE) -> Option<Line> {
    let mut list: Com<IMMDeviceEnumerator> = Com(std::ptr::null_mut());
    let hr = CoCreateInstance(
        &CLSID_IMMDeviceEnumerator,
        std::ptr::null_mut(),
        CLSCTX_ALL,
        &IID_IMMDeviceEnumerator,
        &mut list.0 as *mut _ as _,
    );
    if hr < 0 || list.0.is_null() {
        return None;
    }
    let mut device: Com<IMMDevice> = Com(std::ptr::null_mut());
    if (*list.0).GetDefaultAudioEndpoint(eRender, eConsole, &mut device.0) < 0 || device.0.is_null() {
        return None;
    }
    let mut client: Com<IAudioClient> = Com(std::ptr::null_mut());
    let hr = (*device.0).Activate(
        &IID_IAudioClient,
        CLSCTX_ALL,
        std::ptr::null_mut(),
        &mut client.0 as *mut _ as _,
    );
    if hr < 0 || client.0.is_null() {
        return None;
    }

    let format = WAVEFORMATEX {
        nChannels: consts::CHANNELS as _,
        nSamplesPerSec: consts::SAMPLE_RATE as _,
        wFormatTag: WAVE_FORMAT_EXTENSIBLE,
        wBitsPerSample: 32,
        nBlockAlign: consts::CHANNELS as u16 * 4,
        nAvgBytesPerSec: consts::CHANNELS as u32 * consts::SAMPLE_RATE as u32 * 4,
        cbSize: (std::mem::size_of::<WAVEFORMATEXTENSIBLE>() - std::mem::size_of::<WAVEFORMATEX>())
            as _,
    };

    const FRONT_LEFT: u32 = 0b0001;
    const FRONT_RIGHT: u32 = 0b0010;

    let format_extensible = WAVEFORMATEXTENSIBLE {
        Format: format,
        Samples: 4 * 8,
        dwChannelMask: FRONT_LEFT | FRONT_RIGHT,
        SubFormat: ksmedia::KSDATAFORMAT_SUBTYPE_IEEE_FLOAT,
    };

    // https://docs.microsoft.com/en-us/windows/win32/coreaudio/audclnt-streamflags-xxx-constants
    const AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM: u32 = 0x80000000;
    const AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY: u32 = 0x08000000;

    let dur = consts::BUFFER_FRAMES as f64 / (consts::SAMPLE_RATE as f64 * 1.0 / 10000000.0);
    let hr = (*client.0).Initialize(
        AUDCLNT_SHAREMODE_SHARED,
        AUDCLNT_STREAMFLAGS_EVENTCALLBACK
            | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM
            | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY,
        dur as _,
        0,
        &format_extensible as *const _ as _,
        std::ptr::null(),
    );
    let mut room = 0;
    let mut out: Com<IAudioRenderClient> = Com(std::ptr::null_mut());
    if hr < 0
        || (*client.0).GetBufferSize(&mut room) < 0
        || (*client.0).GetService(&IID_IAudioRenderClient, &mut out.0 as *mut _ as _) < 0
        || out.0.is_null()
        || (*client.0).SetEventHandle(event) < 0
        || (*client.0).Start() < 0
    {
        return None;
    }
    Some(Line { out, client, _device: device, room })
}

/// pixcs: plays until the loudspeaker is gone, for example because someone pulled out the headphones.
unsafe fn play(line: &Line, event: winapi::um::winnt::HANDLE, mixer: &mut crate::mixer::Mixer) {
    loop {
        // a device that has gone may never call again
        if WaitForSingleObject(event, 2000) != 0 {
            return;
        }
        let mut padding = 0;
        if (*line.client.0).GetCurrentPadding(&mut padding) < 0 {
            return;
        }
        let num_frames = line.room.saturating_sub(padding);
        if num_frames == 0 {
            continue;
        }
        let mut wasapi_buffer: *mut u8 = std::ptr::null_mut();
        if (*line.out.0).GetBuffer(num_frames, &mut wasapi_buffer) < 0 || wasapi_buffer.is_null() {
            return;
        }
        let buffer = std::slice::from_raw_parts_mut(
            wasapi_buffer as *mut f32,
            num_frames as usize * consts::CHANNELS as usize,
        );
        mixer.fill_audio_buffer(buffer, num_frames as _);
        (*line.out.0).ReleaseBuffer(num_frames, 0);
    }
}

unsafe fn audio_thread(mut mixer: crate::mixer::Mixer) {
    CoInitializeEx(std::ptr::null_mut(), COINIT_MULTITHREADED);
    let event = CreateEventA(std::ptr::null_mut(), FALSE, FALSE, std::ptr::null());
    if event.is_null() {
        return;
    }
    let mut silence = vec![0f32; consts::SAMPLE_RATE as usize * consts::CHANNELS as usize];
    loop {
        if let Some(line) = open(event) {
            play(&line, event, &mut mixer);
        }
        // without a loudspeaker time goes on, so that the sounds that were asked for do not pile up; then look for one again
        std::thread::sleep(std::time::Duration::from_secs(1));
        mixer.fill_audio_buffer(&mut silence, consts::SAMPLE_RATE as _);
    }
}

pub struct AudioContext {
    pub(crate) mixer_ctrl: crate::mixer::MixerControl,
}

impl AudioContext {
    pub fn new() -> AudioContext {
        use crate::mixer::Mixer;

        let (mixer_builder, mixer_ctrl) = Mixer::new();
        std::thread::spawn(move || unsafe {
            audio_thread(mixer_builder.build());
        });

        AudioContext { mixer_ctrl }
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
