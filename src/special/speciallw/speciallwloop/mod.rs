use super::*;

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

unsafe extern "C" fn palutena_speciallwloop_init(_fighter: &mut L2CFighterCommon) -> L2CValue {
    0.into()
}

unsafe extern "C" fn palutena_speciallwloop_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    WorkModule::set_int(fighter.module_accessor, 0, FIGHTER_PALUTENA_INSTANCE_WORK_ID_INT_CHARGE_FRAME_SPECIAL_LW);
    WorkModule::off_flag(fighter.module_accessor, *FIGHTER_PALUTENA_STATUS_SPECIAL_LW_FLAG_CONTINUE_MOT);
    helper::FUN_7100024ec0(fighter);
    fighter.sub_shift_status_main(L2CValue::Ptr(palutena_speciallwloop_main_loop as *const () as _))
}

unsafe extern "C" fn palutena_speciallwloop_main_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let is_off_button_special = ControlModule::check_button_off(fighter.module_accessor, *CONTROL_PAD_BUTTON_SPECIAL);
    if is_off_button_special {
        fighter.change_status(FIGHTER_PALUTENA_STATUS_KIND_SPECIAL_LW_END.into(), false.into());
        return 0.into();
    }

    let charge_frame = WorkModule::get_int(fighter.module_accessor, FIGHTER_PALUTENA_INSTANCE_WORK_ID_INT_CHARGE_FRAME_SPECIAL_LW);
    if charge_frame >= SPECIAL_LW_CHARGE_FRAME_MAX {
        fighter.change_status(FIGHTER_PALUTENA_STATUS_KIND_SPECIAL_LW_END.into(), false.into());
        return 0.into();
    }

    let is_changing = StatusModule::is_changing(fighter.module_accessor);
    if !is_changing {
        if fighter.global_table[PREV_SITUATION_KIND] != *SITUATION_KIND_GROUND {
            if fighter.global_table[SITUATION_KIND] == *SITUATION_KIND_GROUND {
                helper::FUN_7100024ec0(fighter);
            }
        } else {
            helper::FUN_7100024ec0(fighter);
        }
    }

    return 0.into();
}

unsafe extern "C" fn palutena_speciallwloop_exec(fighter: &mut L2CFighterCommon) -> L2CValue {
    WorkModule::inc_int(fighter.module_accessor, FIGHTER_PALUTENA_INSTANCE_WORK_ID_INT_CHARGE_FRAME_SPECIAL_LW);
    let charge_frame = WorkModule::get_int(fighter.module_accessor, FIGHTER_PALUTENA_INSTANCE_WORK_ID_INT_CHARGE_FRAME_SPECIAL_LW);
    if charge_frame == SPECIAL_LW_CHARGE_PARALYZE_FRAME {
        let pos = Vector3f { x: 0.0, y: 6.0, z: 0.0 };
        let rot = Vector3f { x: 0.0, y: 0.0, z: 0.0 };
        EffectModule::req_follow(fighter.module_accessor, Hash40::new("sys_smash_flash"), Hash40::new("havel"), &pos, &rot, 0.9, true, 0, 0, 0, 0, 0, false, false);
        SoundModule::play_se(fighter.module_accessor, Hash40::new("se_palutena_special_l01"), true, false, false, false, smash::app::enSEType(0));
    }
    0.into()
}

unsafe extern "C" fn palutena_speciallwloop_end(_fighter: &mut L2CFighterCommon) -> L2CValue {
    0.into()
}

unsafe extern "C" fn palutena_speciallwloop_exit(_fighter: &mut L2CFighterCommon) -> L2CValue {
    0.into()
}

unsafe extern "C" fn palutena_game_speciallwloop(agent: &mut L2CAgentBase) {
    macros::FT_MOTION_RATE(agent, 3.0);
}

unsafe extern "C" fn palutena_effect_speciallwloop(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 1.0);
    if macros::is_excute(agent) {
        macros::FOOT_EFFECT(agent, Hash40::new("sys_run_smoke"), Hash40::new("top"), -2, 0, 0, 0, 0, 0, 1, 10, 0, 4, 0, 0, 0, false);
        macros::EFFECT_FOLLOW(agent, Hash40::new("palutena_wand_light4"), Hash40::new("stick"), 0, 8.65, 0, 0, 0, 0, 1, true);
    }
    loop {
        wait(agent.lua_state_agent, 15.0);
        if macros::is_excute(agent) {
            macros::EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("stick"), 0, 8.5, 3, 0, 0, 0, 1, 2, 3, 3, 0, 0, 0, true);
        }
    }
}

unsafe extern "C" fn palutena_sound_speciallwloop(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 2.0);
    if macros::is_excute(agent) {
        macros::PLAY_SE(agent, Hash40::new("se_common_smash_start_03"));
    }
}

unsafe extern "C" fn palutena_expression_speciallwloop(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_L);
        ItemModule::set_have_item_visibility(agent.module_accessor, false, 0);
        ControlModule::set_rumble(agent.module_accessor, Hash40::new("rbkind_smashhold1"), 0, true, *BATTLE_OBJECT_ID_INVALID as u32);
    }
    frame(agent.lua_state_agent, 61.0);
    if macros::is_excute(agent) {
        ControlModule::set_rumble(agent.module_accessor, Hash40::new("rbkind_smashhold2"), 0, true, *BATTLE_OBJECT_ID_INVALID as u32);
    }
}

pub fn install() {
    Agent::new("palutena")
        .set_costume(marked_costumes())
        .status(Pre, FIGHTER_PALUTENA_STATUS_KIND_SPECIAL_LW_LOOP, palutena_speciallwloop_pre)
        .status(Init, FIGHTER_PALUTENA_STATUS_KIND_SPECIAL_LW_LOOP, palutena_speciallwloop_init)
        .status(Main, FIGHTER_PALUTENA_STATUS_KIND_SPECIAL_LW_LOOP, palutena_speciallwloop_main)
        .status(Exec, FIGHTER_PALUTENA_STATUS_KIND_SPECIAL_LW_LOOP, palutena_speciallwloop_exec)
        .status(End, FIGHTER_PALUTENA_STATUS_KIND_SPECIAL_LW_LOOP, palutena_speciallwloop_end)
        .status(Exit, FIGHTER_PALUTENA_STATUS_KIND_SPECIAL_LW_LOOP, palutena_speciallwloop_exit)
        .game_acmd("game_speciallwloop", palutena_game_speciallwloop, Default)
        .effect_acmd("effect_speciallwloop", palutena_effect_speciallwloop, Default)
        .sound_acmd("sound_speciallwloop", palutena_sound_speciallwloop, Default)
        .expression_acmd("expression_speciallwloop", palutena_expression_speciallwloop, Default)
        .install();
}
