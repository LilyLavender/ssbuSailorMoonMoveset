use super::*;

// Moon
// Neutral special
pub const SPECIAL_N_WAVE_COUNT: i32 = 6;                    // Number of wave projectiles spawned per neutral b
pub const SPECIAL_N_AIR_STALL_FRAMES: i32 = 14;             // Frames to stall momentum for
pub const SPECIAL_N_AIR_FALL_ACCEL: f32 = 0.02;             // Gravity after stalling
pub const SPECIAL_N_AIR_FALL_SPEED: f32 = 0.5;              // Max fall speed during neutral b
pub const SPECIAL_N_AIR_BRAKE_X: f32 = 0.1;                 // Horizontal air brake
pub const SPECIAL_N_WAVE_START_FRAME: f32 = 16.0;           // Frame the first wave spawns
pub const SPECIAL_N_WAVE_INTERVAL: f32 = 4.0;               // Frames between wave spawns
pub const SPECIAL_N_WAVE_LIFE: i32 = 44;                    // Life
pub const SPECIAL_N_WAVE_SPEED: f32 = 1.0;                  // Wave speed
pub const SPECIAL_N_ORIGIN_HEIGHT: f32 = 14.0;              // Wave spawn point offset y
pub const SPECIAL_N_WAVE_SCALE_START: f32 = 0.5;            // Wave effect scale at spawn
pub const SPECIAL_N_WAVE_SCALE_STEP: f32 = 0.03;            // Wave effect scale added per frame
pub const SPECIAL_N_WAVE_HITBOX_SIZE: f32 = 4.0;            // Hitbox size at size 1.0
// Up special
pub const SPECIAL_HI_LR_STICK_X: f32 = 0.25;                // Stick x needed to turn around at the start of the move
pub const SPECIAL_HI_DIR_STICK_X: f32 = 0.5;                // Stick x needed to angle sideways
pub const SPECIAL_HI_DIR_MUL: f32 = 26.0;                   // Strength of the sideways angle when the stick is held past DIR_STICK_X
pub const SPECIAL_HI_PASS_MUL: f32 = 0.65;                  // i forgor
pub const SPECIAL_HI_AIR_ACCEL_Y: f32 = 0.5;                // Gravity applied while rising
pub const SPECIAL_HI_AIR_START_X_MUL: f32 = 0.66;           // Multiplier on x speed at the start of the aerial version
pub const SPECIAL_HI_AIR_PASS_MUL: f32 = 0.78;              // i forgor
pub const SPECIAL_HI_FALL_X_MUL: f32 = 0.4;                 // Multiplier on x speed on fall
pub const SPECIAL_HI_LANDING_FRAME: i32 = 36;               // Landing lag
pub const SPECIAL_HI_ANGLE_WINDOW: i32 = 8;                 // Frame window to choose the angle
// Down special
pub const SPECIAL_LW_BRAKE_X: f32 = 0.02;                   // Horizontal decel in the air
pub const SPECIAL_LW_HEAL_AMOUNT: f32 = 0.6;                // Damage healed per heal
pub const SPECIAL_LW_HEAL_INTERVAL: i32 = 16;               // Frames between each heal
pub const SPECIAL_LW_HEAL_POOL: f32 = 10.0;                 // Total damage able to be healed per stock
pub const SPECIAL_LW_AIR_FALL_ACCEL: f32 = 0.02;            // Gravity while healing in the air
pub const SPECIAL_LW_AIR_FALL_SPEED: f32 = 0.5;             // Max fall speed while healing in the air

// Final Smash
pub const FINAL_WAIT_TIME: i32 = 78;                        // Frames between moon appearing and final beam appearing
pub const FINAL_BG_EXTRA_TIME: i32 = 40;                    // Frames background stays after beam ends
pub const SCOUT_BEAM_SPIN: f32 = 0.7;                       // Degrees per frame Scout beams rotate
pub const SCOUT_BEAM_INNER: f32 = 56.0;                     // Distance from moon center Scout beam hitbox starts
pub const SCOUT_BEAM_LENGTH: f32 = 500.0;                   // Length of Scout beam hitboxes (FROM MOON CENTER)
pub const SCOUT_BEAM_GROW_TIME: f32 = 60.0;                 // Frames a Scout beam hitbox takes to reach full length

// Tiara
pub const TIARA_LIFE: i32 = 180;                // Life
pub const TIARA_SPEED: f32 = 2.8;               // Initial speed x
pub const TIARA_BRAKE: f32 = 0.05;              // Horizontal decel for a parabolic path
pub const TIARA_SCALE: f32 = 0.8;               // Model scale
pub const TIARA_REFLECT_SIZE: f32 = 3.5;        // Reflector size
pub const TIARA_REFLECT_DAMAGE_MUL: f32 = 1.2;  // Reflector damage mul
pub const TIARA_REFLECT_SPEED_MUL: f32 = 0.9;   // Reflector speed mul
pub const TIARA_REFLECT_LIFE_MUL: f32 = 0.9;    // Reflector life mul
pub const BARRIER_TYPE_TIARA: i32 = 0;          // Value attached to the barrier article when it's Tiara. 1+ are waves
pub const BARRIER_TYPE_SCOUT_BEAM: i32 = 100;   // Value attached to the barrier article when it's a final smash beam (100-103)
pub const SCOUT_BEAM_INIT_LIFE: i32 = 9000;     // Init life for a final smash beam (9000-9003)

// Params
pub const PARAM_WALK_SPEED_MAX: f32 = 1.25;
pub const PARAM_GROUND_BRAKE: f32 = 0.1;
pub const PARAM_RUN_SPEED_MAX: f32 = 1.9;
pub const PARAM_RUN_ACCEL_MUL: f32 = 0.12;
pub const PARAM_DASH_SPEED: f32 = 2.0;
pub const PARAM_AIR_ACCEL_Y: f32 = 0.1;
pub const PARAM_AIR_SPEED_Y_STABLE: f32 = 1.2;
pub const PARAM_AIR_SPEED_X_STABLE: f32 = 1.2;
pub const PARAM_DAMAGE_FLY_TOP_AIR_ACCEL_Y: f32 = 0.069552;
pub const PARAM_DIVE_SPEED_Y: f32 = 1.78;
pub const PARAM_LANDING_ATTACK_AIR_FRAME_N: f32 = 14.0;
pub const PARAM_LANDING_ATTACK_AIR_FRAME_B: f32 = 12.0;
pub const PARAM_LANDING_ATTACK_AIR_FRAME_HI: f32 = 8.0;
pub const PARAM_WEIGHT: f32 = 94.0;
pub const PARAM_JUMP_COUNT_MAX: i32 = 3;
pub const PARAM_JUMP_INITIAL_Y: f32 = 18.15;
pub const PARAM_JUMP_Y: f32 = 33.0;
pub const PARAM_JUMP_AERIAL_Y: f32 = 33.0;
