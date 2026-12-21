use flight_scene2d_canvas::*;

mod create_canvas_shape_commands {
    use super::*;

    #[test]
    fn lists_the_vector_commands_and_no_texture_styles() {
        let keys: Vec<String> = create_canvas_shape_commands()
            .into_iter()
            .map(|c| c.key)
            .collect();
        assert_eq!(keys.len(), 15);
        assert!(keys.contains(&"beginGradientFill".to_string()));
        assert!(keys.contains(&"endStroke".to_string()));
        assert!(keys.contains(&"lineGradientStyle".to_string()));
        assert!(!keys.contains(&"beginTextureFill".to_string()));
    }
}

mod create_canvas_texture_shape_commands {
    use super::*;

    #[test]
    fn lists_the_texture_styles() {
        let keys: Vec<String> = create_canvas_texture_shape_commands()
            .into_iter()
            .map(|c| c.key)
            .collect();
        assert_eq!(keys, ["beginTextureFill", "lineTextureStyle"]);
    }
}
