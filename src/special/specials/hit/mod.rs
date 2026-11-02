use super::*;

unsafe extern "C" fn palutena_tiara_break_pre(weapon: &mut L2CWeaponCommon) -> L2CValue {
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

unsafe extern "C" fn palutena_tiara_break_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    MotionModule::change_motion(weapon.module_accessor, Hash40::new("break"), 0.0, 1.0, false, 0.0, false, false);
    ReflectorModule::set_status(weapon.module_accessor, *WEAPON_PALUTENA_REFLECTIONBOARD_REFLECTOR_KIND_REFLECTOR, smash::app::ShieldStatus(*SHIELD_STATUS_NONE), 0);
    EffectModule::detach_all(weapon.module_accessor, 5);
    // Fastshift
    weapon.fastshift(L2CValue::Ptr(palutena_tiara_break_main_loop as *const () as _))
}

unsafe extern "C" fn palutena_tiara_break_main_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let status_frame = weapon.global_table[STATUS_FRAME].get_f32();
    if status_frame > 1.0 {
        notify_event_msc_cmd!(weapon, Hash40::new("wn_msc_cmd_self_wn_remove"));
    }
    0.into()
}

unsafe extern "C" fn palutena_tiara_break_end(_weapon: &mut L2CWeaponCommon) -> L2CValue {
    0.into()
}

pub fn install() {
    Agent::new("palutena_reflectionboard")
        .set_costume(marked_costumes())
        .status(Pre, *WEAPON_PALUTENA_REFLECTIONBOARD_STATUS_KIND_BREAK, palutena_tiara_break_pre)
        .status(Main, *WEAPON_PALUTENA_REFLECTIONBOARD_STATUS_KIND_BREAK, palutena_tiara_break_main)
        .status(End, *WEAPON_PALUTENA_REFLECTIONBOARD_STATUS_KIND_BREAK, palutena_tiara_break_end)
        .install();
}