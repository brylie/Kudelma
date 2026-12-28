// A face's mesh (ADR-0119): a grid of points, each with a brightness and a
// place on the scale of hues. The vertex stage turns them into a colour with
// the instance's stops and mixes in the light, so a style or a light that
// changes needs no new point. The UI layer's paint shaders come before it in
// the same module and hold the globals.

struct MeshIn {
    // Brightness, then the place on the scale of hues.
    @location(0) point: vec2<f32>,
    // Left, top, width, height, in world units.
    @location(1) place: vec4<f32>,
    @location(2) stop_0: vec4<f32>,
    @location(3) stop_1: vec4<f32>,
    @location(4) stop_2: vec4<f32>,
    @location(5) stop_3: vec4<f32>,
    @location(6) lit: vec4<f32>,
    // The corners' radius in world units, how far the brightest part turns to
    // white, and the points across and down.
    @location(7) params: vec4<f32>,
    // The light's reach ahead and behind in world units, and its lean.
    @location(8) reach: vec4<f32>,
    // Where the light is across, how strong it is, and 1 for everywhere.
    @location(9) light: vec4<f32>,
};

struct MeshOut {
    @builtin(position) position: vec4<f32>,
    // Premultiplied.
    @location(0) colour: vec4<f32>,
    // From the middle, in pixels.
    @location(1) local: vec2<f32>,
    // Half the size, then the corners' radius, in pixels.
    @location(2) @interpolate(flat) box_px: vec3<f32>,
};

@vertex
fn vs_mesh(@builtin(vertex_index) vi: u32, mesh: MeshIn) -> MeshOut {
    let columns = u32(mesh.params.z);
    let cell = vec2<f32>(f32(vi % columns), f32(vi / columns));
    let uv = cell / (mesh.params.zw - 1.0);
    let bright = mesh.point.x;

    let hue = mesh.point.y * 3.0;
    var colour = mix(mesh.stop_0.rgb, mesh.stop_1.rgb, clamp(hue, 0.0, 1.0));
    colour = mix(colour, mesh.stop_2.rgb, clamp(hue - 1.0, 0.0, 1.0));
    colour = mix(colour, mesh.stop_3.rgb, clamp(hue - 2.0, 0.0, 1.0));
    colour = mix(colour, vec3<f32>(1.0), smoothstep(0.55, 0.95, bright) * mesh.params.y);

    // Ahead of its middle the light is shorter than behind, and it leans to
    // the right as it goes up.
    let up = (0.5 - uv.y) * mesh.place.w;
    let off = (uv.x - mesh.light.x) * mesh.place.z - up * mesh.reach.z;
    let near = off / select(mesh.reach.y, mesh.reach.x, off > 0.0);
    let light = mesh.light.y * select(exp(-near * near), 1.0, mesh.light.z > 0.5);
    colour = mix(colour, mesh.lit.rgb, light);
    let alpha = clamp(bright * (1.0 + 1.3 * light), 0.0, 1.0);

    let px = px_per_world();
    var result: MeshOut;
    result.position = to_clip(mesh.place.xy + uv * mesh.place.zw);
    result.colour = vec4<f32>(colour * alpha, alpha);
    result.local = (uv - 0.5) * mesh.place.zw * px;
    result.box_px = vec3<f32>(mesh.place.zw * 0.5, mesh.params.x) * px;
    return result;
}

// A fixed number from 0 to 1 for a pixel, with no pattern the eye can see.
// Source: J. Jimenez, "Next Generation Post Processing in Call of Duty:
// Advanced Warfare", SIGGRAPH 2014, interleaved gradient noise.
fn grain(at: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(at, vec2<f32>(0.06711056, 0.00583715))));
}

@fragment
fn fs_mesh(v: MeshOut) -> @location(0) vec4<f32> {
    let radius = v.box_px.z;
    let q = abs(v.local) - v.box_px.xy + radius;
    let d = length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - radius;
    // Under one step of an 8-bit colour, so that a slow fade shows no bands.
    let noise = (grain(v.position.xy) - 0.5) * 0.9 / 255.0;
    let colour = v.colour.rgb + noise * clamp(v.colour.a * 32.0, 0.0, 1.0);
    return vec4<f32>(max(colour, vec3<f32>(0.0)), v.colour.a) * clamp(0.5 - d, 0.0, 1.0);
}
