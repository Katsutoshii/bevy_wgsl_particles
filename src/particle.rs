use bevy::{
    app::Plugin,
    color::{Color, LinearRgba},
    math::Vec3,
    render::render_resource::ShaderType,
    shader::load_shader_library,
};

pub struct ParticlePlugin;
impl Plugin for ParticlePlugin {
    fn build(&self, app: &mut bevy::app::App) {
        load_shader_library!(app, "particle.wesl");
    }
}

/// Defines common attributes of a particle.
/// WGPU is 4-byte aligned so we must group fields together
/// such that the layout is identical to that in WGPU.
#[derive(ShaderType, Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(C)]
pub struct Particle {
    pub position: Vec3,
    pub lifetime: f32,
    pub velocity: Vec3,
    pub generation: u32,
    pub color: LinearRgba,
}
impl Default for Particle {
    fn default() -> Self {
        Self {
            position: Vec3::ZERO,
            velocity: Vec3::ZERO,
            lifetime: 0.0,
            generation: 0,
            color: Color::WHITE.to_linear(),
        }
    }
}

/// Per-instance spawn parameters uploaded from CPU to GPU.
#[derive(ShaderType, Copy, Clone, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(C)]
pub struct EffectInstance {
    pub position: Vec3,
    pub generation: u32,
}
