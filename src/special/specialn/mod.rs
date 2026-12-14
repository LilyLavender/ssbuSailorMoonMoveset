use super::*;

// ACMD
unsafe extern "C" fn palutena_game_specialn(agent: &mut L2CAgentBase) {
    macros::FT_MOTION_RATE(agent, 1.0);
    frame(agent.lua_state_agent, 1.0);
    if macros::is_excute(agent) {
        WorkModule::set_int(agent.module_accessor, 0, FIGHTER_PALUTENA_INSTANCE_WORK_ID_INT_SPECIAL_N_WAVE_INDEX);
    }
    frame(agent.lua_state_agent, SPECIAL_N_WAVE_START_FRAME - 3.0);
    if macros::is_excute(agent) {
        // Set origin at beginnning of move so every wave is spawned at the same position
        let origin_x = PostureModule::pos_x(agent.module_accessor);
        let origin_y = PostureModule::pos_y(agent.module_accessor) + SPECIAL_N_ORIGIN_HEIGHT;
        WorkModule::set_int(agent.module_accessor, (origin_x * 100.0) as i32, FIGHTER_PALUTENA_INSTANCE_WORK_ID_INT_SPECIAL_N_ORIGIN_X);
        WorkModule::set_int(agent.module_accessor, (origin_y * 100.0) as i32, FIGHTER_PALUTENA_INSTANCE_WORK_ID_INT_SPECIAL_N_ORIGIN_Y);
    }
    frame(agent.lua_state_agent, SPECIAL_N_WAVE_START_FRAME);
    macros::FT_MOTION_RATE(agent, 1.0);
    for _ in 0..SPECIAL_N_WAVE_COUNT {
        if macros::is_excute(agent) {
            WorkModule::inc_int(agent.module_accessor, FIGHTER_PALUTENA_INSTANCE_WORK_ID_INT_SPECIAL_N_WAVE_INDEX);
            ArticleModule::generate_article(agent.module_accessor, *FIGHTER_PALUTENA_GENERATE_ARTICLE_REFLECTIONBOARD, false, -1);
        }
        wait(agent.lua_state_agent, SPECIAL_N_WAVE_INTERVAL);
    }
}

unsafe extern "C" fn palutena_effect_specialn(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 8.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("sys_bomber_sweat"), Hash40::new("head"), 0, 2, 0, 0, 0, 0, 1, true);
    }
}

unsafe extern "C" fn palutena_sound_specialn(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 10.0);
    if macros::is_excute(agent) {
        macros::PLAY_SE(agent, Hash40::new("vc_palutena_damagefly01"));
    }
}

// STATUS
unsafe extern "C" fn palutena_specialn_init(fighter: &mut L2CFighterCommon) -> L2CValue {
    FUN_7100009d40(fighter);

    sv_kinetic_energy!(set_speed, fighter, *FIGHTER_KINETIC_ENERGY_ID_CONTROL, 0.0, 0.0);

    sv_kinetic_energy!(controller_set_accel_x_add, fighter, 0.0);

    KineticModule::unable_energy(fighter.module_accessor, *FIGHTER_KINETIC_ENERGY_ID_CONTROL);
    sv_kinetic_energy!(set_speed, fighter, *FIGHTER_KINETIC_ENERGY_ID_MOTION, 0.0, 0.0);

    KineticModule::unable_energy(fighter.module_accessor, *FIGHTER_KINETIC_ENERGY_ID_MOTION);
    return 0.into();
}

unsafe extern "C" fn FUN_7100009d40(fighter: &mut L2CFighterCommon) {
    let sum_speed_x = KineticModule::get_sum_speed_x(fighter.module_accessor, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN);
    let energy_reset_type = if fighter.global_table[SITUATION_KIND] == *SITUATION_KIND_AIR { *ENERGY_STOP_RESET_TYPE_AIR } else { *ENERGY_STOP_RESET_TYPE_GROUND };

    sv_kinetic_energy!(reset_energy, fighter, *FIGHTER_KINETIC_ENERGY_ID_STOP, energy_reset_type, 0.0, 0.0, 0.0, 0.0, 0.0);
    sv_kinetic_energy!(set_speed, fighter, *FIGHTER_KINETIC_ENERGY_ID_STOP, sum_speed_x, 0.0);
    KineticModule::enable_energy(fighter.module_accessor, *FIGHTER_KINETIC_ENERGY_ID_STOP);
}

unsafe extern "C" fn palutena_specialn_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    fighter.sub_status_pre_SpecialNCommon();
    StatusModule::init_settings(
        fighter.module_accessor,
        smash::app::SituationKind(*SITUATION_KIND_NONE),
        *FIGHTER_KINETIC_TYPE_UNIQ,
        GROUND_CORRECT_KIND_KEEP.into(),
        smash::app::GroundCliffCheckKind(*GROUND_CLIFF_CHECK_KIND_NONE),
        true,
        FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_FLAG.into(),
        *FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_INT,
        FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_FLOAT.into(),
        0
    );
    FighterStatusModuleImpl::set_fighter_status_data(
        fighter.module_accessor,
        false,
        *FIGHTER_TREADED_KIND_NO_REAC,
        false,
        false,
        false,
        (*FIGHTER_LOG_MASK_FLAG_ATTACK_KIND_SPECIAL_N | *FIGHTER_LOG_MASK_FLAG_ACTION_CATEGORY_ATTACK | *FIGHTER_LOG_MASK_FLAG_ACTION_TRIGGER_ON) as u64,
        FIGHTER_STATUS_ATTR_START_TURN.into(),
        FIGHTER_POWER_UP_ATTACK_BIT_SPECIAL_N.into(),
        0
    );
    0.into()
}

unsafe extern "C" fn palutena_specialn_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    if fighter.global_table[SITUATION_KIND] == *SITUATION_KIND_GROUND {
        WorkModule::on_flag(fighter.module_accessor, FIGHTER_PALUTENA_INSTANCE_WORK_ID_FLAG_SPECIAL_N_STALL_DONE);
        MotionModule::change_motion(fighter.module_accessor, Hash40::new("special_n"), 0.0, 1.0, false, 0.0, false, false);
    } else {
        WorkModule::off_flag(fighter.module_accessor, FIGHTER_PALUTENA_INSTANCE_WORK_ID_FLAG_SPECIAL_N_STALL_DONE);
        MotionModule::change_motion(fighter.module_accessor, Hash40::new("special_air_n"), 0.0, 1.0, false, 0.0, false, false);
    }
    fighter.sub_shift_status_main(L2CValue::Ptr(palutena_specialn_main_loop as *const () as _))
}

unsafe extern "C" fn palutena_specialn_main_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    // Trans to fall or wait at end
    let is_changing = StatusModule::is_changing(fighter.module_accessor);
    if !is_changing && MotionModule::is_end(fighter.module_accessor) {
        if fighter.global_table[SITUATION_KIND] != *SITUATION_KIND_GROUND {
            fighter.change_status(FIGHTER_STATUS_KIND_FALL.into(), false.into());
        } else {
            fighter.change_status(FIGHTER_STATUS_KIND_WAIT.into(), false.into());
        }
        return 1.into();
    }

    // End stall
    if !WorkModule::is_flag(fighter.module_accessor, FIGHTER_PALUTENA_INSTANCE_WORK_ID_FLAG_SPECIAL_N_STALL_DONE)
    && fighter.global_table[SITUATION_KIND] != *SITUATION_KIND_GROUND
    && fighter.global_table[STATUS_FRAME].get_i32() >= SPECIAL_N_AIR_STALL_FRAMES {
        WorkModule::on_flag(fighter.module_accessor, FIGHTER_PALUTENA_INSTANCE_WORK_ID_FLAG_SPECIAL_N_STALL_DONE);
        palutena_scream_air_kinetics(fighter);
    }

    if fighter.sub_transition_group_check_air_cliff().get_bool() {
        return 1.into();
    }
    if fighter.sub_wait_ground_check_common(false.into()).get_bool()
    || fighter.sub_air_check_fall_common().get_bool() {
        return 1.into();
    }

    if !is_changing
    && fighter.global_table[PREV_SITUATION_KIND] != *SITUATION_KIND_GROUND
    && fighter.global_table[SITUATION_KIND] != *SITUATION_KIND_GROUND {
        return 0.into();
    }

    let motion;
    if fighter.global_table[SITUATION_KIND] != *SITUATION_KIND_GROUND {
        fighter.set_situation(SITUATION_KIND_AIR.into());
        GroundModule::correct(fighter.module_accessor, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
        KineticModule::change_kinetic(fighter.module_accessor, *FIGHTER_KINETIC_TYPE_AIR_STOP);
        if fighter.global_table[PREV_SITUATION_KIND] == *SITUATION_KIND_GROUND {
            WorkModule::on_flag(fighter.module_accessor, FIGHTER_PALUTENA_INSTANCE_WORK_ID_FLAG_SPECIAL_N_STALL_DONE);
        }
        palutena_scream_air_kinetics(fighter);
        motion = "special_air_n";
    } else {
        fighter.set_situation(SITUATION_KIND_GROUND.into());
        GroundModule::correct(fighter.module_accessor, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP_ATTACK));
        KineticModule::change_kinetic(fighter.module_accessor, *FIGHTER_KINETIC_TYPE_GROUND_STOP);
        motion = "special_n";
    }
    if is_changing {
        MotionModule::change_motion(fighter.module_accessor, Hash40::new(motion), 0.0, 1.0, false, 0.0, false, false);
    } else {
        MotionModule::change_motion_inherit_frame(fighter.module_accessor, Hash40::new(motion), -1.0, 1.0, 0.0, false, false);
    }
    return 0.into();
}

// Helper to handle stalling w/ sv_kinetic_energy
unsafe fn palutena_scream_air_kinetics(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    sv_kinetic_energy!(set_speed, fighter, *FIGHTER_KINETIC_ENERGY_ID_STOP, 0.0, 0.0);
    sv_kinetic_energy!(set_brake, fighter, *FIGHTER_KINETIC_ENERGY_ID_STOP, SPECIAL_N_AIR_BRAKE_X, 0.0);
    sv_kinetic_energy!(reset_energy, fighter, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY, *ENERGY_GRAVITY_RESET_TYPE_GRAVITY, 0.0, 0.0, 0.0, 0.0, 0.0);
    if WorkModule::is_flag(boma, FIGHTER_PALUTENA_INSTANCE_WORK_ID_FLAG_SPECIAL_N_STALL_DONE) {
        sv_kinetic_energy!(set_accel, fighter, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY, -SPECIAL_N_AIR_FALL_ACCEL);
        sv_kinetic_energy!(set_limit_speed, fighter, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY, SPECIAL_N_AIR_FALL_SPEED);
        KineticModule::enable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY);
    } else {
        KineticModule::unable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY);
    }
}

unsafe extern "C" fn palutena_specialn_end(_fighter: &mut L2CFighterCommon) -> L2CValue {
    0.into()
}

pub fn install() {
    Agent::new("palutena")
        .set_costume(marked_costumes())
        .game_acmd("game_specialn", palutena_game_specialn, Default)
        .effect_acmd("effect_specialn", palutena_effect_specialn, Default)
        .sound_acmd("sound_specialn", palutena_sound_specialn, Default)
        .game_acmd("game_specialairn", palutena_game_specialn, Default)
        .effect_acmd("effect_specialairn", palutena_effect_specialn, Default)
        .sound_acmd("sound_specialairn", palutena_sound_specialn, Default)
        .status(Init, *FIGHTER_STATUS_KIND_SPECIAL_N, palutena_specialn_init)
        .status(Pre, *FIGHTER_STATUS_KIND_SPECIAL_N, palutena_specialn_pre)
        .status(Main, *FIGHTER_STATUS_KIND_SPECIAL_N, palutena_specialn_main)
        .status(End, *FIGHTER_STATUS_KIND_SPECIAL_N, palutena_specialn_end)
        .install();
}
