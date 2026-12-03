use super::*;

unsafe extern "C" fn palutena_effect_appealhil(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 50.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("moon_appeal_feather"), Hash40::new("top"), 0, 18, 0, 0, 180, 0, 1, true);
    }
}

unsafe extern "C" fn palutena_effect_appealhir(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 50.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("moon_appeal_feather"), Hash40::new("top"), 0, 18, 0, 0, 0, 0, 1, true);
    }
}

unsafe extern "C" fn palutena_effect_appeals(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 19.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("moon_appeal_twinkle"), Hash40::new("footl"), 0, 0, 0, 0, 0, 0, 0.9, true);
    }
    frame(agent.lua_state_agent, 60.0);
    if macros::is_excute(agent) {
        macros::EFFECT_OFF_KIND(agent, Hash40::new("moon_appeal_twinkle"), false, false);
    }
}

unsafe extern "C" fn palutena_effect_appeallw(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 54.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("moon_appeal_twinkle"), Hash40::new("handr"), 0, 0, 0, 0, 0, 0, 0.7, true);
    }
    frame(agent.lua_state_agent, 60.0);
    if macros::is_excute(agent) {
        macros::EFFECT_OFF_KIND(agent, Hash40::new("moon_appeal_twinkle"), false, false);
    }
}

unsafe extern "C" fn palutena_effect_entryl(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::FLASH(agent, 0, 0, 0.039, 0.9);
        macros::EFFECT(agent, Hash40::new("moon_entry"), Hash40::new("top"), 0, 1, 0, 0, 180, 0, 1, 0, 0, 0, 0, 0, 0, true);
        ColorBlendModule::set_disable_camera_depth_influence(agent.module_accessor, true);
    }
    wait(agent.lua_state_agent, 16.0);
    if macros::is_excute(agent) {
        macros::FLASH_FRM(agent, 50, 0.784, 0.784, 1, 0);
    }
    wait(agent.lua_state_agent, 50.0);
    if macros::is_excute(agent) {
        macros::COL_NORMAL(agent);
        ColorBlendModule::set_disable_camera_depth_influence(agent.module_accessor, false);
    }
}

unsafe extern "C" fn palutena_effect_entryr(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::FLASH(agent, 0, 0, 0.039, 0.9);
        ColorBlendModule::set_disable_camera_depth_influence(agent.module_accessor, true);
        macros::EFFECT(agent, Hash40::new("moon_entry"), Hash40::new("top"), 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    wait(agent.lua_state_agent, 16.0);
    if macros::is_excute(agent) {
        macros::FLASH_FRM(agent, 50, 0.784, 0.784, 1, 0);
    }
    wait(agent.lua_state_agent, 50.0);
    if macros::is_excute(agent) {
        macros::COL_NORMAL(agent);
        ColorBlendModule::set_disable_camera_depth_influence(agent.module_accessor, false);
    }
}

unsafe extern "C" fn palutena_effect_escapen(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::FOOT_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
    }
    frame(agent.lua_state_agent, 5.0);
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("moon_escape_start"), Hash40::new("rot"), 0, 2, 0, 0, 0, 0, 0.7, 0, 0, 0, 0, 0, 0, true);
    }
    frame(agent.lua_state_agent, 18.0);
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("moon_escape_end"), Hash40::new("rot"), 0, 2, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, true);
    }
    frame(agent.lua_state_agent, 20.0);
}

unsafe extern "C" fn palutena_effect_escapef(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 4, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(agent.lua_state_agent, 5.0);
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("moon_escape_start"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 0.7, 0, 0, 0, 0, 0, 0, true);
        macros::FLASH(agent, 0.27, 1, 0.91, 0.1);
    }
    frame(agent.lua_state_agent, 9.0);
    if macros::is_excute(agent) {
        macros::FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -8, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
    }
    frame(agent.lua_state_agent, 16.0);
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("moon_escape_end"), Hash40::new("rot"), 0, 0, 3.5, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(agent.lua_state_agent, 18.0);
    if macros::is_excute(agent) {
        macros::COL_NORMAL(agent);
    }
}

unsafe extern "C" fn palutena_effect_escapeb(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 4, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(agent.lua_state_agent, 5.0);
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("moon_escape_start"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 0.7, 0, 0, 0, 0, 0, 0, true);
        macros::FLASH(agent, 0.27, 1, 0.91, 0.1);
    }
    frame(agent.lua_state_agent, 9.0);
    if macros::is_excute(agent) {
        macros::FOOT_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), 8, 0, 0, 0, 180, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
    }
    frame(agent.lua_state_agent, 16.0);
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("moon_escape_end"), Hash40::new("rot"), 0, 0, -1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(agent.lua_state_agent, 18.0);
    if macros::is_excute(agent) {
        macros::COL_NORMAL(agent);
    }
}

unsafe extern "C" fn palutena_effect_escapeair(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 5.0);
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("moon_escape_start"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 0.7, 0, 0, 0, 0, 0, 0, true);
    }
    frame(agent.lua_state_agent, 21.0);
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("moon_escape_end"), Hash40::new("rot"), 0, -8, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(agent.lua_state_agent, 23.0);
}

unsafe extern "C" fn palutena_effect_escapeairslide(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 8.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("moon_escape_twinkle"), Hash40::new("rot"), 0, 0, 0, 0, 0, 0, 1, true);
    }
}

unsafe extern "C" fn palutena_effect_cliffattack(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 18.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("moon_twinkle"), Hash40::new("toel"), 0, 0, 0, 0, 0, 0, 0.9, false);
    }
    frame(agent.lua_state_agent, 19.0);
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("sys_smash_flash"), Hash40::new("top"), 0, 5, -8, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
    frame(agent.lua_state_agent, 21.0);
    if macros::is_excute(agent) {
        macros::LANDING_EFFECT(agent, Hash40::new("sys_whirlwind_r"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.9, 0, 0, 0, 0, 0, 0, false);
    }
    frame(agent.lua_state_agent, 22.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("moon_cliffatk_arc"), Hash40::new("top"), 0, 4, 1, 11, 0, 180, 1, true);
    }
    frame(agent.lua_state_agent, 25.0);
    if macros::is_excute(agent) {
        macros::EFFECT_OFF_KIND(agent, Hash40::new("moon_twinkle"), false, false);
    }
}

unsafe extern "C" fn palutena_effect_cliffescape(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 14.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("moon_escape_twinkle"), Hash40::new("top"), 0, 7, 0, 0, 0, 0, 1, true);
    }
    frame(agent.lua_state_agent, 18.0);
    if macros::is_excute(agent) {
        macros::FOOT_EFFECT(agent, Hash40::new("sys_turn_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
    frame(agent.lua_state_agent, 28.0);
    if macros::is_excute(agent) {
        macros::LANDING_EFFECT(agent, Hash40::new("sys_down_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn palutena_effect_wait(_agent: &mut L2CAgentBase) {}

unsafe extern "C" fn palutena_effect_win(_agent: &mut L2CAgentBase) {}

unsafe extern "C" fn palutena_effect_downattackd(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 20.0);
    if macros::is_excute(agent) {
        macros::LANDING_EFFECT(agent, Hash40::new("sys_whirlwind_r"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn palutena_effect_downattacku(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 20.0);
    if macros::is_excute(agent) {
        macros::LANDING_EFFECT(agent, Hash40::new("sys_whirlwind_l"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn palutena_effect_slipattack(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 14.0);
    if macros::is_excute(agent) {
        macros::LANDING_EFFECT(agent, Hash40::new("sys_whirlwind_r"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
}

pub fn install() {
    Agent::new("palutena")
        .set_costume(marked_costumes())
        .effect_acmd("effect_appealhil", palutena_effect_appealhil, Default)
        .effect_acmd("effect_appealhir", palutena_effect_appealhir, Default)
        .effect_acmd("effect_appealsl", palutena_effect_appeals, Default)
        .effect_acmd("effect_appealsr", palutena_effect_appeals, Default)
        .effect_acmd("effect_appeallwl", palutena_effect_appeallw, Default)
        .effect_acmd("effect_appeallwr", palutena_effect_appeallw, Default)
        .effect_acmd("effect_entryl", palutena_effect_entryl, Default)
        .effect_acmd("effect_entryr", palutena_effect_entryr, Default)
        .effect_acmd("effect_escapen", palutena_effect_escapen, Default)
        .effect_acmd("effect_escapef", palutena_effect_escapef, Default)
        .effect_acmd("effect_escapeb", palutena_effect_escapeb, Default)
        .effect_acmd("effect_escapeair", palutena_effect_escapeair, Default)
        .effect_acmd("effect_escapeairslide", palutena_effect_escapeairslide, Default)
        .effect_acmd("effect_cliffattack", palutena_effect_cliffattack, Default)
        .effect_acmd("effect_cliffescape", palutena_effect_cliffescape, Default)
        .effect_acmd("effect_wait2", palutena_effect_wait, Default)
        .effect_acmd("effect_wait3", palutena_effect_wait, Default)
        .effect_acmd("effect_win1a", palutena_effect_win, Default)
        .effect_acmd("effect_win1b", palutena_effect_win, Default)
        .effect_acmd("effect_win2a", palutena_effect_win, Default)
        .effect_acmd("effect_win2b", palutena_effect_win, Default)
        .effect_acmd("effect_win3", palutena_effect_win, Default)
        .effect_acmd("effect_downattackd", palutena_effect_downattackd, Default)
        .effect_acmd("effect_downattacku", palutena_effect_downattacku, Default)
        .effect_acmd("effect_slipattack", palutena_effect_slipattack, Default)
        .install();
}
