use bevy::pbr::StandardMaterial;
use bevy::render::alpha::AlphaMode;
use bevy::prelude::*;
use crate::components::HittableTarget;
use crate::utils::make_wireframe_from_mesh;

/// Sets up the 3D scene with a camera, "ground" plane, 5 white cubes, directional light,
/// and a blue transparent sphere with red wireframe overlay for raycasting demonstrations.
pub fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Spawn 5 white cubes randomly within 10 units of origin as raytest targets
    let mut cube_positions = Vec::new();
    let increment = 1.5;
    for i in 0..5 {
        let x = -5.0 + i as f32 * increment;
        let y = 0.0;
        let z = 0.0;

        let position = Vec3::new(x, y, z);
        cube_positions.push(position);

        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 1.0))),
            MeshMaterial3d(materials.add(Color::WHITE)),
            Transform::from_translation(position),
            HittableTarget,
            Pickable {
                should_block_lower: true,
                is_hoverable: true,
            },
        ));
    }

    // Calculate bounding box of all cubes
    let mut min_pos = Vec3::splat(f32::INFINITY);
    let mut max_pos = Vec3::splat(f32::NEG_INFINITY);

    for &pos in &cube_positions {
        min_pos = min_pos.min(pos);
        max_pos = max_pos.max(pos);
    }

    // Add some padding around the bounding box
    let padding = 1.0;
    min_pos -= Vec3::splat(padding);
    max_pos += Vec3::splat(padding);

    // Calculate center of the bounding box
    let center = (min_pos + max_pos) / 2.0;

    // Calculate the distance needed to fit all cubes in view
    let diagonal = (max_pos - min_pos).length();
    let fov_radians = 60.0_f32.to_radians(); // Default camera FOV
    let distance = diagonal / (2.0 * (fov_radians / 2.0).tan());

    // Position camera to look at the center from a good angle
    let camera_position = center + Vec3::new(0.0, distance * 0.3, distance);
    let look_target = center;

    commands.spawn((
        Camera3d::default(),
        Camera {
            order: 0,
            ..default()
        },
        Transform::from_translation(camera_position).looking_at(look_target, Vec3::Y),
    ));

    // Add a light source
    commands.spawn((
        DirectionalLight {
            illuminance: 1000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(4.0, 8.0, 4.0),
    ));

    commands.spawn((
        Mesh3d(meshes.add(Plane3d::new(Vec3::Z, Vec2::new(1.0, 1.0)))),
        MeshMaterial3d(materials.add(Color::linear_rgb(0.5, 0.2, 1.0))),
        Transform {
            translation: Vec3::new(0.0, 0.0, -5.0),
            rotation: Quat::IDENTITY,
            scale: Vec3::new(5.0, 5.0, 1.0),
        },
        //HittableTarget, // Don't Mark as a hittable target
        Pickable::IGNORE, // Disable picking for the Plane.
    ));

    let sphere_mesh_handle = meshes.add(Sphere::new(1.0));
    let mut sphere_mat = StandardMaterial::from(Color::linear_rgba(0.0, 0.0, 1.0, 0.5));
    sphere_mat.alpha_mode = AlphaMode::Blend;
    let sphere_material = materials.add(sphere_mat);
    let sphere_transform = Transform {
        translation: Vec3::new(-6.0, 0.0, -5.0),
        rotation: Quat::IDENTITY,
        scale: Vec3::new(1.0, 1.0, 1.0),
    };

    commands.spawn((
        Mesh3d(sphere_mesh_handle.clone()),
        MeshMaterial3d(sphere_material),
        sphere_transform,
        HittableTarget,
        Pickable {
            should_block_lower: true,
            is_hoverable: true,
        },
    ));

    // Example of adding a wireframe overlay to the blue sphere
    if let Some(src_mesh) = meshes.get(&sphere_mesh_handle) {
        if let Some(wire_mesh) = make_wireframe_from_mesh(src_mesh) {
            // add the generated wireframe mesh to the asset storage
            let wire_handle = meshes.add(wire_mesh);

            // choose a bright material for the lines (your repo uses MeshMaterial3d)
            let wire_mat = materials.add(Color::srgba(1.0, 0.0, 0.0, 1.0));

            // tiny offset along view/local Z to reduce z-fighting
            // (adjust direction depending on your mesh orientation)
            let offset = Vec3::new(0.0, 0.0, 0.0005);

            // reuse the original transform and nudge it slightly
            let mut overlay_t = sphere_transform.clone();
            overlay_t.translation += offset;

            commands.spawn((Mesh3d(wire_handle), MeshMaterial3d(wire_mat), overlay_t));
        }
    }
}
