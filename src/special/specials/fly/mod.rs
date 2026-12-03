use super::*;

// Whether the barrier is a tiara or a wave
pub unsafe fn get_barrier_type(boma: *mut BattleObjectModuleAccessor) -> i32 {
    let owner_boma = sv_battle_object::module_accessor(WorkModule::get_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LINK_OWNER) as u32);
    WorkModule::get_int(owner_boma, FIGHTER_PALUTENA_INSTANCE_WORK_ID_INT_SPECIAL_N_WAVE_INDEX)
}

// True if barrier is wave (duh). Separate from get_barrier_type, as this can only be used before life is inited
pub unsafe fn palutena_barrier_is_wave(boma: *mut BattleObjectModuleAccessor) -> bool {
    WorkModule::get_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_INIT_LIFE) != TIARA_LIFE
}

// Scale wave
pub unsafe fn palutena_wave_scale(boma: *mut BattleObjectModuleAccessor) -> f32 {
    let age = SPECIAL_N_WAVE_LIFE - WorkModule::get_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LIFE);
    SPECIAL_N_WAVE_SCALE_START + SPECIAL_N_WAVE_SCALE_STEP * age as f32
}

fn palutena_wave_effect_handle(boma: *mut BattleObjectModuleAccessor) -> u32 {
    unsafe { WorkModule::get_float(boma, *WEAPON_PALUTENA_REFLECTIONBOARD_INSTANCE_WORK_ID_FLOAT_DAMAGE_STORE).to_bits() }
}

pub unsafe fn palutena_tiara_is_exist(owner_boma: *mut BattleObjectModuleAccessor) -> bool {
    let tiara_id = WorkModule::get_int64(owner_boma, FIGHTER_PALUTENA_INSTANCE_WORK_ID_INT_TIARA_ID);
    tiara_id != 0 && sv_battle_object::is_active(tiara_id as u32)
}

unsafe fn palutena_tiara_has_reflected(boma: *mut BattleObjectModuleAccessor) -> bool {
    let module = *((boma as *const u8).add(0x108) as *const *const u8);
    !module.is_null() && *module.add(0x7d) != 0
}

unsafe fn palutena_wave_reflector_off(boma: *mut BattleObjectModuleAccessor) {
    for group in 0..ReflectorModule::get_group_num(boma) as i32 {
        ReflectorModule::set_status_all(boma, smash::app::ShieldStatus(*SHIELD_STATUS_NONE), group);
    }
    ReflectorModule::sleep(boma, true);
}

unsafe fn kill_mirror_effect(boma: *mut BattleObjectModuleAccessor) {
    EffectModule::kill_kind(boma, Hash40::new("palutena_mirror"), false, true);
}

unsafe extern "C" fn palutena_barrier_fly_pre(weapon: &mut L2CWeaponCommon) -> L2CValue {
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

unsafe extern "C" fn palutena_barrier_fly_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let boma = weapon.module_accessor;
    let owner_boma = sv_battle_object::module_accessor(WorkModule::get_int(weapon.module_accessor, *WEAPON_INSTANCE_WORK_ID_INT_LINK_OWNER) as u32);
    let role = get_barrier_type(boma);
    kill_mirror_effect(boma);

    // Motion
    MotionModule::change_motion(boma, Hash40::new("shoot"), 0.0, 1.0, false, 0.0, false, false);
    VisibilityModule::set_whole(boma, false);

    // Speed by facing
    let facing = PostureModule::lr(boma);
    let dir = if facing == 1.0 { 1.0 } else { -1.0 };

    // Scout beam
    if role >= BARRIER_TYPE_SCOUT_BEAM {
        palutena_wave_reflector_off(boma);
        finalsmash::scout_beam_handler_init(weapon, (role - BARRIER_TYPE_SCOUT_BEAM) as usize);
        weapon.global_table[SUB_STATUS].assign(&L2CValue::Ptr(palutena_barrier_fly_substatus as *const () as _));
        return weapon.fastshift(L2CValue::Ptr(palutena_barrier_fly_main_loop as *const () as _));
    }

    // Handle separation between tiara and wave logic
    if role == BARRIER_TYPE_TIARA { // TIARA
        WorkModule::set_int64(owner_boma, (*boma).battle_object_id as u64, FIGHTER_PALUTENA_INSTANCE_WORK_ID_INT_TIARA_ID);
        WorkModule::set_int(boma, TIARA_LIFE, *WEAPON_INSTANCE_WORK_ID_INT_LIFE);
        WorkModule::set_int(boma, TIARA_LIFE, *WEAPON_INSTANCE_WORK_ID_INT_INIT_LIFE);

        // Reflector
        ReflectorModule::sleep(boma, false);
        ReflectorModule::set_status(boma, *WEAPON_PALUTENA_REFLECTIONBOARD_REFLECTOR_KIND_REFLECTOR, smash::app::ShieldStatus(*SHIELD_STATUS_NORMAL), 0);
        ReflectorModule::set_size(boma, *WEAPON_PALUTENA_REFLECTIONBOARD_REFLECTOR_KIND_REFLECTOR, TIARA_REFLECT_SIZE, 0);
        ReflectorModule::set_attack_mul(boma, TIARA_REFLECT_DAMAGE_MUL, 0);
        ReflectorModule::set_speed_mul(boma, TIARA_REFLECT_SPEED_MUL, 0);
        ReflectorModule::set_life_mul(boma, TIARA_REFLECT_LIFE_MUL, 0);

        // Set speed & size
        sv_kinetic_energy!(set_speed, weapon, *WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL, dir * TIARA_SPEED, 0.0);
        sv_kinetic_energy!(set_accel, weapon, *WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL, -dir * TIARA_BRAKE, 0.0);
        PostureModule::set_scale(boma, TIARA_SCALE, false);
    } else { // WAVES
        let init_life = if role < SPECIAL_N_WAVE_COUNT { SPECIAL_N_WAVE_LIFE } else { SPECIAL_N_WAVE_LIFE + 1 };
        WorkModule::set_int(boma, SPECIAL_N_WAVE_LIFE, *WEAPON_INSTANCE_WORK_ID_INT_LIFE);
        WorkModule::set_int(boma, init_life, *WEAPON_INSTANCE_WORK_ID_INT_INIT_LIFE);

        // Disable reflector
        palutena_wave_reflector_off(boma);

        // Summon at origin
        let origin = Vector3f {
            x: WorkModule::get_int(owner_boma, FIGHTER_PALUTENA_INSTANCE_WORK_ID_INT_SPECIAL_N_ORIGIN_X) as f32 / 100.0,
            y: WorkModule::get_int(owner_boma, FIGHTER_PALUTENA_INSTANCE_WORK_ID_INT_SPECIAL_N_ORIGIN_Y) as f32 / 100.0,
            z: PostureModule::pos_z(owner_boma),
        };
        PostureModule::set_pos(boma, &origin);

        // Set speed
        sv_kinetic_energy!(set_speed, weapon, *WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL, dir * SPECIAL_N_WAVE_SPEED, 0.0);
        sv_kinetic_energy!(set_accel, weapon, *WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL, 0.0, 0.0);
        sv_kinetic_energy!(set_brake, weapon, *WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL, 0.0, 0.0);
        sv_kinetic_energy!(set_stable_speed, weapon, *WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL, SPECIAL_N_WAVE_SPEED, 0.0);

        // Ring effect
        let pos = Vector3f { x: 0.0, y: 0.0, z: 0.0 };
        let rot = Vector3f { x: 0.0, y: 15.0, z: 90.0 };
        let handle = EffectModule::req_follow(boma, Hash40::new("moon_wave"), Hash40::new("top"), &pos, &rot, SPECIAL_N_WAVE_SCALE_START, true, 0, 0, 0, 0, 0, false, false) as u32;
        WorkModule::set_float(boma, f32::from_bits(handle), *WEAPON_PALUTENA_REFLECTIONBOARD_INSTANCE_WORK_ID_FLOAT_DAMAGE_STORE);
    }

    // :D
    weapon.global_table[SUB_STATUS].assign(&L2CValue::Ptr(palutena_barrier_fly_substatus as *const () as _));
    weapon.fastshift(L2CValue::Ptr(palutena_barrier_fly_main_loop as *const () as _))
}

unsafe extern "C" fn palutena_barrier_fly_substatus(weapon: &mut L2CWeaponCommon) {
    let boma = weapon.module_accessor;

    // Effects
    kill_mirror_effect(boma);

    // Ensure reflector is off for wave
    if palutena_barrier_is_wave(boma) {
        palutena_wave_reflector_off(boma);
    }

    // Dec life (both)
    if StopModule::is_stop(boma) {
        return;
    }

    // Scout beam
    if let Some(index) = finalsmash::scout_beam_handler_index(boma) {
        finalsmash::scout_beam_handler_update(weapon, index);
        return;
    }

    WorkModule::dec_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LIFE);
    
    // Change size (wave only)
    if palutena_barrier_is_wave(boma) {
        let scale = palutena_wave_scale(boma);
        let handle = palutena_wave_effect_handle(boma);
        if handle != 0 {
            EffectModule::set_scale(boma, handle, &Vector3f { x: scale, y: scale, z: scale });
        }
        AttackModule::set_size(boma, 0, SPECIAL_N_WAVE_HITBOX_SIZE * scale);
    }
}

unsafe extern "C" fn palutena_barrier_fly_main_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let boma = weapon.module_accessor;
    let life = WorkModule::get_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LIFE);
    let is_touch = GroundModule::is_touch(boma, *GROUND_TOUCH_FLAG_ALL as u32)
                && finalsmash::scout_beam_handler_index(boma).is_none();

    // Break once reflected (tiara only)
    let reflected = !palutena_barrier_is_wave(boma) && palutena_tiara_has_reflected(boma);
    if life <= 0 || is_touch || reflected {
        weapon.change_status(WEAPON_PALUTENA_REFLECTIONBOARD_STATUS_KIND_BREAK.into(), false.into());
    }
    
    0.into()
}

unsafe extern "C" fn palutena_barrier_fly_end(_weapon: &mut L2CWeaponCommon) -> L2CValue {
    0.into()
}

pub fn install() {
    Agent::new("palutena_reflectionboard")
        .set_costume(marked_costumes())
        .status(Pre, *WEAPON_PALUTENA_REFLECTIONBOARD_STATUS_KIND_SHOOT, palutena_barrier_fly_pre)
        .status(Main, *WEAPON_PALUTENA_REFLECTIONBOARD_STATUS_KIND_SHOOT, palutena_barrier_fly_main)
        .status(End, *WEAPON_PALUTENA_REFLECTIONBOARD_STATUS_KIND_SHOOT, palutena_barrier_fly_end)
        .install();
}
