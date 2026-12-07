use flight_scene2d_canvas::*;

mod create_canvas_shape_command_table {
    use super::*;

    #[test]
    fn keys_every_vector_command_in_order() {
        let table = create_canvas_shape_command_table();
        let keys: Vec<String> = create_canvas_shape_commands()
            .into_iter()
            .map(|c| c.key)
            .collect();
        assert_eq!(table.key_order, keys);
        let entry = table.entries.get("drawPath").unwrap();
        assert_eq!(
            entry.downcast_ref::<CanvasShapeCommand>().unwrap().key,
            "drawPath"
        );
    }
}
