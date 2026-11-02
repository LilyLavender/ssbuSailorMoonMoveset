use super::*;

unsafe extern "C" fn palutena_tiara_game_shoot(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::ATTACK(agent, 0, 0, Hash40::new("top"), 5.5, 361, 22, 0, 55, 2.3, 0.0, 0.5, -7.0, Some(0.0), Some(0.5), Some(7.0), 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_SPEED, false, 0, 0.0, 20, true, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_magic"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_NONE);
    }
}

unsafe extern "C" fn palutena_tiara_effect_shoot(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        if get_value_float(agent.lua_state_agent, *SO_VAR_FLOAT_LR) < 0.0 {
            macros::EFFECT_FOLLOW(agent, Hash40::new("link_swordbeam"), Hash40::new("top"), 0, 0, 0, 0, 0, -10, 1, true);
        } else {
            macros::EFFECT_FOLLOW(agent, Hash40::new("link_swordbeam"), Hash40::new("top"), 0, 0, 0, 0, 0, 10, 1, true);
        }
    }
}

unsafe extern "C" fn palutena_tiara_sound_shoot(_agent: &mut L2CAgentBase) {}

unsafe extern "C" fn palutena_tiara_effect_break(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("link_swordbeam_hit"), Hash40::new("top"), 0, 0, 3, 0, 0, 0, 0.6, 0, 0, 0, 0, 0, 0, true);
        macros::LAST_EFFECT_SET_RATE(agent, 1.3);
    }
}

unsafe extern "C" fn palutena_tiara_sound_break(_agent: &mut L2CAgentBase) {}

pub fn install() {
    Agent::new("palutena_reflectionboard")
        .set_costume(marked_costumes())
        .game_acmd("game_shoot", palutena_tiara_game_shoot, Default)
        .effect_acmd("effect_shoot", palutena_tiara_effect_shoot, Default)
        .sound_acmd("sound_shoot", palutena_tiara_sound_shoot, Default)
        .effect_acmd("effect_break", palutena_tiara_effect_break, Default)
        .sound_acmd("sound_break", palutena_tiara_sound_break, Default)
        .install();
}
