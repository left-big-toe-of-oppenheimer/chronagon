use crate::sim::PlayerInput;
use evdev::{Device, EventSummary, KeyCode};
use sdl3::keyboard::Keycode as SdlKey;
use std::collections::HashSet;
use std::os::unix::io::AsRawFd;

pub struct KeyboardSlot {
    pub name: String,
    pub device: Device,
    pub held: HashSet<KeyCode>,
    pub just_pressed: HashSet<KeyCode>,
}

pub struct InputManager {
    pub evdev_slots: Vec<KeyboardSlot>,
    pub split_mode: bool,
    pub evdev_status: String,
    sdl_held: HashSet<SdlKey>,
    sdl_just_pressed: HashSet<SdlKey>,
}

impl InputManager {
    pub fn new() -> Self {
        let mut mgr = Self {
            evdev_slots: Vec::new(),
            split_mode: true,
            evdev_status: String::new(),
            sdl_held: HashSet::new(),
            sdl_just_pressed: HashSet::new(),
        };
        mgr.scan_evdev();
        mgr
    }

    pub fn scan_evdev(&mut self) {
        self.evdev_slots.clear();
        let mut found = 0usize;
        for (_path, dev) in evdev::enumerate() {
            let is_kb = dev
                .supported_keys()
                .map(|keys| {
                    keys.contains(KeyCode::KEY_A)
                        && keys.contains(KeyCode::KEY_SPACE)
                        && keys.contains(KeyCode::KEY_ENTER)
                })
                .unwrap_or(false);
            if !is_kb {
                continue;
            }
            // Set non-blocking mode on raw fd
            let fd = dev.as_raw_fd();
            unsafe {
                let flags = libc_fcntl_getfl(fd);
                if flags >= 0 {
                    libc_fcntl_setfl(fd, flags | O_NONBLOCK);
                }
            }
            let name = dev.name().unwrap_or("Linux Keyboard").to_string();
            self.evdev_slots.push(KeyboardSlot {
                name,
                device: dev,
                held: HashSet::new(),
                just_pressed: HashSet::new(),
            });
            found += 1;
            if found >= 4 {
                break;
            }
        }

        if found >= 2 {
            self.split_mode = false;
            self.evdev_status = format!("EVDEV MULTI-KB ACTIVE ({} KEYBOARDS)", found);
        } else if found == 1 {
            self.split_mode = true;
            self.evdev_status = "1 EVDEV KB FOUND -> SPLIT-KB MODE (F2 TOGGLE)".into();
        } else {
            self.split_mode = true;
            self.evdev_status = "SPLIT-KB MODE (ADD USER TO 'input' GROUP FOR MULTI-KB)".into();
        }
    }

    pub fn on_sdl_key_down(&mut self, key: SdlKey, repeat: bool) {
        if !repeat {
            self.sdl_just_pressed.insert(key);
        }
        self.sdl_held.insert(key);
    }

    pub fn on_sdl_key_up(&mut self, key: SdlKey) {
        self.sdl_held.remove(&key);
    }

    pub fn begin_frame(&mut self) {
        // Poll all evdev devices non-blockingly
        for slot in &mut self.evdev_slots {
            slot.just_pressed.clear();
            if let Ok(events) = slot.device.fetch_events() {
                for ev in events {
                    if let EventSummary::Key(_, code, val) = ev.destructure() {
                        if val == 1 {
                            slot.held.insert(code);
                            slot.just_pressed.insert(code);
                        } else if val == 0 {
                            slot.held.remove(&code);
                        }
                    }
                }
            }
        }
    }

    pub fn end_frame(&mut self) {
        self.sdl_just_pressed.clear();
    }

    pub fn sample_players(&self) -> [PlayerInput; 4] {
        let mut out = [PlayerInput::default(); 4];

        if !self.split_mode && !self.evdev_slots.is_empty() {
            // True multi-keyboard: each physical keyboard controls its own player!
            for (i, slot) in self.evdev_slots.iter().enumerate().take(4) {
                let mut inp = PlayerInput::default();
                if slot.held.contains(&KeyCode::KEY_A) || slot.held.contains(&KeyCode::KEY_LEFT) {
                    inp.move_x -= 1.0;
                }
                if slot.held.contains(&KeyCode::KEY_D) || slot.held.contains(&KeyCode::KEY_RIGHT) {
                    inp.move_x += 1.0;
                }
                if slot.held.contains(&KeyCode::KEY_W) || slot.held.contains(&KeyCode::KEY_UP) {
                    inp.move_y -= 1.0;
                }
                if slot.held.contains(&KeyCode::KEY_S) || slot.held.contains(&KeyCode::KEY_DOWN) {
                    inp.move_y += 1.0;
                }
                inp.link_pressed = slot.just_pressed.contains(&KeyCode::KEY_SPACE)
                    || slot.just_pressed.contains(&KeyCode::KEY_ENTER);
                inp.dispatch_pressed = slot.just_pressed.contains(&KeyCode::KEY_R)
                    || slot.just_pressed.contains(&KeyCode::KEY_F);
                inp.cycle_pipe_pressed = slot.just_pressed.contains(&KeyCode::KEY_Q);
                inp.cycle_unit_pressed = slot.just_pressed.contains(&KeyCode::KEY_E);
                inp.throw_pressed = slot.just_pressed.contains(&KeyCode::KEY_C)
                    || slot.just_pressed.contains(&KeyCode::KEY_LEFTSHIFT)
                    || slot.just_pressed.contains(&KeyCode::KEY_RIGHTSHIFT);
                out[i] = inp;
            }
            return out;
        }

        // Split-keyboard fallback on 1 keyboard (P1: WASD + Space/R/Q/E/C, P2: Arrows + Enter/Slash/N/M/RShift)
        {
            let p1 = &mut out[0];
            if self.sdl_held.contains(&SdlKey::A) {
                p1.move_x -= 1.0;
            }
            if self.sdl_held.contains(&SdlKey::D) {
                p1.move_x += 1.0;
            }
            if self.sdl_held.contains(&SdlKey::W) {
                p1.move_y -= 1.0;
            }
            if self.sdl_held.contains(&SdlKey::S) {
                p1.move_y += 1.0;
            }
            p1.link_pressed = self.sdl_just_pressed.contains(&SdlKey::Space);
            p1.dispatch_pressed =
                self.sdl_just_pressed.contains(&SdlKey::R) || self.sdl_just_pressed.contains(&SdlKey::F);
            p1.cycle_pipe_pressed = self.sdl_just_pressed.contains(&SdlKey::Q);
            p1.cycle_unit_pressed = self.sdl_just_pressed.contains(&SdlKey::E);
            p1.throw_pressed = self.sdl_just_pressed.contains(&SdlKey::C);
        }
        {
            let p2 = &mut out[1];
            if self.sdl_held.contains(&SdlKey::Left) {
                p2.move_x -= 1.0;
            }
            if self.sdl_held.contains(&SdlKey::Right) {
                p2.move_x += 1.0;
            }
            if self.sdl_held.contains(&SdlKey::Up) {
                p2.move_y -= 1.0;
            }
            if self.sdl_held.contains(&SdlKey::Down) {
                p2.move_y += 1.0;
            }
            p2.link_pressed = self.sdl_just_pressed.contains(&SdlKey::Return);
            p2.dispatch_pressed =
                self.sdl_just_pressed.contains(&SdlKey::Slash) || self.sdl_just_pressed.contains(&SdlKey::Period);
            p2.cycle_pipe_pressed = self.sdl_just_pressed.contains(&SdlKey::N);
            p2.cycle_unit_pressed = self.sdl_just_pressed.contains(&SdlKey::M);
            p2.throw_pressed =
                self.sdl_just_pressed.contains(&SdlKey::RShift) || self.sdl_just_pressed.contains(&SdlKey::Comma);
        }

        out
    }
}

// Tiny POSIX fcntl externs so we don't need an extra crate just for O_NONBLOCK
const F_GETFL: i32 = 3;
const F_SETFL: i32 = 4;
const O_NONBLOCK: i32 = 2048;

unsafe extern "C" {
    fn fcntl(fd: i32, cmd: i32, ...) -> i32;
}

unsafe fn libc_fcntl_getfl(fd: i32) -> i32 {
    unsafe { fcntl(fd, F_GETFL) }
}

unsafe fn libc_fcntl_setfl(fd: i32, flags: i32) -> i32 {
    unsafe { fcntl(fd, F_SETFL, flags) }
}
