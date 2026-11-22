use super::*;

unsafe extern "C" fn palutena_frame(fighter: &mut L2CFighterCommon) {
    finalsmash::palutena_final_background(fighter);
    finalsmash::palutena_final_timer(fighter);

    let situation_kind = fighter.global_table[SITUATION_KIND].get_i32();
    let status_kind = StatusModule::status_kind(fighter.module_accessor);
    if [*SITUATION_KIND_GROUND, *SITUATION_KIND_CLIFF].contains(&situation_kind)
    || [*FIGHTER_STATUS_KIND_REBIRTH, *FIGHTER_STATUS_KIND_DEAD, *FIGHTER_STATUS_KIND_LANDING].contains(&status_kind) {
        WorkModule::off_flag(fighter.module_accessor, FIGHTER_PALUTENA_INSTANCE_WORK_ID_FLAG_DISABLE_AIR_SPECIAL_HI);
    }

    // Refill down b heal pool on death
    if [*FIGHTER_STATUS_KIND_REBIRTH, *FIGHTER_STATUS_KIND_DEAD].contains(&status_kind) || !sv_information::is_ready_go() {
        WorkModule::set_int(fighter.module_accessor, 0, FIGHTER_PALUTENA_INSTANCE_WORK_ID_INT_SPECIAL_LW_HEALED);
    }

    // Summon wings on the third jump
    if WorkModule::is_flag(fighter.module_accessor, FIGHTER_PALUTENA_INSTANCE_WORK_ID_FLAG_WING_JUMP)
    && status_kind != *FIGHTER_STATUS_KIND_JUMP_AERIAL {
        if ![*FIGHTER_STATUS_KIND_ATTACK_AIR, *FIGHTER_STATUS_KIND_SPECIAL_HI].contains(&status_kind) {
            ArticleModule::remove_exist(fighter.module_accessor, *FIGHTER_PALUTENA_GENERATE_ARTICLE_GODWING, ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL));
        }
        WorkModule::off_flag(fighter.module_accessor, FIGHTER_PALUTENA_INSTANCE_WORK_ID_FLAG_WING_JUMP);
    }

    if WorkModule::is_flag(fighter.module_accessor, FIGHTER_PALUTENA_INSTANCE_WORK_ID_FLAG_DISABLE_AIR_SPECIAL_HI) {
        WorkModule::enable_transition_term_forbid(fighter.module_accessor, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_HI);
    } else {
        WorkModule::unable_transition_term_forbid(fighter.module_accessor, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_HI);
    }
}

pub fn install() {
    Agent::new("palutena")
        .set_costume(marked_costumes())
        .on_line(Main, palutena_frame)
        .install();
}
