//! Pure domain model for Iron Chests tiers, grid layouts, and upgrade rules.
//!
//! Kept independent of `horizon-mod-api` types so unit tests run directly with `cargo test`.

/// Item IDs accepted by the Dirt Chest 9000! (classic dirt variants).
pub const DIRT_CHEST_ALLOWED_ITEMS: &[&str] = &[
    "minecraft:dirt",
    "minecraft:coarse_dirt",
    "minecraft:rooted_dirt",
    "minecraft:podzol",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChestTier {
    Copper,
    Iron,
    Gold,
    Diamond,
    Crystal,
    Obsidian,
    Dirt,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChestLayout {
    pub width: f32,
    pub height: f32,
    pub cols: usize,
    pub rows: usize,
    pub slot_origin_x: f32,
    pub slot_origin_y: f32,
    pub inventory_x: f32,
    pub inventory_y: f32,
}

impl ChestTier {
    pub const ALL: [ChestTier; 7] = [
        ChestTier::Copper,
        ChestTier::Iron,
        ChestTier::Gold,
        ChestTier::Diamond,
        ChestTier::Crystal,
        ChestTier::Obsidian,
        ChestTier::Dirt,
    ];

    pub const fn slug(self) -> &'static str {
        match self {
            ChestTier::Copper => "chest_1_copper",
            ChestTier::Iron => "chest_2_iron",
            ChestTier::Gold => "chest_3_gold",
            ChestTier::Diamond => "chest_4_diamond",
            ChestTier::Crystal => "chest_5_crystal",
            ChestTier::Obsidian => "chest_6_obsidian",
            ChestTier::Dirt => "chest_7_dirt",
        }
    }

    pub const fn texture_slug(self) -> &'static str {
        match self {
            ChestTier::Copper => "copper_chest",
            ChestTier::Iron => "iron_chest",
            ChestTier::Gold => "gold_chest",
            ChestTier::Diamond => "diamond_chest",
            ChestTier::Crystal => "crystal_chest",
            ChestTier::Obsidian => "obsidian_chest",
            ChestTier::Dirt => "dirt_chest",
        }
    }

    pub const fn top_sprite(self) -> &'static str {
        match self {
            ChestTier::Copper => "iron_chests_next:block/copper_chest_top",
            ChestTier::Iron => "iron_chests_next:block/iron_chest_top",
            ChestTier::Gold => "iron_chests_next:block/gold_chest_top",
            ChestTier::Diamond => "iron_chests_next:block/diamond_chest_top",
            ChestTier::Crystal => "iron_chests_next:block/crystal_chest_top",
            ChestTier::Obsidian => "iron_chests_next:block/obsidian_chest_top",
            ChestTier::Dirt => "iron_chests_next:block/dirt_chest_top",
        }
    }

    pub const fn front_sprite(self) -> &'static str {
        match self {
            ChestTier::Copper => "iron_chests_next:block/copper_chest_front",
            ChestTier::Iron => "iron_chests_next:block/iron_chest_front",
            ChestTier::Gold => "iron_chests_next:block/gold_chest_front",
            ChestTier::Diamond => "iron_chests_next:block/diamond_chest_front",
            ChestTier::Crystal => "iron_chests_next:block/crystal_chest_front",
            ChestTier::Obsidian => "iron_chests_next:block/obsidian_chest_front",
            ChestTier::Dirt => "iron_chests_next:block/dirt_chest_front",
        }
    }

    pub const fn side_sprite(self) -> &'static str {
        match self {
            ChestTier::Copper => "iron_chests_next:block/copper_chest_side",
            ChestTier::Iron => "iron_chests_next:block/iron_chest_side",
            ChestTier::Gold => "iron_chests_next:block/gold_chest_side",
            ChestTier::Diamond => "iron_chests_next:block/diamond_chest_side",
            ChestTier::Crystal => "iron_chests_next:block/crystal_chest_side",
            ChestTier::Obsidian => "iron_chests_next:block/obsidian_chest_side",
            ChestTier::Dirt => "iron_chests_next:block/dirt_chest_side",
        }
    }

    pub const fn block_id(self) -> &'static str {
        match self {
            ChestTier::Copper => "iron_chests_next:chest_1_copper",
            ChestTier::Iron => "iron_chests_next:chest_2_iron",
            ChestTier::Gold => "iron_chests_next:chest_3_gold",
            ChestTier::Diamond => "iron_chests_next:chest_4_diamond",
            ChestTier::Crystal => "iron_chests_next:chest_5_crystal",
            ChestTier::Obsidian => "iron_chests_next:chest_6_obsidian",
            ChestTier::Dirt => "iron_chests_next:chest_7_dirt",
        }
    }

    pub fn from_block_id(block_id: &str) -> Option<Self> {
        match block_id {
            "iron_chests_next:chest_1_copper" => Some(ChestTier::Copper),
            "iron_chests_next:chest_2_iron" => Some(ChestTier::Iron),
            "iron_chests_next:chest_3_gold" => Some(ChestTier::Gold),
            "iron_chests_next:chest_4_diamond" => Some(ChestTier::Diamond),
            "iron_chests_next:chest_5_crystal" => Some(ChestTier::Crystal),
            "iron_chests_next:chest_6_obsidian" => Some(ChestTier::Obsidian),
            "iron_chests_next:chest_7_dirt" => Some(ChestTier::Dirt),
            _ => None,
        }
    }

    /// Custom Horizon `MenuType` ID declared under `data/ironchest/horizon/menu/<slug>.json`.
    pub const fn menu_id(self) -> &'static str {
        self.block_id()
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            ChestTier::Copper => "Copper Chest",
            ChestTier::Iron => "Iron Chest",
            ChestTier::Gold => "Gold Chest",
            ChestTier::Diamond => "Diamond Chest",
            ChestTier::Crystal => "Crystal Chest",
            ChestTier::Obsidian => "Obsidian Chest",
            ChestTier::Dirt => "Dirt Chest",
        }
    }

    pub const fn cols(self) -> usize {
        match self {
            ChestTier::Copper | ChestTier::Iron | ChestTier::Gold => 9,
            ChestTier::Diamond | ChestTier::Crystal | ChestTier::Obsidian => 12,
            ChestTier::Dirt => 1,
        }
    }

    pub const fn rows(self) -> usize {
        match self {
            ChestTier::Copper => 5,
            ChestTier::Iron => 6,
            ChestTier::Gold | ChestTier::Diamond | ChestTier::Crystal | ChestTier::Obsidian => 9,
            ChestTier::Dirt => 1,
        }
    }

    pub const fn slots(self) -> usize {
        self.cols() * self.rows()
    }

    pub const fn is_dirt_only(self) -> bool {
        matches!(self, ChestTier::Dirt)
    }

    pub const fn layout(self) -> ChestLayout {
        let cols = self.cols();
        let rows = self.rows();
        match self {
            ChestTier::Dirt => ChestLayout {
                width: 176.0,
                height: 166.0,
                cols: 1,
                rows: 1,
                slot_origin_x: 80.0,
                slot_origin_y: 35.0,
                inventory_x: 8.0,
                inventory_y: 84.0,
            },
            _ => {
                let grid_w = (cols as f32) * 18.0;
                let width = grid_w + 16.0;
                let grid_h = (rows as f32) * 18.0;
                let inventory_y = 18.0 + grid_h + 14.0;
                let height = inventory_y + 82.0;
                let inventory_x = (width - 162.0) * 0.5;
                ChestLayout {
                    width,
                    height,
                    cols,
                    rows,
                    slot_origin_x: 8.0,
                    slot_origin_y: 18.0,
                    inventory_x,
                    inventory_y,
                }
            }
        }
    }

    /// Generates `[x, y]` pixel coordinates for every slot in the chest screen.
    pub fn slot_positions(self) -> Vec<[f32; 2]> {
        let layout = self.layout();
        let mut positions = Vec::with_capacity(self.slots());
        for row in 0..layout.rows {
            for col in 0..layout.cols {
                positions.push([
                    layout.slot_origin_x + (col as f32) * 18.0,
                    layout.slot_origin_y + (row as f32) * 18.0,
                ]);
            }
        }
        positions
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChestUpgrade {
    WoodToCopper,
    WoodToIron,
    CopperToIron,
    IronToGold,
    GoldToDiamond,
    DiamondToCrystal,
    DiamondToObsidian,
}

impl ChestUpgrade {
    pub const ALL: [ChestUpgrade; 7] = [
        Self::WoodToCopper,
        Self::WoodToIron,
        Self::CopperToIron,
        Self::IronToGold,
        Self::GoldToDiamond,
        Self::DiamondToCrystal,
        Self::DiamondToObsidian,
    ];

    pub const fn item_id(self) -> &'static str {
        match self {
            Self::WoodToCopper => "iron_chests_next:upgrade_1_wood_to_copper",
            Self::WoodToIron => "iron_chests_next:upgrade_2_wood_to_iron",
            Self::CopperToIron => "iron_chests_next:upgrade_3_copper_to_iron",
            Self::IronToGold => "iron_chests_next:upgrade_4_iron_to_gold",
            Self::GoldToDiamond => "iron_chests_next:upgrade_5_gold_to_diamond",
            Self::DiamondToCrystal => "iron_chests_next:upgrade_6_diamond_to_crystal",
            Self::DiamondToObsidian => "iron_chests_next:upgrade_7_diamond_to_obsidian",
        }
    }

    pub const fn tooltip_key(self) -> &'static str {
        match self {
            Self::WoodToCopper => "tooltip.iron_chests_next.upgrade_1_wood_to_copper",
            Self::WoodToIron => "tooltip.iron_chests_next.upgrade_2_wood_to_iron",
            Self::CopperToIron => "tooltip.iron_chests_next.upgrade_3_copper_to_iron",
            Self::IronToGold => "tooltip.iron_chests_next.upgrade_4_iron_to_gold",
            Self::GoldToDiamond => "tooltip.iron_chests_next.upgrade_5_gold_to_diamond",
            Self::DiamondToCrystal => "tooltip.iron_chests_next.upgrade_6_diamond_to_crystal",
            Self::DiamondToObsidian => "tooltip.iron_chests_next.upgrade_7_diamond_to_obsidian",
        }
    }

    pub fn from_item_id(item_id: &str) -> Option<Self> {
        match item_id {
            "iron_chests_next:upgrade_1_wood_to_copper" => Some(Self::WoodToCopper),
            "iron_chests_next:upgrade_2_wood_to_iron" => Some(Self::WoodToIron),
            "iron_chests_next:upgrade_3_copper_to_iron" => Some(Self::CopperToIron),
            "iron_chests_next:upgrade_4_iron_to_gold" => Some(Self::IronToGold),
            "iron_chests_next:upgrade_5_gold_to_diamond" => Some(Self::GoldToDiamond),
            "iron_chests_next:upgrade_6_diamond_to_crystal" => Some(Self::DiamondToCrystal),
            "iron_chests_next:upgrade_7_diamond_to_obsidian" => Some(Self::DiamondToObsidian),
            _ => None,
        }
    }

    pub const fn source_block_id(self) -> &'static str {
        match self {
            Self::WoodToCopper | Self::WoodToIron => "minecraft:chest",
            Self::CopperToIron => ChestTier::Copper.block_id(),
            Self::IronToGold => ChestTier::Iron.block_id(),
            Self::GoldToDiamond => ChestTier::Gold.block_id(),
            Self::DiamondToCrystal | Self::DiamondToObsidian => ChestTier::Diamond.block_id(),
        }
    }

    pub const fn source_display_name(self) -> &'static str {
        match self {
            Self::WoodToCopper | Self::WoodToIron => "Chest",
            Self::CopperToIron => ChestTier::Copper.display_name(),
            Self::IronToGold => ChestTier::Iron.display_name(),
            Self::GoldToDiamond => ChestTier::Gold.display_name(),
            Self::DiamondToCrystal | Self::DiamondToObsidian => ChestTier::Diamond.display_name(),
        }
    }

    pub const fn source_slots(self) -> usize {
        match self {
            Self::WoodToCopper | Self::WoodToIron => 27,
            Self::CopperToIron => ChestTier::Copper.slots(),
            Self::IronToGold => ChestTier::Iron.slots(),
            Self::GoldToDiamond => ChestTier::Gold.slots(),
            Self::DiamondToCrystal | Self::DiamondToObsidian => ChestTier::Diamond.slots(),
        }
    }

    pub const fn target_tier(self) -> ChestTier {
        match self {
            Self::WoodToCopper => ChestTier::Copper,
            Self::WoodToIron | Self::CopperToIron => ChestTier::Iron,
            Self::IronToGold => ChestTier::Gold,
            Self::GoldToDiamond => ChestTier::Diamond,
            Self::DiamondToCrystal => ChestTier::Crystal,
            Self::DiamondToObsidian => ChestTier::Obsidian,
        }
    }

    pub fn applies_to(self, block_id: &str) -> bool {
        self.source_block_id() == block_id
    }

    pub fn tooltip_line(self) -> String {
        format!(
            "Shift + Right-Click: {} -> {}",
            self.source_display_name(),
            self.target_tier().display_name()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slot_counts_match_iron_chests_spec() {
        assert_eq!(ChestTier::Copper.slots(), 45);
        assert_eq!(ChestTier::Iron.slots(), 54);
        assert_eq!(ChestTier::Gold.slots(), 81);
        assert_eq!(ChestTier::Diamond.slots(), 108);
        assert_eq!(ChestTier::Crystal.slots(), 108);
        assert_eq!(ChestTier::Obsidian.slots(), 108);
        assert_eq!(ChestTier::Dirt.slots(), 1);
    }

    #[test]
    fn menu_ids_and_block_ids_roundtrip() {
        for tier in ChestTier::ALL {
            assert_eq!(tier.menu_id(), format!("iron_chests_next:{}", tier.slug()));
            assert_eq!(ChestTier::from_block_id(tier.block_id()), Some(tier));
        }
        assert_eq!(ChestTier::from_block_id("minecraft:chest"), None);
    }

    #[test]
    fn slot_positions_fit_inside_screen_without_overlap() {
        for tier in ChestTier::ALL {
            let layout = tier.layout();
            let positions = tier.slot_positions();
            assert_eq!(positions.len(), tier.slots());
            for &[x, y] in &positions {
                assert!(x >= 0.0 && x + 16.0 <= layout.width);
                assert!(y >= 0.0 && y + 16.0 <= layout.inventory_y);
            }
        }
    }

    #[test]
    fn diamond_layout_centers_player_inventory() {
        let layout = ChestTier::Diamond.layout();
        assert_eq!(layout.width, 232.0);
        assert_eq!(layout.inventory_x, 35.0);
    }

    #[test]
    fn upgrade_transitions_roundtrip_and_validate() {
        for upgrade in ChestUpgrade::ALL {
            assert_eq!(ChestUpgrade::from_item_id(upgrade.item_id()), Some(upgrade));
            assert!(upgrade.applies_to(upgrade.source_block_id()));
            assert!(!upgrade.applies_to(upgrade.target_tier().block_id()));
            assert!(upgrade.tooltip_line().contains("Shift + Right-Click"));
            assert!(upgrade.source_slots() <= upgrade.target_tier().slots());
            assert!(upgrade.tooltip_key().starts_with("tooltip.iron_chests_next."));
        }
    }

    #[test]
    fn dirt_chest_filter_flag_only_on_dirt_tier() {
        for tier in ChestTier::ALL {
            assert_eq!(tier.is_dirt_only(), matches!(tier, ChestTier::Dirt));
        }
        assert!(DIRT_CHEST_ALLOWED_ITEMS.contains(&"minecraft:dirt"));
    }
}
