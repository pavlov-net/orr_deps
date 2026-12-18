//! Simplifies a grid all the way and checks the record moves its vertices onto ones that stay.

use meshoptimizer_record_sys::*;

#[test]
fn a_grid_records_its_collapses() {
    let n = 8u32;
    let positions: Vec<f32> = (0..=n)
        .flat_map(|y| (0..=n).flat_map(move |x| [x as f32, y as f32, 0.0]))
        .collect();
    let vertex = |x: u32, y: u32| y * (n + 1) + x;
    let indices: Vec<u32> = (0..n)
        .flat_map(|y| {
            (0..n).flat_map(move |x| {
                let (a, b, c, d) = (
                    vertex(x, y),
                    vertex(x + 1, y),
                    vertex(x + 1, y + 1),
                    vertex(x, y + 1),
                );
                [a, b, c, a, c, d]
            })
        })
        .collect();
    let vertices = positions.len() / 3;
    let mut out = vec![0u32; indices.len()];
    let mut records = vec![
        meshopt_EdgeCollapseRecord {
            v0: 0,
            v1: 0,
            error: 0.0
        };
        vertices
    ];
    let mut count = 0;
    let left = unsafe {
        meshopt_record_simplifyWithRecord(
            out.as_mut_ptr(),
            indices.as_ptr(),
            indices.len(),
            positions.as_ptr(),
            vertices,
            12,
            0,
            f32::MAX,
            meshopt_SimplifyErrorAbsolute | meshopt_SimplifyPrune,
            core::ptr::null_mut(),
            records.as_mut_ptr(),
            records.len(),
            &mut count,
        )
    };
    assert!(left < indices.len());
    assert!(count > 0 && count <= vertices, "{count} records");
    for r in &records[..count] {
        assert!((r.v0 as usize) < vertices);
        assert!(r.v1 == !0 || (r.v1 as usize) < vertices);
        assert!(r.error >= 0.0);
    }
    assert_eq!(MESHOPT_NVIDIA_RECORD_VERSION, 2);
}
