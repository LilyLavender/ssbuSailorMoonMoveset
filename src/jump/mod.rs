use super::*;

// Third jump
unsafe fn palutena_wing_jump(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        let jump_count = WorkModule::get_int(agent.module_accessor, *FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT);
        if jump_count >= PARAM_JUMP_COUNT_MAX {
            ArticleModule::generate_article(agent.module_accessor, *FIGHTER_PALUTENA_GENERATE_ARTICLE_GODWING, false, -1);
            ArticleModule::change_motion(agent.module_accessor, *FIGHTER_PALUTENA_GENERATE_ARTICLE_GODWING, Hash40::new("attack_air_b"), false, 9.0);
            WorkModule::on_flag(agent.module_accessor, FIGHTER_PALUTENA_INSTANCE_WORK_ID_FLAG_WING_JUMP);
        }
    }
}

unsafe extern "C" fn palutena_game_jumpaerialfront(agent: &mut L2CAgentBase) {
    palutena_wing_jump(agent);
}

unsafe extern "C" fn palutena_game_jumpaerialback(agent: &mut L2CAgentBase) {
    palutena_wing_jump(agent);
}

pub fn install() {
    Agent::new("palutena")
        .set_costume(marked_costumes())
        .game_acmd("game_jumpaerialfront", palutena_game_jumpaerialfront, Default)
        .game_acmd("game_jumpaerialback", palutena_game_jumpaerialback, Default)
        .install();
}
