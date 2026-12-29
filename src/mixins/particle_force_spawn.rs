fn particle_force_spawn(
    engine: &mut ParticleEngine,
    options: &ParticleOptions,
    p: [f64; 3],
    v: [f64; 3],
    override_limiter: bool,
) -> ::core::ops::ControlFlow<()> {
    if !override_limiter
        && let ::core::option::Option::Some(name) = options.mod_particle.as_deref()
        && polytone_plus::should_force_spawn_particle(name)
    {
        engine.add_with(options, p, v, true, true);
        return ::core::ops::ControlFlow::Break(());
    }
    ::core::ops::ControlFlow::Continue(())
}
