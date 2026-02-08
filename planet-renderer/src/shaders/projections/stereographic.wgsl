// Stereographic Projection

fn get_stereographic(pt: RotatedPoint) -> vec3<f32> {
    let denom = max(1.0 + pt.p.z, 0.0001);
    
    // Scale by 2.0 to match Orthographic center scale
    return vec3<f32>(pt.p.xy * 2.0 / denom, 0.0);
}
