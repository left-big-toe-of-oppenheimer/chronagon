use super::*;
use crate::sim::pipes::PipeMode;

#[test]
fn test_temporal_pipe_echo_and_bridge_toggle() {
    let mut sim = GameSim::new_seeded(42);
    sim.start_match();
    sim.players[0].selected_pipe_mode = PipeMode::EchoOne;
    sim.players[0].selected_unit = UnitKind::PulseSpark;
    sim.create_or_update_pipe(0, 0, 8);
    assert_eq!(sim.pipes.len(), 1);

    let initial_raised = sim.arena.bridges[0].raised;
    sim.dispatch_from_node(0, 0);
    assert_eq!(sim.cocoons.len(), 1);

    let idle = [PlayerInput::default(); 4];
    for _ in 0..660 {
        sim.step(1.0 / 60.0, &idle);
    }
    assert_eq!(sim.cocoons.len(), 0);
    assert_ne!(sim.arena.bridges[0].raised, initial_raised);
}

#[test]
fn test_day_growth_and_swift_striders_speed_unlock() {
    let mut sim = GameSim::new_seeded(42);
    sim.start_match();
    let day1_spd = sim.players[0].npc_speed_mult(1);
    let day4_spd = sim.players[0].npc_speed_mult(4);
    assert!(day4_spd > day1_spd + 0.2);

    sim.players[0].silk = 100.0;
    sim.apply_phone_command(PhoneCommand::UnlockAbility {
        player_id: 0,
        ability: AbilityId::SwiftStriders,
    });
    assert!(sim.players[0].abilities.has(AbilityId::SwiftStriders));
    assert!(sim.players[0].npc_speed_mult(1) > day1_spd + 0.4);
}

#[test]
fn test_ecs_autonomous_harvesters_acquire_silk() {
    let mut sim = GameSim::new_seeded(42);
    sim.start_match();
    assert_eq!(sim.players[0].harvester_count, 4);
    sim.players[0].silk = 0.0;

    let idle = [PlayerInput::default(); 4];
    for _ in 0..840 {
        sim.step(1.0 / 60.0, &idle);
    }
    assert!(
        sim.players[0].silk > 20.0,
        "Expected autonomous Harvesters to deliver Silk, got {:.1}",
        sim.players[0].silk
    );
}

#[test]
fn test_ecs_keyboard_rally_and_consumable_swarm_damage() {
    let mut sim = GameSim::new_seeded(42);
    sim.start_match();
    sim.players[0].x = 360.0;
    sim.players[0].y = 330.0;
    let mut inp = [PlayerInput::default(); 4];
    inp[0].link_pressed = true;
    sim.step(1.0 / 60.0, &inp);
    let rallied = sim
        .render_npcs()
        .iter()
        .filter(|n| n.owner == 0 && n.rallied)
        .count();
    assert!(rallied >= 1, "Expected keyboard rally to command nearby NPCs");

    let before_p1 = sim.players[0].npc_count;
    sim.players[1].x = 240.0;
    sim.players[1].y = 250.0;
    sim.players[1].abilities.consumables = vec![ConsumableKind::IronRain];
    let mut inp2 = [PlayerInput::default(); 4];
    inp2[1].throw_pressed = true;
    sim.step(1.0 / 60.0, &inp2);
    assert!(sim.players[0].npc_count < before_p1);
}

#[test]
fn test_phone_ability_tree_hidden_stockpile_and_keyboard_consumable() {
    let mut sim = GameSim::new_seeded(42);
    sim.start_match();
    sim.players[0].silk = 200.0;
    sim.create_or_update_pipe(0, 0, 4);

    sim.apply_phone_command(PhoneCommand::UnlockAbility {
        player_id: 0,
        ability: AbilityId::GildedConduits,
    });
    assert!(sim.players[0].abilities.has(AbilityId::GildedConduits));
    assert!(sim.pipes[0].gilded);

    sim.apply_phone_command(PhoneCommand::UnlockAbility {
        player_id: 0,
        ability: AbilityId::SkyLanternFireworks,
    });
    sim.players[0].abilities.lantern_stacks = 3;
    sim.apply_phone_command(PhoneCommand::UnleashLanterns { player_id: 0 });
    assert_eq!(sim.players[0].abilities.lantern_stacks, 0);
    let lanterns = sim
        .render_npcs()
        .iter()
        .filter(|u| u.role == UnitKind::SkyLantern)
        .count();
    assert_eq!(lanterns, 6);

    sim.players[0].abilities.consumables.clear();
    sim.apply_phone_command(PhoneCommand::BuyConsumable {
        player_id: 0,
        kind: ConsumableKind::WorldTremor,
    });
    assert_eq!(
        sim.players[0].abilities.consumables,
        vec![ConsumableKind::WorldTremor]
    );
    let mut inputs = [PlayerInput::default(); 4];
    inputs[0].throw_pressed = true;
    sim.step(1.0 / 60.0, &inputs);
    assert!(sim.players[0].abilities.consumables.is_empty());
    assert!(sim.vfx.screen_shake >= 15.0);
}

#[test]
fn test_civic_riot_and_collapse_thresholds() {
    let mut sim = GameSim::new_seeded(42);
    sim.start_match();
    sim.players[0].civic.democracy = 18.0;
    let idle = [PlayerInput::default(); 4];
    sim.step(1.0 / 60.0, &idle);
    assert!(sim.players[0].civic.in_riot);
    assert!(sim.players[0].civic.riot_misfire_chance() > 0.2);

    sim.players[0].civic.stability = 0.0;
    sim.step(1.0 / 60.0, &idle);
    assert!(sim.players[0].civic.collapsed);
    assert_eq!(sim.phase, MatchPhase::GameOver);
}

#[test]
fn test_greater_event_coop_resolution() {
    let mut sim = GameSim::new_seeded(42);
    sim.start_match();
    sim.greater_event = Some(GreaterEvent::new(GreaterEventKind::AbyssalBreach));
    let before_gci_p2 = sim.players[1].civic.good_realm;

    if let Some(ev) = &mut sim.greater_event {
        ev.add_contribution(0, 2.0);
        ev.add_contribution(1, 2.0);
    }
    let idle = [PlayerInput::default(); 4];
    sim.step(1.0 / 60.0, &idle);
    assert!(sim.greater_event.is_none());
    assert!(sim.players[1].civic.good_realm > before_gci_p2 + 10.0);
}

#[test]
fn test_high_tide_event_bridges_and_resolution() {
    let mut sim = GameSim::new_seeded(42);
    sim.start_match();
    sim.audio_queue.clear();

    sim.start_greater_event(GreaterEventKind::HighTide);
    assert!(sim.arena.bridges.iter().all(|b| !b.raised));
    assert!(sim.audio_queue.contains(&AudioCue::EventHighTide));

    sim.players[0].selected_pipe_mode = PipeMode::Live;
    sim.players[0].selected_unit = UnitKind::PulseSpark;
    sim.players[0].silk = 100.0;
    sim.create_or_update_pipe(0, 0, 8);
    sim.create_or_update_pipe(0, 0, 9);

    let before_stb = sim.players[0].civic.stability;
    let before_gci = sim.players[0].civic.good_realm;
    sim.audio_queue.clear();

    sim.dispatch_from_node(0, 0);
    let idle = [PlayerInput::default(); 4];
    for _ in 0..240 {
        sim.step(1.0 / 60.0, &idle);
    }

    assert!(sim.greater_event.is_none());
    assert!(sim.arena.bridges.iter().all(|b| b.raised));
    assert!(sim.audio_queue.contains(&AudioCue::EventProgressTick));
    assert!(sim.audio_queue.contains(&AudioCue::GreaterEventWin));
    assert!(sim.players[0].civic.stability > before_stb + 10.0);
    assert!(sim.players[0].civic.good_realm > before_gci + 12.0);
}

#[test]
fn test_golden_gust_speed_boost_and_completion() {
    let mut sim = GameSim::new_seeded(42);
    sim.start_match();
    sim.audio_queue.clear();

    sim.players[0].selected_pipe_mode = PipeMode::Live;
    sim.players[0].selected_unit = UnitKind::Courier;
    sim.players[0].silk = 200.0;
    sim.create_or_update_pipe(0, 0, 4);
    sim.dispatch_from_node(0, 0);

    let idle = [PlayerInput::default(); 4];
    sim.step(0.1, &idle);
    let read_courier_prog = |sim: &GameSim| {
        sim.ecs
            .query::<(&ecs::Role, &ecs::Task)>()
            .iter()
            .find_map(|(r, t)| match (r.0, t) {
                (UnitKind::Courier, ecs::Task::PipeTransit { progress, .. }) => Some(*progress),
                _ => None,
            })
            .expect("expected active Courier in PipeTransit")
    };
    let normal_prog = read_courier_prog(&sim);

    sim.start_greater_event(GreaterEventKind::GoldenGust);
    assert!(sim.audio_queue.contains(&AudioCue::EventGoldenGust));
    sim.step(0.1, &idle);
    let gust_delta = read_courier_prog(&sim) - normal_prog;
    assert!(
        (gust_delta / normal_prog - 1.4).abs() < 0.02,
        "Expected 1.4x courier speed during GoldenGust, got ratio {}",
        gust_delta / normal_prog
    );

    let before_hdi = sim.players[1].civic.hdi;
    for _ in 0..5 {
        sim.dispatch_from_node(0, 0);
    }
    for _ in 0..240 {
        sim.step(1.0 / 60.0, &idle);
    }
    assert!(sim.greater_event.is_none());
    assert!(sim.audio_queue.contains(&AudioCue::GreaterEventWin));
    assert!(sim.players[1].civic.hdi >= before_hdi + 6.0);
}

#[test]
fn test_belfry_omen_dem_drain_and_shrine_harmony() {
    let mut sim = GameSim::new_seeded(42);
    sim.start_match();
    sim.audio_queue.clear();

    sim.start_greater_event(GreaterEventKind::BelfryOmen);
    assert!(sim.audio_queue.contains(&AudioCue::EventBelfryOmen));

    let dem_before = sim.players[0].civic.democracy;
    let idle = [PlayerInput::default(); 4];
    sim.step(1.0, &idle);
    assert!(
        sim.players[0].civic.democracy < dem_before - 1.0,
        "Expected BelfryOmen to gently drain DEM"
    );

    sim.players[0].selected_pipe_mode = PipeMode::Live;
    sim.players[0].selected_unit = UnitKind::PulseSpark;
    sim.players[0].silk = 200.0;
    sim.create_or_update_pipe(0, 0, 4);
    for _ in 0..4 {
        sim.dispatch_from_node(0, 0);
    }
    let dem_mid = sim.players[1].civic.democracy;
    for _ in 0..240 {
        sim.step(1.0 / 60.0, &idle);
    }
    assert!(sim.greater_event.is_none());
    assert!(sim.audio_queue.contains(&AudioCue::EventProgressTick));
    assert!(sim.audio_queue.contains(&AudioCue::GreaterEventWin));
    assert!(sim.players[1].civic.democracy > dem_mid + 8.0);
}

#[test]
fn test_edge_triggered_audio_state_alerts() {
    let mut sim = GameSim::new_seeded(42);
    sim.start_match();
    sim.audio_queue.clear();
    let idle = [PlayerInput::default(); 4];

    sim.players[0].civic.democracy = 20.0;
    sim.step(1.0 / 60.0, &idle);
    assert_eq!(
        sim.audio_queue
            .iter()
            .filter(|&&c| c == AudioCue::RiotStarted)
            .count(),
        1
    );
    sim.audio_queue.clear();
    sim.step(1.0 / 60.0, &idle);
    assert_eq!(
        sim.audio_queue
            .iter()
            .filter(|&&c| c == AudioCue::RiotStarted)
            .count(),
        0
    );

    sim.players[0].civic.stability = 12.0;
    sim.step(1.0 / 60.0, &idle);
    assert_eq!(
        sim.audio_queue
            .iter()
            .filter(|&&c| c == AudioCue::StabilityCritical)
            .count(),
        1
    );
    sim.audio_queue.clear();
    sim.step(1.0 / 60.0, &idle);
    assert_eq!(
        sim.audio_queue
            .iter()
            .filter(|&&c| c == AudioCue::StabilityCritical)
            .count(),
        0
    );

    sim.players[1].civic.democracy = 82.0;
    sim.players[1].civic.hdi = 82.0;
    sim.players[1].civic.good_realm = 82.0;
    sim.players[1].civic.stability = 82.0;
    sim.step(1.0 / 60.0, &idle);
    assert_eq!(
        sim.audio_queue
            .iter()
            .filter(|&&c| c == AudioCue::AscensionNear)
            .count(),
        1
    );

    sim.audio_queue.clear();
    sim.players[0].civic.stability = 0.0;
    sim.step(1.0 / 60.0, &idle);
    assert_eq!(
        sim.audio_queue
            .iter()
            .filter(|&&c| c == AudioCue::PolityCollapsed)
            .count(),
        1
    );
}

#[test]
fn test_seeded_simulation_is_deterministic() {
    let mut a = GameSim::new_seeded(1337);
    let mut b = GameSim::new_seeded(1337);
    a.start_match();
    b.start_match();

    let idle = [PlayerInput::default(); 4];
    for _ in 0..300 {
        a.step(1.0 / 60.0, &idle);
        b.step(1.0 / 60.0, &idle);
    }

    assert!((a.players[0].silk - b.players[0].silk).abs() < 1e-5);
    assert!((a.players[1].silk - b.players[1].silk).abs() < 1e-5);
    assert_eq!(a.players[0].npc_count, b.players[0].npc_count);
    assert_eq!(a.epoch.beat_index, b.epoch.beat_index);
}
