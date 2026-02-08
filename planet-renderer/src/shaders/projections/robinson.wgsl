fn get_robinson(pt: RotatedPoint) -> vec3<f32> {
    // Robinson Projection
    // Interpolation based on 5-degree intervals
    
    // Table values (PLEN, PDFE)
    // 0: (1.0000, 0.0000)
    // 5: (0.9986, 0.0620)
    // 10: (0.9954, 0.1240)
    // ...
    // 90: (0.5322, 1.0000)
    
    // We can store these as arrays. Since WGSL arrays must be constant size, we use 19 elements.
    // PLEN (X scale)
    var X: array<f32, 19>;
    X[0] = 1.0000; X[1] = 0.9986; X[2] = 0.9954; X[3] = 0.9900; X[4] = 0.9822;
    X[5] = 0.9730; X[6] = 0.9600; X[7] = 0.9427; X[8] = 0.9216; X[9] = 0.8962;
    X[10] = 0.8679; X[11] = 0.8350; X[12] = 0.7986; X[13] = 0.7597; X[14] = 0.7186;
    X[15] = 0.6732; X[16] = 0.6213; X[17] = 0.5722; X[18] = 0.5322;

    // PDFE (Y scale)
    var Y: array<f32, 19>;
    Y[0] = 0.0000; Y[1] = 0.0620; Y[2] = 0.1240; Y[3] = 0.1860; Y[4] = 0.2480;
    Y[5] = 0.3100; Y[6] = 0.3720; Y[7] = 0.4340; Y[8] = 0.4958; Y[9] = 0.5571;
    Y[10] = 0.6176; Y[11] = 0.6769; Y[12] = 0.7346; Y[13] = 0.7903; Y[14] = 0.8435;
    Y[15] = 0.8936; Y[16] = 0.9394; Y[17] = 0.9761; Y[18] = 1.0000;

    let abs_lat = abs(pt.phi);
    let lat_deg = degrees(abs_lat);
    
    // Find index
    // Interval is 5 degrees.
    let index_float = lat_deg / 5.0;
    let i = i32(floor(index_float));
    let t = index_float - f32(i);
    
    // Clamp index to safe range [0, 17] for interpolation
    let idx = clamp(i, 0, 17);
    
    // Interpolate
    let x_factor = mix(X[idx], X[idx + 1], t);
    let y_factor = mix(Y[idx], Y[idx + 1], t);
    
    // Apply scale factors
    let R = 1.0;
    let x = 0.8487 * R * x_factor * pt.lambda;
    let y = 1.3523 * R * y_factor * sign(pt.phi); 
    
    return vec3<f32>(x, y, 0.0);
}
