//! flight-compiler: rust-only

use flight_render::{
    BatchFormat, RenderRegistryTable, SceneCoverage, batch_format, render_registry_table,
    scene_coverage,
};

mod batch_format {
    use super::*;

    #[test]
    fn maps_every_exact_key_to_its_value_and_refuses_others() {
        assert_eq!(batch_format("Quad"), Some(BatchFormat::Quad as u32));
        assert_eq!(
            batch_format("VertexStream"),
            Some(BatchFormat::VertexStream as u32)
        );
        assert_eq!(batch_format("quad"), None);
        assert_eq!(batch_format(""), None);
    }
}

mod render_registry_table {
    use super::*;

    #[test]
    fn maps_every_exact_key_to_its_byte_and_refuses_others() {
        for (label, value) in [
            ("BlendRealization", RenderRegistryTable::BlendRealization),
            (
                "EffectPaddingResolver",
                RenderRegistryTable::EffectPaddingResolver,
            ),
            ("MaterialRenderer", RenderRegistryTable::MaterialRenderer),
            (
                "MaterialTextureLister",
                RenderRegistryTable::MaterialTextureLister,
            ),
            ("ModifierSnippet", RenderRegistryTable::ModifierSnippet),
            ("NodeRenderer", RenderRegistryTable::NodeRenderer),
            (
                "ShapeCommandHandler",
                RenderRegistryTable::ShapeCommandHandler,
            ),
            ("ShapeRasterizer", RenderRegistryTable::ShapeRasterizer),
            ("TextureResolver", RenderRegistryTable::TextureResolver),
        ] {
            assert_eq!(render_registry_table(label), Some(value as u8), "{label}");
        }
        assert_eq!(render_registry_table("TextureResolver"), Some(8));
        assert_eq!(render_registry_table("nodeRenderer"), None);
        assert_eq!(render_registry_table(""), None);
    }
}

mod scene_coverage {
    use super::*;

    #[test]
    fn maps_every_exact_key_to_its_value_and_refuses_others() {
        for (label, value) in [
            ("FallbackRemediable", SceneCoverage::FallbackRemediable),
            ("FallbackUnavailable", SceneCoverage::FallbackUnavailable),
            ("Satisfied", SceneCoverage::Satisfied),
            ("Unavailable", SceneCoverage::Unavailable),
            ("Unregistered", SceneCoverage::Unregistered),
        ] {
            assert_eq!(scene_coverage(label), Some(value as u32), "{label}");
        }
        assert_eq!(scene_coverage("satisfied"), None);
    }
}
