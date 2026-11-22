use super::*;

unsafe extern "C" fn palutena_barrier_game_shoot(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        let role = fly::get_barrier_type(agent.module_accessor);
        if role >= BARRIER_TYPE_SCOUT_BEAM {
            // Scout beam
            // Hitbox is summoned in the status
        } else if role == BARRIER_TYPE_TIARA {
            // Tiara
            macros::ATTACK(agent, 0, 0, Hash40::new("top"), 4.2, 361, 22, 0, 55, 2.3, 0.0, 0.5, -7.0, Some(0.0), Some(0.5), Some(7.0), 1.0, 1.5, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 20, true, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_magic"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_NONE);
        } else if role < SPECIAL_N_WAVE_COUNT {
            // Normal wave
            let size = SPECIAL_N_WAVE_HITBOX_SIZE * SPECIAL_N_WAVE_SCALE_START;
            macros::ATTACK(agent, 0, 0, Hash40::new("top"), 1.2, 366, 100, 30, 0, size, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_NONE);
        } else {
            // Final wave
            let size = SPECIAL_N_WAVE_HITBOX_SIZE * SPECIAL_N_WAVE_SCALE_START;
            macros::ATTACK(agent, 0, 0, Hash40::new("top"), 5.0, 60, 90, 0, 50, size, 0.0, 0.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_paralyze"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_NONE);
        }
    }
}

unsafe extern "C" fn palutena_barrier_effect_shoot(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        // Only spawn effect for Tiara
        if fly::get_barrier_type(agent.module_accessor) != BARRIER_TYPE_TIARA { return; }

        if get_value_float(agent.lua_state_agent, *SO_VAR_FLOAT_LR) < 0.0 {
            macros::EFFECT_FOLLOW(agent, Hash40::new("palutena_tiara"), Hash40::new("top"), 0, 0, 0, 0, 0, -10, 1, true);
        } else {
            macros::EFFECT_FOLLOW(agent, Hash40::new("palutena_tiara"), Hash40::new("top"), 0, 0, 0, 0, 0, 10, 1, true);
        }
    }
}

unsafe extern "C" fn palutena_barrier_sound_shoot(_agent: &mut L2CAgentBase) {}

unsafe extern "C" fn palutena_barrier_effect_break(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        // Only spawn effect for Tiara
        if fly::palutena_barrier_is_wave(agent.module_accessor) { return; }

        macros::EFFECT(agent, Hash40::new("palutena_tiara_hit"), Hash40::new("top"), 0, 0, 3, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 0, true);
        macros::LAST_EFFECT_SET_RATE(agent, 1.3);
    }
}

unsafe extern "C" fn palutena_barrier_sound_break(_agent: &mut L2CAgentBase) {}

pub fn install() {
    Agent::new("palutena_reflectionboard")
        .set_costume(marked_costumes())
        .game_acmd("game_shoot", palutena_barrier_game_shoot, Default)
        .effect_acmd("effect_shoot", palutena_barrier_effect_shoot, Default)
        .sound_acmd("sound_shoot", palutena_barrier_sound_shoot, Default)
        .effect_acmd("effect_break", palutena_barrier_effect_break, Default)
        .sound_acmd("sound_break", palutena_barrier_sound_break, Default)
        .install();
}
