use super::*;

#[test]
fn composites_the_opaque_window_opaque_whatever_the_request() {
    let supported = [
        wgpu::CompositeAlphaMode::Opaque,
        wgpu::CompositeAlphaMode::PreMultiplied,
    ];
    assert_eq!(
        get_opaque_window_composite_alpha_mode(&supported),
        Some(wgpu::CompositeAlphaMode::Opaque)
    );
}

#[test]
fn falls_back_to_the_window_then_the_platform_choice() {
    let inherit = [
        wgpu::CompositeAlphaMode::PreMultiplied,
        wgpu::CompositeAlphaMode::Inherit,
        wgpu::CompositeAlphaMode::Auto,
    ];
    assert_eq!(
        get_opaque_window_composite_alpha_mode(&inherit),
        Some(wgpu::CompositeAlphaMode::Inherit)
    );
    let auto = [
        wgpu::CompositeAlphaMode::PostMultiplied,
        wgpu::CompositeAlphaMode::Auto,
    ];
    assert_eq!(
        get_opaque_window_composite_alpha_mode(&auto),
        Some(wgpu::CompositeAlphaMode::Auto)
    );
    assert_eq!(
        get_opaque_window_composite_alpha_mode(&[wgpu::CompositeAlphaMode::PostMultiplied]),
        Some(wgpu::CompositeAlphaMode::PostMultiplied)
    );
    assert_eq!(get_opaque_window_composite_alpha_mode(&[]), None);
}

#[test]
fn uses_only_an_advertised_mode_even_without_opaque_or_auto() {
    use wgpu::CompositeAlphaMode::*;
    for supported in [
        &[PreMultiplied][..],
        &[PostMultiplied, PreMultiplied],
        &[Inherit],
    ] {
        assert!(supported.contains(&get_opaque_window_composite_alpha_mode(supported).unwrap()));
    }
}
