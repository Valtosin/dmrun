use dmrun_client::render::{AntiAliasing, GraphicsPreset, MapScalingMode, RenderSettings};

#[test]
fn aleph_display_policy() {
    let defaults = RenderSettings::default();
    assert_eq!(defaults.anti_aliasing, AntiAliasing::SharpBilinear);
    let mut loaded: RenderSettings = serde_json::from_str(
        r#"{"fog_of_war":false,"scaling_mode":"pixel","anti_aliasing":"smaa"}"#,
    ).unwrap();
    assert_eq!(loaded.anti_aliasing, AntiAliasing::Smaa);
    assert!(loaded.fog_of_war);
    assert_eq!(loaded.scaling_mode, MapScalingMode::Stretch);
    for preset in [GraphicsPreset::Performance, GraphicsPreset::Original, GraphicsPreset::Ultra] {
        loaded.apply_preset(preset);
        assert!(loaded.fog_of_war);
        assert_eq!(loaded.scaling_mode, MapScalingMode::Stretch);
    }
}

#[test]
fn same_height_same_tile_size() {
    use dmrun_client::scene::{ViewportConfig, ZoomMode, camera::aleph_map_span};
    let cfg = ViewportConfig { zoom_mode: ZoomMode::Distort, ..Default::default() };
    for width in [800, 1280, 2100] {
        let span = aleph_map_span(width, 800, [992., 480.], &cfg);
        assert!((width as f32 / (31. * span) - 800. / 15.).abs() < 0.001);
    }
}
