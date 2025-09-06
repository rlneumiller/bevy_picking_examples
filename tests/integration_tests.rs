use bevy::prelude::*;
use bevy::pbr::StandardMaterial;
use bevy_picking_examples::*;

// Integration test for setup_scene function
#[test]
fn test_setup_scene_creates_entities() {
    let mut app = App::new();
    // Use minimal plugins to avoid window creation issues in tests
    app.add_plugins((
        bevy::asset::AssetPlugin::default(),
        bevy::transform::TransformPlugin::default(),
    ));

    // Insert required resources
    app.insert_resource(UiState {
        show_debug_ray: false,
        checkbox_checked: false,
        marker_duration_seconds: 60.0,
        picking_mode: PickingMode::Custom,
    });

    // Manually add the required resources that would normally be provided by plugins
    app.insert_resource(Assets::<Mesh>::default());
    app.insert_resource(Assets::<StandardMaterial>::default());

    // Add the setup system
    app.add_systems(Startup, setup_scene);

    // Run the app to trigger startup systems
    app.update();

    // Check that entities were created
    let world = app.world_mut();

    // Should have created cubes, camera, light, and ground plane
    let mesh_count = world.query::<&Mesh3d>().iter(world).count();
    assert!(mesh_count > 0, "Should have created mesh entities");

    // Should have created hittable targets (cubes)
    let hittable_count = world.query::<&HittableTarget>().iter(world).count();
    assert_eq!(hittable_count, 6, "Should have 5 cubes + 1 sphere as hittable targets");

    // Should have a camera
    let camera_count = world.query::<&Camera>().iter(world).count();
    assert_eq!(camera_count, 1, "Should have exactly one camera");

    // Should have a directional light
    let light_count = world.query::<&DirectionalLight>().iter(world).count();
    assert_eq!(light_count, 1, "Should have exactly one directional light");
}

// Test for UI system with proper Bevy parameters
#[test]
fn test_ui_system_initialization() {
    let mut app = App::new();
    // Use minimal plugins for testing
    app.add_plugins((
        bevy::asset::AssetPlugin::default(),
        bevy::transform::TransformPlugin::default(),
    ));

    // Insert required resources
    app.insert_resource(UiState {
        show_debug_ray: false,
        checkbox_checked: false,
        marker_duration_seconds: 60.0,
        picking_mode: PickingMode::Custom,
    });

    // The UI system should be able to run without panicking
    // We can't easily test the actual egui rendering in unit tests,
    // but we can verify the system can be added and the resources are accessible
    app.add_systems(Update, ui_system);

    // This should not panic
    app.update();
}

// Separate test for marker timeout functionality
#[test]
fn test_marker_timeout_despawn() {
    let mut app = App::new();
    app.add_plugins(bevy::time::TimePlugin::default());

    // Create a marker entity manually
    let marker_duration = 1.0;
    let marker_entity = app.world_mut().spawn((
        Transform::from_translation(Vec3::ZERO),
        EphemeralMarker {
            timer: Timer::from_seconds(marker_duration, TimerMode::Once),
        },
    )).id();

    // Add the despawn system
    app.add_systems(Update, despawn_markers_system);

    // Initially, marker should exist
    let world = app.world_mut();
    assert!(world.get_entity(marker_entity).is_ok(), "Marker should exist initially");

    // Manually tick the timer past its duration
    let mut marker_query = world.query::<&mut EphemeralMarker>();
    for mut marker in marker_query.iter_mut(world) {
        // Tick the timer with a large delta to finish it
        marker.timer.tick(std::time::Duration::from_secs_f32(marker_duration + 0.1));
    }

    // Run the despawn system
    app.update();

    // Marker should be despawned
    let world = app.world_mut();
    assert!(world.get_entity(marker_entity).is_err(), "Marker should be despawned after timeout");
}
