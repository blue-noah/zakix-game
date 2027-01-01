use super::*;
use crate::reference::Reference;

fn game(seed: u32) -> Game {
    Game::new(Rules::default(), FREE, seed).unwrap()
}

/// Un taglio verticale all'ascissa data.
fn upright(x: i16) -> Cut {
    Cut { from: Point::new(x, 0), dir: Dir::RIGHT.left() }
}

/// Fa correre la lama fino in fondo, con l'inquilino fermo dov'è.
fn finish(game: &mut Game) -> Events {
    let finished = |game: &mut Game| {
        let events = game.step(None);
        game.blade.is_none().then_some(events)
    };
    (0..200).find_map(|_| finished(game)).expect("la lama arriva")
}

/// Mette l'inquilino in un punto, e ce lo tiene.
fn pin(game: &mut Game, x: i16, y: i16) {
    game.tenant.at = Point::new(x, y);
    let radius = game.tenant.radius;
    game.tenant.settle(&game.arena, &game.walls, radius, 0);
}

#[test]
fn given_rules_that_do_not_hold_or_no_worlds_when_starting_then_there_is_no_game() {
    let broken = Rules { blade_speed: 0, ..Rules::default() };

    assert_eq!(Game::new(broken, FREE, 1).unwrap_err(), RulesError::BladeSpeed);
    assert_eq!(Game::new(Rules::default(), &[], 1).unwrap_err(), RulesError::Worlds);
}

#[test]
fn given_a_new_game_then_the_first_world_is_whole_and_the_tenant_moves_from_its_middle() {
    let game = game(1);

    assert_eq!((game.arena().sides(), game.world_index(), game.zoom()), (6, 0, 0));
    assert_eq!((game.depth(), game.finished(), game.rules()), (0, 0, &Rules::default()));
    assert_eq!(game.world(), &FREE[0]);
    assert_eq!(game.tenant().at(), Point::ORIGIN);
    assert!(game.blade().is_none() && game.slice().is_none());
    // 0,062 e 0,62 / 60 della taglia.
    let size = f64::from(game.size());
    assert!((f64::from(game.tenant().radius()) - size * 0.062).abs() < 1.5);
    assert!((f64::from(game.tenant().speed()) - size * 0.62 / 60.0).abs() < 1.5);
}

#[test]
fn given_different_seeds_then_slab_grain_and_heading_differ() {
    let (one, two) = (game(1), game(2));

    assert_ne!(one.arena(), two.arena());
    assert_ne!(one.grain(), two.grain());
    assert_ne!(one.tenant().heading(), two.tenant().heading());
    let mut quarters = [0_u8; 4];
    for seed in 0..80 {
        let heading = game(seed).tenant().heading();
        quarters[usize::from(heading.x() > 0) * 2 + usize::from(heading.y() > 0)] += 1;
    }
    assert!(quarters.iter().all(|games| *games > 9), "{quarters:?}");
}

#[test]
fn given_the_grain_then_it_is_nine_tenths_of_a_radian_from_the_first_corner() {
    for seed in 0..20 {
        let game = game(seed);
        let (corner, _) = Dir::toward(game.arena().points()[0] - game.arena().middle());

        assert!(f64::from(corner.cosine(game.grain())) / 16_384.0 - 0.9_f64.cos() < 0.01);
    }
}

#[test]
fn given_a_cut_that_misses_or_is_too_short_when_asked_then_it_is_refused() {
    let mut game = game(3);
    let right = game.arena().points().iter().map(|corner| corner.x()).max().unwrap();

    for x in [right + 1, right - 30] {
        let events = game.step(Some(upright(x)));
        assert!(events.has(Event::Refused) && !events.has(Event::Launched), "a {x}");
        assert!(game.blade().is_none());
    }
    assert!(game.step(Some(upright(right - 9_000))).has(Event::Launched));
}

#[test]
fn given_the_shortest_cut_then_only_what_is_shorter_is_refused() {
    let (diagonal, _) = Dir::toward(Offset { x: 1, y: 1 });
    let mut game = game(3);
    game.replace(Polygon::regular(4, diagonal, Dir::RIGHT.left()));
    let corner = game.arena().points()[0];
    // Di traverso in un angolo retto, il taglio è lungo il doppio della distanza dall'angolo.
    let length = |cut: Cut| length(&game.split(cut).unwrap(), cut.dir);
    let across = |inside: i16| Cut { from: corner + diagonal.times(-inside), dir: diagonal.left() };
    let shortest = fraction(game.size(), 8_520);

    assert!(game.split(across(shortest.cast_signed() / 2 - 3)).is_none());
    assert!((shortest..shortest + 12).contains(&length(across(shortest.cast_signed() / 2 + 3))));
}

#[test]
fn given_a_running_blade_when_asking_another_cut_then_nothing_changes() {
    let mut game = game(3);
    game.step(Some(upright(6_000)));
    let blade = *game.blade().unwrap();

    let events = game.step(Some(upright(-9_000)));

    assert!(!events.has(Event::Launched) && !events.has(Event::Refused));
    assert_eq!(game.blade().unwrap().to(), blade.to());
}

#[test]
fn given_a_blade_across_the_tenant_when_it_arrives_then_it_breaks_and_the_arena_stays() {
    let mut game = game(3);
    pin(&mut game, 0, 0);
    let arena = *game.arena();
    game.step(Some(upright(100)));

    let events = finish(&mut game);

    assert!(events.has(Event::Broken) && !events.has(Event::Cut));
    assert_eq!((game.arena(), game.slice()), (&arena, None));
}

#[test]
fn given_a_cut_when_the_blade_arrives_then_the_piece_without_the_tenant_falls_and_the_other_grows() {
    for (x, tenant) in [(3_000, -8_000), (-3_000, 8_000)] {
        let mut game = game(3);
        pin(&mut game, tenant, 0);
        let before = *game.arena();
        game.step(Some(upright(x)));

        let events = finish(&mut game);

        assert!(events.has(Event::Cut) && !events.has(Event::NewWorld) && !events.has(Event::Broken));
        let slice = game.slice().unwrap();
        assert!(slice.piece.points().iter().all(|corner| (corner.x() - x).signum() != tenant.signum()));
        assert_eq!(game.tenant().at(), slice.fit.apply(Point::new(tenant, 0)));
        assert!(before.double_area() > slice.piece.double_area());
        assert!(
            game.arena().points().iter().any(|corner| corner.y().abs() > 16_000 || corner.x().abs() > 16_000)
        );
        assert!(game.zoom() > 0 && game.blade().is_none());
    }
}

#[test]
fn given_half_the_arena_cut_then_the_zoom_is_about_the_square_root_of_two() {
    let mut game = game(3);
    pin(&mut game, -9_000, 0);
    let before = game.size();
    game.step(Some(upright(0)));

    finish(&mut game);

    // log₂ √2 = 0,5, cioè 128; la metà di un esagono però è schiacciata, e può contare il cerchio inscritto.
    assert!((120..=150).contains(&game.zoom()), "{}", game.zoom());
    assert_eq!(game.depth(), game.zoom().unsigned_abs());
    // Più piccolo e più svelto rispetto all'arena: z^0,1 e z^0,25.
    let zoom = (f64::from(game.zoom()) / 256.0).exp2();
    let size = f64::from(game.size());
    assert!((f64::from(game.tenant().radius()) - size * 0.062 * zoom.powf(0.1)).abs() < size * 0.0005);
    assert!((f64::from(game.tenant().speed()) - size * 0.62 / 60.0 * zoom.powf(0.25)).abs() < 2.0);
    assert!(before > 20_000);
}

#[test]
fn given_a_far_cut_then_the_points_are_the_percentage_and_a_near_one_is_worth_up_to_three_times() {
    let play = |tenant: i16| {
        let mut game = game(3);
        pin(&mut game, tenant, 0);
        let whole = f64::from(game.arena().double_area());
        game.step(Some(upright(0)));
        let events = finish(&mut game);
        let slice = *game.slice().unwrap();
        (events, slice, f64::from(slice.piece.double_area()) / whole * 100.0)
    };

    let (events, far, percent) = play(-12_500);
    assert_eq!(far.bravery, 256);
    assert!((f64::from(far.points) - percent).abs() <= 0.52, "{} per {percent}", far.points);
    assert!(!events.has(Event::Zakun));

    let radius = game(3).tenant().radius();
    let (events, near, percent) = play(-radius - 20);
    assert!((764..=768).contains(&near.bravery), "{}", near.bravery);
    let expected = percent * f64::from(near.bravery) / 256.0;
    assert!((f64::from(near.points) - expected).abs() <= 0.52, "{} per {expected}", near.points);
    assert!(events.has(Event::Zakun));
}

#[test]
fn given_a_distance_from_the_blade_then_the_bravery_falls_in_a_line_from_three_to_one() {
    let game = game(3);
    let radius = game.tenant().radius().unsigned_abs();
    let reach = fraction(game.size(), 19_661);

    assert_eq!([0, radius, radius + reach, u16::MAX].map(|near| game.bravery(near)), [768, 768, 256, 256]);
    assert!(game.bravery(radius + reach / 2).abs_diff(512) <= 1);
}

#[test]
fn given_bravery_exactly_at_the_threshold_then_it_is_not_zakun_yet() {
    let bravery = |rules: Rules| {
        let mut game = Game::new(rules, FREE, 3).unwrap();
        pin(&mut game, -5_000, 0);
        game.step(Some(upright(0)));
        let events = finish(&mut game);
        (game.slice().unwrap().bravery, events.has(Event::Zakun))
    };
    let (found, _) = bravery(Rules::default());

    assert!((257..768).contains(&found));
    assert_eq!(bravery(Rules { zakun: found, ..Rules::default() }), (found, false));
    assert_eq!(bravery(Rules { zakun: found - 1, ..Rules::default() }), (found, true));
}

#[test]
fn given_a_zoom_of_ten_then_a_new_world_begins_faster_and_the_last_leads_back_to_the_first() {
    let mut game = Game::new(Rules { goal: 100, ..Rules::default() }, FREE, 3).unwrap();
    let mut deep = 0;
    for finished in 1..=4_u16 {
        let slower = f64::from(game.tenant().speed()) / f64::from(game.size());
        pin(&mut game, -9_000, 0);
        game.step(Some(upright(-2_000)));

        let events = finish(&mut game);

        assert!(events.has(Event::NewWorld) && events.has(Event::Cut));
        assert_eq!((game.finished(), game.world_index()), (finished, usize::from(finished % 2)));
        assert_eq!(game.arena().sides(), [6, 4][usize::from(finished % 2)]);
        assert_eq!((game.zoom(), game.tenant().at()), (0, Point::ORIGIN));
        assert!(game.depth() >= deep + 100);
        deep = game.depth();
        let faster = f64::from(game.tenant().speed()) / f64::from(game.size());
        assert!((faster / slower - 1.1).abs() < 0.01, "{}", faster / slower);
    }
}

#[test]
fn given_a_zoom_exactly_at_the_goal_then_the_world_is_finished() {
    let play = |goal: i16| {
        let mut game = Game::new(Rules { goal, ..Rules::default() }, FREE, 3).unwrap();
        pin(&mut game, -9_000, 0);
        game.step(Some(upright(0)));
        (finish(&mut game).has(Event::NewWorld), game.zoom())
    };
    let (_, zoom) = play(850);

    assert!(play(zoom).0);
    assert!(!play(zoom + 1).0);
}

#[test]
fn given_the_wood_when_cutting_along_the_grain_then_the_blade_is_faster_than_across() {
    let steps = |along: bool| {
        let mut game = Game::new(Rules::default(), &FREE[1..], 3).unwrap();
        pin(&mut game, 0, 0);
        let side = game.grain().left();
        let dir = if along { game.grain() } else { side };
        let from = Point::ORIGIN + dir.left().times(6_000);
        game.step(Some(Cut { from, dir }));
        let run = (game.blade().unwrap().tip() - game.blade().unwrap().from()).squared();
        f64::from(run).sqrt() / f64::from(game.size()) * 60.0 / 2.4
    };

    assert!((steps(true) - 1.7).abs() < 0.01 && (steps(false) - 0.5).abs() < 0.01);
}

#[test]
fn given_a_very_deep_game_then_the_tenant_never_passes_its_top_speed_nor_gets_stuck() {
    let mut game = game(3);
    game.finished = 60_000;
    game.zoom = 800;
    let measure = game.arena.measure(&game.walls);
    game.settle(measure);

    assert_eq!(game.tenant().speed().unsigned_abs(), fraction(game.size(), 5_461));
    game.settle(Measure { room: 100, ..measure });
    assert_eq!(game.tenant().radius(), 44);
}

#[test]
fn given_many_seeds_when_playing_then_the_zoom_never_goes_back_and_the_tenant_is_always_inside() {
    for seed in 0..10 {
        let mut game = game(seed);
        let mut player = Reference::new(FREE).unwrap();
        for _ in 0..seed * 7 {
            player.cut();
        }
        for step in 0..20_000 {
            let (depth, before) = (game.depth(), *game.tenant());

            let events = game.step(player.cut());

            assert!(game.depth() >= depth);
            let mut measured = *game.tenant();
            measured.settle(&game.arena, &game.walls, before.radius().min(1), measured.speed());
            assert!(measured.radius() >= 1, "seme {seed}, passo {step}: {game:?}");
            measured.radius = game.tenant.radius;
            assert_eq!(measured, game.tenant, "seme {seed}, passo {step}, {events:?}");
        }
        assert!(game.finished() > 3, "seme {seed}: solo {} mondi", game.finished());
    }
}
