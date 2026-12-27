//! Iron Chests port for Minecraft Horizon (Rust, `horizon-mod-api` 0.2).
//!
//! Registers 7 tiered single chests (Copper 45, Iron 54, Gold 81, Diamond 108,
//! Crystal 108, Obsidian 108 blast-resistant, Dirt Chest 9000! 1 slot with dirt filter)
//! and 7 Shift+Right-Click in-place chest upgrade items that preserve contents, facing,
//! custom names, and container locks.

pub mod chest;
pub mod tiers;
pub mod upgrade;

use mod_api::*;

use crate::chest::{ChestBlockPart, DirtChestMenuPart, IronChestPart};
use crate::tiers::{ChestTier, ChestUpgrade, DIRT_CHEST_ALLOWED_ITEMS};
use crate::upgrade::ChestUpgradePart;

#[derive(Default)]
struct IronChestsMod;

#[mod_api::horizon_mod]
impl Hooks for IronChestsMod {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        let dirt_keys: Vec<ItemKey> = DIRT_CHEST_ALLOWED_ITEMS
            .iter()
            .map(|id| registrar.item_key(id))
            .collect();

        for tier in ChestTier::ALL {
            let allowed_items = tier.is_dirt_only().then(|| dirt_keys.clone());
            let part = IronChestPart::new(tier, allowed_items);
            let block_key = registrar.block_key(tier.block_id());
            registrar.block_container(&block_key, part.container());
            registrar.block_container_facing(&block_key, "facing");
            registrar.block_part(
                block_key,
                ChestBlockPart {
                    is_crystal: tier == ChestTier::Crystal,
                },
            );

            let block_entity = registrar
                .block_entity_type(tier.slug())
                .blocks(&[tier.block_id()])
                .build();
            registrar
                .block_entity_part(&block_entity, part)
                .expect("ironchest block entity type registration");
        }

        // Enforce Dirt Chest 9000! item filter in GUI clicks and Shift-Clicks as well.
        registrar.menu_part(ChestTier::Dirt.menu_id(), DirtChestMenuPart::new(dirt_keys));

        for upgrade in ChestUpgrade::ALL {
            let item_key = registrar.item_key(upgrade.item_id());
            registrar.item_part(item_key, ChestUpgradePart::new(upgrade));
        }
    }

    fn mod_container_viewers(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ModContainerViewersEvent<'_>,
    ) {
        let opening = event.previous == 0 && event.viewers > 0;
        let closing = event.previous > 0 && event.viewers == 0;
        if !opening && !closing {
            return;
        }
        let Some(level) = host.level(event.dimension) else {
            return;
        };
        let Some(block_key) = level.block(host, event.pos) else {
            return;
        };
        let block_id = block_key.id(host);
        let Some(tier) = ChestTier::from_block_id(&block_id) else {
            return;
        };

        let open_flag = if opening { "true" } else { "false" };
        if let Some(facing) = level.block_property(host, event.pos, "facing")
            && let Some(next_state) = host.block_state_id(&format!(
                "{}[facing={},open={}]",
                tier.block_id(),
                facing,
                open_flag
            ))
        {
            let flags = BlockUpdateFlags::CLIENTS | BlockUpdateFlags::SKIP_BLOCK_ENTITY_SIDE_EFFECTS;
            let _ = level.set_block(host, event.pos, next_state, flags);
        }

        let center = [
            event.pos[0] as f64 + 0.5,
            event.pos[1] as f64 + 0.5,
            event.pos[2] as f64 + 0.5,
        ];
        let sound = if opening {
            "minecraft:block.chest.open"
        } else {
            "minecraft:block.chest.close"
        };
        level.play_sound(host, sound, center, SoundSource::Blocks, 0.5, 0.95);
    }
}
