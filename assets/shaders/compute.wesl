import bevy_wgsl_particles::particle::{ComputeInput, Particle, EffectInstance, frand3, pcg_hash, seed};

@group(0) @binding(0)
var<storage, read_write> particles: array<Particle>;
@group(0) @binding(1)
var<uniform> dt: f32;
@group(0) @binding(2)
var<storage, read> instances: array<EffectInstance>;
@group(0) @binding(3)
var<uniform> particles_per_instance: u32;

const half3 = vec3<f32>(0.5, 0.5, 0.5);
const white = vec4<f32>(1.0, 1.0, 1.0, 1.0);
const drag: f32 = 1.0;
const alpha_fade: f32 = 1.0;
const position_spawn_r: f32 = 10.0;
const velocity_factor: f32 = 2.0;
const effect_seed: u32 = 12345;

// Update the features of each particle.
@compute @workgroup_size(constants::WORKGROUP_SIZE_X)
fn update(in: ComputeInput) {
    let i = in.id.x;
    let instance = instances[i / particles_per_instance];

    // When generation mistmatched, particle needs to be re-initialized.
    if particles[i].generation != instance.generation {
        seed = pcg_hash(i ^ effect_seed ^ instance.generation);

        let offset = position_spawn_r * (frand3() - half3);
        particles[i].position = instance.position + offset;
        particles[i].velocity = velocity_factor * offset;
        particles[i].color = white;
        particles[i].lifetime = 1000.0;
        particles[i].generation = instance.generation;
    }

    if particles[i].lifetime <= 0.0 {
        particles[i].color.a = 0.0;
        return;
    }

    particles[i].velocity -= drag * particles[i].velocity * dt;
    particles[i].position += particles[i].velocity * dt;
    particles[i].color.a -= alpha_fade * dt;
    particles[i].lifetime -= dt;
}
