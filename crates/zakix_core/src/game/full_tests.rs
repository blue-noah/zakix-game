//! Le regole dei mondi che ci sono solo nell'edizione completa.

use super::*;
use crate::geometry::Offset;
use crate::reference::Reference;

/// Una partita che comincia nel mondo dato.
fn game(worlds: &'static [World], seed: u32) -> Game {
    Game::new(Rules::default(), worlds, seed).unwrap()
}

fn grass(seed: u32) -> Game {
    game(&WORLDS[2..3], seed)
}

fn void(seed: u32) -> Game {
    game(&WORLDS[3..], seed)
}

#[test]
fn given_the_grass_then_the_tenant_waits_dashes_and_trembles_just_before() {
    let mut game = grass(3);
    let whole = i32::from(game.speed);
    for round in 0..3 {
        for step in 0..i32::from(CYCLE) {
            let now = i32::from(game.tenant().speed()) * 100 / whole;
            let (expected, trembles) = match step {
                0..45 => (17..=18, false),
                45..66 => (17..=18, true),
                _ => (199..=200, false),
            };
            assert!(expected.contains(&now), "giro {round}, passo {step}: {now}");
            assert_eq!(game.trembles(), trembles, "giro {round}, passo {step}");
            game.step(None);
        }
    }
}

#[test]
fn given_the_grass_then_it_bounces_on_the_walls_and_stays_inside() {
    for seed in 0..5 {
        let mut game = grass(seed);
        let mut bounces = 0;
        for _ in 0..5_000 {
            bounces += u32::from(game.step(None).has(Event::Bounced));
            for (normal, corner) in game.walls.normals().iter().zip(game.arena.points()) {
                let gap = normal.along(game.tenant.at - *corner) >> 14;
                assert!(gap >= i32::from(game.tenant.radius) - 2, "{game:?}");
            }
        }
        assert!(bounces > 10, "{bounces}");
    }
}

#[test]
fn given_a_very_fast_tenant_when_it_dashes_then_it_stays_under_the_top_speed() {
    let rules = Rules { tenant_speed: 5_000, ..Rules::default() };
    let mut game = Game::new(rules, &WORLDS[2..3], 1).unwrap();
    for _ in 0..WAIT {
        game.step(None);
    }

    assert_eq!(game.tenant().speed().unsigned_abs(), fraction(game.size(), rules.tenant_top_speed));
}

#[test]
fn given_a_new_slab_then_the_wait_starts_again() {
    let mut game = Game::new(Rules { goal: 1, ..Rules::default() }, &WORLDS[2..3], 2_027).unwrap();
    for _ in 0..50 {
        game.step(None);
    }
    let aside = Cut { from: Point::new(11_000, 0), dir: Dir::RIGHT.left() };
    game.step(Some(aside));
    assert!((0..4_000).any(|_| game.step(None).has(Event::NewWorld)));

    assert_eq!((game.clock, game.trembles()), (0, false));
}

#[test]
fn given_the_void_when_the_tenant_leaves_then_it_comes_back_from_the_other_end_and_turns_a_bit() {
    let (mut turns, mut lefts) = ([0; 6], 0);
    for seed in 0..20 {
        let mut game = void(seed);
        for _ in 0..3_000 {
            let (before, gates) = (*game.tenant(), game.gates().unwrap());

            let events = game.step(None);

            assert!(!events.has(Event::Bounced));
            if events.has(Event::Crossed) {
                // Rientra dove diceva il secondo anello.
                assert!(
                    (game.tenant().at() - gates.1).squared() <= 40,
                    "{} {before:?} {gates:?} {:?}",
                    (game.tenant().at() - gates.1).squared(),
                    game.tenant()
                );
                let cosine = f64::from(before.heading().cosine(game.tenant().heading())) / 16_384.0;
                let angle = cosine.acos().to_degrees();
                let kind = (0..6).find(|kind| (angle - f64::from(15 + kind * 5)).abs() < 0.2);
                turns[usize::try_from(kind.expect("uno dei sei angoli")).unwrap()] += 1;
                let side = Offset { x: game.tenant().heading().x(), y: game.tenant().heading().y() };
                lefts += i32::from(before.heading().aside(side).signum() > 0);
            } else {
                assert_eq!(before.heading(), game.tenant().heading());
            }
        }
    }
    assert!(turns.iter().all(|times| *times > 30), "{turns:?}");
    assert!(lefts > 100, "{lefts}");
}

#[test]
fn given_the_void_then_the_centre_never_leaves_and_it_never_goes_out_twice_in_a_row() {
    for seed in 0..10 {
        let mut game = void(seed);
        let mut player = Reference::new(FREE).unwrap();
        let (mut in_a_row, mut most) = (0, 0);
        for step in 0..10_000 {
            let events = game.step(player.cut());

            in_a_row = if events.has(Event::Crossed) { in_a_row + 1 } else { 0 };
            most = most.max(in_a_row);
            for (normal, corner) in game.walls.normals().iter().zip(game.arena.points()) {
                let gap = normal.along(game.tenant.at - *corner) >> 14;
                assert!(gap >= -3, "seme {seed}, passo {step}: {gap} {game:?}");
            }
        }
        assert!(most <= 2, "seme {seed}: {most}");
    }
}

#[test]
fn given_the_void_then_the_rings_are_on_the_way_and_elsewhere_there_are_none() {
    let game = void(9);
    let (exit, entry) = game.gates().unwrap();
    let (at, heading) = (game.tenant().at(), game.tenant().heading());

    assert!(Dir::toward(exit - at).0.cosine(heading) > 16_380);
    assert!(Dir::toward(entry - at).0.cosine(heading) < -16_380);
    assert_eq!(grass(9).gates(), None);
    assert!(!game.trembles());
}

#[test]
fn given_little_room_in_the_void_then_the_tenant_does_not_shrink_near_the_edge() {
    let mut game = void(1);
    let radius = game.tenant().radius();
    game.tenant.at = Point::new(0, 15_900);

    game.settle(game.arena.measure(&game.walls));

    assert_eq!(game.tenant().radius(), radius);
}

#[test]
fn given_every_world_when_playing_then_they_come_in_order_and_start_again() {
    let mut game = game(WORLDS, 11);
    let mut player = Reference::new(FREE).unwrap();
    let mut met = std::vec![0];
    for _ in 0..40_000 {
        if game.step(player.cut()).has(Event::NewWorld) {
            met.push(game.world_index());
        }
    }
    assert!(met.len() > 5, "{met:?}");
    for (count, world) in met.iter().enumerate() {
        assert_eq!(*world, count % 4);
    }
}
