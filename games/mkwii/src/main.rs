//! Mario Kart Wii (RMCE01) on the engine. Its addresses were found by comparing its
//! code with Super Mario Galaxy 2's and, for its controllers, Galaxy 1's (tools/find-like.py).

use sb4_host::{Code, Port};
use sb4_hw::GuestOs;

// The two addresses of game.cfg: the hooks os_save_context and os_init_context.
sb4_host::os_hooks!(save_context: orig_fn_801a1e38, init_context: orig_fn_801a201c);

// The Wii Remotes. Its KPAD is Galaxy 1's generation (August 2007): KPADRead, records of 132
// bytes; it sets no connect callback, and its channels are smaller (1336 bytes).
sb4_host::pad_hooks!(probe: orig_fn_801c08f0, get_info_async: orig_fn_801c0c04, control_motor: orig_fn_801c0e24);
sb4_host::speaker_hooks!(
    control: orig_fn_801c1790,
    is_enabled: orig_fn_801c174c,
    can_send: orig_fn_801c2f68,
    send: orig_fn_801c2fec,
    encode: orig_fn_801bd120,
);

unsafe extern "Rust" {
    safe fn orig_fn_801c0ab4(c: &mut sb4_host::Cpu);
}

#[unsafe(no_mangle)]
pub fn hle_wpad_get_data_format(c: &mut sb4_host::Cpu) {
    sb4_host::pad::get_data_format(c, |c| orig_fn_801c0ab4(c));
}

static PADS: sb4_host::pad::PadLibrary = sb4_host::pad::PadLibrary {
    kpad_channel0: 0x8034_1460,
    kpad_channel_size: 1336,
    connect_callback: sb4_host::pad::Callback::None,
    repeat: 0x4CC,
    status_size: 0x84,
    wpad_blocks: 0x8034_c5b0,
    extension_callback: 0x8A0,
    motor_enabled: Some(0x8038_28b4),
    remote_idle: Some(0x8038_284c),
    nunchuk: true,
    speaker: Some(sb4_host::pad::Speaker { volume: 0x8038_28b2 }),
    wheel: true,
};

/// The game's sounds: besides the streams, those the archive (sound/revo_kart.brsar) has for its
/// `PL_BGM` player, and the fanfare of the last lap.
static SOUNDS: sb4_host::sound::Nw4r = sb4_host::sound::Nw4r {
    stream: 0x8027_07c0,
    number: 0x90,
    volume: 0xa4,
    music: &[(0x1, 0x4), (0x54, 0x55), (0x74, 0x74)],
};

unsafe extern "Rust" {
    safe fn orig_fn_8008ee80(c: &mut sb4_host::Cpu);
}

/// `BasicSound::UpdateParam`, with the music or the effects volume in it.
#[unsafe(no_mangle)]
pub fn hle_sound_update(c: &mut sb4_host::Cpu) {
    SOUNDS.update(c, |c| orig_fn_8008ee80(c));
}

struct Game;

impl Port for Game {
    fn title(&self) -> &str {
        "Mario Kart Wii"
    }

    fn code(&self) -> Code {
        Code {
            game_id: sb4_code::GAME_ID,
            entry_point: sb4_code::ENTRY_POINT,
            functions: &sb4_code::FUNCTIONS,
            code: &sb4_code::CODE,
            noreturn: &sb4_code::NORETURN,
            idle: &sb4_code::IDLE,
            modules: &sb4_code::MODULE_TEXT,
            pokes: &sb4_code::MODULE_POKES,
            intro: &sb4_code::INTRO,
        }
    }

    fn guest_os(&self) -> GuestOs {
        // __OSDispatchInterrupt and the decrementer's callback.
        GuestOs { dispatch_interrupt: 0x801a_699c, decrementer_callback: 0x801a_09dc }
    }

    fn offers(&self) -> sb4_host::Offers {
        sb4_host::Offers { language: true, sound_classes: true, ..sb4_host::Offers::NONE }
    }

    fn commit(&self) -> Option<&'static str> {
        None
    }

    fn loads_modules(&self) -> bool {
        true
    }

    fn pads(&self) -> Option<&'static sb4_host::pad::PadLibrary> {
        Some(&PADS)
    }
}

fn main() -> std::process::ExitCode {
    sb4_host::run(&Game)
}
