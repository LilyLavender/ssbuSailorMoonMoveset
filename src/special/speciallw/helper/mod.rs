use super::*;

// Damage next heal would heal (to handle reaching the max heal per stock)
pub unsafe fn palutena_heal_next(boma: *mut BattleObjectModuleAccessor) -> f32 {
    let healed = WorkModule::get_int(boma, FIGHTER_PALUTENA_INSTANCE_WORK_ID_INT_SPECIAL_LW_HEALED) as f32 / 100.0;
    SPECIAL_LW_HEAL_AMOUNT.min(SPECIAL_LW_HEAL_POOL - healed).min(DamageModule::damage(boma, 0))
}

// Whether there is anything to heal
pub unsafe fn palutena_heal_available(boma: *mut BattleObjectModuleAccessor) -> bool {
    palutena_heal_next(boma) > 0.01
}

// Burst hitbox
pub unsafe fn palutena_heal_pulse(agent: &mut L2CAgentBase) {
    macros::ATTACK(agent, 0, 0, Hash40::new("top"), 4.0, 361, 100, 60, 0, 14.0, 0.0, 9.0, 0.0, None, None, None, 1.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_magic"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_MAGIC, *ATTACK_REGION_MAGIC);
}

// Motion/kinetics shared by all three statuses
pub unsafe fn palutena_heal_motion(fighter: &mut L2CFighterCommon, ground: &str, air: &str, first: bool) {
    let boma = fighter.module_accessor;
    let motion;
    if fighter.global_table[SITUATION_KIND] != *SITUATION_KIND_GROUND {
        let fall_speed = KineticModule::get_sum_speed_y(boma, *KINETIC_ENERGY_RESERVE_ATTRIBUTE_MAIN).clamp(-SPECIAL_LW_AIR_FALL_SPEED, 0.0);
        KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_AIR_STOP);
        GroundModule::correct(boma, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
        sv_kinetic_energy!(set_brake, fighter, *FIGHTER_KINETIC_ENERGY_ID_STOP, SPECIAL_LW_BRAKE_X, 0.0);
        sv_kinetic_energy!(reset_energy, fighter, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY, *ENERGY_GRAVITY_RESET_TYPE_GRAVITY, 0.0, fall_speed, 0.0, 0.0, 0.0);
        sv_kinetic_energy!(set_accel, fighter, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY, -SPECIAL_LW_AIR_FALL_ACCEL);
        sv_kinetic_energy!(set_limit_speed, fighter, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY, SPECIAL_LW_AIR_FALL_SPEED);
        KineticModule::enable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY);
        motion = air;
    } else {
        KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_GROUND_STOP);
        GroundModule::correct(boma, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP));
        motion = ground;
    }
    if first {
        MotionModule::change_motion(boma, Hash40::new(motion), 0.0, 1.0, false, 0.0, false, false);
    } else {
        MotionModule::change_motion_inherit_frame(boma, Hash40::new(motion), -1.0, 1.0, 0.0, false, false);
    }
}

// Swap between ground/air animations
pub unsafe fn palutena_heal_situation_check(fighter: &mut L2CFighterCommon, ground: &str, air: &str) {
    if !StatusModule::is_changing(fighter.module_accessor)
    && fighter.global_table[PREV_SITUATION_KIND].get_i32() != fighter.global_table[SITUATION_KIND].get_i32() {
        palutena_heal_motion(fighter, ground, air, false);
    }
}
