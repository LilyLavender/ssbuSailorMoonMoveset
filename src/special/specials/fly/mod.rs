use super::*;

unsafe extern "C" fn palutena_tiara_fly_pre(weapon: &mut L2CWeaponCommon) -> L2CValue {
    StatusModule::init_settings(
        weapon.module_accessor, 
        smash::app::SituationKind(*SITUATION_KIND_AIR),  
        *WEAPON_KINETIC_TYPE_NORMAL,
        GROUND_CORRECT_KIND_AIR.into(), 
        smash::app::GroundCliffCheckKind(0), 
        false, 
        0, 
        0, 
        0, 
        0
    );
    0.into()
}

unsafe fn palutena_tiara_has_reflected(boma: *mut BattleObjectModuleAccessor) -> bool {
    let module = *((boma as *const u8).add(0x108) as *const *const u8);
    !module.is_null() && *module.add(0x7d) != 0
}

unsafe extern "C" fn palutena_tiara_fly_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    // Change motion
    MotionModule::change_motion(weapon.module_accessor, Hash40::new("shoot"), 0.0, 1.0, false, 0.0, false, false);
    
    // ReflectorModule bs
    VisibilityModule::set_whole(weapon.module_accessor, false);
    ReflectorModule::set_status(weapon.module_accessor, *WEAPON_PALUTENA_REFLECTIONBOARD_REFLECTOR_KIND_REFLECTOR, smash::app::ShieldStatus(*SHIELD_STATUS_NORMAL), 0);
    ReflectorModule::set_size(weapon.module_accessor, *WEAPON_PALUTENA_REFLECTIONBOARD_REFLECTOR_KIND_REFLECTOR, TIARA_REFLECT_SIZE, 0);
    ReflectorModule::set_attack_mul(weapon.module_accessor, TIARA_REFLECT_DAMAGE_MUL, 0);
    ReflectorModule::set_speed_mul(weapon.module_accessor, TIARA_REFLECT_SPEED_MUL, 0);
    ReflectorModule::set_life_mul(weapon.module_accessor, TIARA_REFLECT_LIFE_MUL, 0);
    
    // Set life
    WorkModule::set_int(weapon.module_accessor, TIARA_LIFE, *WEAPON_INSTANCE_WORK_ID_INT_LIFE);
    WorkModule::set_int(weapon.module_accessor, TIARA_LIFE, *WEAPON_INSTANCE_WORK_ID_INT_INIT_LIFE);
    
    // Set speed & accel
    let facing = PostureModule::lr(weapon.module_accessor);
    let speed_x: f32 = if facing == 1.0 { TIARA_SPEED } else { -TIARA_SPEED };
    let brake_x: f32 = if facing == 1.0 { -TIARA_BRAKE } else { TIARA_BRAKE };
    
    sv_kinetic_energy!(set_speed, weapon, *WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL, speed_x, 0.0);
    
    sv_kinetic_energy!(set_accel, weapon, *WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL, brake_x, 0.0);
    
    // Set scale
    PostureModule::set_scale(weapon.module_accessor, TIARA_SCALE, false);
    
    // Assign substatus
    weapon.global_table[SUB_STATUS].assign(&L2CValue::Ptr(palutena_tiara_fly_substatus as *const () as _));
    
    // Fastshift
    weapon.fastshift(L2CValue::Ptr(palutena_tiara_fly_main_loop as *const () as _))
}

unsafe extern "C" fn palutena_tiara_fly_substatus(weapon: &mut L2CWeaponCommon) {
    // Decrement life each frame
    let is_stop = StopModule::is_stop(weapon.module_accessor);
    if !is_stop {
        WorkModule::dec_int(weapon.module_accessor, *WEAPON_INSTANCE_WORK_ID_INT_LIFE);
    }
}

unsafe extern "C" fn palutena_tiara_fly_main_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    // Kill when life expires or touching surface
    let life = WorkModule::get_int(weapon.module_accessor, *WEAPON_INSTANCE_WORK_ID_INT_LIFE);
    let is_touch = GroundModule::is_touch(weapon.module_accessor, *GROUND_TOUCH_FLAG_ALL as u32);
    if life <= 0 || is_touch || palutena_tiara_has_reflected(weapon.module_accessor) {
        weapon.change_status(WEAPON_PALUTENA_REFLECTIONBOARD_STATUS_KIND_BREAK.into(), false.into());
    }
    
    0.into()
}

unsafe extern "C" fn palutena_tiara_fly_end(_weapon: &mut L2CWeaponCommon) -> L2CValue {
    0.into()
}

pub fn install() {
    Agent::new("palutena_reflectionboard")
        .set_costume(marked_costumes())
        .status(Pre, *WEAPON_PALUTENA_REFLECTIONBOARD_STATUS_KIND_SHOOT, palutena_tiara_fly_pre)
        .status(Main, *WEAPON_PALUTENA_REFLECTIONBOARD_STATUS_KIND_SHOOT, palutena_tiara_fly_main)
        .status(End, *WEAPON_PALUTENA_REFLECTIONBOARD_STATUS_KIND_SHOOT, palutena_tiara_fly_end)
        .install();
}