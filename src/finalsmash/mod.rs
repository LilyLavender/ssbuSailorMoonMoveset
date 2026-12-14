use super::*;

const SCOUT_BEAMS: [&str; 4] = ["moon_beam_mercury", "moon_beam_mars", "moon_beam_jupiter", "moon_beam_venus"];
const SCOUT_BEAM_ANGLES: [f32; 4] = [135.0, 45.0, 225.0, 315.0];
const SCOUT_BEAM_STARTS: [f32; 4] = [14.0, 38.0, 62.0, 86.0];
const SCOUT_BEAM_END: f32 = 219.0;

// Ret angle of beam given beam no & frame
fn scout_beam_angle(index: usize, frame: f32) -> f32 {
    SCOUT_BEAM_ANGLES[index] + (frame - SCOUT_BEAM_STARTS[3]).max(0.0) * SCOUT_BEAM_SPIN
}

unsafe extern "C" fn palutena_blackhole_game_blackhole(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 11.0);
    if macros::is_excute(agent) {
        macros::AREA_WIND_2ND_RAD_arg9(agent, 0, 4, -0.1, 1000, 1, 0, 0, 110, 80);
    }
    for step in 0..(SCOUT_BEAM_END as i32 - 11) {
        if macros::is_excute(agent) {
            // Summon hitbox
            let damage = if step % 12 == 0 { 0.6 } else { 0.0 };
            macros::ATTACK(agent, 0, 0, Hash40::new("top"), damage, 366, 100, 50, 0, 36.0, 0.0, 0.0, 0.0, None, None, None, 0.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, f32::NAN, 0.0, 1, false, false, true, true, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_FIGHTER, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_NONE, *ATTACK_REGION_NONE);
            AttackModule::set_final_finish_cut_in(agent.module_accessor, 0, true, true, -1.0, false);
            // Summon each beam
            let now = 11.0 + step as f32;
            for index in 0..4 {
                if now == SCOUT_BEAM_STARTS[index] {
                    let owner_boma = sv_battle_object::module_accessor(WorkModule::get_int(agent.module_accessor, *WEAPON_INSTANCE_WORK_ID_INT_LINK_OWNER) as u32);
                    WorkModule::set_int(owner_boma, BARRIER_TYPE_SCOUT_BEAM + index as i32, FIGHTER_PALUTENA_INSTANCE_WORK_ID_INT_SPECIAL_N_WAVE_INDEX);
                    ArticleModule::generate_article(owner_boma, *FIGHTER_PALUTENA_GENERATE_ARTICLE_REFLECTIONBOARD, false, -1);
                }
            }
        }
        wait(agent.lua_state_agent, 1.0);
    }
    if macros::is_excute(agent) {
        AttackModule::clear_all(agent.module_accessor);
        AreaModule::erase_wind(agent.module_accessor, 0);
    }
}

unsafe extern "C" fn palutena_blackhole_effect_blackhole(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("moon_final_moon"), Hash40::new("top"), 0, 0, 4, 0, 0, 0, 2.4, true);
    }
    let mut handles = [0u32; 4];
    for index in 0..4 {
        frame(agent.lua_state_agent, SCOUT_BEAM_STARTS[index]);
        if macros::is_excute(agent) {
            macros::EFFECT_FOLLOW(agent, Hash40::new(SCOUT_BEAMS[index]), Hash40::new("top"), 0, 0, 0, 0, 0, SCOUT_BEAM_ANGLES[index], 0.5, true);
            handles[index] = EffectModule::get_last_handle(agent.module_accessor) as u32;
        }
    }
    // Set rotation of beams each frame
    for step in 1..=136 {
        wait(agent.lua_state_agent, 1.0);
        if macros::is_excute(agent) {
            for index in 0..4 {
                let angle = scout_beam_angle(index, SCOUT_BEAM_STARTS[3] + step as f32);
                EffectModule::set_rot(agent.module_accessor, handles[index], &Vector3f { x: 0.0, y: 0.0, z: angle });
            }
        }
    }
    frame(agent.lua_state_agent, 224.0);
    if macros::is_excute(agent) {
        for effect in SCOUT_BEAMS {
            macros::EFFECT_OFF_KIND(agent, Hash40::new(effect), false, false);
        }
    }
    frame(agent.lua_state_agent, 234.0);
    if macros::is_excute(agent) {
        macros::EFFECT_OFF_KIND(agent, Hash40::new("moon_final_moon"), false, false);
    }
}

// Set up moon
pub unsafe fn scout_beam_handler_init(weapon: &mut L2CWeaponCommon, index: usize) {
    let boma = weapon.module_accessor;
    let owner_boma = sv_battle_object::module_accessor(WorkModule::get_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LINK_OWNER) as u32);
    WorkModule::set_int(boma, 1, *WEAPON_INSTANCE_WORK_ID_INT_LIFE);
    WorkModule::set_int(boma, SCOUT_BEAM_INIT_LIFE + index as i32, *WEAPON_INSTANCE_WORK_ID_INT_INIT_LIFE);
    if ArticleModule::is_exist(owner_boma, *FIGHTER_PALUTENA_GENERATE_ARTICLE_BLACKHOLE) {
        let article = ArticleModule::get_article(owner_boma, *FIGHTER_PALUTENA_GENERATE_ARTICLE_BLACKHOLE);
        let moon_boma = sv_battle_object::module_accessor(smash::app::lua_bind::Article::get_battle_object_id(article) as u32);
        PostureModule::set_pos(boma, &Vector3f { x: PostureModule::pos_x(moon_boma), y: PostureModule::pos_y(moon_boma), z: 0.0 });
    }
    sv_kinetic_energy!(set_speed, weapon, *WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL, 0.0, 0.0);
    sv_kinetic_energy!(set_accel, weapon, *WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL, 0.0, 0.0);
}

// Which beam the given board article contains
pub unsafe fn scout_beam_handler_index(boma: *mut BattleObjectModuleAccessor) -> Option<usize> {
    let init_life = WorkModule::get_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_INIT_LIFE);
    if (SCOUT_BEAM_INIT_LIFE..SCOUT_BEAM_INIT_LIFE + 4).contains(&init_life) { Some((init_life - SCOUT_BEAM_INIT_LIFE) as usize) } else { None }
}

// Scout beam handler
pub unsafe fn scout_beam_handler_update(weapon: &mut L2CWeaponCommon, index: usize) {
    let boma = weapon.module_accessor;
    let owner_boma = sv_battle_object::module_accessor(WorkModule::get_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LINK_OWNER) as u32);
    
    // Clear hitboxes, ret
    let now = WorkModule::get_int(owner_boma, FIGHTER_PALUTENA_INSTANCE_WORK_ID_INT_FINAL_TIMER);
    if now == 0 || now as f32 >= SCOUT_BEAM_END {
        AttackModule::clear_all(boma);
        WorkModule::set_int(boma, 0, *WEAPON_INSTANCE_WORK_ID_INT_LIFE);
        return;
    }
    if now % 6 != 0 { return; }

    // Calc angle & spawn hitbox
    let beam_angle = scout_beam_angle(index, now as f32);
    let angle = if PostureModule::lr(boma) < 0.0 { 180.0 - beam_angle } else { beam_angle }.to_radians();
    let (along, up) = (angle.cos(), angle.sin());
    let grown = ((now as f32 - SCOUT_BEAM_STARTS[index]) / SCOUT_BEAM_GROW_TIME).clamp(0.0, 1.0);
    let length = (SCOUT_BEAM_LENGTH * grown).max(SCOUT_BEAM_INNER + 6.0);
    let toward_moon = (angle.to_degrees() + 180.0).rem_euclid(360.0).round() as u64 % 360;
    AttackModule::clear(boma, 0, false);
    macros::ATTACK(weapon, 0, 0, Hash40::new("top"), 0.6, toward_moon, 100, 85, 0, 8.0, 0.0, up * SCOUT_BEAM_INNER, along * SCOUT_BEAM_INNER, Some(0.0), Some(up * length), Some(along * length), 0.0, 0.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_NONE);
}

unsafe extern "C" fn palutena_beam_game_beam(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 1.0);
    if macros::is_excute(agent) {
        macros::ATTACK(agent, 0, 0, Hash40::new("top"), 1.8, 10, 100, 3, 0, 6.0, 0.0, 6.0, 0.0, Some(0.0), Some(6.0), Some(0.0), 0.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, f32::NAN, 0.0, 8, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_NONE);
        macros::ATTACK(agent, 1, 0, Hash40::new("top"), 1.8, 75, 100, 10, 0, 6.0, 0.0, -6.0, 0.0, Some(0.0), Some(-6.0), Some(0.0), 0.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, f32::NAN, 0.0, 8, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_NONE);
        AttackModule::set_final_finish_cut_in(agent.module_accessor, 0, true, true, -1.0, false);
        AttackModule::set_final_finish_cut_in(agent.module_accessor, 1, true, true, -1.0, false);
    }
    wait(agent.lua_state_agent, 100.0);
    if macros::is_excute(agent) {
        AttackModule::clear_all(agent.module_accessor);
        macros::ATTACK(agent, 0, 0, Hash40::new("top"), 12.0, 40, 127, 0, 60, 17.0, 0.0, 0.0, 0.0, Some(0.0), Some(0.0), Some(0.0), 0.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, f32::NAN, 0.0, 0, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_NONE);
        macros::ATTACK(agent, 1, 0, Hash40::new("top"), 12.0, 40, 97, 0, 60, 17.0, 0.0, 0.0, 0.0, Some(0.0), Some(0.0), Some(0.0), 0.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, f32::NAN, 0.0, 0, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_NONE);
        macros::ATTACK(agent, 2, 0, Hash40::new("top"), 12.0, 40, 97, 0, 60, 17.0, 0.0, 0.0, 0.0, Some(0.0), Some(0.0), Some(0.0), 0.0, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_F, false, f32::NAN, 0.0, 0, false, false, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_normal"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_BOMB, *ATTACK_REGION_NONE);
        AttackModule::set_force_reaction(agent.module_accessor, 0, true, false);
        AttackModule::set_force_reaction(agent.module_accessor, 1, true, false);
        AttackModule::set_force_reaction(agent.module_accessor, 2, true, false);
        AttackModule::set_final_finish_cut_in(agent.module_accessor, 0, true, true, -1.0, false);
        AttackModule::set_final_finish_cut_in(agent.module_accessor, 1, true, true, -1.0, false);
        AttackModule::set_final_finish_cut_in(agent.module_accessor, 2, true, true, -1.0, false);
    }
    wait(agent.lua_state_agent, 4.0);
    if macros::is_excute(agent) {
        AttackModule::clear_all(agent.module_accessor);
    }
}

// Inc timer while moon exists
pub unsafe fn palutena_final_timer(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    if ArticleModule::is_exist(boma, *FIGHTER_PALUTENA_GENERATE_ARTICLE_BLACKHOLE) {
        WorkModule::inc_int(boma, FIGHTER_PALUTENA_INSTANCE_WORK_ID_INT_FINAL_TIMER);
    } else {
        WorkModule::set_int(boma, 0, FIGHTER_PALUTENA_INSTANCE_WORK_ID_INT_FINAL_TIMER);
    }
}

// Spawn background
pub unsafe fn palutena_final_background(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
    let status_kind = StatusModule::status_kind(boma);
    let status_frame = fighter.global_table[STATUS_FRAME].get_i32();
    if status_kind == *FIGHTER_PALUTENA_STATUS_KIND_FINAL_BEAM {
        if status_frame == 1 {
            EffectModule::req_screen(boma, Hash40::new("bg_palutena_final"), false, false, false);
        }
    } else if status_kind == *FIGHTER_PALUTENA_STATUS_KIND_FINAL_BEAM_END {
        if status_frame == FINAL_BG_EXTRA_TIME {
            EffectModule::remove_screen(boma, Hash40::new("bg_palutena_final"), -1);
        }
    } else if StatusModule::prev_status_kind(boma, 0) == *FIGHTER_PALUTENA_STATUS_KIND_FINAL_BEAM_END && status_frame <= 1 {
        EffectModule::remove_screen(boma, Hash40::new("bg_palutena_final"), -1);
    }
}

unsafe extern "C" fn palutena_finalwait_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    smashline::original_status(Main, fighter, *FIGHTER_PALUTENA_STATUS_KIND_FINAL_WAIT)(fighter);
    fighter.sub_shift_status_main(L2CValue::Ptr(palutena_finalwait_main_loop as *const () as _))
}

unsafe extern "C" fn palutena_finalwait_main_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    if fighter.global_table[STATUS_FRAME].get_i32() > FINAL_WAIT_TIME {
        fighter.change_status(FIGHTER_PALUTENA_STATUS_KIND_FINAL_BEAM_START.into(), false.into());
    }
    0.into()
}

unsafe extern "C" fn palutena_effect_final(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        EffectModule::req_screen(agent.module_accessor, Hash40::new("bg_palutena_final"), false, false, false);
    }
    if get_value_float(agent.lua_state_agent, *SO_VAR_FLOAT_LR) < 0.0 {
        if macros::is_excute(agent) {
            macros::EFFECT_FLW_POS(agent, Hash40::new("moon_final_ripple"), Hash40::new("footl"), 0, 0, 0, 0, 0, 0, 1, true);
        }
    } else {
        if macros::is_excute(agent) {
            macros::EFFECT_FLW_POS(agent, Hash40::new("moon_final_ripple"), Hash40::new("footl"), 0, 0, 0, 0, 180, 0, 1, true);
        }
    }
    if macros::is_excute(agent) {
        macros::EFFECT_FLW_POS(agent, Hash40::new("moon_final_flash"), Hash40::new("footl"), 0, 0, 0, 0, 0, 0, 1, true);
    }
    frame(agent.lua_state_agent, 135.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("moon_final_gliderjump"), Hash40::new("waist"), 0, 0, 0, 0, 0, 0, 1.5, false);
    }
}

unsafe extern "C" fn palutena_effect_finalbeam(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::EFFECT_OFF_KIND(agent, Hash40::new("moon_final_gliderjump"), false, false);
    }
}

pub fn install() {
    Agent::new("palutena_blackhole")
        .set_costume(marked_costumes())
        .game_acmd("game_blackhole", palutena_blackhole_game_blackhole, Default)
        .effect_acmd("effect_blackhole", palutena_blackhole_effect_blackhole, Default)
        .install();
    Agent::new("palutena_beam")
        .set_costume(marked_costumes())
        .game_acmd("game_beam", palutena_beam_game_beam, Default)
        .install();
    Agent::new("palutena")
        .set_costume(marked_costumes())
        .status(Main, *FIGHTER_PALUTENA_STATUS_KIND_FINAL_WAIT, palutena_finalwait_main)
        .effect_acmd("effect_final", palutena_effect_final, Default)
        .effect_acmd("effect_finalair", palutena_effect_final, Default)
        .effect_acmd("effect_finalbeam", palutena_effect_finalbeam, Default)
        .effect_acmd("effect_finalairbeam", palutena_effect_finalbeam, Default)
        .install();
}
