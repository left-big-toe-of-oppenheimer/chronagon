use crate::sim::{PlayerInput, RemoteAction};
use evdev::{Device, EventSummary, KeyCode};
use sdl3::keyboard::Keycode as SdlKey;
use std::collections::HashSet;
use std::fs;
use std::os::unix::io::AsRawFd;

#[derive(Debug, Clone, Copy, Default)]
pub struct RemoteInputState {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub link_pressed: bool,
    pub dispatch_pressed: bool,
    pub cycle_pipe_pressed: bool,
    pub cycle_unit_pressed: bool,
    pub throw_pressed: bool,
}

impl RemoteInputState {
    fn clear_edges(&mut self) {
        self.link_pressed = false;
        self.dispatch_pressed = false;
        self.cycle_pipe_pressed = false;
        self.cycle_unit_pressed = false;
        self.throw_pressed = false;
    }

    fn merge_into(&self, dst: &mut PlayerInput) {
        if self.left {
            dst.move_x -= 1.0;
        }
        if self.right {
            dst.move_x += 1.0;
        }
        if self.up {
            dst.move_y -= 1.0;
        }
        if self.down {
            dst.move_y += 1.0;
        }
        dst.move_x = dst.move_x.clamp(-1.0, 1.0);
        dst.move_y = dst.move_y.clamp(-1.0, 1.0);
        dst.link_pressed |= self.link_pressed;
        dst.dispatch_pressed |= self.dispatch_pressed;
        dst.cycle_pipe_pressed |= self.cycle_pipe_pressed;
        dst.cycle_unit_pressed |= self.cycle_unit_pressed;
        dst.throw_pressed |= self.throw_pressed;
    }
}

pub struct KeyboardSlot {
    pub name: String,
    pub phys: String,
    pub device: Device,
    pub held: HashSet<KeyCode>,
    pub just_pressed: HashSet<KeyCode>,
}

pub struct InputManager {
    pub evdev_slots: Vec<KeyboardSlot>,
    pub split_mode: bool,
    pub keyd_active: bool,
    pub evdev_status: String,
    pub remote: [RemoteInputState; 4],
    sdl_held: HashSet<SdlKey>,
    sdl_just_pressed: HashSet<SdlKey>,
}

fn detect_keyd_virtual_keyboard() -> bool {
    fs::read_to_string("/proc/bus/input/devices")
        .map(|txt| txt.to_ascii_lowercase().contains("keyd virtual keyboard"))
        .unwrap_or(false)
}

impl InputManager {
    pub fn new() -> Self {
        let mut mgr = Self {
            evdev_slots: Vec::new(),
            split_mode: true,
            keyd_active: false,
            evdev_status: String::new(),
            remote: [RemoteInputState::default(); 4],
            sdl_held: HashSet::new(),
            sdl_just_pressed: HashSet::new(),
        };
        mgr.scan_evdev();
        mgr
    }

    pub fn scan_evdev(&mut self) {
        self.evdev_slots.clear();
        self.keyd_active = detect_keyd_virtual_keyboard();

        let mut seen_phys: HashSet<String> = HashSet::new();
        let mut candidates: Vec<(String, String, Device)> = Vec::new();

        for (path, dev) in evdev::enumerate() {
            let name = dev.name().unwrap_or("Linux Keyboard").to_string();
            let name_lc = name.to_ascii_lowercase();
            let phys = dev.physical_path().unwrap_or("").to_string();

            // Skip virtual/remapper keyboards (e.g. keyd, uinput, xtest) which merge physical keyboards!
            if name_lc.contains("virtual")
                || name_lc.contains("keyd")
                || name_lc.contains("consumer control")
                || name_lc.contains("system control")
                || phys.is_empty()
            {
                continue;
            }

            // Require a full alpha + WASD + Space + Enter keyboard
            let is_kb = dev
                .supported_keys()
                .map(|keys| {
                    keys.contains(KeyCode::KEY_W)
                        && keys.contains(KeyCode::KEY_A)
                        && keys.contains(KeyCode::KEY_S)
                        && keys.contains(KeyCode::KEY_D)
                        && keys.contains(KeyCode::KEY_SPACE)
                        && keys.contains(KeyCode::KEY_ENTER)
                })
                .unwrap_or(false);
            if !is_kb {
                continue;
            }

            // Deduplicate by physical USB/PS2 port path
            if !seen_phys.insert(phys.clone()) {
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

            let path_str = path.to_string_lossy().to_string();
            candidates.push((path_str, format!("{} [{}]", name, phys), dev));
        }

        // Stable ordering by /dev/input/event path so P1/P2 assignment stays consistent
        candidates.sort_by(|a, b| a.0.cmp(&b.0));

        for (_path, _desc, dev) in candidates.into_iter().take(4) {
            let name = dev.name().unwrap_or("Linux Keyboard").to_string();
            let phys = dev.physical_path().unwrap_or("").to_string();
            self.evdev_slots.push(KeyboardSlot {
                name,
                phys,
                device: dev,
                held: HashSet::new(),
                just_pressed: HashSet::new(),
            });
        }

        let found = self.evdev_slots.len();
        if self.keyd_active && found > 0 {
            // keyd holds EVIOCGRAB on physical keyboards, blocking raw evdev reads!
            self.split_mode = true;
            self.evdev_status =
                "KEYD IS GRABBING KEYBOARDS! LAUNCH VIA ./play.sh FOR TRUE MULTI-KB".into();
        } else if self.keyd_active && found == 0 {
            self.split_mode = true;
            self.evdev_status =
                "NO EVDEV ACCESS + KEYD ACTIVE -> RUN ./play.sh FOR TRUE MULTI-KB".into();
        } else if found >= 2 {
            self.split_mode = false;
            self.evdev_status = format!("EVDEV MULTI-KB ACTIVE ({} PHYSICAL KEYBOARDS)", found);
        } else if found == 1 {
            self.split_mode = true;
            self.evdev_status = "1 EVDEV KB FOUND -> SPLIT-KB MODE (F2 TOGGLE, F3 RESCAN)".into();
        } else {
            self.split_mode = true;
            self.evdev_status = "NO EVDEV ACCESS -> RUN ./play.sh (OR ADD USER TO 'input' GROUP)".into();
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

    pub fn apply_remote_key_state(
        &mut self,
        player_id: usize,
        up: bool,
        down: bool,
        left: bool,
        right: bool,
    ) {
        if player_id < 4 {
            self.remote[player_id].up = up;
            self.remote[player_id].down = down;
            self.remote[player_id].left = left;
            self.remote[player_id].right = right;
        }
    }

    pub fn apply_remote_action(&mut self, player_id: usize, action: RemoteAction) {
        if player_id >= 4 {
            return;
        }
        let r = &mut self.remote[player_id];
        match action {
            RemoteAction::Link => r.link_pressed = true,
            RemoteAction::Dispatch => r.dispatch_pressed = true,
            RemoteAction::CyclePipe => r.cycle_pipe_pressed = true,
            RemoteAction::CycleUnit => r.cycle_unit_pressed = true,
            RemoteAction::ThrowConsumable => r.throw_pressed = true,
        }
    }

    pub fn end_frame(&mut self) {
        self.sdl_just_pressed.clear();
        for r in &mut self.remote {
            r.clear_edges();
        }
    }

    pub fn sample_players(&self) -> [PlayerInput; 4] {
        let mut out = [PlayerInput::default(); 4];

        if !self.split_mode && !self.evdev_slots.is_empty() {
            // True multi-keyboard: each physical keyboard controls its own player with WASD/Arrows!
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
        } else {
            // Split-keyboard fallback on 1 keyboard (P1: WASD + Space/R/Q/E/C, P2: Arrows + Enter/./N/M/RShift)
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
        }

        // Merge remote laptop/browser keyboard abstraction layer for all 4 player slots!
        for i in 0..4 {
            self.remote[i].merge_into(&mut out[i]);
        }

        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_remote_laptop_keyboard_independent_from_local() {
        let mut mgr = InputManager {
            evdev_slots: Vec::new(),
            split_mode: true,
            keyd_active: false,
            evdev_status: String::new(),
            remote: [RemoteInputState::default(); 4],
            sdl_held: HashSet::new(),
            sdl_just_pressed: HashSet::new(),
        };

        // Laptop 1 (local SDL) holds W + presses Space for Player 1
        mgr.on_sdl_key_down(SdlKey::W, false);
        mgr.on_sdl_key_down(SdlKey::Space, false);

        // Laptop 2 (remote WebSocket over Wi-Fi/USB-Ethernet/BT PAN) holds D + presses Dispatch for Player 2
        mgr.apply_remote_key_state(1, false, false, false, true);
        mgr.apply_remote_action(1, RemoteAction::Dispatch);

        let sampled = mgr.sample_players();
        assert_eq!(sampled[0].move_y, -1.0);
        assert!(sampled[0].link_pressed);
        assert!(!sampled[0].dispatch_pressed);

        assert_eq!(sampled[1].move_x, 1.0);
        assert!(sampled[1].dispatch_pressed);
        assert!(!sampled[1].link_pressed);

        // End of frame clears edge triggers but keeps held movement
        mgr.end_frame();
        let next = mgr.sample_players();
        assert_eq!(next[1].move_x, 1.0);
        assert!(!next[1].dispatch_pressed);
    }
}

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
