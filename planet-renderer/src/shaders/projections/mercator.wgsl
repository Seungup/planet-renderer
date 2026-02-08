// Mercator Projection
// Uses 2D center offset for North-Up panning (like Google Maps)

fn get_mercator(pt: RotatedPoint) -> vec3<f32> {
    // Y: natural log of tan, scale matches radians
    // Clamp latitude to +/- 1.4844 (approx 85.05 deg), the Web Mercator limit.
    // This makes the map square (Y approx PI), matching standard map expectations.
    let merc_y = log(tan(PI / 4.0 + clamp(pt.phi, -1.4844, 1.4844) / 2.0));
    
    // Return straight coordinates without perspective skew
    return vec3<f32>(pt.lambda, merc_y, 0.0);
}
