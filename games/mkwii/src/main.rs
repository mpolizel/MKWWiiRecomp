//! Mario Kart Wii (RMCE01) on the engine. Its addresses were found by comparing its
//! code with Super Mario Galaxy 2's and, for its controllers, Galaxy 1's (tools/find-like.py).

use sb4_host::{Code, Port};
use sb4_hw::GuestOs;

// The two addresses of game.cfg: the hooks os_save_context and os_init_context.
sb4_host::os_hooks!(save_context: orig_fn_801a1e38, init_context: orig_fn_801a201c);

// The Wii Remotes. Its KPAD is Galaxy 1's generation (August 2007): KPADRead, records of 132
// bytes; it sets no connect callback, and its channels are smaller (1336 bytes).
sb4_host::pad_hooks!(probe: orig_fn_801c08f0, get_info_async: orig_fn_801c0c04, control_motor: orig_fn_801c0e24);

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
    speaker: None,
    wheel: true,
};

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
