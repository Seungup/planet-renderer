// Equal Earth Projection
// A visually pleasing equal-area pseudocylindrical projection

fn get_equal_earth(pt: RotatedPoint) -> vec3<f32> {
    // Lat/Lon are already in pt.phi and pt.lambda
    
    // Constants for Equal Earth
    let A1: f32 = 1.340264;
    let A2: f32 = -0.081106;
    let A3: f32 = 0.000893;
    let A4: f32 = 0.003796;
    let sqrt3: f32 = 1.7320508;
    
    // 1. Parametric latitude theta
    let theta = asin((sqrt3 / 2.0) * sin(pt.phi));

    // 2. Projected X
    let theta2 = theta * theta;
    let theta6 = theta2 * theta2 * theta2;
    let x = (2.0 * sqrt3 * pt.lambda * cos(theta)) / (3.0 * (A1 + 3.0 * A2 * theta2 + theta6 * (7.0 * A3 + 9.0 * A4 * theta2)));
    
    // 3. Projected Y
    let y = theta * (A1 + A2 * theta2 + theta6 * (A3 + A4 * theta2));
    
    return vec3<f32>(x, y, 0.0);
}
