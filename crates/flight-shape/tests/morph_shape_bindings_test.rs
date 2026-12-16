use std::sync::{Arc, RwLock};

use flight_entity::Ref;
use flight_node::contract::{get_node_local_bounds_revision, get_node_local_content_revision};
use flight_path::{
    PathMorph, append_path_line_to, append_path_move_to, create_path, create_path_morph,
};
use flight_shape::*;

fn prepared(x: f64) -> Ref<PathMorph> {
    let mut start = create_path(None);
    let mut end = create_path(None);
    append_path_move_to(&mut start, 0.0, 0.0);
    append_path_line_to(&mut start, x, x);
    append_path_move_to(&mut end, 0.0, 0.0);
    append_path_line_to(&mut end, x + 2.0, x + 4.0);
    Arc::new(RwLock::new(create_path_morph(&start, &end).unwrap()))
}

mod get_morph_shape_binding_count {
    use super::*;

    #[test]
    fn counts_saved_bindings_after_the_original_list_changes() {
        let shape = create_morph_shape(&prepared(2.0));
        let snapshot = save_morph_shape_path_bindings(&shape).unwrap();
        shape.write().unwrap().data.path_bindings.clear();
        assert_eq!(get_morph_shape_binding_count(&snapshot), 1);
    }
}

mod restore_morph_shape_paint_bindings {
    use super::*;

    #[test]
    fn samples_current_progress_only_on_matching_layout() {
        let morph = prepared(2.0);
        let shape = create_morph_shape(&morph);
        let start = MorphShapeColorEndpoint {
            color: 0,
            alpha: Some(0.0),
        };
        let end = MorphShapeColorEndpoint {
            color: 0,
            alpha: Some(1.0),
        };
        append_morph_shape_begin_fill(&shape, &start, &end);
        let saved = save_morph_shape_paint_bindings(&shape).unwrap();
        assert_eq!(get_morph_shape_binding_count(&saved), 1);
        let other = create_morph_shape(&morph);
        append_morph_shape_begin_fill(&other, &start, &end);
        assert!(!restore_morph_shape_paint_bindings(&other, &saved));
        shape.write().unwrap().data.paint_bindings.clear();
        set_morph_shape_progress(&shape, 0.5);
        let revision = get_node_local_content_revision(&*shape.read().unwrap());
        shape.write().unwrap().data.commands[0] = ShapeCommandToken::String("other".into());
        assert!(!restore_morph_shape_paint_bindings(&shape, &saved));
        assert_eq!(
            get_node_local_content_revision(&*shape.read().unwrap()),
            revision
        );
        assert!(shape.read().unwrap().data.paint_bindings.is_empty());
        shape.write().unwrap().data.commands[0] = ShapeCommandToken::String("beginFill".into());
        assert!(restore_morph_shape_paint_bindings(&shape, &saved));
        assert_eq!(
            shape.read().unwrap().data.commands[3].as_number(),
            Some(0.5)
        );
        assert_eq!(
            get_node_local_content_revision(&*shape.read().unwrap()),
            revision + 1
        );
    }
}

mod restore_morph_shape_path_bindings {
    use super::*;

    #[test]
    fn rejects_other_owner_and_stale_primary() {
        let morph = prepared(2.0);
        let shape = create_morph_shape(&morph);
        let saved = save_morph_shape_path_bindings(&shape).unwrap();
        assert!(!restore_morph_shape_path_bindings(
            &create_morph_shape(&morph),
            &saved
        ));
        shape.write().unwrap().data.path_bindings.clear();
        let replacement = prepared(4.0);
        assert!(!set_morph_shape_primary_morph(&shape, &replacement));
        assert!(restore_morph_shape_path_bindings(&shape, &saved));
        assert!(restore_morph_shape_path_bindings(&shape, &saved));
        assert!(set_morph_shape_primary_morph(&shape, &replacement));
        assert!(!restore_morph_shape_path_bindings(&shape, &saved));
        assert!(Arc::ptr_eq(
            &shape.read().unwrap().data.path_bindings[0].morph,
            &replacement
        ));
    }
}

mod save_morph_shape_paint_bindings {
    use super::*;

    #[test]
    fn rejects_invalid_commands_without_mutation() {
        let morph = prepared(2.0);
        let shape = create_morph_shape(&morph);
        for arity in [f64::NAN, f64::INFINITY, -1.0, 1.0, 2.5, 8.0] {
            shape.write().unwrap().data.commands = vec![
                ShapeCommandToken::String("beginFill".into()),
                ShapeCommandToken::Number(arity),
                ShapeCommandToken::Number(0.0),
                ShapeCommandToken::Number(1.0),
            ];
            assert!(save_morph_shape_paint_bindings(&shape).is_none());
            assert!(save_morph_shape_path_bindings(&shape).is_none());
            assert!(!set_morph_shape_primary_morph(&shape, &prepared(4.0)));
            assert!(Arc::ptr_eq(&shape.read().unwrap().data.morph, &morph));
        }
    }
}

mod save_morph_shape_path_bindings {
    use super::*;

    #[test]
    fn refuses_a_draw_path_missing_its_winding() {
        let shape = create_morph_shape(&prepared(2.0));
        shape.write().unwrap().data.commands = vec![
            ShapeCommandToken::String("drawPath".into()),
            ShapeCommandToken::Number(2.0),
            ShapeCommandToken::Null,
            ShapeCommandToken::Null,
        ];
        assert!(save_morph_shape_path_bindings(&shape).is_none());
    }
}

mod set_morph_shape_primary_morph {
    use super::*;

    #[test]
    fn preserves_path_and_invalidates_once() {
        let morph = prepared(2.0);
        let shape = create_morph_shape(&morph);
        let path = append_morph_shape_path(&shape, &morph);
        set_morph_shape_progress(&shape, 0.5);
        let content = get_node_local_content_revision(&*shape.read().unwrap());
        let bounds = get_node_local_bounds_revision(&*shape.read().unwrap());
        assert!(set_morph_shape_primary_morph(&shape, &prepared(4.0)));
        let guard = shape.read().unwrap();
        assert!(Arc::ptr_eq(&guard.data.path, &path));
        assert_eq!(&path.read().unwrap().data[6..], &[5.0, 6.0]);
        let ShapeCommandToken::Numbers(coords) = &guard.data.commands[3] else {
            panic!("expected path coordinates")
        };
        assert_eq!(&coords.values[6..], &[5.0, 6.0]);
        assert_eq!(get_node_local_content_revision(&*guard), content + 1);
        assert_eq!(get_node_local_bounds_revision(&*guard), bounds + 1);
    }
}
