use super::*;

// STATUS
unsafe extern "C" fn palutena_speciallw_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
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
        (*FIGHTER_LOG_MASK_FLAG_ATTACK_KIND_SPECIAL_LW | *FIGHTER_LOG_MASK_FLAG_ACTION_CATEGORY_ATTACK | *FIGHTER_LOG_MASK_FLAG_ACTION_TRIGGER_ON) as u64,
        FIGHTER_STATUS_ATTR_START_TURN.into(),
        FIGHTER_POWER_UP_ATTACK_BIT_SPECIAL_LW.into(),
        0
    );
    0.into()
}

unsafe extern "C" fn palutena_speciallw_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    WorkModule::off_flag(fighter.module_accessor, FIGHTER_PALUTENA_INSTANCE_WORK_ID_FLAG_SPECIAL_LW_HEALED);
    helper::palutena_heal_motion(fighter, "special_lw_start", "special_air_lw_start", true);
    fighter.sub_shift_status_main(L2CValue::Ptr(palutena_speciallw_main_loop as *const () as _))
}

unsafe extern "C" fn palutena_speciallw_main_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    if MotionModule::is_end(boma) {
        let held = ControlModule::check_button_on(boma, *CONTROL_PAD_BUTTON_SPECIAL);
        let next = if held && helper::palutena_heal_available(boma) {
            FIGHTER_PALUTENA_STATUS_KIND_SPECIAL_LW_LOOP
        } else {
            FIGHTER_PALUTENA_STATUS_KIND_SPECIAL_LW_END
        };
        fighter.change_status(next.into(), false.into());
        return 1.into();
    }
    helper::palutena_heal_situation_check(fighter, "special_lw_start", "special_air_lw_start");
    0.into()
}

unsafe extern "C" fn blank_status(_fighter: &mut L2CFighterCommon) -> L2CValue {
    0.into()
}

// ACMD
unsafe extern "C" fn palutena_game_speciallwstart(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 3.0);
    if macros::is_excute(agent) {
        if helper::palutena_heal_available(agent.module_accessor) {
            helper::palutena_heal_pulse(agent);
        }
    }
    wait(agent.lua_state_agent, 2.0);
    if macros::is_excute(agent) {
        AttackModule::clear_all(agent.module_accessor);
    }
}

unsafe extern "C" fn palutena_effect_speciallwstart(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 3.0);
    if macros::is_excute(agent) {
        if helper::palutena_heal_available(agent.module_accessor) {
            macros::EFFECT(agent, Hash40::new("sys_flash"), Hash40::new("top"), 0, 9, 0, 0, 0, 0, 1.6, 0, 0, 0, 0, 0, 0, true);
        }
    }
    frame(agent.lua_state_agent, 4.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("palutena_wand_light4"), Hash40::new("stick"), 0, 8.65, 0, 0, 0, 0, 1, true);
    }
}

unsafe extern "C" fn palutena_sound_speciallwstart(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 5.0);
    if macros::is_excute(agent) {
        macros::PLAY_SEQUENCE(agent, Hash40::new("seq_palutena_rnd_special_l01"));
    }
}

unsafe extern "C" fn palutena_expression_speciallwstart(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_LR);
        ItemModule::set_have_item_visibility(agent.module_accessor, false, 0);
    }
}

pub fn install() {
    Agent::new("palutena")
        .set_costume(marked_costumes())
        .status(Pre, *FIGHTER_STATUS_KIND_SPECIAL_LW, palutena_speciallw_pre)
        .status(Init, *FIGHTER_STATUS_KIND_SPECIAL_LW, blank_status)
        .status(Main, *FIGHTER_STATUS_KIND_SPECIAL_LW, palutena_speciallw_main)
        .status(Exec, *FIGHTER_STATUS_KIND_SPECIAL_LW, blank_status)
        .status(Exit, *FIGHTER_STATUS_KIND_SPECIAL_LW, blank_status)
        .status(End, *FIGHTER_STATUS_KIND_SPECIAL_LW, blank_status)
        .game_acmd("game_speciallwstart", palutena_game_speciallwstart, Default)
        .game_acmd("game_specialairlwstart", palutena_game_speciallwstart, Default)
        .effect_acmd("effect_speciallwstart", palutena_effect_speciallwstart, Default)
        .effect_acmd("effect_specialairlwstart", palutena_effect_speciallwstart, Default)
        .sound_acmd("sound_speciallwstart", palutena_sound_speciallwstart, Default)
        .sound_acmd("sound_specialairlwstart", palutena_sound_speciallwstart, Default)
        .expression_acmd("expression_speciallwstart", palutena_expression_speciallwstart, Default)
        .expression_acmd("expression_specialairlwstart", palutena_expression_speciallwstart, Default)
        .install();
}
