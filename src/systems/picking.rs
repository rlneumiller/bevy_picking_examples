//! Picking Systems
//! 
//! This module contains both custom raycasting and built-in Bevy picking systems.
//! Demonstrates different approaches to object picking and hit detection

use bevy::input::mouse::MouseButton;
use bevy::pbr::StandardMaterial;
use bevy::prelude::*;
use bevy::render::mesh::{Indices, VertexAttributeValues};
use crate::components::{EphemeralMarker, HittableTarget};
use crate::resources::{UiState, PickingMode};
use crate::utils::{process_triangles_from_indices, process_triangles_no_indices};

/// Casts a ray from the mouse position and performs triangle-level intersection detection
/// on all entities that contain a Mesh3d and a HittableTarget component. Spawns ephemeral red marker spheres at hit points
/// when the debug ray is enabled and left mouse button is clicked.
/// 
/// This system implements custom ray-triangle intersection using the Moller-Trumbore algorithm
/// for precise hit detection and detailed triangle-level information.
/// Supports using multiple cameras; it finds the active camera automatically.
pub fn custom_raycast_system(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    ui_state: Res<UiState>,
    window_q: Query<&Window>,
    camera_q: Query<(&Camera, &GlobalTransform)>, 
    hittable_target_q: Query<(Entity, &GlobalTransform, &Mesh3d), With<HittableTarget>>, 
    mouse_button_input: Res<ButtonInput<MouseButton>>,
) {
    // Only run the system if the debug ray checkbox is enabled, left mouse button is pressed, and picking mode is Custom
    if !ui_state.show_debug_ray || !mouse_button_input.just_pressed(MouseButton::Left) || ui_state.picking_mode != PickingMode::Custom {
        return;
    }

    let Ok(window) = window_q.single() else {
        return;
    };

    // In the event of multiple cameras, find the active one
    let Some((camera, camera_transform)) = camera_q.iter().find(|(cam, _)| cam.is_active) else {
        return;
    };

    if let Some(cursor_position) = window.cursor_position() {

        // Create a ray from the camera
        if let Ok(ray) = camera.viewport_to_world(camera_transform, cursor_position) {
            info!(
                "Custom raycast from {:?} in direction {:?}",
                ray.origin, ray.direction
            );

            // Perform triangle-level intersection using Moller-Trumbore algorithm
            // Store (entity, hit_point, distance, entity_center, surface_normal, triangle_info)
            // Store extra triangle info as a string for detailed logging
            let mut closest_hit: Option<(Entity, Vec3, f32, Vec3, Vec3, String)> = None;
            // Use a reference size for marker scaling (approximately matches cube dimensions)
            // This is used to clamp marker size relative to target object size
            let reference_half_extent = 0.5; // reference half-extent for marker scaling

            // Prepare ray origin and normalized direction once
            let ray_origin = ray.origin;
            let mut ray_dir_vec = ray.direction.as_vec3();
            let dir_len = ray_dir_vec.length();

            if dir_len == 0.0 {
                return;
            }

            ray_dir_vec = ray_dir_vec.normalize();

            for (entity, transform, mesh3d) in hittable_target_q.iter() {
                let entity_center = transform.translation();

                // Resolve the mesh from the Mesh3d wrapper (it's a tuple struct around Handle<Mesh>)
                let mesh_handle = mesh3d.0.clone();
                let mesh = match meshes.get(&mesh_handle) {
                    Some(m) => m,
                    None => continue,
                };

                // Read vertex positions
                let positions: Vec<Vec3> = match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
                    Some(VertexAttributeValues::Float32x3(p)) => p.iter().map(|&pos| pos.into()).collect(),
                    _ => continue,
                };

                // Process triangles based on indices or assume triangle list
                let hit_result = if let Some(indices) = mesh.indices() {
                    match indices {
                        Indices::U32(vec) => process_triangles_from_indices(vec, &positions, transform, ray_origin, ray_dir_vec, &mesh_handle),
                        Indices::U16(vec) => {
                            let u32_indices: Vec<u32> = vec.iter().map(|&i| i as u32).collect();
                            process_triangles_from_indices(&u32_indices, &positions, transform, ray_origin, ray_dir_vec, &mesh_handle)
                        }
                    }
                } else {
                    process_triangles_no_indices(&positions, transform, ray_origin, ray_dir_vec, &mesh_handle)
                };

                // Update closest hit if we found a better one
                if let Some((hit_point, t, world_normal, tri_info)) = hit_result {
                    if closest_hit.is_none() || t < closest_hit.as_ref().unwrap().2 {
                        closest_hit = Some((entity, hit_point, t, entity_center, world_normal, tri_info));
                    }
                }
            }

            // If we found a hit, spawn a marker
            if let Some((hit_entity, hit_point, distance, _entity_center, hit_normal, tri_info)) =
                closest_hit
            {
                    // Log the hit and triangle diagnostics so we can identify the triangle on the mesh
                    info!(
                        "Custom raycast hit detected on {:?} {:?} at distance {:.2}, position: {:?}\nTriangle: {}",
                        hit_entity.to_string(),
                        hit_entity,
                        distance,
                        hit_point,
                        tri_info
                    );

                spawn_hit_marker(
                    &mut commands,
                    &mut meshes,
                    &mut materials,
                    hit_point,
                    hit_normal,
                    distance,
                    reference_half_extent,
                    ui_state.marker_duration_seconds,
                );
            } else {
                    warn!("Custom raycast: No hittable target intersection detected");
            }
        }
    }
}

/// A system that handles built-in picking events and spawns markers when objects are clicked.
/// 
/// This system uses Bevy's built-in picking infrastructure, which is more performant but
/// provides less detailed hit information compared to the custom raycast system.
pub fn builtin_picking_system(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    ui_state: Res<UiState>,
    mut click_events: EventReader<Pointer<Click>>,
    hittable_target_q: Query<(Entity, &GlobalTransform, &Mesh3d), With<HittableTarget>>,
    camera_q: Query<(&Camera, &GlobalTransform)>,
) {
    // Only run if picking mode is BuiltIn
    if ui_state.picking_mode != PickingMode::BuiltIn {
        return;
    }

    for click_event in click_events.read() {

        debug!("Bevy picking: Received click event: target={:?}, hit_data={:?}", click_event.target, click_event.hit);

        // Check if the target entity has a Mesh3d component
        let has_mesh = hittable_target_q.iter().any(|(entity, _, _)| entity == click_event.target);
        debug!("Bevy picking: Target entity has Mesh3d: {}", has_mesh);

        // Get the hit position from the click event
        let hit_data = &click_event.hit;
        
        // Only proceed if we have valid position and normal data
        if let (Some(hit_point), Some(hit_normal)) = (hit_data.position, hit_data.normal) {
            let target_entity = click_event.target;

            info!("Bevy picking: Hit detected on entity {:?} at position: {:?}", target_entity, hit_point);

            if !ui_state.show_debug_ray {
                warn!("Bevy picking: Debug ray is disabled, not spawning marker.");
                continue;
            }

            // Calculate actual distance from camera to hit point (matching custom raycast system)
            // Find the active camera to get proper distance calculation
            let distance = if let Some((_camera, camera_transform)) = camera_q.iter().find(|(cam, _)| cam.is_active) {
                // Calculate actual distance from camera to hit point
                let camera_pos = camera_transform.translation();
                (hit_point - camera_pos).length()
            } else {
                // Fallback: use distance from world origin if no active camera found
                hit_point.length()
            };
            
            let reference_half_extent = 0.5; // Match the custom raycast system

                info!("Bevy picking: Distance={:.2}", distance);

            spawn_hit_marker(
                &mut commands,
                &mut meshes,
                &mut materials,
                hit_point,
                hit_normal,
                distance,
                reference_half_extent,
                ui_state.marker_duration_seconds,
            );

                info!("Bevy picking: Marker spawned at: {:?}", hit_point);
        }
    }
}

/// Helper function to spawn a hit marker sphere at the specified location.
fn spawn_hit_marker(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    hit_point: Vec3,
    hit_normal: Vec3,
    distance: f32,
    reference_half_extent: f32,
    marker_duration_seconds: f32,
) {
    // Calculate sphere radius to subtend the desired angular size at current distance.
    // Clamp the computed radius so the marker never visually detaches from the face.
    let angular_size_degrees = 0.3; // apparent angular size in degrees (tweakable)
    let angular_size_radians = angular_size_degrees * std::f32::consts::PI / 180.0;
    let desired_radius = angular_size_radians * distance / 2.0;
    // Never allow the marker to be larger than a percentage of the reference size
    let max_radius = reference_half_extent * 0.9; // keep marker slightly smaller than the reference object
    let min_radius = 0.01; // tiny lower bound so markers remain visible
    let sphere_radius = desired_radius.clamp(min_radius, max_radius);

        debug!("Hit marker: Distance={:.2}, desired_radius={:.4}, final_radius={:.4}", 
                 distance, desired_radius, sphere_radius);

    // Use the surface normal to offset the marker slightly inward to prevent z-fighting
    let offset_position = hit_point - hit_normal * (sphere_radius * 0.5);

    // Spawn a red sphere at the offset position (embedded halfway in surface)
    let marker_material = StandardMaterial {
        base_color: Color::srgb(1.0, 0.0, 0.0),
        emissive: LinearRgba::new(2.0, 0.0, 0.0, 1.0), // bright red emission
        ..default()
    };

    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(sphere_radius))),
        MeshMaterial3d(materials.add(marker_material)),
        Transform::from_translation(offset_position),
        EphemeralMarker {
            timer: Timer::from_seconds(marker_duration_seconds, TimerMode::Once),
        },
    ));
}
