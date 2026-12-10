#![feature(concat_idents)]
#![feature(proc_macro_hygiene)]

use smash::app::lua_bind::*;
use smash::app::sv_animcmd;
use smash::lib::lua_const::*;
use smash::lua2cpp::L2CAgentBase;
use smash::phx::*;
use smashline::*;

// ==========================================
// ATAQUE 1: FORWARD SMASH DE DANTE (DRIVE)
// Personaje Base: Joker (nombre interno: "jack")
// ==========================================
#[acmd_script( agent = "jack", script = "game_attacks4", category = ACMD_GAME, low_priority )]
unsafe fn dante_fsmash(agent: &mut L2CAgentBase) {
    // Frame 10: Sonido del tajo de espada
    frame(agent.lua_state_agent, 10.0);
    if macros::is_excute(agent) {
        macros::PLAY_SE(agent, Hash40::new("se_common_sword_swing_l"));
    }

    // Frame 15: ACTIVACIÓN DE HITBOX (El golpe demoledor de Rebellion)
    frame(agent.lua_state_agent, 15.0);
    if macros::is_excute(agent) {
        // Daño: 16%, Ángulo: 45°, Knockback fuerte (BKB 40, KBG 100)
        macros::ATTACK(agent, 0, 0, Hash40::new("top"), 16.0, 45, 100, 0, 40, 5.0, 0.0, 9.0, 12.0, None, None, None, 1.2, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_cut"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_CUTUP, *ATTACK_REGION_SWORD);
    }

    // Frame 18: Se apaga el golpe
    frame(agent.lua_state_agent, 18.0);
    if macros::is_excute(agent) {
        AttackModule::clear_all(agent.module_accessor);
    }
}

// ==========================================
// REGISTRO DEL MOD EN SMASH
// ==========================================
#[skyline::main(name = "dante_mod")]
pub fn main() {
    smashline::install_acmd_scripts!(
        dante_fsmash
    );
}