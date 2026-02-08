fn get_gall_peters(pt: RotatedPoint) -> vec3<f32> {
    // Scale factors:
    // x = lon * cos(45deg) ~ lon * 0.7071
    // y = sin(lat) / cos(45deg) ~ sin(lat) * 1.4142
    
    // Standard Gall-Peters uses 45 degrees as standard parallel
    let x = pt.lambda * 0.70710678;
    let y = 1.41421356 * sin(pt.phi);
    
    return vec3<f32>(x, y, 0.0);
}
