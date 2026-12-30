use super::*;
use crate::spatial::{
    layout::{self, Placement},
    scene::Block,
};

const VAULT: &str = "00000000-0000-0000-0000-000000000001";
fn plane(session: u64) -> Arc<Plane> {
    Arc::new(Plane {
        hints: Default::default(),
        layers: vec![],
        session,
        vault: Some(VAULT.into()),
        path: vec![],
        key: format!("scene-{session}"),
        view: "root".into(),
        affinities: vec![],
        links: vec![],
        blocks: ["alpha", "beta"]
            .into_iter()
            .map(|id| Block {
                status: None,
                layer: 0,
                parent: None,
                id: id.into(),
                title: id.into(),
                summary: String::new(),
                kind: String::new(),
                properties: vec![],
            })
            .collect(),
    })
}
#[test]
fn superseded_displays_are_skipped_but_accepted_edits_run_in_order() {
    let tmp = tempfile::tempdir().unwrap();
    let (queue, runner) = channel();
    let initial = plane(1);
    // Hold the worker until several commands have arrived.
    let mut store = Store::open(Some(tmp.path().into()), Some(VAULT)).unwrap();
    store.view("root").insert(
        "alpha".into(),
        Placement {
            center: [0., 0.],
            pinned: false,
        },
    );
    store.view("root").insert(
        "beta".into(),
        Placement {
            center: [600., 0.],
            pinned: false,
        },
    );
    store.save().unwrap();
    queue.request(initial.clone(), Intent::Display).unwrap();
    for _ in 0..3 {
        queue
            .request(initial.clone(), Intent::Move("alpha".into(), 16., 0.))
            .unwrap();
    }
    queue
        .request(initial, Intent::TogglePin("alpha".into()))
        .unwrap();
    queue.clear();
    let last = queue.request(plane(2), Intent::Display).unwrap();
    drop(queue);
    let mut completed = vec![];
    runner.run(Some(tmp.path().into()), |p| completed.push(p));
    assert_eq!(completed.len(), 1);
    assert_eq!(completed[0].generation, last);
    assert_eq!(completed[0].scene.session, 2);
    assert_eq!(
        completed[0].scene.layout["alpha"],
        Placement {
            center: [48., 0.],
            pinned: true
        }
    );
}

#[test]
fn reflow_cannot_overwrite_conflicting_pins() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = Some(tmp.path().to_owned());
    let mut store = Store::open(dir.clone(), Some(VAULT)).unwrap();
    let pin = Placement {
        center: [0., 0.],
        pinned: true,
    };
    for id in ["alpha", "beta"] {
        store.view("root").insert(id.into(), pin);
    }
    store.save().unwrap();
    let mut state = State::default();
    let mut apply = |intent| {
        state
            .process(
                &dir,
                Job {
                    generation: 1,
                    plane: plane(1),
                    intent,
                },
                || false,
            )
            .unwrap()
    };
    let result = apply(Intent::Reflow);
    assert!(result.notice.contains("Overlapping pins"));
    assert!(!result.scene.cards[0].overlaps(result.scene.cards[1], layout::GAP));
    let mut restored = Store::open(dir.clone(), Some(VAULT)).unwrap();
    assert_eq!(restored.view("root")["beta"], pin);
    let resolved = apply(Intent::TogglePin("beta".into()));
    assert!(resolved.notice.is_empty());
    assert_eq!(resolved.scene.layout["alpha"], pin);
    assert!(!resolved.scene.layout["beta"].pinned);
}

#[test]
fn shutdown_drains_edits_without_publishing_to_a_closed_window() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = Some(tmp.path().to_owned());
    let mut store = Store::open(dir.clone(), Some(VAULT)).unwrap();
    store.view("root").insert(
        "alpha".into(),
        Placement {
            center: [10., -5.],
            pinned: false,
        },
    );
    store.save().unwrap();
    let (queue, runner) = channel();
    queue
        .request(plane(1), Intent::TogglePin("alpha".into()))
        .unwrap();
    queue.shutdown_handle()();
    runner.run(dir.clone(), |_| panic!("closed window received a frame"));
    assert!(Store::open(dir, Some(VAULT)).unwrap().view("root")["alpha"].pinned);
}

#[test]
fn cancel_a_running_solve_before_commit() {
    let mut state = State::default();
    let checks = std::cell::Cell::new(0);
    let result = state.process(
        &None,
        Job {
            generation: 1,
            plane: plane(1),
            intent: Intent::Display,
        },
        || {
            checks.set(checks.get() + 1);
            checks.get() > 3
        },
    );
    assert!(result.is_none());
    assert!(state.store.view("root").is_empty());
}

#[test]
fn stack_shares_pins_and_picks_front_in_both_directions() {
    let mut stack = plane(1);
    let p = Arc::get_mut(&mut stack).unwrap();
    p.layers = vec!["root".into(), "children".into()];
    p.blocks[1].layer = 1;
    p.links.push(crate::spatial::scene::Link {
        from: "alpha".into(),
        to: "beta".into(),
        kind: "contains".into(),
        label: "contains".into(),
    });
    let mut state = State::default();
    let mut apply = |intent| {
        state
            .process(
                &None,
                Job {
                    generation: 1,
                    plane: stack.clone(),
                    intent,
                },
                || false,
            )
            .unwrap()
            .scene
    };
    let first = apply(Intent::Display);
    assert!(first.stacked());
    assert_eq!(first.cards[0].center(), first.cards[1].center());
    let mut camera = first.fit((960, 720));
    let pivot = first.cards[0].center();
    for (angle, front) in [(90., 0), (-90., 1)] {
        camera.look_at((pivot, 0.), (0., angle));
        let [x, y] = camera.project(pivot);
        let (x, y) = camera.point(x, y);
        assert_eq!(first.pick(camera, x, y), Some(front));
    }
    let moved = apply(Intent::Move("beta".into(), 20., 0.));
    assert_eq!(moved.cards[1].center()[0], pivot[0] + 20.);
    apply(Intent::TogglePin("beta".into()));
    assert!(state.store.view("children")["beta"].pinned);
    assert!(!state.store.view("root").contains_key("beta"));
}

#[test]
fn weighted_parents_guide_children_without_cross_plane_writes() {
    let mut p = plane(1);
    let child = Arc::get_mut(&mut p).unwrap();
    child.blocks.truncate(1);
    child.view = "child".into();
    child.hints.guides = vec![
        ("alpha".into(), "a".into(), "root".into(), 1.),
        ("alpha".into(), "b".into(), "root".into(), 3.),
    ];
    let mut state = State::default();
    let display = |state: &mut State, plane: Arc<Plane>| {
        state
            .process(
                &None,
                Job {
                    generation: 1,
                    plane,
                    intent: Intent::Display,
                },
                || false,
            )
            .unwrap()
            .scene
    };
    display(&mut state, plane(1));
    for (id, x) in [("a", -1200.), ("b", 1200.)] {
        state.store.view("root").insert(
            id.into(),
            Placement {
                center: [x, 350.],
                pinned: true,
            },
        );
    }
    let first = display(&mut state, p.clone());
    assert_eq!(first.cards[0].center(), [600., 350.]);
    assert_eq!(state.store.view("child").len(), 1);
    let child = Arc::get_mut(&mut p).unwrap();
    child.layers = vec!["root".into(), "child".into()];
    child.blocks[0].layer = 1;
    for id in ["a", "b"] {
        child.blocks.insert(
            0,
            Block {
                id: id.into(),
                layer: 0,
                ..child.blocks.last().unwrap().clone()
            },
        );
    }
    let stack = display(&mut state, p);
    assert_eq!(stack.cards[2], first.cards[0]);
    assert!(stack.z(0) > stack.z(2));
    assert_eq!(stack.cards[0].center(), [1200., 350.]);
    assert_eq!(stack.cards[1].center(), [-1200., 350.]);
}

#[test]
fn configured_clearance_and_saved_centres_survive_filter_changes() {
    let mut p = plane(1);
    let data = Arc::get_mut(&mut p).unwrap();
    data.hints.gap = Some(128.);
    data.affinities.push(("alpha".into(), "beta".into(), 3.));
    data.links.push(crate::spatial::scene::Link {
        from: "alpha".into(),
        to: "beta".into(),
        kind: "requires".into(),
        label: "requires".into(),
    });
    let a = Scene::layout(data, Layout::new());
    assert!(!a.cards[0].overlaps(a.cards[1], 127.99));
    data.links.clear();
    let b = Scene::layout(data, a.layout);
    assert_eq!(a.cards, b.cards);
    assert!(b.routes.is_empty());
}

#[test]
fn shaped_fields_track_content_and_bound_wrapped_text() {
    let mut data = plane(1);
    let note = &mut Arc::get_mut(&mut data).unwrap().blocks[0];
    let mut cache = Default::default();
    let mut side = |b: &Block| {
        let mut p = plane(1);
        Arc::get_mut(&mut p).unwrap().blocks[0] = b.clone();
        Measured::new(&p, &mut cache, &|| false).unwrap().sizes[0][0]
    };
    note.title.clear();
    assert_eq!(side(note), 240.);
    note.title = "iiiiiiii".into();
    let narrow = side(note);
    note.title = "WWWWWWWW".into();
    let wide = side(note);
    assert!(wide > narrow);
    note.summary = "first line\nsecond line".into();
    let preview = side(note);
    assert!(preview > wide);
    note.properties = vec![("Owner".into(), "Research".into()); 2];
    let full = side(note);
    assert!(full > preview);
    note.properties.push(("Ignored".into(), "Extra".into()));
    assert_eq!(side(note), full);
    note.title = "\u{6771}\u{4eac}\u{20}\u{627}\u{644}\u{3bb} ".repeat(80);
    note.summary = note.title.repeat(2);
    assert!((241.0..=364.0).contains(&side(note)));
}

#[test]
fn measurement_can_stop_between_notes() {
    let calls = std::cell::Cell::new(0);
    assert!(Measured::new(&plane(1), &mut Default::default(), &|| {
        calls.set(calls.get() + 1);
        calls.get() == 2
    })
    .is_none());
    assert_eq!(calls.get(), 2);
}

#[test]
fn updated_footprints_preserve_centers_and_constrain_moves() {
    let mut state = State::default();
    let mut data = plane(1);
    let mut run = |plane: Arc<Plane>, intent| {
        state
            .process(
                &None,
                Job {
                    generation: 1,
                    plane,
                    intent,
                },
                || false,
            )
            .unwrap()
            .scene
    };
    run(data.clone(), Intent::Display);
    let initial = run(data.clone(), Intent::TogglePin("alpha".into()));
    let a = initial.layout["alpha"];
    let b = initial.layout["beta"];
    // Shrinking the moving note keeps both previous centers valid.
    Arc::get_mut(&mut data).unwrap().blocks[1].title.clear();
    let edited = run(data.clone(), Intent::Display);
    assert_eq!(edited.layout, initial.layout);
    assert!(a.pinned);
    assert!(edited.cards[1].2 < initial.cards[1].2);
    let edge = a.center[0] + (edited.cards[0].2 + edited.cards[1].2) * 0.5 + data.hints.gap();
    let moved = run(
        data.clone(),
        Intent::Move(
            "beta".into(),
            edge - b.center[0] + 1.,
            a.center[1] - b.center[1],
        ),
    );
    assert!((moved.layout["beta"].center[0] - edge - 1.).abs() < 0.01);
    let rejected = run(data, Intent::Move("beta".into(), -2., 0.));
    assert_eq!(moved.layout, rejected.layout);
}
