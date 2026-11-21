use super::*;

// STATUS
unsafe extern "C" fn palutena_speciallwend_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    StatusModule::init_settings(
        fighter.module_accessor,
        smash::app::SituationKind(*SITUATION_KIND_NONE),
        *FIGHTER_KINETIC_TYPE_UNIQ,
        GROUND_CORRECT_KIND_KEEP.into(),
        smash::app::GroundCliffCheckKind(*GROUND_CLIFF_CHECK_KIND_NONE),
        true,
        0.into(),
        0,
        0.into(),
        0
    );
    FighterStatusModuleImpl::set_fighter_status_data(
        fighter.module_accessor,
        false,
        *FIGHTER_TREADED_KIND_NO_REAC,
        false,
        false,
        false,
        (*FIGHTER_LOG_MASK_FLAG_ATTACK_KIND_SPECIAL_LW | *FIGHTER_LOG_MASK_FLAG_ACTION_CATEGORY_ATTACK) as u64,
        0,
        FIGHTER_POWER_UP_ATTACK_BIT_SPECIAL_LW.into(),
        0
    );
    0.into()
}

unsafe extern "C" fn palutena_speciallwend_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    helper::palutena_heal_motion(fighter, "special_lw_end", "special_air_lw_end", true);
    fighter.sub_shift_status_main(L2CValue::Ptr(palutena_speciallwend_main_loop as *const () as _))
}

unsafe extern "C" fn palutena_speciallwend_main_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    if MotionModule::is_end(fighter.module_accessor) {
        let status = if fighter.global_table[SITUATION_KIND] == *SITUATION_KIND_GROUND {
            FIGHTER_STATUS_KIND_WAIT
        } else {
            FIGHTER_STATUS_KIND_FALL
        };
        fighter.change_status(status.into(), false.into());
        return 1.into();
    }
    helper::palutena_heal_situation_check(fighter, "special_lw_end", "special_air_lw_end");
    0.into()
}

unsafe extern "C" fn palutena_speciallwend_end(fighter: &mut L2CFighterCommon) -> L2CValue {
    AttackModule::clear_all(fighter.module_accessor);
    macros::EFFECT_OFF_KIND(fighter, Hash40::new("palutena_wand_light4"), false, false);
    0.into()
}

unsafe extern "C" fn blank_status(_fighter: &mut L2CFighterCommon) -> L2CValue {
    0.into()
}

// ACMD
unsafe extern "C" fn palutena_game_speciallwend(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 1.0);
    if macros::is_excute(agent) {
        if WorkModule::is_flag(agent.module_accessor, FIGHTER_PALUTENA_INSTANCE_WORK_ID_FLAG_SPECIAL_LW_HEALED) {
            helper::palutena_heal_pulse(agent);
        }
    }
    wait(agent.lua_state_agent, 2.0);
    if macros::is_excute(agent) {
        AttackModule::clear_all(agent.module_accessor);
    }
}

unsafe extern "C" fn palutena_effect_speciallwend(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 1.0);
    if macros::is_excute(agent) {
        macros::EFFECT_OFF_KIND(agent, Hash40::new("palutena_wand_light4"), false, false);
        if WorkModule::is_flag(agent.module_accessor, FIGHTER_PALUTENA_INSTANCE_WORK_ID_FLAG_SPECIAL_LW_HEALED) {
            macros::EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("top"), 0, 9, 0, 0, 0, 0, 1.6, 0, 0, 0, 0, 0, 0, true);
            macros::EFFECT_FOLLOW_ALPHA(agent, Hash40::new("palutena_backlight"), Hash40::new("top"), 0, 10, 2, 0, 0, 0, 1, true, 0.7);
        }
    }
}

unsafe extern "C" fn palutena_sound_speciallwend(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 1.0);
    if macros::is_excute(agent) {
        if WorkModule::is_flag(agent.module_accessor, FIGHTER_PALUTENA_INSTANCE_WORK_ID_FLAG_SPECIAL_LW_HEALED) {
            macros::PLAY_SE(agent, Hash40::new("se_palutena_special_l02"));
        }
    }
}

unsafe extern "C" fn palutena_expression_speciallwend(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_LR);
    }
}

pub fn install() {
    Agent::new("palutena")
        .set_costume(marked_costumes())
        .status(Pre, FIGHTER_PALUTENA_STATUS_KIND_SPECIAL_LW_END, palutena_speciallwend_pre)
        .status(Init, FIGHTER_PALUTENA_STATUS_KIND_SPECIAL_LW_END, blank_status)
        .status(Main, FIGHTER_PALUTENA_STATUS_KIND_SPECIAL_LW_END, palutena_speciallwend_main)
        .status(Exec, FIGHTER_PALUTENA_STATUS_KIND_SPECIAL_LW_END, blank_status)
        .status(Exit, FIGHTER_PALUTENA_STATUS_KIND_SPECIAL_LW_END, blank_status)
        .status(End, FIGHTER_PALUTENA_STATUS_KIND_SPECIAL_LW_END, palutena_speciallwend_end)
        .game_acmd("game_speciallwend", palutena_game_speciallwend, Default)
        .game_acmd("game_specialairlwend", palutena_game_speciallwend, Default)
        .effect_acmd("effect_speciallwend", palutena_effect_speciallwend, Default)
        .effect_acmd("effect_specialairlwend", palutena_effect_speciallwend, Default)
        .sound_acmd("sound_speciallwend", palutena_sound_speciallwend, Default)
        .sound_acmd("sound_specialairlwend", palutena_sound_speciallwend, Default)
        .expression_acmd("expression_speciallwend", palutena_expression_speciallwend, Default)
        .expression_acmd("expression_specialairlwend", palutena_expression_speciallwend, Default)
        .install();
}
