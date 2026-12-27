//! In-place Shift+Right-Click chest upgrade items (`ItemPart`).

use mod_api::*;

use crate::chest::sync_crystal_display_items;
use crate::tiers::{ChestTier, ChestUpgrade};

pub struct ChestUpgradePart {
    pub upgrade: ChestUpgrade,
}

impl ChestUpgradePart {
    pub const fn new(upgrade: ChestUpgrade) -> Self {
        Self { upgrade }
    }

    fn can_upgrade_target(&self, host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> bool {
        let Some(block_key) = level.block(host, pos) else {
            return false;
        };
        let block_id = block_key.id(host);
        if !self.upgrade.applies_to(&block_id) {
            return false;
        }
        // Only upgrade single vanilla chests (never half of a double chest).
        if block_id == "minecraft:chest"
            && level.block_property(host, pos, "type").as_deref() != Some("single")
        {
            return false;
        }
        true
    }

    /// Snapshots every non-empty slot from the source chest before replacing the block.
    /// Fails closed (`None`) if the inventory cannot be read completely or if any non-empty
    /// stack cannot be reconstructed, ensuring player items are never silently lost.
    fn snapshot_items(
        &self,
        host: &mut dyn ServerHost,
        level: LevelRef,
        pos: [i32; 3],
        old_be: BlockEntityRef,
    ) -> Option<Vec<(u32, ItemStack)>> {
        let target_slots = self.upgrade.target_tier().slots();
        let mut saved_items: Vec<(u32, ItemStack)> = Vec::new();

        if let Some(handler) = level.capability(host, &ITEMS, pos, None) {
            let slot_count = handler.size(host);
            if slot_count == 0 || slot_count > target_slots {
                return None;
            }
            for slot in 0..slot_count {
                let count = handler.amount(host, slot);
                if count == 0 {
                    continue;
                }
                let resource = handler.resource(host, slot)?;
                let stack = resource.to_stack(count)?;
                saved_items.push((slot as u32, stack));
            }
            return Some(saved_items);
        }

        // Fallback when ITEMS capability is unavailable (e.g. solid block above a vanilla chest):
        // read slots directly from the BlockEntityRef; abort on any error.
        let source_slots = self.upgrade.source_slots();
        if source_slots > target_slots {
            return None;
        }
        for slot in 0..source_slots {
            match old_be.item_slot(host, slot as u32) {
                Ok(Some(stack)) if stack.count() > 0 => {
                    saved_items.push((slot as u32, stack));
                }
                Ok(_) => {}
                Err(_) => return None,
            }
        }
        Some(saved_items)
    }

    fn restore_items_into(
        host: &mut dyn ServerHost,
        be: BlockEntityRef,
        custom_name: Option<&str>,
        saved_items: &[(u32, ItemStack)],
    ) -> Result<(), ()> {
        if let Some(name) = custom_name {
            let _ = be.set_name(host, Some(name));
        }
        if !saved_items.is_empty() {
            host.transaction(|host, tx| -> Result<(), ()> {
                for (slot, stack) in saved_items {
                    let wrote = be
                        .set_item_slot(host, tx, *slot, Some(stack.clone()))
                        .map_err(|_| ())?;
                    if !wrote {
                        return Err(());
                    }
                }
                Ok(())
            })?;
        }
        let _ = be.set_changed(host);
        Ok(())
    }

    fn rollback_chest(
        host: &mut dyn ServerHost,
        level: LevelRef,
        pos: [i32; 3],
        old_state: BlockState,
        flags: BlockUpdateFlags,
        custom_name: Option<&str>,
        saved_items: &[(u32, ItemStack)],
    ) {
        if matches!(level.set_block(host, pos, old_state, flags), Ok(true))
            && let Some(restored_be) = host.block_entity(level, pos)
        {
            let _ = Self::restore_items_into(host, restored_be, custom_name, saved_items);
            host.block_entity_sync(pos);
        }
    }

    fn perform_upgrade(
        &self,
        host: &mut dyn ServerHost,
        event: &UseOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.player)?;
        if player.is_spectator(host).unwrap_or(false) {
            return None;
        }
        let entity = player.entity();
        if !entity.is_shift_key_down(host).unwrap_or(false) {
            return None;
        }

        let level = player.level(host)?;
        let pos = event.pos;
        if !self.can_upgrade_target(host, level, pos) {
            return None;
        }

        let old_be = host.block_entity(level, pos)?;
        // Refuse upgrading while any player currently has the chest open.
        if old_be.viewers(host).is_some_and(|viewers| !viewers.is_empty()) {
            return Some(InteractionResult::Fail);
        }
        // Refuse upgrading key-locked chests so container locks cannot be tampered with.
        if old_be.lock(host).is_some() {
            return Some(InteractionResult::Fail);
        }

        // Unpack any pending dungeon/village loot table BEFORE snapshotting items
        // so unopened loot chests never lose their ungenerated loot on upgrade.
        let _ = old_be.unpack_loot_table(host);

        let Some(old_state) = level.block_state(host, pos) else {
            return Some(InteractionResult::Fail);
        };
        let facing = level.block_property(host, pos, "facing");
        let custom_name = old_be.name(host);

        // Fail closed if the inventory cannot be snapshotted completely.
        let Some(saved_items) = self.snapshot_items(host, level, pos, old_be) else {
            return Some(InteractionResult::Fail);
        };

        // Build target chest block state, preserving facing with explicit `open=false`
        // for barrel-templated chests, falling back cleanly if a state variant differs.
        let target_id = self.upgrade.target_tier().block_id();
        let target_state = facing
            .as_deref()
            .and_then(|dir| {
                host.block_state_id(&format!("{target_id}[facing={dir},open=false]"))
                    .or_else(|| host.block_state_id(&format!("{target_id}[facing={dir}]")))
            })
            .or_else(|| {
                let target_key = host.block_key(target_id)?;
                host.block_state_default(target_key)
            })?;

        // Replace in place while suppressing the old block entity's container spill.
        let flags = BlockUpdateFlags::NEIGHBORS
            | BlockUpdateFlags::CLIENTS
            | BlockUpdateFlags::SKIP_BLOCK_ENTITY_SIDE_EFFECTS;
        if !matches!(level.set_block(host, pos, target_state, flags), Ok(true)) {
            return Some(InteractionResult::Fail);
        }

        // Restore custom name and all inventory slots atomically; roll back on any failure
        // so player items are never lost.
        let Some(new_be) = host.block_entity(level, pos) else {
            Self::rollback_chest(
                host,
                level,
                pos,
                old_state,
                flags,
                custom_name.as_deref(),
                &saved_items,
            );
            return Some(InteractionResult::Fail);
        };
        if Self::restore_items_into(host, new_be, custom_name.as_deref(), &saved_items).is_err() {
            Self::rollback_chest(
                host,
                level,
                pos,
                old_state,
                flags,
                custom_name.as_deref(),
                &saved_items,
            );
            return Some(InteractionResult::Fail);
        }

        if self.upgrade.target_tier() == ChestTier::Crystal {
            sync_crystal_display_items(host, level, pos);
        } else {
            host.block_entity_sync(pos);
        }

        // Consume one upgrade item in Survival/Adventure mode only after restore succeeds.
        if !player.is_creative(host).unwrap_or(false)
            && let Some(living) = host.living(entity)
        {
            let count = event.stack.count();
            let next_stack = if count <= 1 {
                None
            } else {
                let mut remaining = event.stack.clone();
                if remaining.set_count(count - 1).is_ok() {
                    Some(remaining)
                } else {
                    None
                }
            };
            let _ = living.set_hand_item(host, event.hand, next_stack);
        }

        // Play an anvil-like upgrade chime at the chest center.
        let center = [
            pos[0] as f64 + 0.5,
            pos[1] as f64 + 0.5,
            pos[2] as f64 + 0.5,
        ];
        level.play_sound(
            host,
            "minecraft:block.anvil.use",
            center,
            SoundSource::Blocks,
            0.5,
            1.2,
        );

        Some(InteractionResult::SuccessServer)
    }
}

#[mod_api::horizon_part]
impl ItemPart for ChestUpgradePart {
    fn tooltip(&self, _host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        event.lines.push((
            Text::translate_with_fallback(
                self.upgrade.tooltip_key(),
                self.upgrade.tooltip_line(),
                Vec::new(),
            ),
            0xffaaaaaa,
        ));
    }

    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        match host {
            HostSide::Server(server) => self.perform_upgrade(server, event),
            HostSide::Client(client) => {
                let player = client.player(event.player)?;
                if player.is_spectator(client).unwrap_or(false)
                    || !player.entity().is_shift_key_down(client).unwrap_or(false)
                {
                    return None;
                }
                let level = player.level(client)?;
                if self.can_upgrade_target(client, level, event.pos) {
                    Some(InteractionResult::Success)
                } else {
                    None
                }
            }
        }
    }
}
