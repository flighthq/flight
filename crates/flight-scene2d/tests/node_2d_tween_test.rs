//! flight-compiler: rust-only — tests the rust-only node_2d_tween bridge.

mod node_2d_tween_property {
    use flight_scene2d::{Node2DRef, create_display_object, node_2d_tween_property};
    use flight_tween::{apply_tween, create_tween_manager};

    #[test]
    fn resolves_scalar_keys_and_invalidates_only_the_affected_axes() {
        let target: Node2DRef = create_display_object();
        let keys = [
            "alpha", "pivotX", "pivotY", "rotation", "scaleX", "scaleY", "skewX", "skewY", "x", "y",
        ];
        let props = keys
            .iter()
            .enumerate()
            .map(|(i, key)| {
                let prop = node_2d_tween_property(key, i as f64 + 0.5).unwrap();
                assert_eq!(prop.key, *key);
                prop
            })
            .collect::<Vec<_>>();
        let revisions = || {
            let node = target.read().unwrap();
            let runtime = node.node_runtime();
            (runtime.appearance_id, runtime.local_transform_id)
        };
        let (appearance, transform) = revisions();
        let manager = create_tween_manager(None);
        apply_tween(&manager, &target, &props[..1]);
        assert_eq!(revisions(), (appearance + 1, transform));
        apply_tween(&manager, &target, &props[1..]);
        assert_eq!(revisions(), (appearance + 1, transform + 9));
        let node = target.read().unwrap();
        let fields = node.node2d_fields();
        assert_eq!(fields.alpha, 0.5);
        assert_eq!(
            [
                fields.pivot_x,
                fields.pivot_y,
                fields.rotation,
                fields.scale_x,
                fields.scale_y,
                fields.skew_x,
                fields.skew_y,
                fields.x,
                fields.y
            ],
            [1.5, 2.5, 3.5, 4.5, 5.5, 6.5, 7.5, 8.5, 9.5]
        );
        for key in ["", "pivot_x", "depth", "Alpha", "visible"] {
            assert!(node_2d_tween_property(key, 1.0).is_none());
        }
    }
}
