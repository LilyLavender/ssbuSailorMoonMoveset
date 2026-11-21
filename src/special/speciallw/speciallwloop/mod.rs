use super::*;

// STATUS
unsafe extern "C" fn palutena_speciallwloop_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    StatusModule::init_settings(
        fighter.module_accessor,
        smash::app::SituationKind(*SITUATION_KIND_NONE),
        *FIGHTER_KINETIC_TYPE_UNIQ,
        GROUND_CORRECT_KIND_KEEP.into(),
        smash::app::GroundCliffCheckKind(*GROUND_CLIFF_CHECK_KIND_NONE),
        true,
        FIGHTER_STATUS_WORK_KEEP_FLAG_ALL_FLAG.into(),
        *FIGHTER_STATUS_WORK_KEEP_FLAG_ALL_INT,
        FIGHTER_STATUS_WORK_KEEP_FLAG_ALL_FLOAT.into(),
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

unsafe extern "C" fn palutena_speciallwloop_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    helper::palutena_heal_motion(fighter, "special_lw_loop", "special_air_lw_loop", true);
    fighter.sub_shift_status_main(L2CValue::Ptr(palutena_speciallwloop_main_loop as *const () as _))
}

unsafe extern "C" fn palutena_speciallwloop_main_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;

    // Heal
    let frame = fighter.global_table[STATUS_FRAME].get_i32();
    if frame > 0 && frame % SPECIAL_LW_HEAL_INTERVAL == 0 && helper::palutena_heal_available(boma) {
        // Heal
        let amount = helper::palutena_heal_next(boma);
        DamageModule::heal(boma, -amount, 0);
        WorkModule::add_int(boma, (amount * 100.0).round() as i32, FIGHTER_PALUTENA_INSTANCE_WORK_ID_INT_SPECIAL_LW_HEALED);
        if !WorkModule::is_flag(boma, FIGHTER_PALUTENA_INSTANCE_WORK_ID_FLAG_SPECIAL_LW_HEALED) {
            WorkModule::on_flag(boma, FIGHTER_PALUTENA_INSTANCE_WORK_ID_FLAG_SPECIAL_LW_HEALED);
            SoundModule::play_se(boma, Hash40::new("se_common_lifeup"), true, false, false, false, smash::app::enSEType(0));
        }

        // Sparkle effect
        if (frame / SPECIAL_LW_HEAL_INTERVAL) % 3 == 1 {
            let pos = Vector3f { x: 0.0, y: 0.0, z: 0.0 };
            let rot = Vector3f { x: 0.0, y: 0.0, z: 0.0 };
            EffectModule::req_follow(boma, Hash40::new("sys_recovery"), Hash40::new("top"), &pos, &rot, 1.0, true, 0, 0, 0, 0, 0, false, false);
        }
    }

    // Trans into end on release
    if ControlModule::check_button_off(boma, *CONTROL_PAD_BUTTON_SPECIAL)
    || !helper::palutena_heal_available(boma) {
        fighter.change_status(FIGHTER_PALUTENA_STATUS_KIND_SPECIAL_LW_END.into(), false.into());
        return 1.into();
    }

    helper::palutena_heal_situation_check(fighter, "special_lw_loop", "special_air_lw_loop");
    0.into()
}

unsafe extern "C" fn blank_status(_fighter: &mut L2CFighterCommon) -> L2CValue {
    0.into()
}

// ACMD
unsafe extern "C" fn palutena_game_speciallwloop(_agent: &mut L2CAgentBase) {}

unsafe extern "C" fn palutena_effect_speciallwloop(agent: &mut L2CAgentBase) {
    loop {
        wait(agent.lua_state_agent, 4.0);
        if macros::is_excute(agent) {
            macros::EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("stick"), 0, 8.5, 0, 0, 0, 0, 1, 2, 3, 3, 0, 0, 0, true);
        }
    }
}

unsafe extern "C" fn palutena_sound_speciallwloop(_agent: &mut L2CAgentBase) {}

unsafe extern "C" fn palutena_expression_speciallwloop(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_LR);
        ItemModule::set_have_item_visibility(agent.module_accessor, false, 0);
    }
}

pub fn install() {
    Agent::new("palutena")
        .set_costume(marked_costumes())
        .status(Pre, FIGHTER_PALUTENA_STATUS_KIND_SPECIAL_LW_LOOP, palutena_speciallwloop_pre)
        .status(Init, FIGHTER_PALUTENA_STATUS_KIND_SPECIAL_LW_LOOP, blank_status)
        .status(Main, FIGHTER_PALUTENA_STATUS_KIND_SPECIAL_LW_LOOP, palutena_speciallwloop_main)
        .status(Exec, FIGHTER_PALUTENA_STATUS_KIND_SPECIAL_LW_LOOP, blank_status)
        .status(End, FIGHTER_PALUTENA_STATUS_KIND_SPECIAL_LW_LOOP, blank_status)
        .status(Exit, FIGHTER_PALUTENA_STATUS_KIND_SPECIAL_LW_LOOP, blank_status)
        .game_acmd("game_speciallwloop", palutena_game_speciallwloop, Default)
        .game_acmd("game_specialairlwloop", palutena_game_speciallwloop, Default)
        .effect_acmd("effect_speciallwloop", palutena_effect_speciallwloop, Default)
        .effect_acmd("effect_specialairlwloop", palutena_effect_speciallwloop, Default)
        .sound_acmd("sound_speciallwloop", palutena_sound_speciallwloop, Default)
        .sound_acmd("sound_specialairlwloop", palutena_sound_speciallwloop, Default)
        .expression_acmd("expression_speciallwloop", palutena_expression_speciallwloop, Default)
        .expression_acmd("expression_specialairlwloop", palutena_expression_speciallwloop, Default)
        .install();
}
