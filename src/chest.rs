//! Horizon `BlockPart`, `BlockEntityPart`, and `MenuPart` implementation for Iron Chests.

use std::collections::HashMap;
use std::sync::Mutex;

use mod_api::*;

use crate::tiers::ChestTier;

/// NBT key storing up to 8 top items for Crystal Chest client-side display.
const DISPLAY_ITEMS_KEY: &str = "DisplayItems";
/// Maximum number of floating items rendered inside a Crystal Chest (matches upstream Iron Chests).
const MAX_CRYSTAL_DISPLAY_ITEMS: usize = 8;

/// 8 interior anchor points (2 layers x 4 quadrants) inside the 14x14x14 chest volume.
const CRYSTAL_ITEM_SHIFTS: [[f32; 3]; MAX_CRYSTAL_DISPLAY_ITEMS] = [
    [0.32, 0.26, 0.32],
    [0.68, 0.26, 0.32],
    [0.32, 0.26, 0.68],
    [0.68, 0.26, 0.68],
    [0.32, 0.56, 0.32],
    [0.68, 0.56, 0.32],
    [0.32, 0.56, 0.68],
    [0.68, 0.56, 0.68],
];

/// Computes the top 8 stacks in a Crystal Chest (sorted by count descending, then slot index),
/// writes them into the block entity's `DisplayItems` NBT tag, and triggers a client sync.
pub fn sync_crystal_display_items(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    let Some(be) = host.block_entity(level, pos) else {
        return;
    };

    let mut stacks: Vec<(usize, u32, ItemStack)> = Vec::new();
    for slot in 0..ChestTier::Crystal.slots() {
        if let Ok(Some(stack)) = be.item_slot(host, slot as u32) {
            let count = stack.count();
            if count > 0 {
                stacks.push((slot, count, stack));
            }
        }
    }

    // Show the largest stacks first (tie-breaking by slot index for stability).
    stacks.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    let mut list: Vec<Tag> = Vec::with_capacity(MAX_CRYSTAL_DISPLAY_ITEMS);
    for (_, _, mut stack) in stacks.into_iter().take(MAX_CRYSTAL_DISPLAY_ITEMS) {
        let _ = stack.set_count(1);
        if let Some(nbt) = stack.to_nbt(host) {
            list.push(Tag::Compound(nbt));
        }
    }

    let mut patch = Compound::new();
    patch.insert(DISPLAY_ITEMS_KEY.into(), Tag::List(list));
    let _ = be.merge_data(host, patch);
    host.block_entity_sync(pos);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ChestFacing {
    North,
    East,
    South,
    West,
    Up,
    Down,
}

/// Cap on cached Crystal Chest display stacks so long world travel never leaks memory.
const MAX_CRYSTAL_CACHE_ENTRIES: usize = 128;

type CrystalDisplayCache = HashMap<[i32; 3], (Vec<Tag>, Vec<ItemStack>)>;

pub struct IronChestPart {
    pub tier: ChestTier,
    pub allowed_items: Option<Vec<ItemKey>>,
    /// Per-chest client-side lid animation state: `(prev_openness, openness)` in `0.0..=1.0`.
    lid_states: Mutex<HashMap<[i32; 3], (f32, f32)>>,
    /// Cached `BlockState -> (facing, open)` (at most 12 states per tier) so hot tick/render
    /// paths never allocate or call `host.block_state_string()` per frame.
    state_cache: Mutex<HashMap<BlockState, (ChestFacing, bool)>>,
    /// Cached decoded display stacks for Crystal Chests so `ItemStack::from_nbt` only runs
    /// when a chest's `DisplayItems` NBT actually changes, not on every rendered frame.
    crystal_cache: Mutex<CrystalDisplayCache>,
}

impl IronChestPart {
    pub fn new(tier: ChestTier, allowed_items: Option<Vec<ItemKey>>) -> Self {
        Self {
            tier,
            allowed_items,
            lid_states: Mutex::new(HashMap::new()),
            state_cache: Mutex::new(HashMap::new()),
            crystal_cache: Mutex::new(HashMap::new()),
        }
    }

    /// Builds the `ModContainer` definition with full hopper/pipe access on all 6 faces
    /// and binds the tier's custom Horizon `MenuType` so right-clicking opens the chest GUI.
    pub fn container(&self) -> ModContainer {
        let count = self.tier.slots();
        let all_slots: Vec<usize> = (0..count).collect();
        ModContainer {
            slots: count,
            faces: std::array::from_fn(|_| all_slots.clone()),
            inputs: all_slots.clone(),
            outputs: all_slots,
            menu: Some(self.tier.menu_id().to_string()),
        }
    }

    fn parse_state_props(state_str: &str) -> (ChestFacing, bool) {
        let mut facing = ChestFacing::North;
        let mut open = false;
        if let Some(start) = state_str.find('[')
            && let Some(end) = state_str[start + 1..].find(']')
        {
            for pair in state_str[start + 1..start + 1 + end].split(',') {
                if let Some((k, v)) = pair.split_once('=') {
                    match k {
                        "facing" => {
                            facing = match v {
                                "east" => ChestFacing::East,
                                "south" => ChestFacing::South,
                                "west" => ChestFacing::West,
                                "up" => ChestFacing::Up,
                                "down" => ChestFacing::Down,
                                _ => ChestFacing::North,
                            };
                        }
                        "open" => open = v == "true",
                        _ => {}
                    }
                }
            }
        }
        (facing, open)
    }

    fn state_props(&self, host: &dyn ClientHost, state: BlockState) -> (ChestFacing, bool) {
        if let Ok(cache) = self.state_cache.lock()
            && let Some(&props) = cache.get(&state)
        {
            return props;
        }
        let state_str = host.block_state_string(state).unwrap_or_default();
        let props = Self::parse_state_props(&state_str);
        if let Ok(mut cache) = self.state_cache.lock() {
            cache.insert(state, props);
        }
        props
    }

    fn render_crystal_items(
        &self,
        host: &dyn ClientHost,
        pos: [i32; 3],
        entity: &ModBlockEntity,
        draw: &mut dyn BlockEntityDrawContext,
    ) {
        let Some(Tag::List(entries)) = entity.nbt.get(&DISPLAY_ITEMS_KEY.into()) else {
            if let Ok(mut cache) = self.crystal_cache.lock() {
                cache.remove(&pos);
            }
            return;
        };
        if entries.is_empty() {
            if let Ok(mut cache) = self.crystal_cache.lock() {
                cache.remove(&pos);
            }
            return;
        }

        let cached_stacks: Option<Vec<ItemStack>> = self.crystal_cache.lock().ok().and_then(|cache| {
            cache.get(&pos).and_then(|(cached_tags, stacks)| {
                if cached_tags == entries {
                    Some(stacks.clone())
                } else {
                    None
                }
            })
        });

        let stacks = match cached_stacks {
            Some(stacks) => stacks,
            None => {
                let mut decoded = Vec::with_capacity(entries.len().min(MAX_CRYSTAL_DISPLAY_ITEMS));
                for tag in entries.iter().take(MAX_CRYSTAL_DISPLAY_ITEMS) {
                    if let Tag::Compound(nbt) = tag
                        && let Some(stack) = ItemStack::from_nbt(host, nbt)
                    {
                        decoded.push(stack);
                    }
                }
                if let Ok(mut cache) = self.crystal_cache.lock() {
                    if cache.len() >= MAX_CRYSTAL_CACHE_ENTRIES && !cache.contains_key(&pos) {
                        cache.clear();
                    }
                    cache.insert(pos, (entries.clone(), decoded.clone()));
                }
                decoded
            }
        };

        let anim_time = draw.animation_time();
        for (idx, stack) in stacks.iter().enumerate() {
            let shift = CRYSTAL_ITEM_SHIFTS[idx];
            let bob = ((anim_time * 0.1 + idx as f64 * 0.8).sin() as f32) * 0.025;
            let spin_deg = ((anim_time * 3.5) as f32 + idx as f32 * 45.0) % 360.0;

            draw.push();
            draw.translate([shift[0], shift[1] + bob, shift[2]]);
            draw.rotate_about([0.0, 1.0, 0.0], spin_deg, [0.0, 0.0, 0.0]);
            draw.scale([0.38, 0.38, 0.38]);
            draw.item(stack, ItemDisplayContext::Fixed, None, idx as i32);
            draw.pop();
        }
    }
}

/// Lightweight `BlockPart` attached to every Iron Chest block:
/// - Forces horizontal-only placement (`north`/`south`/`east`/`west`, never `up`/`down`),
///   matching vanilla chests even though the underlying block template is `minecraft:barrel`.
/// - On Crystal Chests, syncs top-8 displayed items whenever container contents change.
pub struct ChestBlockPart {
    pub is_crystal: bool,
}

impl ChestBlockPart {
    /// Returns the horizontal cardinal direction facing toward a placer with the given yaw
    /// (equivalent to vanilla `Direction.fromYRot(yaw).getOpposite()`).
    fn horizontal_facing_toward(yaw: f32) -> &'static str {
        let normalized = yaw.rem_euclid(360.0);
        match (((normalized + 45.0) / 90.0).floor() as i32) % 4 {
            0 => "north",
            1 => "east",
            2 => "south",
            _ => "west",
        }
    }
}

#[mod_api::horizon_part]
impl BlockPart for ChestBlockPart {
    fn state_for_placement(
        &self,
        host: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = Self::horizontal_facing_toward(event.context.yaw);
        let placed = host.state_with_property(event.state, "facing", facing)?;
        Some(Some(placed))
    }

    fn contents_changed(&self, host: &mut dyn ServerHost, event: &mut ContentsChangedEvent) {
        if self.is_crystal {
            let pos = [event.pos.x, event.pos.y, event.pos.z];
            sync_crystal_display_items(host, event.level, pos);
        }
    }
}

#[mod_api::horizon_part]
impl BlockPart for IronChestPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for IronChestPart {
    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        let allowed = self.allowed_items.as_ref()?;
        Some(allowed.contains(&event.stack.item()))
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        if self.tier != ChestTier::Crystal {
            return None;
        }
        let mut tag = Compound::new();
        let key = DISPLAY_ITEMS_KEY.into();
        let items = event
            .entity
            .nbt
            .get(&key)
            .cloned()
            .unwrap_or_else(|| Tag::List(Vec::new()));
        tag.insert(key, items);
        Some(tag)
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        let layout = self.tier.layout();
        let slots = self
            .tier
            .slot_positions()
            .into_iter()
            .map(Some)
            .collect();
        // Delegate panel, beveled slot frames, localized block/custom title, and
        // localized "Inventory" label natively to Horizon (`own_labels: false`,
        // `own_background: false`) to prevent slot overdraw and preserve i18n/anvil names.
        Some(Screen {
            width: layout.width,
            height: layout.height,
            slots,
            inventory_x: layout.inventory_x,
            inventory_y: layout.inventory_y,
            own_labels: false,
            own_background: false,
            ..Screen::default()
        })
    }

    fn block_entity_client_ticks(
        &self,
        _host: &dyn ClientHost,
        event: &mut BlockEntityClientTicksEvent<'_>,
    ) {
        event.ticks = true;
    }

    fn block_entity_client_tick(
        &self,
        host: &mut dyn ClientHost,
        event: &mut BlockEntityClientTickEvent<'_>,
    ) {
        let (_, is_open) = self.state_props(host, event.state);

        if let Ok(mut map) = self.lid_states.lock() {
            // Fast path: closed idle chests do not touch or allocate in the animation map.
            if !is_open && !map.contains_key(&event.pos) {
                return;
            }
            let entry = map.entry(event.pos).or_insert((0.0, 0.0));
            let prev = entry.1;
            let next = if is_open {
                (prev + 0.1).min(1.0)
            } else {
                (prev - 0.1).max(0.0)
            };
            *entry = (prev, next);
            if !is_open && prev == 0.0 && next == 0.0 {
                map.remove(&event.pos);
            }
        }
    }

    fn block_entity_submit(
        &self,
        host: &dyn ClientHost,
        event: &mut BlockEntitySubmitEvent<'_>,
    ) {
        let (facing, is_open) = self.state_props(host, event.state);

        let (prev, cur) = self
            .lid_states
            .lock()
            .ok()
            .and_then(|map| map.get(&event.pos).copied())
            .unwrap_or(if is_open { (1.0, 1.0) } else { (0.0, 0.0) });

        // Vanilla ChestLidController cubic ease-out curve: 0° closed -> 90° open.
        let t = (prev + (cur - prev) * event.draw.partial()).clamp(0.0, 1.0);
        let eased = 1.0 - (1.0 - t).powi(3);
        let lid_angle_deg = eased * 90.0;

        let top_sprite = self.tier.top_sprite();
        let front_sprite = self.tier.front_sprite();
        let side_sprite = self.tier.side_sprite();

        // Tiny inward UV margin (1/50 texel) prevents atlas-border texel bleeding
        // (white/bright dots on cube edges) under MSAA or mipmap sampling.
        const UV_EPS: f32 = 0.02;
        const FULL_UV: [f32; 4] = [UV_EPS, UV_EPS, 16.0 - UV_EPS, 16.0 - UV_EPS];
        const BASE_SIDE_UV: [f32; 4] = [UV_EPS, 5.0 + UV_EPS, 16.0 - UV_EPS, 16.0 - UV_EPS];
        const LID_SIDE_UV: [f32; 4] = [UV_EPS, UV_EPS, 16.0 - UV_EPS, 5.0 - UV_EPS];
        const LATCH_UV: [f32; 4] = [7.0 + UV_EPS, 5.0 + UV_EPS, 9.0 - UV_EPS, 8.0 - UV_EPS];

        let is_crystal = self.tier == ChestTier::Crystal;
        let is_lid_open = lid_angle_deg > 0.0;

        let draw = &mut *event.draw;

        // Draw floating interior items inside Crystal Chest before the glass walls.
        if is_crystal {
            self.render_crystal_items(host, event.pos, event.entity, draw);
        }

        draw.push();
        match facing {
            ChestFacing::East => draw.rotate_about([0.0, 1.0, 0.0], -90.0, [0.5, 0.5, 0.5]),
            ChestFacing::South => draw.rotate_about([0.0, 1.0, 0.0], 180.0, [0.5, 0.5, 0.5]),
            ChestFacing::West => draw.rotate_about([0.0, 1.0, 0.0], 90.0, [0.5, 0.5, 0.5]),
            ChestFacing::Up => draw.rotate_about([1.0, 0.0, 0.0], 90.0, [0.5, 0.5, 0.5]),
            ChestFacing::Down => draw.rotate_about([1.0, 0.0, 0.0], -90.0, [0.5, 0.5, 0.5]),
            ChestFacing::North => {}
        }

        if !is_lid_open {
            // Closed chest: render as a single unified 14x14x14 cube so there is no
            // horizontal y = 9 geometry split and no coplanar internal faces that can
            // leak bright subpixel dots along the seam.
            let closed_faces = [
                Some(CubeFace::new(top_sprite).with_uv(FULL_UV)),
                Some(CubeFace::new(top_sprite).with_uv(FULL_UV)),
                Some(CubeFace::new(side_sprite).with_uv(FULL_UV)),
                Some(CubeFace::new(side_sprite).with_uv(FULL_UV)),
                Some(CubeFace::new(side_sprite).with_uv(FULL_UV)),
                Some(CubeFace::new(side_sprite).with_uv(FULL_UV)),
            ];
            let closed_latch_faces = [
                Some(CubeFace::new(front_sprite).with_uv(LATCH_UV)),
                Some(CubeFace::new(front_sprite).with_uv(LATCH_UV)),
                Some(CubeFace::new(front_sprite).with_uv(LATCH_UV)),
                None, // Back face is flush against chest front at z = 1.0
                Some(CubeFace::new(front_sprite).with_uv(LATCH_UV)),
                Some(CubeFace::new(front_sprite).with_uv(LATCH_UV)),
            ];
            draw.cube([1.0, 0.0, 1.0], [15.0, 14.0, 15.0], closed_faces, 0xFFFFFF);
            draw.cube([7.0, 7.0, 0.0], [9.0, 11.0, 1.0], closed_latch_faces, 0xFFFFFF);
        } else {
            let lid_side_sprite = if is_crystal {
                "iron_chests_next:block/crystal_chest_lid_open_side"
            } else {
                side_sprite
            };
            let crystal_rim_sprite = "iron_chests_next:block/crystal_chest_lid_rim";

            let base_faces = [
                Some(CubeFace::new(top_sprite).with_uv(FULL_UV)),
                if !is_crystal {
                    Some(CubeFace::new(top_sprite).with_uv([2.0, 2.0, 14.0, 14.0]))
                } else {
                    Some(CubeFace::new(crystal_rim_sprite).with_uv(FULL_UV))
                },
                Some(CubeFace::new(side_sprite).with_uv(BASE_SIDE_UV)),
                Some(CubeFace::new(side_sprite).with_uv(BASE_SIDE_UV)),
                Some(CubeFace::new(side_sprite).with_uv(BASE_SIDE_UV)),
                Some(CubeFace::new(side_sprite).with_uv(BASE_SIDE_UV)),
            ];

            let lid_faces = [
                if !is_crystal {
                    Some(CubeFace::new(top_sprite).with_uv(FULL_UV))
                } else {
                    Some(CubeFace::new(crystal_rim_sprite).with_uv(FULL_UV))
                },
                Some(CubeFace::new(top_sprite).with_uv(FULL_UV)),
                Some(CubeFace::new(lid_side_sprite).with_uv(LID_SIDE_UV)),
                Some(CubeFace::new(lid_side_sprite).with_uv(LID_SIDE_UV)),
                Some(CubeFace::new(lid_side_sprite).with_uv(LID_SIDE_UV)),
                Some(CubeFace::new(lid_side_sprite).with_uv(LID_SIDE_UV)),
            ];

            let open_latch_faces = [
                Some(CubeFace::new(front_sprite).with_uv(LATCH_UV)),
                Some(CubeFace::new(front_sprite).with_uv(LATCH_UV)),
                Some(CubeFace::new(front_sprite).with_uv(LATCH_UV)),
                Some(CubeFace::new(front_sprite).with_uv(LATCH_UV)),
                Some(CubeFace::new(front_sprite).with_uv(LATCH_UV)),
                Some(CubeFace::new(front_sprite).with_uv(LATCH_UV)),
            ];

            // Chest base: 14x9x14 texels at y = 0..9.
            draw.cube([1.0, 0.0, 1.0], [15.0, 9.0, 15.0], base_faces, 0xFFFFFF);

            // Rotate lid + latch backward around the rear hinge (z = 15/16, y = 9/16).
            draw.rotate_about(
                [1.0, 0.0, 0.0],
                lid_angle_deg,
                [0.5, 9.0 / 16.0, 15.0 / 16.0],
            );

            // Lid box: 14x5x14 texels flush at y = 9..14.
            draw.cube([1.0, 9.0, 1.0], [15.0, 14.0, 15.0], lid_faces, 0xFFFFFF);
            // Front latch: 2x4x1 texels protruding at z = 0..1.
            draw.cube([7.0, 7.0, 0.0], [9.0, 11.0, 1.0], open_latch_faces, 0xFFFFFF);
        }
        draw.pop();
    }
}

/// Enforces the Dirt Chest 9000! item filter on player GUI clicks and Shift-Clicks
/// (complementing `BlockEntityPart::can_place_item`, which governs hopper/pipe insertion).
pub struct DirtChestMenuPart {
    pub allowed_items: Vec<ItemKey>,
}

impl DirtChestMenuPart {
    pub fn new(allowed_items: Vec<ItemKey>) -> Self {
        Self { allowed_items }
    }
}

#[mod_api::horizon_part]
impl MenuPart for DirtChestMenuPart {
    fn menu_slot_rules(&self, _host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container == MenuContainer::Main
            && !self.allowed_items.contains(&event.stack.item())
        {
            event.may_place = false;
        }
    }
}
