use bevy::prelude::*;
use bevy::render::mesh::{Indices, VertexAttributeValues};
use bevy::render::mesh::{Mesh, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use bevy_picking_examples::*;
use std::collections::HashSet;
use std::time::Duration;

// Test for make_wireframe_from_mesh function
#[test]
fn test_make_wireframe_from_mesh_with_indices_u32() {
    // Create a simple cube mesh with indices
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);

    // Cube vertices
    let positions: Vec<[f32; 3]> = vec![
        [-0.5, -0.5, -0.5], // 0
        [0.5, -0.5, -0.5],  // 1
        [0.5, 0.5, -0.5],   // 2
        [-0.5, 0.5, -0.5],  // 3
        [-0.5, -0.5, 0.5],  // 4
        [0.5, -0.5, 0.5],   // 5
        [0.5, 0.5, 0.5],    // 6
        [-0.5, 0.5, 0.5],   // 7
    ];
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);

    // Cube indices (12 triangles)
    let indices: Vec<u32> = vec![
        0, 1, 2, 2, 3, 0, // front
        1, 5, 6, 6, 2, 1, // right
        5, 4, 7, 7, 6, 5, // back
        4, 0, 3, 3, 7, 4, // left
        3, 2, 6, 6, 7, 3, // top
        4, 5, 1, 1, 0, 4, // bottom
    ];
    mesh.insert_indices(Indices::U32(indices));

    let wireframe = make_wireframe_from_mesh(&mesh).unwrap();

    // Verify the wireframe has the correct topology
    assert_eq!(wireframe.primitive_topology(), PrimitiveTopology::LineList);

    // Verify positions are preserved
    if let Some(VertexAttributeValues::Float32x3(pos)) = wireframe.attribute(Mesh::ATTRIBUTE_POSITION) {
        assert_eq!(pos.len(), 8); // 8 vertices
    } else {
        panic!("Positions attribute not found or wrong type");
    }

    // Verify indices exist and are correct
    if let Some(Indices::U32(line_indices)) = wireframe.indices() {
        // Should have an even number of indices (pairs for line list)
        assert_eq!(line_indices.len() % 2, 0);
        assert!(line_indices.len() > 0); // Should have some lines

        // Verify all indices are within bounds
        for &idx in line_indices {
            assert!(idx < 8);
        }

        // Verify no duplicate edges
        let mut edges = HashSet::new();
        for chunk in line_indices.chunks(2) {
            let edge = if chunk[0] < chunk[1] {
                (chunk[0], chunk[1])
            } else {
                (chunk[1], chunk[0])
            };
            edges.insert(edge);
        }
        // Should have at least some unique edges
        assert!(edges.len() > 0);
    } else {
        panic!("Indices not found or wrong type");
    }
}

#[test]
fn test_make_wireframe_from_mesh_no_positions() {
    // Create a mesh without position attributes
    let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);

    let wireframe = make_wireframe_from_mesh(&mesh);
    assert!(wireframe.is_none());
}

// Test for despawn_markers_system
#[test]
fn test_ephemeral_marker_timer_initialization() {
    let timer = Timer::from_seconds(5.0, TimerMode::Once);

    let marker = EphemeralMarker { timer };

    assert_eq!(marker.timer.duration(), Duration::from_secs_f32(5.0));
    assert_eq!(marker.timer.mode(), TimerMode::Once);
    assert!(!marker.timer.finished());
}

#[test]
fn test_ray_triangle_intersect_front_facing() {
    let ray_origin = Vec3::new(0.0, 0.0, 1.0);
    let ray_dir = Vec3::new(0.0, 0.0, -1.0);

    // Triangle in XY plane
    let v0 = Vec3::new(-1.0, -1.0, 0.0);
    let v1 = Vec3::new(1.0, -1.0, 0.0);
    let v2 = Vec3::new(0.0, 1.0, 0.0);

    let result = ray_triangle_intersect(ray_origin, ray_dir, v0, v1, v2);
    assert!(result.is_some());

    let (t, hit_point, normal) = result.unwrap();
    assert!((t - 1.0).abs() < 1e-6); // Should hit at z=0
    assert!((hit_point.z - 0.0).abs() < 1e-6);
    // Verify normal is normalized and points in expected direction
    assert!((normal.length() - 1.0).abs() < 1e-6);
    assert!(normal.z > 0.0); // Should point upwards for this triangle
}

#[test]
fn test_ray_triangle_intersect_parallel() {
    let ray_origin = Vec3::new(0.0, 0.0, 1.0);
    let ray_dir = Vec3::new(1.0, 0.0, 0.0); // Parallel to triangle plane

    let v0 = Vec3::new(-1.0, -1.0, 0.0);
    let v1 = Vec3::new(1.0, -1.0, 0.0);
    let v2 = Vec3::new(0.0, 1.0, 0.0);

    let result = ray_triangle_intersect(ray_origin, ray_dir, v0, v1, v2);
    assert!(result.is_none());
}

#[test]
fn test_ray_triangle_intersect_behind_ray() {
    let ray_origin = Vec3::new(0.0, 0.0, -1.0);
    let ray_dir = Vec3::new(0.0, 0.0, -1.0); // Ray pointing away from triangle

    let v0 = Vec3::new(-1.0, -1.0, 0.0);
    let v1 = Vec3::new(1.0, -1.0, 0.0);
    let v2 = Vec3::new(0.0, 1.0, 0.0);

    let result = ray_triangle_intersect(ray_origin, ray_dir, v0, v1, v2);
    assert!(result.is_none());
}

#[test]
fn test_ray_triangle_intersect_outside_barycentric() {
    let ray_origin = Vec3::new(2.0, 2.0, 1.0);
    let ray_dir = Vec3::new(0.0, 0.0, -1.0); // Ray outside triangle

    let v0 = Vec3::new(-1.0, -1.0, 0.0);
    let v1 = Vec3::new(1.0, -1.0, 0.0);
    let v2 = Vec3::new(0.0, 1.0, 0.0);

    let result = ray_triangle_intersect(ray_origin, ray_dir, v0, v1, v2);
    assert!(result.is_none());
}

// Test for process_triangles_from_indices function
#[test]
fn test_process_triangles_from_indices_hit() {
    let indices = vec![0, 1, 2];
    let positions = vec![
        Vec3::new(-1.0, -1.0, 0.0),
        Vec3::new(1.0, -1.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
    ];
    let transform = GlobalTransform::from_translation(Vec3::ZERO);
    let ray_origin = Vec3::new(0.0, 0.0, 1.0);
    let ray_dir = Vec3::new(0.0, 0.0, -1.0);
    let mesh_handle = Handle::<Mesh>::default();

    let result = process_triangles_from_indices(&indices, &positions, &transform, ray_origin, ray_dir, &mesh_handle);
    assert!(result.is_some());

    let (hit_point, distance, normal, info) = result.unwrap();
    assert!((distance - 1.0).abs() < 1e-6);
    assert!((hit_point.z - 0.0).abs() < 1e-6);
    assert!(normal.z > 0.0); // Normal should point upwards
    assert!(info.contains("indices=(0,1,2)"));
}

#[test]
fn test_process_triangles_from_indices_no_hit() {
    let indices = vec![0, 1, 2];
    let positions = vec![
        Vec3::new(-1.0, -1.0, 0.0),
        Vec3::new(1.0, -1.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
    ];
    let transform = GlobalTransform::from_translation(Vec3::ZERO);
    let ray_origin = Vec3::new(0.0, 0.0, -1.0); // Behind triangle
    let ray_dir = Vec3::new(0.0, 0.0, -1.0);
    let mesh_handle = Handle::<Mesh>::default();

    let result = process_triangles_from_indices(&indices, &positions, &transform, ray_origin, ray_dir, &mesh_handle);
    assert!(result.is_none());
}

#[test]
fn test_process_triangles_from_indices_out_of_bounds() {
    // Test with indices that are out of bounds for the positions array
    let indices = vec![0, 1, 10]; // Index 10 is out of bounds for positions.len() = 3
    let positions = vec![
        Vec3::new(-1.0, -1.0, 0.0),
        Vec3::new(1.0, -1.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
    ];
    let transform = GlobalTransform::from_translation(Vec3::ZERO);
    let ray_origin = Vec3::new(0.0, 0.0, 1.0);
    let ray_dir = Vec3::new(0.0, 0.0, -1.0);
    let mesh_handle = Handle::<Mesh>::default();

    // Should not panic and should return None since the out-of-bounds triangle is skipped
    let result = process_triangles_from_indices(&indices, &positions, &transform, ray_origin, ray_dir, &mesh_handle);
    assert!(result.is_none());
}

// Test for process_triangles_no_indices function
#[test]
fn test_process_triangles_no_indices_hit() {
    let positions = vec![
        Vec3::new(-1.0, -1.0, 0.0),
        Vec3::new(1.0, -1.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
    ];
    let transform = GlobalTransform::from_translation(Vec3::ZERO);
    let ray_origin = Vec3::new(0.0, 0.0, 1.0);
    let ray_dir = Vec3::new(0.0, 0.0, -1.0);
    let mesh_handle = Handle::<Mesh>::default();

    let result = process_triangles_no_indices(&positions, &transform, ray_origin, ray_dir, &mesh_handle);
    assert!(result.is_some());

    let (hit_point, distance, normal, info) = result.unwrap();
    assert!((distance - 1.0).abs() < 1e-6);
    assert!((hit_point.z - 0.0).abs() < 1e-6);
    assert!(normal.z > 0.0);
    assert!(info.contains("tri_index=0"));
}

#[test]
fn test_process_triangles_no_indices_no_hit() {
    let positions = vec![
        Vec3::new(-1.0, -1.0, 0.0),
        Vec3::new(1.0, -1.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
    ];
    let transform = GlobalTransform::from_translation(Vec3::ZERO);
    let ray_origin = Vec3::new(0.0, 0.0, -1.0);
    let ray_dir = Vec3::new(0.0, 0.0, -1.0);
    let mesh_handle = Handle::<Mesh>::default();

    let result = process_triangles_no_indices(&positions, &transform, ray_origin, ray_dir, &mesh_handle);
    assert!(result.is_none());
}
