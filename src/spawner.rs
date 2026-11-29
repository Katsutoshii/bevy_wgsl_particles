use std::{marker::PhantomData, time::Duration};

use bevy::{
    app::{App, Plugin, Update},
    asset::Assets,
    ecs::{
        component::Component,
        name::Name,
        system::{Commands, Local, Query, Res, ResMut},
    },
    log::info,
    reflect::Reflect,
    render::storage::ShaderBuffer,
    time::{Time, Timer, TimerMode},
    transform::components::Transform,
};

use crate::{Effect, EffectInstance, ParticleAssets};

pub struct ParticleSpawnerPlugin<E: Effect> {
    pub _marker: PhantomData<E>,
}
impl<E: Effect> Plugin for ParticleSpawnerPlugin<E> {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, ParticleSpawner::<E>::update);
    }
}
impl<E: Effect> Default for ParticleSpawnerPlugin<E> {
    fn default() -> Self {
        Self {
            _marker: PhantomData,
        }
    }
}

/// Particle spawner component. Spawn this to add new live particles to the effect.
#[derive(Component, Clone, Debug, Reflect)]
#[require(Name::new("ParticleSpawner"))]
pub struct ParticleSpawner<E: Effect> {
    pub n: usize,
    pub timer: Timer,
    pub _marker: PhantomData<E>,
}
impl<E: Effect> ParticleSpawner<E> {
    pub fn new(n: usize, duration: Duration) -> Self {
        let mut timer = Timer::new(duration, TimerMode::Repeating);
        timer.almost_finish();
        Self {
            n,
            timer,
            _marker: PhantomData,
        }
    }
    pub fn update(
        commands: Commands,
        mut query: Query<(&mut Self, &Transform)>,
        time: Res<Time>,
        assets: Res<ParticleAssets<E>>,
        mut buffers: ResMut<Assets<ShaderBuffer>>,
        mut next_instance: Local<usize>,
    ) {
        let _ = commands;
        if E::max_instances() == 0 {
            return;
        }
        for (mut spawner, transform) in query.iter_mut() {
            if !spawner.timer.tick(time.delta()).is_finished() {
                continue;
            }
            if spawner.n == 0 {
                continue;
            }

            if let Some(mut buf) = buffers.get_mut(&assets.instances) {
                if let Some(instances) = buf.cast_slice_mut::<EffectInstance>() {
                    info!("Spawn!");
                    let instance = &mut instances[*next_instance];
                    instance.position = transform.translation;
                    instance.generation = instance.generation.wrapping_add(1);
                    *next_instance = (*next_instance + 1) % E::max_instances();
                    spawner.n -= 1;
                }
            }
        }
    }
}
impl<E: Effect> Default for ParticleSpawner<E> {
    fn default() -> Self {
        Self::new(1, Duration::from_secs(1))
    }
}
