//! Catalog defaults for trap fields a level file leaves out (`docs/GAME_DESIGN.md` 7).

pub fn hold_s() -> f32 {
    0.4
}
pub fn respawn_s() -> f32 {
    3.0
}
pub fn trigger_px() -> f32 {
    24.0
}
pub fn pop_time_s() -> f32 {
    0.1
}
pub fn crate_trigger_px() -> f32 {
    8.0
}
pub fn drop_delay_s() -> f32 {
    0.2
}
pub fn path_tiles() -> i32 {
    4
}
pub fn platform_speed() -> f32 {
    40.0
}
pub fn yes() -> bool {
    true
}
pub fn jet_period_s() -> f32 {
    2.4
}
pub fn jet_on_s() -> f32 {
    0.8
}
pub fn warn_s() -> f32 {
    0.6
}
pub fn two() -> u32 {
    2
}
pub fn three() -> u32 {
    3
}
pub fn four() -> u32 {
    4
}
pub fn fog_s() -> f32 {
    2.5
}
pub fn drip_s() -> f32 {
    0.6
}
pub fn fang_speed() -> f32 {
    260.0
}
pub fn boost() -> f32 {
    1.4
}
pub fn ghost_period_s() -> f32 {
    3.0
}
pub fn ghost_solid_s() -> f32 {
    1.8
}
pub fn wind_period_s() -> f32 {
    3.0
}
pub fn wind_on_s() -> f32 {
    1.2
}
pub fn wind_force() -> f32 {
    70.0
}
/// Playtest fix: at 24 px a running wolf reached the gate's column just as it came down,
/// so the gate killed anyone who did not stop inside a 17 px window they could not see.
/// From 56 px the gate is shut about 0.15 s before a running wolf gets there.
pub fn gate_trigger_px() -> f32 {
    56.0
}
pub fn slam_delay_s() -> f32 {
    0.3
}
pub fn reopen_s() -> f32 {
    2.0
}
pub fn stun_s() -> f32 {
    2.0
}
pub fn reveal_px() -> f32 {
    24.0
}
pub fn pendulum_length() -> u32 {
    3
}
pub fn pendulum_period_s() -> f32 {
    2.6
}
pub fn pendulum_angle_deg() -> f32 {
    55.0
}
pub fn tide_period_s() -> f32 {
    4.0
}
pub fn tide_rise_s() -> f32 {
    0.5
}
pub fn tide_high_s() -> f32 {
    1.2
}
