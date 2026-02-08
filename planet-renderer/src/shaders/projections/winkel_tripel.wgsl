// Winkel Tripel Projection
// Modified arithmetic mean of Aitoff and Equirectangular projections

fn get_winkel_tripel(pt: RotatedPoint) -> vec3<f32> {
    // phi1 = acos(2/pi)
    let phi1 = acos(2.0 / PI);
    let alpha = acos(cos(pt.phi) * cos(pt.lambda / 2.0));

    // Sinc function: sin(x)/x, handling x -> 0 case
    var sinc_alpha = 1.0;
    if (abs(alpha) > 0.0001) {
        sinc_alpha = sin(alpha) / alpha;
    }

    // Term 1: Equirectangular (with phi1 standard parallel)
    let x1 = pt.lambda * cos(phi1);
    let y1 = pt.phi;

    // Term 2: Aitoff
    let term2_x = (2.0 * cos(pt.phi) * sin(pt.lambda / 2.0)) / sinc_alpha;
    let term2_y = sin(pt.phi) / sinc_alpha;

    let x = 0.5 * (x1 + term2_x);
    let y = 0.5 * (y1 + term2_y);

    return vec3<f32>(x, y, 0.0);
}
