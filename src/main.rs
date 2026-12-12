mod audio;
mod input;
mod net;
mod render;
mod sim;

use audio::AudioEngine;
use input::InputManager;
use net::{NetBridge, PHONE_PORT};
use render::Renderer;
use sdl3::event::Event;
use sdl3::keyboard::Keycode;
use sim::{GameSim, MatchPhase, PhoneCommand};
use std::time::{Duration, Instant};

fn main() -> Result<(), String> {
    let sdl = sdl3::init().map_err(|e| e.to_string())?;
    let video = sdl.video().map_err(|e| e.to_string())?;
    let audio_sub = sdl.audio().ok();
    let audio = AudioEngine::new(audio_sub);

    let window = video
        .window("CHRONAGON — Chronos + Agon", 1280, 720)
        .position_centered()
        .resizable()
        .build()
        .map_err(|e| e.to_string())?;

    let mut canvas = window.into_canvas();
    let _ = canvas.set_logical_size(
        1920,
        1080,
        sdl3::sys::render::SDL_RendererLogicalPresentation::LETTERBOX,
    );

    let tc = canvas.texture_creator();
    let mut renderer = Renderer::new(&tc)?;
    let mut input = InputManager::new();
    let net = NetBridge::start();
    let mut sim = GameSim::new();

    println!("====================================================");
    println!("  CHRONAGON — Linux Multi-Keyboard + Phone Arena");
    println!("  Phone Companion Server: http://{}:{}", net.local_ip, PHONE_PORT);
    for (i, qr) in net.qr_codes.iter().enumerate() {
        println!("    Player {} Phone / Remote Laptop URL: {}", i + 1, qr.url);
    }
    println!("  Input Status: {}", input.evdev_status);
    for (i, slot) in input.evdev_slots.iter().enumerate() {
        println!("    Player {} Keyboard: {} ({})", i + 1, slot.name, slot.phys);
    }
    println!("====================================================");

    let mut event_pump = sdl.event_pump().map_err(|e| e.to_string())?;
    let mut last_tick = Instant::now();
    let mut net_pub_accum = 0.0_f32;
    let fixed_dt = 1.0_f32 / 60.0;
    let mut accum = 0.0_f32;

    'running: loop {
        let now = Instant::now();
        let frame_dt = (now - last_tick).as_secs_f32().min(0.05);
        last_tick = now;
        accum += frame_dt;
        net_pub_accum += frame_dt;

        input.begin_frame();

        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. } => break 'running,
                Event::KeyDown {
                    keycode: Some(code),
                    repeat,
                    ..
                } => {
                    if !repeat {
                        match code {
                            Keycode::Escape => {
                                if renderer.show_qr_overlay {
                                    renderer.show_qr_overlay = false;
                                } else if sim.phase == MatchPhase::Playing {
                                    sim.phase = MatchPhase::Lobby;
                                } else {
                                    break 'running;
                                }
                            }
                            Keycode::F1 => {
                                renderer.show_qr_overlay = !renderer.show_qr_overlay;
                            }
                            Keycode::F2 => {
                                if !input.evdev_slots.is_empty() {
                                    input.split_mode = !input.split_mode;
                                    input.evdev_status = if input.split_mode {
                                        "SPLIT-KB MODE ACTIVE (F2 TOGGLE)".into()
                                    } else {
                                        format!(
                                            "EVDEV MULTI-KB ACTIVE ({} KEYBOARDS)",
                                            input.evdev_slots.len()
                                        )
                                    };
                                }
                            }
                            Keycode::F3 => {
                                input.scan_evdev();
                                println!("Rescanned keyboards: {}", input.evdev_status);
                            }
                            Keycode::F11 => {
                                let is_off = canvas.window().fullscreen_state()
                                    == sdl3::video::FullscreenType::Off;
                                let _ = canvas.window_mut().set_fullscreen(is_off);
                            }
                            Keycode::_1 if sim.phase == MatchPhase::Lobby => {
                                sim.toggle_player_active(0);
                            }
                            Keycode::_2 if sim.phase == MatchPhase::Lobby => {
                                sim.toggle_player_active(1);
                            }
                            Keycode::_3 if sim.phase == MatchPhase::Lobby => {
                                sim.toggle_player_active(2);
                            }
                            Keycode::_4 if sim.phase == MatchPhase::Lobby => {
                                sim.toggle_player_active(3);
                            }
                            Keycode::Return | Keycode::Space => {
                                if sim.phase == MatchPhase::Lobby {
                                    sim.start_match();
                                    continue;
                                } else if sim.phase == MatchPhase::GameOver {
                                    sim.phase = MatchPhase::Lobby;
                                    continue;
                                }
                            }
                            _ => {}
                        }
                    }
                    input.on_sdl_key_down(code, repeat);
                }
                Event::KeyUp {
                    keycode: Some(code),
                    ..
                } => {
                    input.on_sdl_key_up(code);
                }
                _ => {}
            }
        }

        // Sync phone connections & drain incoming phone commands
        let connected = net.connected_phones();
        for i in 0..4 {
            sim.set_phone_connected(i, connected[i]);
        }
        for cmd in net.drain_commands() {
            match cmd {
                PhoneCommand::KeyState {
                    player_id,
                    up,
                    down,
                    left,
                    right,
                } => input.apply_remote_key_state(player_id, up, down, left, right),
                PhoneCommand::KeyAction { player_id, action } => {
                    input.apply_remote_action(player_id, action);
                }
                other => sim.apply_phone_command(other),
            }
        }

        // Sample player keyboard inputs & step simulation at fixed 60 Hz
        let player_inputs = input.sample_players();
        let mut consumed_edges = false;
        while accum >= fixed_dt {
            let step_inputs = if !consumed_edges {
                consumed_edges = true;
                player_inputs
            } else {
                // Clear edge-triggered button presses on extra substeps, keep continuous movement
                let mut hold_only = player_inputs;
                for pi in &mut hold_only {
                    pi.link_pressed = false;
                    pi.dispatch_pressed = false;
                    pi.cycle_pipe_pressed = false;
                    pi.cycle_unit_pressed = false;
                    pi.throw_pressed = false;
                }
                hold_only
            };
            sim.step(fixed_dt, &step_inputs);
            accum -= fixed_dt;
        }

        // Drain procedural audio cues
        for cue in sim.audio_queue.drain(..) {
            audio.play(cue);
        }

        // Publish updated views to Phone Companions ~8x/sec
        if net_pub_accum >= 0.12 {
            net_pub_accum = 0.0;
            let views = [
                sim.phone_view(0),
                sim.phone_view(1),
                sim.phone_view(2),
                sim.phone_view(3),
            ];
            net.publish_views(views);
        }

        // Render frame
        renderer.render(&mut canvas, &sim, &input, &net, frame_dt);
        canvas.present();
        input.end_frame();

        std::thread::sleep(Duration::from_millis(4));
    }

    Ok(())
}
