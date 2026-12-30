use super::*;
fn node() -> Node {
    Node {
        content: 0,
        center: V(-1., 2., 3.),
        size: V(1., 1.2, 0.95),
        yaw: 0.64,
        state: State::Default,
        change: Change::None,
    }
}
#[test]
fn outward_faces_and_ports() {
    let n = node();
    for face in FACES {
        let f = n.face(face);
        let (p, normal) = Anchor {
            node: 0,
            face,
            uv: [1., 0.],
        }
        .resolve(&[n]);
        assert_eq!(p, f.corners()[1]);
        assert!(normal.dot((f.center - n.center).unit()) > 0.9999);
        assert!((n.hit(f.center + normal, normal * (-1.)).unwrap() - 1.).abs() < 1e-5);
    }
}
#[test]
fn projected_scale_and_pick() {
    let n = node();
    for az in (0..360).step_by(13) {
        for el in [-90., -32., 0., 39., 90.] {
            let mut view = View::orthographic(az as f32, el, 120., n.center);
            let sheet = n.sheet(view, Material::default());
            assert_eq!(sheet.center, n.center);
            assert!(sheet.normal().dot(view.eye) > 0.9999);
            assert!(sheet.down.unit().dot(view.up) < -0.9999);
            for p in sheet.corners() {
                for face in FACES {
                    let f = n.face(face);
                    assert!((p - f.center).dot(f.normal()) < 0.);
                }
            }
            assert!(matches!(
                render::density(view.projected(sheet), None),
                ink::Detail::Title
            ));
            view.pixels = 600.;
            assert!(matches!(
                render::density(view.projected(sheet), None),
                ink::Detail::Compact | ink::Detail::Reading
            ));
            let (o, d) = view.ray(0., 0.);
            assert!(n.hit(o, d).is_some());
            let (o, d) = view.ray(1200., 0.);
            assert!(n.hit(o, d).is_none());
        }
    }
}
