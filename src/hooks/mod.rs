use super::*;
use dionysus_api::v2::{hook, slot};
use special::specials::fly;

// Kill vanilla reflectionboard effects
#[hook(slot = slot::weapon::WEAPON_GENERATE_3, article = "reflectionboard")]
unsafe fn palutena_barrier_generate3(class: u64, weapon: *mut smash::app::Weapon) -> u64 {
    let ret = call_original!(class, weapon);
    let boma = (*weapon).battle_object.module_accessor;

    EffectModule::set_alpha_last(boma, 0.0);
    EffectModule::set_visible_kind(boma, Hash40::new("palutena_mirror"), false);
    fly::kill_mirror_effect(boma);

    if fly::palutena_barrier_is_wave(boma) {
        fly::palutena_wave_reflector_off(boma);
    }
    ret
}

pub fn install() {
    dionysus_api::install_hooks!(palutena_barrier_generate3);
}
