use macroquad::prelude::*;
use macroquad::models::{Mesh, Vertex, draw_mesh};
use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, CullFace, Equation};
use std::collections::{HashMap, HashSet};


// ---------- Sonidos procedurales (sin assets) ----------
struct Sounds {
    break_snd: Sound,
    place_snd: Sound,
    step_snd: Sound,
    jump_snd: Sound,
    click_snd: Sound,
}

#[derive(Clone)]
struct Particle {
    pos: Vec3,
    vel: Vec3,
    life: f32,
    max_life: f32,
    color: Color,
    size: f32,
}

fn spawn_hit_particles(particles: &mut Vec<Particle>, wx: i32, wy: i32, wz: i32, block: u8, count: usize, seed_tick: u32) {
    let (r,g,b,a) = match block {
        GRASS => (95, 165, 65, 255),
        DIRT  => (134, 96, 67, 255),
        STONE => (125, 125, 125, 255),
        SAND  => (219, 211, 160, 255),
        WOOD  => (102, 76, 46, 255),
        LEAVES=> (70, 135, 55, 220),
        PLANKS=> (162, 130, 78, 255),
        BRICK => (150, 75, 66, 255),
        GLASS => (200, 225, 235, 160),
        WATER => (90, 140, 220, 170),
        COBBLE=> (110,110,110,255),
        COAL_ORE => (90,90,90,255),
        IRON_ORE => (140,126,116,255),
        GRAVEL => (130,126,124,255),
        SNOW => (240,243,245,255),
        OBSIDIAN => (35,28,45,255),
        GOLD_ORE => (150,130,55,255),
        DIAMOND_ORE => (80,200,210,255),
        CACTUS => (55,130,60,255),
        TORCH => (230,190,90,255),
        CRAFTING_TABLE => (160,120,70,255),
        _ => (180,180,180,255),
    };
    let base = Color::from_rgba(r,g,b,a);
    for i in 0..count {
        let h = ((i as u32).wrapping_add(seed_tick)).wrapping_mul(2654435761)
            ^ (wx as u32).wrapping_mul(374761393)
            ^ (wz as u32).wrapping_mul(668265263);
        let rx = ((h & 255) as f32 / 255.0 - 0.5) * 0.7;
        let ry = (((h >> 8) & 255) as f32 / 255.0) * 0.7;
        let rz = (((h >> 16) & 255) as f32 / 255.0 - 0.5) * 0.7;
        let vx = ((h & 127) as f32 / 127.0 - 0.5) * 2.2;
        let vy = (((h >> 8) & 127) as f32 / 127.0) * 2.5 + 1.0;
        let vz = (((h >> 16) & 127) as f32 / 127.0 - 0.5) * 2.2;
        let max_life = 0.45 + ((h >> 24) & 15) as f32 * 0.03;
        particles.push(Particle {
            pos: Vec3::new(wx as f32 + 0.5 + rx, wy as f32 + 0.35 + ry, wz as f32 + 0.5 + rz),
            vel: Vec3::new(vx, vy, vz),
            life: max_life,
            max_life,
            color: base,
            size: 0.065 + ((h >> 4) & 7) as f32 * 0.01,
        });
    }
}

fn spawn_break_particles(particles: &mut Vec<Particle>, wx: i32, wy: i32, wz: i32, block: u8) {
    spawn_hit_particles(particles, wx, wy, wz, block, 12, 0);
}

fn make_wav(samples: &[f32], sample_rate: u32) -> Vec<u8> {
    let ints: Vec<i16> = samples.iter().map(|&s| (s.clamp(-1.0, 1.0) * 32767.0) as i16).collect();
    let data_len = (ints.len() * 2) as u32;
    let mut buf = Vec::with_capacity(44 + data_len as usize);
    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&(36 + data_len).to_le_bytes());
    buf.extend_from_slice(b"WAVEfmt ");
    buf.extend_from_slice(&16u32.to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes());
    buf.extend_from_slice(&sample_rate.to_le_bytes());
    buf.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    buf.extend_from_slice(&2u16.to_le_bytes());
    buf.extend_from_slice(&16u16.to_le_bytes());
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_len.to_le_bytes());
    for &v in &ints { buf.extend_from_slice(&v.to_le_bytes()); }
    buf
}

fn synth_break() -> Vec<f32> {
    let rate=44100.0f32; let dur=0.18; let n=(dur*rate) as usize; let mut rng=12345u32; let mut lp=0.0f32; let mut out=Vec::with_capacity(n);
    for i in 0..n { let t=i as f32/rate; let env=(1.0-t/dur).max(0.0).powf(3.0); rng=rng.wrapping_mul(1103515245).wrapping_add(12345); let noise=((rng>>16) as i16) as f32/32768.0; lp=lp*0.85+noise*0.15; out.push(lp*env*0.8); }
    out
}
fn synth_place() -> Vec<f32> {
    let rate=44100.0f32; let dur=0.08; let n=(dur*rate) as usize; let mut rng=54321u32; let mut out=Vec::with_capacity(n);
    for i in 0..n { let t=i as f32/rate; let env=(1.0-t/dur).max(0.0).powf(4.0); rng=rng.wrapping_mul(1103515245).wrapping_add(12345); let noise=((rng>>16) as i16) as f32/32768.0; let sine=(t*220.0*std::f32::consts::TAU).sin(); out.push((noise*0.3+sine*0.3)*env*0.7); }
    out
}
fn synth_step() -> Vec<f32> {
    let rate=44100.0f32; let dur=0.12; let n=(dur*rate) as usize; let mut rng=98765u32; let mut lp=0.0f32; let mut out=Vec::with_capacity(n);
    for i in 0..n { let t=i as f32/rate; let env=(1.0-t/dur).max(0.0).powf(2.0); rng=rng.wrapping_mul(1103515245).wrapping_add(12345); let noise=((rng>>16) as i16) as f32/32768.0; lp=lp*0.92+noise*0.08; out.push(lp*env*0.6); }
    out
}
fn synth_jump() -> Vec<f32> {
    let rate=44100.0f32; let dur=0.15; let n=(dur*rate) as usize; let mut out=Vec::with_capacity(n); let mut phase=0.0f32;
    for i in 0..n { let t=i as f32/rate; let env=(1.0-t/dur).max(0.0).powf(1.5); let freq=300.0+200.0*(t/dur); phase += freq/rate; out.push((phase*std::f32::consts::TAU).sin()*env*0.5); }
    out
}
fn synth_click() -> Vec<f32> {
    let rate=44100.0f32; let dur=0.05; let n=(dur*rate) as usize; let mut out=Vec::with_capacity(n);
    for i in 0..n { let t=i as f32/rate; let env=(1.0-t/dur).max(0.0).powf(5.0); let sine=(t*800.0*std::f32::consts::TAU).sin(); out.push(sine*env*0.5); }
    out
}
async fn load_sounds() -> Option<Sounds> {
    let break_snd = load_sound_from_bytes(&make_wav(&synth_break(), 44100)).await.ok()?;
    let place_snd = load_sound_from_bytes(&make_wav(&synth_place(), 44100)).await.ok()?;
    let step_snd  = load_sound_from_bytes(&make_wav(&synth_step(),  44100)).await.ok()?;
    let jump_snd  = load_sound_from_bytes(&make_wav(&synth_jump(),  44100)).await.ok()?;
    let click_snd = load_sound_from_bytes(&make_wav(&synth_click(), 44100)).await.ok()?;
    Some(Sounds { break_snd, place_snd, step_snd, jump_snd, click_snd })
}
fn play_sfx(sounds: Option<&Sounds>, pick: fn(&Sounds) -> &Sound, volume: f32) {
    if let Some(s) = sounds { play_sound(pick(s), PlaySoundParams { looped: false, volume }); }
}
const CS: i32 = 16;      // chunk size x/z
const CH: i32 = 64;      // world height
const DEFAULT_RENDER_DIST: i32 = 5; // chunks radius
const WORLD_SEED: u32 = 1337;

fn world_seed() -> u32 { WORLD_SEED }

// --- Sandbox constants ---
const CREATIVE_WALK_SPEED: f32 = 10.0;
const CREATIVE_FLY_VERTICAL: f32 = 8.0;
const DOUBLE_TAP_WINDOW: f64 = 0.30; // doble-tap Space para vuelo (creativo)
const BREAK_COOLDOWN: f32 = 0.05;    // 20 bloques/seg al mantener click

// --- v1.1 inventario / drops / crafting ---
const INVENTORY_SIZE: usize = 36;
const HOTBAR_SLOTS: usize = 9;
const MAX_STACK: u32 = 64;
const PICKUP_RADIUS: f32 = 1.5;
const DROP_GRAVITY: f32 = -20.0;
const DROP_DRAG: f32 = 0.7;

const AIR: u8    = 0;
const GRASS: u8  = 1;
const DIRT: u8   = 2;
const STONE: u8  = 3;
const SAND: u8   = 4;
const WOOD: u8   = 5;
const LEAVES: u8 = 6;
const PLANKS: u8 = 7;
const BRICK: u8  = 8;
const GLASS: u8  = 9;
const WATER: u8  = 10;
const BEDROCK: u8 = 11;
const COBBLE: u8 = 12;
const COAL_ORE: u8 = 13;
const IRON_ORE: u8 = 14;
const GRAVEL: u8 = 15;
const SNOW: u8 = 16;
const OBSIDIAN: u8 = 17;
const GOLD_ORE: u8 = 18;
const DIAMOND_ORE: u8 = 19;
const CACTUS: u8 = 20;
const TORCH: u8 = 21;
const CRAFTING_TABLE: u8 = 22;

// Alias usados por el inventario sandbox
const LOG: u8 = WOOD;
const PLANK: u8 = PLANKS;

const BLOCK_NAMES: [&str; 23] = ["Aire","Pasto","Tierra","Piedra","Arena","Madera","Hojas","Tablas","Ladrillo","Cristal","Agua","Bedrock","Adoquin","Mena carbon","Mena hierro","Grava","Nieve","Obsidiana","Mena oro","Mena diamante","Cactus","Antorcha","Mesa de crafteo"];

// Todos los bloques seleccionables desde la paleta creativa.
const ALL_BLOCKS: [u8; 20] = [
    GRASS, DIRT, STONE, SAND, COBBLE, PLANK, LEAVES, GLASS, BRICK,
    LOG, CACTUS, TORCH, WATER, CRAFTING_TABLE,
    SNOW, OBSIDIAN, COAL_ORE, IRON_ORE, GOLD_ORE, DIAMOND_ORE,
];

fn block_hardness(b: u8) -> f32 {
    match b {
        LEAVES | GLASS | TORCH => 0.25,
        SNOW => 0.30,
        GRASS | DIRT | SAND | GRAVEL | CACTUS => 0.45,
        WOOD | PLANKS | CRAFTING_TABLE => 0.85,
        STONE | COBBLE | BRICK | COAL_ORE => 1.25,
        IRON_ORE | GOLD_ORE => 1.55,
        DIAMOND_ORE => 1.90,
        OBSIDIAN => 3.50,
        BEDROCK => f32::INFINITY,
        _ => 0.60,
    }
}

// ============================================================
// INVENTARIO
// ============================================================
#[derive(Clone, Copy, Debug)]
struct ItemStack {
    block: u8,
    count: u32,
}

struct Inventory {
    slots: [Option<ItemStack>; INVENTORY_SIZE],
}

impl Inventory {
    fn new() -> Self {
        Self { slots: [None; INVENTORY_SIZE] }
    }

    /// Agrega items (stackea con existentes primero, luego ocupa slots vacíos).
    /// Devuelve el sobrante que no entró.
    fn add(&mut self, block: u8, count: u32) -> u32 {
        let mut remaining = count;
        for slot in self.slots.iter_mut() {
            if remaining == 0 { break; }
            if let Some(s) = slot {
                if s.block == block && s.count < MAX_STACK {
                    let take = (MAX_STACK - s.count).min(remaining);
                    s.count += take;
                    remaining -= take;
                }
            }
        }
        for slot in self.slots.iter_mut() {
            if remaining == 0 { break; }
            if slot.is_none() {
                let take = MAX_STACK.min(remaining);
                *slot = Some(ItemStack { block, count: take });
                remaining -= take;
            }
        }
        remaining
    }

    fn count_of(&self, block: u8) -> u32 {
        self.slots.iter()
            .filter_map(|s| *s)
            .filter(|s| s.block == block)
            .map(|s| s.count)
            .sum()
    }

    fn remove(&mut self, block: u8, count: u32) -> bool {
        if self.count_of(block) < count { return false; }
        let mut to_remove = count;
        for slot in self.slots.iter_mut() {
            if to_remove == 0 { break; }
            if let Some(s) = slot {
                if s.block == block {
                    let take = s.count.min(to_remove);
                    s.count -= take;
                    to_remove -= take;
                    if s.count == 0 { *slot = None; }
                }
            }
        }
        true
    }

    fn consume_slot(&mut self, slot: usize, count: u32) -> bool {
        if slot >= INVENTORY_SIZE { return false; }
        if let Some(s) = &mut self.slots[slot] {
            if s.count >= count {
                s.count -= count;
                if s.count == 0 { self.slots[slot] = None; }
                return true;
            }
        }
        false
    }

    fn get(&self, slot: usize) -> Option<ItemStack> {
        if slot >= INVENTORY_SIZE { return None; }
        self.slots[slot]
    }

    fn can_craft(&self, recipe: &Recipe) -> bool {
        recipe.inputs.iter().all(|(b, n)| self.count_of(*b) >= *n)
    }

    fn craft(&mut self, recipe: &Recipe) -> bool {
        if !self.can_craft(recipe) { return false; }
        for (b, n) in recipe.inputs {
            self.remove(*b, *n);
        }
        self.add(recipe.output_block, recipe.output_count);
        true
    }

    fn swap_with_hotbar(&mut self, storage_slot: usize, hotbar_idx: usize) {
        if storage_slot < HOTBAR_SLOTS || storage_slot >= INVENTORY_SIZE { return; }
        self.slots.swap(storage_slot, hotbar_idx);
    }
}

fn starter_inventory() -> Inventory {
    let mut inv = Inventory::new();
    inv.add(CRAFTING_TABLE, 1);
    inv.add(PLANK, 5);
    inv.add(COAL_ORE, 3);
    inv.add(LOG, 2);
    inv
}

// ============================================================
// DROPS DE ITEMS
// ============================================================
struct ItemDrop {
    pos: Vec3,
    vel: Vec3,
    block: u8,
    count: u32,
    age: f32,
}

impl ItemDrop {
    fn new(pos: Vec3, block: u8, count: u32) -> Self {
        Self {
            pos,
            vel: Vec3::new(0.0, 3.0, 0.0),
            block,
            count,
            age: 0.0,
        }
    }

    fn update(&mut self, world: &World, dt: f32) {
        self.age += dt;
        self.vel.y += DROP_GRAVITY * dt;
        let mut new_pos = self.pos + self.vel * dt;
        let cy = (new_pos.y - 0.15).floor() as i32;
        let cx = new_pos.x.floor() as i32;
        let cz = new_pos.z.floor() as i32;
        let below = world.get(cx, cy, cz);
        if self.vel.y < 0.0 && below != AIR && below != WATER {
            new_pos.y = (cy + 1) as f32 + 0.15;
            self.vel.y = 0.0;
            self.vel.x *= DROP_DRAG;
            self.vel.z *= DROP_DRAG;
        }
        self.pos = new_pos;
    }
}

// ============================================================
// RECETAS
// ============================================================
struct Recipe {
    inputs: &'static [(u8, u32)],
    output_block: u8,
    output_count: u32,
}

const RECIPES: &[Recipe] = &[
    Recipe { inputs: &[(LOG, 1)], output_block: PLANK, output_count: 4 },
    Recipe { inputs: &[(SAND, 4)], output_block: GLASS, output_count: 1 },
    Recipe { inputs: &[(COBBLE, 4)], output_block: BRICK, output_count: 1 },
    Recipe { inputs: &[(PLANK, 2), (COAL_ORE, 1)], output_block: TORCH, output_count: 4 },
    Recipe { inputs: &[(PLANK, 4)], output_block: CRAFTING_TABLE, output_count: 1 },
];

#[derive(Clone)]
struct Chunk {
    blocks: Vec<u8>, // CS * CH * CS
}

impl Chunk {
    fn new() -> Self { Self { blocks: vec![AIR; (CS*CH*CS) as usize] } }
    #[inline] fn idx(lx: i32, y: i32, lz: i32) -> usize { (y * CS * CS + lz * CS + lx) as usize }
    #[inline] fn get(&self, lx: i32, y: i32, lz: i32) -> u8 {
        if lx<0||lx>=CS||y<0||y>=CH||lz<0||lz>=CS { AIR } else { self.blocks[Self::idx(lx,y,lz)] }
    }
    #[inline] fn set(&mut self, lx: i32, y: i32, lz: i32, b: u8) {
        if lx<0||lx>=CS||y<0||y>=CH||lz<0||lz>=CS { return; }
        self.blocks[Self::idx(lx,y,lz)] = b;
    }
}

struct World {
    chunks: HashMap<(i32,i32), Chunk>,
    seed: u32,
    noise_table: GradientTable,
}

impl World {
    fn new(seed: u32) -> Self {
        Self {
            chunks: HashMap::new(),
            seed,
            noise_table: GradientTable::new(seed),
        }
    }

    fn chunk_key(wx: i32, wz: i32) -> (i32,i32) {
        (wx.div_euclid(CS), wz.div_euclid(CS))
    }
    fn local(wx: i32, wz: i32) -> (i32,i32) {
        (wx.rem_euclid(CS), wz.rem_euclid(CS))
    }

    fn get(&self, x: i32, y: i32, z: i32) -> u8 {
        if y < 0 || y >= CH { return AIR; }
        let (ck, (lx,lz)) = (Self::chunk_key(x,z), Self::local(x,z));
        match self.chunks.get(&ck) { Some(c) => c.get(lx,y,lz), None => AIR }
    }
    fn set(&mut self, x: i32, y: i32, z: i32, b: u8) {
        if y < 0 || y >= CH { return; }
        let (ck, (lx,lz)) = (Self::chunk_key(x,z), Self::local(x,z));
        if let Some(c) = self.chunks.get_mut(&ck) { c.set(lx,y,lz,b); }
    }
    fn is_solid(&self, x: i32, y: i32, z: i32) -> bool {
        if y < 0 { return true; } // bedrock virtual
        matches!(self.get(x,y,z), GRASS|DIRT|STONE|SAND|WOOD|PLANKS|LEAVES|BRICK|BEDROCK|COBBLE|COAL_ORE|IRON_ORE|GRAVEL|SNOW|OBSIDIAN|GOLD_ORE|DIAMOND_ORE|CACTUS|CRAFTING_TABLE)
    }

    fn ensure_chunk(&mut self, cx: i32, cz: i32) {
        if self.chunks.contains_key(&(cx,cz)) { return; }
        let mut chunk = Chunk::new();
        let seed = self.seed;
        let table = &self.noise_table;
        // terrain (biomas + cuevas + menas)
        for lx in 0..CS {
            for lz in 0..CS {
                let wx = cx * CS + lx;
                let wz = cz * CS + lz;
                let biome = biome_at_enhanced(wx, wz, seed, table);
                let h = terrain_height(wx, wz, seed, table);
                for y in 0..CH {
                    let surface = match biome {
                        Biome::Desert | Biome::Beach => SAND,
                        Biome::Mountains if h > 25 => SNOW,
                        Biome::Mountains if h > 21 => STONE,
                        Biome::Mountains => GRASS,
                        Biome::Ocean => SAND,
                        _ => GRASS,
                    };
                    let under = match biome {
                        Biome::Desert | Biome::Beach | Biome::Ocean => SAND,
                        Biome::Mountains if h > 21 => STONE,
                        Biome::Mountains => DIRT,
                        _ => DIRT,
                    };
                    let b = if y == 0 { BEDROCK }
                        else if y <= 2 && (hash2(wx*3 + y, wz*7) % (y as u32 + 2) != 0) { BEDROCK }
                        else if y > h { AIR }
                        else if y == h {
                            if biome == Biome::Ocean || biome == Biome::Beach || h <= 10 { SAND } else { surface }
                        } else if y > h - 4 {
                            if biome == Biome::Ocean || biome == Biome::Beach || h <= 10 { SAND } else { under }
                        } else {
                            let r = hash2_seeded(wx + y*31, wz + y*17, seed) % 1000;
                            let r2 = hash2_seeded(wx*13 - y*7, wz*19 + y*23, seed.wrapping_add(99)) % 1000;
                            if y <= 5 && r2 < 4 { OBSIDIAN }
                            else if y < 10 && r < 2 { DIAMOND_ORE }
                            else if y < 18 && r < 5 { GOLD_ORE }
                            else if y < 30 && r < 11 { IRON_ORE }
                            else if y < 42 && r < 24 { COAL_ORE }
                            else if r < 38 { GRAVEL }
                            else { STONE }
                        };
                    if b != AIR { chunk.set(lx,y,lz,b); }
                }
                // cuevas 3D (estilo Minecraft: cheese/spaghetti/noodle)
                for y in 2..(h.saturating_sub(2)).max(2) {
                    if cave_at_enhanced(wx, y, wz, seed, table) {
                        let cur = chunk.get(lx,y,lz);
                        if cur != BEDROCK && cur != WATER { chunk.set(lx,y,lz,AIR); }
                    }
                }
                // agua (nivel de mar)
                let water_level = 9;
                if h < water_level {
                    for y in (h+1)..=water_level {
                        if chunk.get(lx,y,lz) == AIR { chunk.set(lx,y,lz,WATER); }
                    }
                    if h >= water_level - 2 {
                        for y in (h.saturating_sub(2))..=h {
                            let cur = chunk.get(lx,y,lz);
                            if cur == GRASS || cur == DIRT { chunk.set(lx,y,lz,SAND); }
                        }
                    }
                }
            }
        }
        // arboles / cactus por bioma
        for lx in 2..(CS-2) {
            for lz in 2..(CS-2) {
                let wx = cx * CS + lx;
                let wz = cz * CS + lz;
                let biome = biome_at_enhanced(wx, wz, seed, table);
                let h = terrain_height(wx, wz, seed, table);
                if h <= 10 || h + 7 >= CH { continue; }
                match biome {
                    Biome::Forest | Biome::Plains => {
                        let chance = if biome == Biome::Forest { 45 } else { 120 };
                        if hash2(wx, wz) % chance != 0 { continue; }
                        if chunk.get(lx,h,lz) != GRASS { continue; }
                        let trunk_h = 4 + (hash2(wx, wz + 99) % 2) as i32;
                        for i in 1..=trunk_h { chunk.set(lx, h+i, lz, WOOD); }
                        let top = h + trunk_h;
                        for dx in -2i32..=2 { for dz in -2i32..=2 { for dy in -2i32..=2 {
                            let dist = dx.abs() + dz.abs() + (dy.max(0));
                            if dist > 4 { continue; }
                            if dy == -2 && dist > 3 { continue; }
                            let (ax, ay, az) = (lx+dx, top+dy, lz+dz);
                            if ax<0||ax>=CS||ay<0||ay>=CH||az<0||az>=CS { continue; }
                            if chunk.get(ax,ay,az) == AIR { chunk.set(ax,ay,az, LEAVES); }
                        }}}
                        for dx in -1i32..=1 { for dz in -1i32..=1 {
                            let (ax, ay, az) = (lx+dx, top+2, lz+dz);
                            if ax<0||ax>=CS||ay<0||ay>=CH||az<0||az>=CS { continue; }
                            if dx.abs()+dz.abs() <= 1 && chunk.get(ax,ay,az) == AIR { chunk.set(ax,ay,az, LEAVES); }
                        }}
                    }
                    Biome::Desert => {
                        if hash2(wx, wz) % 90 != 0 { continue; }
                        if chunk.get(lx,h,lz) != SAND { continue; }
                        let ch = 2 + (hash2(wx, wz + 55) % 3) as i32;
                        for i in 1..=ch {
                            let yy = h + i;
                            if yy < CH { chunk.set(lx, yy, lz, CACTUS); }
                        }
                    }
                    Biome::Mountains | Biome::Ocean | Biome::Beach => {}
                }
            }
        }
        self.chunks.insert((cx,cz), chunk);
    }
}

fn hash2(x: i32, z: i32) -> u32 {
    let mut n = (x as i64).wrapping_mul(374761393) ^ (z as i64).wrapping_mul(668265263);
    n = (n ^ (n >> 13)).wrapping_mul(1274126177);
    (n ^ (n >> 16)) as u32
}

fn hash2_seeded(x: i32, z: i32, seed: u32) -> u32 {
    let mut n = (x as i64).wrapping_mul(374761393)
        ^ (z as i64).wrapping_mul(668265263)
        ^ ((seed as i64).wrapping_mul(1442695041));
    n = (n ^ (n >> 13)).wrapping_mul(1274126177);
    (n ^ (n >> 16)) as u32
}

// --- Nueva tabla de gradientes (pre-calculada) ---
struct GradientTable {
    perms: [u8; 512],        // Permutación duplicada para evitar módulos
    grads: [(f32, f32, f32); 256], // Gradientes 3D (reutilizados para 2D)
}

impl GradientTable {
    fn new(seed: u32) -> Self {
        let mut perms = [0u8; 512];
        let mut grads = [(0.0, 0.0, 0.0); 256];

        // Inicializar permutación y gradientes usando un RNG simple (hash)
        for i in 0..256 {
            perms[i] = i as u8;
            // Gradiente pseudo-aleatorio en la esfera unitaria
            let t = (hash2_seeded(i as i32, 0, seed) as f32 / u32::MAX as f32) * std::f32::consts::TAU;
            let p = (hash2_seeded(i as i32, 1, seed) as f32 / u32::MAX as f32) * std::f32::consts::PI;
            let sp = p.sin();
            grads[i] = (sp * t.cos(), p.cos(), sp * t.sin());
        }

        // Barajar la permutación (Fisher-Yates simple)
        for i in (1..256).rev() {
            let j = (hash2_seeded(i as i32, 2, seed) as usize) % (i + 1);
            perms.swap(i, j);
        }
        // Duplicar para evitar módulos costosos
        for i in 0..256 {
            perms[i + 256] = perms[i];
        }

        GradientTable { perms, grads }
    }

    #[inline]
    fn grad(&self, hash: u8, x: f32, y: f32, z: f32) -> f32 {
        let g = self.grads[hash as usize];
        g.0 * x + g.1 * y + g.2 * z
    }
}

fn fade(t: f32) -> f32 { t * t * t * (t * (t * 6.0 - 15.0) + 10.0) }
fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }

// --- Ruido Perlin 3D mejorado (con envoltura) ---
fn perlin3d_enhanced(x: f32, y: f32, z: f32, table: &GradientTable, wrap: i32) -> f32 {
    let mask = (wrap - 1).max(0) as usize;
    let xi = (x.floor() as i32 & (mask as i32)) as usize;
    let yi = (y.floor() as i32 & 255) as usize; // Y no necesita wrap grande
    let zi = (z.floor() as i32 & (mask as i32)) as usize;

    let xf = x - x.floor();
    let yf = y - y.floor();
    let zf = z - z.floor();

    let u = fade(xf);
    let v = fade(yf);
    let w = fade(zf);

    let p = &table.perms;
    let a = p[xi] as usize;
    let b = p[xi + 1] as usize;
    let aa = p[a + yi] as usize;
    let ab = p[a + yi + 1] as usize;
    let ba = p[b + yi] as usize;
    let bb = p[b + yi + 1] as usize;

    // Gradientes en las 8 esquinas
    let d000 = table.grad(p[aa + zi], xf, yf, zf);
    let d100 = table.grad(p[ba + zi], xf - 1.0, yf, zf);
    let d010 = table.grad(p[ab + zi], xf, yf - 1.0, zf);
    let d110 = table.grad(p[bb + zi], xf - 1.0, yf - 1.0, zf);
    let d001 = table.grad(p[aa + zi + 1], xf, yf, zf - 1.0);
    let d101 = table.grad(p[ba + zi + 1], xf - 1.0, yf, zf - 1.0);
    let d011 = table.grad(p[ab + zi + 1], xf, yf - 1.0, zf - 1.0);
    let d111 = table.grad(p[bb + zi + 1], xf - 1.0, yf - 1.0, zf - 1.0);

    let x00 = lerp(d000, d100, u);
    let x10 = lerp(d010, d110, u);
    let x01 = lerp(d001, d101, u);
    let x11 = lerp(d011, d111, u);
    let y0 = lerp(x00, x10, v);
    let y1 = lerp(x01, x11, v);
    lerp(y0, y1, w)
}

// --- Ruido Perlin 2D mejorado (derivado del 3D, y=0) ---
fn perlin2d_enhanced(x: f32, z: f32, table: &GradientTable, wrap: i32) -> f32 {
    perlin3d_enhanced(x, 0.0, z, table, wrap)
}

// --- FBM 2D/3D usando el nuevo Perlin ---
fn fbm2d_enhanced(x: f32, z: f32, seed: u32, octaves: u32, table: &GradientTable) -> f32 {
    let mut sum = 0.0;
    let mut amp = 1.0;
    let mut freq = 1.0;
    let mut total = 0.0;
    let seed_off = (seed as f32) * 0.00037;
    for o in 0..octaves {
        let offset = o as f32 * 13.7 + seed_off;
        sum += perlin2d_enhanced(x * freq + offset, z * freq + offset * 0.7, table, 256) * amp;
        total += amp;
        amp *= 0.5;
        freq *= 2.0;
    }
    sum / total
}

fn fbm3d_enhanced(x: f32, y: f32, z: f32, seed: u32, octaves: u32, table: &GradientTable) -> f32 {
    let mut sum = 0.0;
    let mut amp = 1.0;
    let mut freq = 1.0;
    let mut total = 0.0;
    let seed_off = (seed as f32) * 0.00037;
    for o in 0..octaves {
        let offset = o as f32 * 13.7 + seed_off; // Desplazamiento por octava/seed
        sum += perlin3d_enhanced(
            x * freq + offset,
            y * freq + offset,
            z * freq + offset,
            table,
            256, // wrap = 256 (período de la tabla)
        ) * amp;
        total += amp;
        amp *= 0.5;
        freq *= 2.0;
    }
    sum / total
}

// --- Generación de cuevas con Perlin 3D (estilo Minecraft) ---
fn cave_at_enhanced(wx: i32, y: i32, wz: i32, seed: u32, table: &GradientTable) -> bool {
    // Escala del ruido: más bajo = cuevas más grandes y suaves
    let scale = 0.05;

    // 1. Cheese caves (burbujas grandes)
    let cheese_noise = fbm3d_enhanced(
        wx as f32 * scale,
        y as f32 * scale * 1.5, // Más frecuencia en Y para cuevas más verticales
        wz as f32 * scale,
        seed.wrapping_add(0x00C4_E5E0),
        2,
        table,
    );
    if cheese_noise > 0.55 {
        return true;
    }

    // 2. Spaghetti caves (túneles largos)
    let spaghetti_noise = fbm3d_enhanced(
        wx as f32 * 0.08,
        y as f32 * 0.12,
        wz as f32 * 0.08,
        seed.wrapping_add(0x005F_46E7),
        2,
        table,
    );
    if spaghetti_noise.abs() < 0.12 {
        return true;
    }

    // 3. Noodle caves (túneles más finos y serpenteantes)
    let noodle_noise = fbm3d_enhanced(
        wx as f32 * 0.15,
        y as f32 * 0.20,
        wz as f32 * 0.15,
        seed.wrapping_add(0x000D_1E5E),
        2,
        table,
    );
    if noodle_noise.abs() < 0.08 {
        return true;
    }

    false
}

// --- Biomas con sistema multi-parámetro ---
#[derive(Copy, Clone, PartialEq, Eq)]
enum Biome {
    Ocean,
    Beach,
    Plains,
    Forest,
    Desert,
    Mountains,
}

fn biome_at_enhanced(wx: i32, wz: i32, seed: u32, table: &GradientTable) -> Biome {
    // 1. Temperatura (0 frío -> 1 caliente)
    let temp = fbm2d_enhanced(wx as f32 * 0.008, wz as f32 * 0.008, seed.wrapping_add(111), 3, table);
    let temp = (temp * 0.5 + 0.5).clamp(0.0, 1.0);

    // 2. Humedad (0 seco -> 1 húmedo)
    let humid = fbm2d_enhanced(wx as f32 * 0.008 + 500.0, wz as f32 * 0.008 + 500.0, seed.wrapping_add(222), 3, table);
    let humid = (humid * 0.5 + 0.5).clamp(0.0, 1.0);

    // 3. Continentalidad (0 océano -> 1 tierra adentro)
    let cont = fbm2d_enhanced(wx as f32 * 0.005, wz as f32 * 0.005, seed.wrapping_add(333), 2, table);
    let cont = (cont * 0.5 + 0.5).clamp(0.0, 1.0);

    // 4. Erosión (0 montañoso -> 1 plano)
    let erosion = fbm2d_enhanced(wx as f32 * 0.006, wz as f32 * 0.006, seed.wrapping_add(444), 2, table);
    let erosion = (erosion * 0.5 + 0.5).clamp(0.0, 1.0);

    // Lógica de selección de bioma (simplificada)
    if cont < 0.35 {
        return Biome::Ocean;
    } else if cont < 0.40 {
        return Biome::Beach;
    } else if erosion < 0.3 && temp < 0.45 {
        return Biome::Mountains;
    } else if temp > 0.65 && humid < 0.35 {
        return Biome::Desert;
    } else if humid > 0.55 {
        return Biome::Forest;
    } else {
        return Biome::Plains;
    }
}

fn terrain_height(x: i32, z: i32, seed: u32, table: &GradientTable) -> i32 {
    let biome = biome_at_enhanced(x, z, seed, table);
    let base = fbm2d_enhanced(x as f32 * 0.02, z as f32 * 0.02, seed.wrapping_add(1000), 4, table);
    let hills = fbm2d_enhanced(x as f32 * 0.05 + 100.0, z as f32 * 0.05 + 100.0, seed.wrapping_add(2000), 3, table);
    let n = (base * 0.7 + hills * 0.3) * 0.5 + 0.5; // 0..1
    let h = match biome {
        Biome::Ocean => 4.0 + n * 3.0,
        Biome::Beach => 8.0 + n * 2.0,
        Biome::Plains => 8.0 + n * 10.0,
        Biome::Forest => 8.0 + n * 12.0,
        Biome::Desert => 9.0 + n * 7.0,
        Biome::Mountains => 12.0 + n * 28.0,
    };
    (h as i32).clamp(3, CH - 6)
}

fn is_transparent(b: u8) -> bool { b == AIR || b == LEAVES || b == GLASS || b == WATER || b == TORCH }


// ---------- Atlas de texturas (procedural, estilo 1.8 / Horizon) ----------
const ATLAS_TILES: usize = 6;
const ATLAS_SIZE: usize = 96;
const TILE_PX: usize = 16;
const TILE_COUNT: usize = 34;
const TILE_GRASS_TOP: usize = 0;
const TILE_GRASS_SIDE: usize = 1;
const TILE_DIRT: usize = 2;
const TILE_STONE: usize = 3;
const TILE_SAND: usize = 4;
const TILE_WOOD_SIDE: usize = 5;
const TILE_WOOD_TOP: usize = 6;
const TILE_LEAVES: usize = 7;
const TILE_PLANKS: usize = 8;
const TILE_BRICK: usize = 9;
const TILE_COBBLE: usize = 10;
const TILE_GRAVEL: usize = 11;
const TILE_ORE_COAL: usize = 12;
const TILE_ORE_IRON: usize = 13;
const TILE_SNOW: usize = 14;
const TILE_OBSIDIAN: usize = 15;
const TILE_ORE_GOLD: usize = 16;
const TILE_ORE_DIAMOND: usize = 17;
const TILE_CACTUS: usize = 18;
const TILE_TORCH: usize = 19;
const TILE_CRAFTING_TOP: usize = 20;
const TILE_CRAFTING_SIDE: usize = 21;
const TILE_GLASS: usize = 22;
const TILE_WATER: usize = 23;
const TILE_BEDROCK: usize = 24;
const TILE_CACTUS_TOP: usize = 25;
const TILE_CRACK_BASE: usize = 26; // 26..34 (8 etapas de grietas)

fn crack_pixel(stage: usize, x: i32, y: i32) -> (u8, u8, u8, u8) {
    // Grietas radiales deterministicas desde el centro del bloque
    let dx = (x - 8) as f32;
    let dy = (y - 8) as f32;
    let dist = (dx * dx + dy * dy).sqrt();
    let max_r = 1.6 + stage as f32 * 1.15;
    let a_idx = (((dy.atan2(dx) + std::f32::consts::PI) / std::f32::consts::TAU) * 16.0) as i32;
    let ray_mask = match stage {
        0 => a_idx == 2 || a_idx == 10,
        1 => a_idx == 2 || a_idx == 6 || a_idx == 10,
        2 => a_idx % 4 == 2 || a_idx == 9,
        3 => a_idx % 3 == 0 || a_idx == 10,
        4 => a_idx % 3 == 0 || a_idx % 5 == 1,
        5 => a_idx % 2 == 0 || a_idx == 7,
        6 => a_idx % 2 == 0 || a_idx % 3 == 1,
        _ => true,
    };
    let h = hash2(x * 7 + stage as i32 * 3, y * 13 + 5);
    let edge_hit = (dist - max_r).abs() < 0.75 && (h % 3 != 0);
    let branch = (ray_mask && dist <= max_r && (h % 4 != 0))
        || (stage >= 2 && dist <= max_r * 0.65 && h % 7 == 0)
        || (stage >= 5 && dist <= max_r && h % 5 == 0)
        || (stage >= 4 && edge_hit);
    let center = dist < 1.2 + stage as f32 * 0.15;
    if center || branch {
        let dark = if h % 3 == 0 { 15 } else { 32 };
        let alpha = (130 + stage * 15).min(235) as u8;
        (dark, dark, dark, alpha)
    } else {
        (0, 0, 0, 0)
    }
}

fn tile_pixel(tile: usize, x: i32, y: i32) -> (u8,u8,u8,u8) {
    let h = hash2(x + tile as i32 * 97, y + tile as i32 * 131);
    let v = (h % 20) as i32 - 10;
    let vary = |r:i32,g:i32,b:i32| -> (u8,u8,u8,u8) {
        ((r+v).clamp(0,255) as u8,(g+v).clamp(0,255) as u8,(b+v).clamp(0,255) as u8,255)
    };
    if tile >= TILE_CRACK_BASE && tile < TILE_CRACK_BASE + 8 {
        return crack_pixel(tile - TILE_CRACK_BASE, x, y);
    }
    match tile {
        TILE_GRASS_TOP => {
            let clump = (hash2(x / 2, y / 2 + 19) % 14) as i32 - 7;
            vary(98 + clump, 168 + clump, 62 + clump / 2)
        }
        TILE_GRASS_SIDE => {
            let fringe = 3 + (hash2(x, 7) % 3) as i32;
            if y < fringe {
                let dark = if y == fringe - 1 { -14 } else { 0 };
                vary(96 + dark, 164 + dark, 60 + dark / 2)
            } else {
                vary(134, 96, 67)
            }
        }
        TILE_DIRT => {
            let pebble = if h % 19 == 0 { -18 } else if h % 23 == 0 { 10 } else { 0 };
            vary(134 + pebble, 96 + pebble, 67 + pebble)
        }
        TILE_STONE => {
            let band = (hash2(x / 3, y / 2 + 3) % 18) as i32 - 9;
            vary(126 + band, 126 + band, 128 + band)
        }
        TILE_SAND => {
            let ripple = if (y + x / 3) % 5 == 0 { 8 } else { 0 };
            vary(218 + ripple, 208 + ripple, 152 + ripple)
        }
        TILE_WOOD_SIDE => {
            let stripe = ((x % 4) == 0) as i32 * -22 + ((x % 4) == 2) as i32 * 8;
            vary(104 + stripe, 76 + stripe / 2, 46 + stripe / 3)
        }
        TILE_WOOD_TOP => {
            let r = (x - 7).abs().max((y - 7).abs());
            if r >= 6 { vary(96, 70, 42) }
            else if r % 2 == 0 { vary(152, 124, 78) }
            else { vary(130, 102, 62) }
        }
        TILE_LEAVES => {
            if h % 5 == 0 {
                (0, 0, 0, 0) // agujeros reales alpha-cutout
            } else {
                let shade = if h % 3 == 0 { -18 } else if h % 4 == 0 { 14 } else { 0 };
                vary(64 + shade, 138 + shade, 52 + shade / 2)
            }
        }
        TILE_PLANKS => {
            let seam = (y % 4 == 0) || (x == ((y / 4) * 7 + 3) % 16);
            let shade = if seam { -28 } else { ((y / 4) % 2) as i32 * 6 - 3 };
            vary(172 + shade, 136 + shade, 84 + shade / 2)
        }
        TILE_BRICK => {
            let mortar = (y % 8 == 0) || ((x + (y / 8) % 2 * 8) % 16 == 0);
            if mortar { vary(184, 178, 166) }
            else {
                let brick_tint = (hash2(x / 8, y / 8) % 20) as i32 - 10;
                vary(156 + brick_tint, 74 + brick_tint / 2, 62 + brick_tint / 2)
            }
        }
        TILE_COBBLE => {
            let n = (hash2(x / 4, y / 4 + 100) % 42) as i32 - 21;
            let mortar = (x % 4 == 0 && hash2(x, y / 4) % 3 == 0) || (y % 4 == 0);
            if mortar { vary(78, 78, 80) } else { vary(118 + n, 118 + n, 120 + n) }
        }
        TILE_GRAVEL => {
            let n = (hash2(x / 2, y / 2 + 55) % 40) as i32 - 20;
            vary(132 + n, 127 + n, 124 + n)
        }
        TILE_ORE_COAL => {
            let ore = (x >= 3 && x <= 12 && y >= 3 && y <= 12) && ((hash2(x / 2, y / 2 + 7) % 6) == 0);
            if ore { vary(36, 36, 40) } else { vary(125, 125, 127) }
        }
        TILE_ORE_IRON => {
            let ore = (x >= 2 && x <= 13 && y >= 2 && y <= 13) && ((hash2(x / 2, y / 2 + 17) % 6) == 0);
            if ore { vary(216, 182, 146) } else { vary(125, 125, 127) }
        }
        TILE_SNOW => {
            let sparkle = if h % 29 == 0 { 12 } else { 0 };
            vary(240 + sparkle, 245 + sparkle, 250)
        }
        TILE_OBSIDIAN => {
            let sheen = if h % 13 == 0 { 22 } else if h % 9 == 0 { -10 } else { 0 };
            vary(32 + sheen, 22 + sheen / 2, 50 + sheen)
        }
        TILE_ORE_GOLD => {
            let ore = (x >= 2 && x <= 13 && y >= 2 && y <= 13) && ((hash2(x / 2, y / 2 + 27) % 6) == 0);
            if ore { vary(246, 206, 62) } else { vary(125, 125, 127) }
        }
        TILE_ORE_DIAMOND => {
            let ore = (x >= 2 && x <= 13 && y >= 2 && y <= 13) && ((hash2(x / 2, y / 2 + 37) % 7) == 0);
            if ore { vary(84, 232, 236) } else { vary(125, 125, 127) }
        }
        TILE_CACTUS => {
            let spine = (y % 4 == 2) && (x % 4 == 1);
            let stripe = ((x % 4) == 0) as i32 * -18;
            if spine { (225, 225, 195, 255) }
            else { vary(56 + stripe, 134 + stripe, 54 + stripe / 2) }
        }
        TILE_CACTUS_TOP => {
            let border = x == 0 || x == 15 || y == 0 || y == 15;
            if border { vary(44, 110, 44) }
            else if (x - 8).abs() < 2 && (y - 8).abs() < 2 { vary(88, 152, 74) }
            else { vary(62, 138, 58) }
        }
        TILE_TORCH => {
            let flame = y >= 1 && y <= 5 && x >= 6 && x <= 9;
            let ember = y >= 2 && y <= 4 && x >= 7 && x <= 8;
            let stick = y >= 6 && y <= 14 && x >= 7 && x <= 8;
            if ember { (255, 246, 175, 255) }
            else if flame { (250, 178, 52, 255) }
            else if stick { vary(138, 98, 56) }
            else { (0, 0, 0, 0) }
        }
        TILE_CRAFTING_TOP => {
            let border = x == 0 || x == 15 || y == 0 || y == 15;
            let grid = (x % 5 == 0) || (y % 5 == 0);
            if border { vary(78, 50, 28) }
            else if grid { vary(96, 62, 34) }
            else { vary(172, 128, 72) }
        }
        TILE_CRAFTING_SIDE => {
            let border = x == 0 || x == 15 || y == 0 || y == 15;
            let tool = (y >= 5 && y <= 11) && (x == 4 || x == 11 || (y == 6 && x >= 10 && x <= 12));
            if border { vary(78, 50, 28) }
            else if y < 3 { vary(112, 76, 42) }
            else if tool { vary(158, 162, 168) }
            else { vary(146, 102, 58) }
        }
        TILE_GLASS => {
            let border = x == 0 || x == 15 || y == 0 || y == 15;
            let glint = (x + y == 7) || (x + y == 8 && x < 5) || (x + y == 22 && x > 10);
            if border { (215, 240, 248, 220) }
            else if glint { (245, 252, 255, 175) }
            else { (175, 222, 238, 55) }
        }
        TILE_WATER => {
            let wave = if (y + ((x / 2) % 3)) % 5 == 0 { 20 } else { 0 };
            let r = (52 + wave + v / 2).clamp(0, 255) as u8;
            let g = (118 + wave + v / 2).clamp(0, 255) as u8;
            let b = (212 + wave / 2 + v / 2).clamp(0, 255) as u8;
            (r, g, b, 175)
        }
        TILE_BEDROCK => {
            let n = (hash2(x / 2, y / 2 + 211) % 70) as i32;
            let c = (28 + n).clamp(0, 255) as u8;
            (c, c, c + 2, 255)
        }
        _ => (255,0,255,255),
    }
}

fn create_atlas() -> Texture2D {
    let mut data = vec![0u8; ATLAS_SIZE * ATLAS_SIZE * 4];
    for tile_id in 0..TILE_COUNT {
        let tx = tile_id % ATLAS_TILES;
        let ty = tile_id / ATLAS_TILES;
        let px0 = tx * TILE_PX;
        let py0 = ty * TILE_PX;
        for y in 0..TILE_PX {
            for x in 0..TILE_PX {
                let (r,g,b,a) = tile_pixel(tile_id, x as i32, y as i32);
                let idx = ((py0 + y) * ATLAS_SIZE + (px0 + x)) * 4;
                data[idx]=r; data[idx+1]=g; data[idx+2]=b; data[idx+3]=a;
            }
        }
    }
    let tex = Texture2D::from_rgba8(ATLAS_SIZE as u16, ATLAS_SIZE as u16, &data);
    tex.set_filter(FilterMode::Nearest);
    tex
}

fn tile_uv(tile: usize) -> (f32,f32,f32,f32) {
    let tx = tile % ATLAS_TILES;
    let ty = tile / ATLAS_TILES;
    let inset = 0.5 / ATLAS_SIZE as f32;
    let u0 = tx as f32 / ATLAS_TILES as f32 + inset;
    let v0 = ty as f32 / ATLAS_TILES as f32 + inset;
    let u1 = (tx + 1) as f32 / ATLAS_TILES as f32 - inset;
    let v1 = (ty + 1) as f32 / ATLAS_TILES as f32 - inset;
    (u0,v0,u1,v1)
}

fn block_tile(block: u8, normal_y: i32) -> usize {
    match block {
        GRASS => if normal_y > 0 { TILE_GRASS_TOP } else if normal_y < 0 { TILE_DIRT } else { TILE_GRASS_SIDE },
        DIRT => TILE_DIRT,
        STONE => TILE_STONE,
        SAND => TILE_SAND,
        WOOD => if normal_y != 0 { TILE_WOOD_TOP } else { TILE_WOOD_SIDE },
        LEAVES => TILE_LEAVES,
        PLANKS => TILE_PLANKS,
        BRICK => TILE_BRICK,
        COBBLE => TILE_COBBLE,
        GRAVEL => TILE_GRAVEL,
        COAL_ORE => TILE_ORE_COAL,
        IRON_ORE => TILE_ORE_IRON,
        SNOW => TILE_SNOW,
        OBSIDIAN => TILE_OBSIDIAN,
        GOLD_ORE => TILE_ORE_GOLD,
        DIAMOND_ORE => TILE_ORE_DIAMOND,
        CACTUS => if normal_y != 0 { TILE_CACTUS_TOP } else { TILE_CACTUS },
        TORCH => TILE_TORCH,
        CRAFTING_TABLE => if normal_y > 0 { TILE_CRAFTING_TOP } else { TILE_CRAFTING_SIDE },
        GLASS => TILE_GLASS,
        WATER => TILE_WATER,
        BEDROCK => TILE_BEDROCK,
        _ => TILE_STONE,
    }
}

fn draw_block_icon(atlas: &Texture2D, block: u8, x: f32, y: f32, size: f32) {
    let tile = block_tile(block, if block == GRASS || block == CRAFTING_TABLE || block == WOOD || block == CACTUS { 0 } else { 1 });
    let (u0, v0, u1, v1) = tile_uv(tile);
    let src = Rect::new(
        u0 * ATLAS_SIZE as f32,
        v0 * ATLAS_SIZE as f32,
        (u1 - u0) * ATLAS_SIZE as f32,
        (v1 - v0) * ATLAS_SIZE as f32,
    );
    draw_texture_ex(atlas, x, y, WHITE, DrawTextureParams {
        source: Some(src),
        dest_size: Some(Vec2::new(size, size)),
        ..Default::default()
    });
    draw_rectangle_lines(x, y, size, size, 1.0, Color::new(0.0, 0.0, 0.0, 0.45));
}

fn face_shade(normal: (i32,i32,i32)) -> f32 {
    match normal {
        (0,1,0) => 1.0,
        (0,-1,0) => 0.55,
        (1,0,0) | (-1,0,0) => 0.8,
        (0,0,1) | (0,0,-1) => 0.72,
        _ => 1.0,
    }
}

fn corner_uv(normal: (i32,i32,i32), corner: [f32;3], u0:f32, v0:f32, u1:f32, v1:f32) -> Vec2 {
    let (u_val, v_tex) = match normal {
        (0,  1,  0) => (corner[0],       1.0 - corner[2]),
        (0, -1,  0) => (corner[0],       corner[2]),
        (1,  0,  0) => (corner[2],       1.0 - corner[1]),
        (-1, 0,  0) => (1.0 - corner[2], 1.0 - corner[1]),
        (0,  0,  1) => (1.0 - corner[0], 1.0 - corner[1]),
        (0,  0, -1) => (corner[0],       1.0 - corner[1]),
        _ => (0.5, 0.5),
    };
    Vec2::new(u0 + (u1-u0)*u_val, v0 + (v1-v0)*v_tex)
}
// ---------- Shaders atmosféricos (niebla, iluminación dinámica, agua) ----------
struct WorldMaterials {
    opaque: Option<Material>,
    transparent: Option<Material>,
}

fn create_world_materials() -> WorldMaterials {
    let vert = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
attribute vec4 normal;

varying lowp vec2 uv;
varying lowp vec4 color;
varying highp vec3 v_world_pos;

uniform mat4 Model;
uniform mat4 Projection;

void main() {
    vec4 wp = Model * vec4(position, 1.0);
    v_world_pos = wp.xyz;
    gl_Position = Projection * wp;
    color = color0 / 255.0;
    uv = texcoord;
}
"#;

    let frag_opaque = r#"#version 100
precision mediump float;

varying lowp vec2 uv;
varying lowp vec4 color;
varying highp vec3 v_world_pos;

uniform sampler2D Texture;
uniform vec4 FogColor;
uniform vec4 FogParams;
uniform vec4 CamPos;
uniform vec4 SunTint;

void main() {
    vec4 tex = texture2D(Texture, uv);
    if (tex.a < 0.15) discard;
    vec3 lit = tex.rgb * color.rgb * SunTint.rgb;
    float dist = length(v_world_pos - CamPos.xyz);
    float fog = clamp((dist - FogParams.x) / max(FogParams.y - FogParams.x, 1.0), 0.0, 1.0);
    fog = fog * fog;
    vec3 final_col = mix(lit, FogColor.rgb, fog);
    gl_FragColor = vec4(final_col, tex.a * color.a);
}
"#;

    let frag_trans = r#"#version 100
precision mediump float;

varying lowp vec2 uv;
varying lowp vec4 color;
varying highp vec3 v_world_pos;

uniform sampler2D Texture;
uniform vec4 FogColor;
uniform vec4 FogParams;
uniform vec4 CamPos;
uniform vec4 SunTint;

void main() {
    vec2 sample_uv = uv;
    // Sutil brillo en superficies de agua (alfa del color de vertice < 0.9)
    float shimmer = 1.0;
    if (color.a > 0.6 && color.a < 0.85) {
        shimmer = 0.93 + 0.07 * sin(v_world_pos.x * 1.3 + v_world_pos.z * 0.9 + FogParams.w * 2.2);
    }
    vec4 tex = texture2D(Texture, sample_uv);
    if (tex.a < 0.05) discard;
    vec3 lit = tex.rgb * color.rgb * SunTint.rgb * shimmer;
    float dist = length(v_world_pos - CamPos.xyz);
    float fog = clamp((dist - FogParams.x) / max(FogParams.y - FogParams.x, 1.0), 0.0, 1.0);
    fog = fog * fog;
    vec3 final_col = mix(lit, FogColor.rgb, fog);
    gl_FragColor = vec4(final_col, tex.a * color.a);
}
"#;

    let blend = BlendState::new(
        Equation::Add,
        BlendFactor::Value(BlendValue::SourceAlpha),
        BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
    );
    let uniforms = vec![
        UniformDesc::new("FogColor", UniformType::Float4),
        UniformDesc::new("FogParams", UniformType::Float4),
        UniformDesc::new("CamPos", UniformType::Float4),
        UniformDesc::new("SunTint", UniformType::Float4),
    ];

    let opaque = load_material(
        ShaderSource::Glsl { vertex: vert, fragment: frag_opaque },
        MaterialParams {
            pipeline_params: PipelineParams {
                depth_write: true,
                depth_test: Comparison::LessOrEqual,
                cull_face: CullFace::Nothing,
                color_blend: Some(blend),
                ..Default::default()
            },
            uniforms: uniforms.clone(),
            textures: vec![],
        },
    ).ok();

    let transparent = load_material(
        ShaderSource::Glsl { vertex: vert, fragment: frag_trans },
        MaterialParams {
            pipeline_params: PipelineParams {
                depth_write: false,
                depth_test: Comparison::LessOrEqual,
                cull_face: CullFace::Nothing,
                color_blend: Some(blend),
                ..Default::default()
            },
            uniforms,
            textures: vec![],
        },
    ).ok();

    WorldMaterials { opaque, transparent }
}

fn sky_and_sun_tint(day_time: f32) -> (Color, Color, f32) {
    // sun_y: -1 medianoche, 0 amanecer/atardecer, +1 mediodia
    let sun_angle = day_time * std::f32::consts::TAU;
    let sun_y = sun_angle.sin();
    let sun = ((sun_y * 1.4).clamp(-1.0, 1.0)) * 0.5 + 0.5;
    let twilight = (1.0 - (sun_y.abs() / 0.35).clamp(0.0, 1.0)).powf(1.5);
    let sky = Color::new(
        (0.03 + 0.45 * sun + 0.36 * twilight).clamp(0.0, 1.0),
        (0.05 + 0.64 * sun + 0.14 * twilight).clamp(0.0, 1.0),
        (0.11 + 0.84 * sun - 0.10 * twilight).clamp(0.0, 1.0),
        1.0,
    );
    let tint = Color::new(
        (0.28 + 0.72 * sun + 0.16 * twilight).clamp(0.0, 1.0),
        (0.32 + 0.66 * sun + 0.02 * twilight).clamp(0.0, 1.0),
        (0.48 + 0.50 * sun - 0.18 * twilight).clamp(0.0, 1.0),
        1.0,
    );
    (sky, tint, sun)
}

#[inline]
fn is_ao_occluder(world: &World, x: i32, y: i32, z: i32) -> bool {
    let b = world.get(x, y, z);
    b != AIR && !is_transparent(b)
}

fn vertex_ao(side1: bool, side2: bool, corner: bool) -> f32 {
    let level = if side1 && side2 {
        0
    } else {
        3 - (side1 as u8 + side2 as u8 + corner as u8)
    };
    match level {
        0 => 0.52,
        1 => 0.70,
        2 => 0.86,
        _ => 1.0,
    }
}

fn corner_ao(world: &World, wx: i32, wy: i32, wz: i32, normal: (i32, i32, i32), corner: [f32; 3]) -> f32 {
    let sx = if corner[0] > 0.5 { 1 } else { -1 };
    let sy = if corner[1] > 0.5 { 1 } else { -1 };
    let sz = if corner[2] > 0.5 { 1 } else { -1 };
    let (nx, ny, nz) = normal;
    let fx = wx + nx;
    let fy = wy + ny;
    let fz = wz + nz;
    let (side1, side2, diag) = if nx != 0 {
        (
            is_ao_occluder(world, fx, fy + sy, fz),
            is_ao_occluder(world, fx, fy, fz + sz),
            is_ao_occluder(world, fx, fy + sy, fz + sz),
        )
    } else if ny != 0 {
        (
            is_ao_occluder(world, fx + sx, fy, fz),
            is_ao_occluder(world, fx, fy, fz + sz),
            is_ao_occluder(world, fx + sx, fy, fz + sz),
        )
    } else {
        (
            is_ao_occluder(world, fx + sx, fy, fz),
            is_ao_occluder(world, fx, fy + sy, fz),
            is_ao_occluder(world, fx + sx, fy + sy, fz),
        )
    };
    vertex_ao(side1, side2, diag)
}

fn build_chunk_mesh(world: &World, cx: i32, cz: i32, atlas: &Texture2D) -> (Vec<Mesh>, Vec<Mesh>) {
    let mut meshes_opaque: Vec<Mesh> = Vec::new();
    let mut meshes_trans: Vec<Mesh> = Vec::new();
    let sections = (CH + 15) / 16;
    for si in 0..sections {
        let y0 = si * 16;
        let y1 = (y0 + 16).min(CH);
        let mut ov: Vec<Vertex> = Vec::with_capacity(2048);
        let mut oi: Vec<u16> = Vec::with_capacity(3072);
        let mut tv: Vec<Vertex> = Vec::with_capacity(512);
        let mut ti: Vec<u16> = Vec::with_capacity(768);
        let faces: [((i32,i32,i32), [f32;3], [[f32;3];4]); 6] = [
            (( 0, 1, 0), [ 0.0, 1.0, 0.0], [[0.0,1.0,0.0],[1.0,1.0,0.0],[1.0,1.0,1.0],[0.0,1.0,1.0]]),
            (( 0,-1, 0), [ 0.0,-1.0, 0.0], [[0.0,0.0,1.0],[1.0,0.0,1.0],[1.0,0.0,0.0],[0.0,0.0,0.0]]),
            (( 1, 0, 0), [ 1.0, 0.0, 0.0], [[1.0,0.0,1.0],[1.0,1.0,1.0],[1.0,1.0,0.0],[1.0,0.0,0.0]]),
            ((-1, 0, 0), [-1.0, 0.0, 0.0], [[0.0,0.0,0.0],[0.0,1.0,0.0],[0.0,1.0,1.0],[0.0,0.0,1.0]]),
            (( 0, 0, 1), [ 0.0, 0.0, 1.0], [[0.0,0.0,1.0],[0.0,1.0,1.0],[1.0,1.0,1.0],[1.0,0.0,1.0]]),
            (( 0, 0,-1), [ 0.0, 0.0,-1.0], [[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0],[0.0,0.0,0.0]]),
        ];
        for lx in 0..CS {
            for y in y0..y1 {
                for lz in 0..CS {
                    let wx = cx*CS + lx;
                    let wz = cz*CS + lz;
                    let b = world.get(wx,y,wz);
                    if b == AIR { continue; }
                    let (fx,fy,fz) = (wx as f32, y as f32, wz as f32);
                    for ((nx,ny,nz), normal, corners) in faces.iter() {
                        let nb = world.get(wx+nx, y+ny, wz+nz);
                        if !is_transparent(nb) { continue; }
                        if b == WATER && nb == WATER { continue; }
                        if b == GLASS && nb == GLASS { continue; }
                        // Hojas y antorchas usan alpha-cutout en el pase opaco (depth_write: true)
                        // Agua y cristal van al pase translucido (depth_write: false)
                        let is_trans_face = matches!(b, WATER|GLASS);
                        let (verts, indices, out_meshes): (&mut Vec<Vertex>, &mut Vec<u16>, &mut Vec<Mesh>) = if is_trans_face {
                            (&mut tv, &mut ti, &mut meshes_trans)
                        } else {
                            (&mut ov, &mut oi, &mut meshes_opaque)
                        };
                        if verts.len() + 4 > 65535 {
                            if !indices.is_empty() {
                                out_meshes.push(Mesh { vertices: std::mem::take(verts), indices: std::mem::take(indices), texture: Some(atlas.clone()) });
                            }
                        }
                        if verts.len() + 4 > 65535 { continue; }
                        let shade = face_shade((*nx,*ny,*nz));
                        let tile = block_tile(b, *ny);
                        let (u0,v0,u1,v1) = tile_uv(tile);
                        let base = verts.len() as u16;
                        let mut aos = [1.0f32; 4];
                        let use_ao = !matches!(b, WATER | GLASS | TORCH);
                        for (ci, corner) in corners.iter().enumerate() {
                            let ao = if use_ao {
                                corner_ao(world, wx, y, wz, (*nx, *ny, *nz), *corner)
                            } else {
                                1.0
                            };
                            aos[ci] = ao;
                            let light_f = (shade * ao).clamp(0.0, 1.0);
                            let light = (light_f * 255.0) as u8;
                            // Agua: alpha=200 (0.78) activa el shimmer en el shader translucido
                            let col = match b {
                                WATER => [light, light, (255.0 * (0.85 + 0.15 * shade)) as u8, 200u8],
                                GLASS => [light, light, light, 235u8],
                                _ => [light, light, light, 255u8],
                            };
                            let uv = corner_uv((*nx,*ny,*nz), *corner, u0, v0, u1, v1);
                            let y_off = if b == WATER && *ny == 1 { -0.10 } else if b == WATER && corner[1] > 0.5 && world.get(wx, y + 1, wz) != WATER { -0.10 } else { 0.0 };
                            verts.push(Vertex {
                                position: Vec3::new(fx+corner[0], fy+corner[1]+y_off, fz+corner[2]),
                                uv,
                                color: col,
                                normal: Vec4::new(normal[0],normal[1],normal[2],0.0),
                            });
                        }
                        // Flip diagonal del quad para evitar artefactos de interpolacion del AO
                        if aos[0] + aos[2] > aos[1] + aos[3] {
                            indices.extend_from_slice(&[base, base+2, base+1, base, base+3, base+2]);
                        } else {
                            indices.extend_from_slice(&[base+1, base+3, base+2, base+1, base, base+3]);
                        }
                    }
                }
            }
        }
        if !oi.is_empty() { meshes_opaque.push(Mesh { vertices: ov, indices: oi, texture: Some(atlas.clone()) }); }
        if !ti.is_empty() { meshes_trans.push(Mesh { vertices: tv, indices: ti, texture: Some(atlas.clone()) }); }
    }
    (meshes_opaque, meshes_trans)
}

fn make_crack_mesh(bx: i32, by: i32, bz: i32, stage: usize, atlas: &Texture2D) -> Mesh {
    let tile = TILE_CRACK_BASE + stage.min(7);
    let (u0, v0, u1, v1) = tile_uv(tile);
    let eps = 0.006f32;
    let lo = -eps;
    let hi = 1.0 + eps;
    let faces: [((i32,i32,i32), [[f32;3];4]); 6] = [
        (( 0, 1, 0), [[lo,hi,lo],[hi,hi,lo],[hi,hi,hi],[lo,hi,hi]]),
        (( 0,-1, 0), [[lo,lo,hi],[hi,lo,hi],[hi,lo,lo],[lo,lo,lo]]),
        (( 1, 0, 0), [[hi,lo,hi],[hi,hi,hi],[hi,hi,lo],[hi,lo,lo]]),
        ((-1, 0, 0), [[lo,lo,lo],[lo,hi,lo],[lo,hi,hi],[lo,lo,hi]]),
        (( 0, 0, 1), [[lo,lo,hi],[lo,hi,hi],[hi,hi,hi],[hi,lo,hi]]),
        (( 0, 0,-1), [[hi,lo,lo],[hi,hi,lo],[lo,hi,lo],[lo,lo,lo]]),
    ];
    let (fx, fy, fz) = (bx as f32, by as f32, bz as f32);
    let mut verts = Vec::with_capacity(24);
    let mut indices = Vec::with_capacity(36);
    for (normal, corners) in faces {
        let base = verts.len() as u16;
        for c in corners {
            let uc = [(c[0] - lo) / (hi - lo), (c[1] - lo) / (hi - lo), (c[2] - lo) / (hi - lo)];
            let uv = corner_uv(normal, uc, u0, v0, u1, v1);
            verts.push(Vertex {
                position: Vec3::new(fx + c[0], fy + c[1], fz + c[2]),
                uv,
                color: [255, 255, 255, 235],
                normal: Vec4::new(normal.0 as f32, normal.1 as f32, normal.2 as f32, 0.0),
            });
        }
        indices.extend_from_slice(&[base, base+2, base+1, base, base+3, base+2]);
    }
    Mesh { vertices: verts, indices, texture: Some(atlas.clone()) }
}

fn draw_held_block_3d(block: u8, atlas: &Texture2D, sw: f32, sh: f32, swing: f32, bob_t: f32, tint: Color) {
    // Cubo 3D texturizado proyectado en espacio de pantalla (nunca atraviesa paredes)
    let swing_sin = (swing * std::f32::consts::PI).sin();
    let bob_x = (bob_t * 0.5).cos() * 5.0;
    let bob_y = bob_t.sin().abs() * 7.0;
    let cx = sw - 150.0 - swing_sin * 34.0 + bob_x;
    let cy = sh - 125.0 + swing_sin * 26.0 + bob_y;
    let scale = 68.0;

    let yaw = -0.62 + swing_sin * 0.35;
    let pitch = 0.42 - swing_sin * 0.52;
    let (sy, cyw) = yaw.sin_cos();
    let (sp, cp) = pitch.sin_cos();

    let project = |p: [f32; 3]| -> (Vec2, f32) {
        let x = p[0] - 0.5;
        let y = p[1] - 0.5;
        let z = p[2] - 0.5;
        let rx = x * cyw - z * sy;
        let rz = x * sy + z * cyw;
        let ry = y * cp - rz * sp;
        let fz = y * sp + rz * cp;
        let persp = 3.2 / (3.2 + fz * 0.45);
        (Vec2::new(cx + rx * scale * persp, cy - ry * scale * persp), fz)
    };

    let faces: [((i32, i32, i32), [[f32; 3]; 4], f32); 6] = [
        (( 0, 1, 0), [[0.0,1.0,0.0],[1.0,1.0,0.0],[1.0,1.0,1.0],[0.0,1.0,1.0]], 1.00),
        (( 0,-1, 0), [[0.0,0.0,1.0],[1.0,0.0,1.0],[1.0,0.0,0.0],[0.0,0.0,0.0]], 0.55),
        (( 1, 0, 0), [[1.0,0.0,1.0],[1.0,1.0,1.0],[1.0,1.0,0.0],[1.0,0.0,0.0]], 0.80),
        ((-1, 0, 0), [[0.0,0.0,0.0],[0.0,1.0,0.0],[0.0,1.0,1.0],[0.0,0.0,1.0]], 0.72),
        (( 0, 0, 1), [[0.0,0.0,1.0],[0.0,1.0,1.0],[1.0,1.0,1.0],[1.0,0.0,1.0]], 0.86),
        (( 0, 0,-1), [[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0],[0.0,0.0,0.0]], 0.68),
    ];

    let mut draw_list: Vec<(f32, (i32, i32, i32), [[f32; 3]; 4], f32)> = faces
        .iter()
        .map(|&(n, c, shd)| {
            let avg_z: f32 = c.iter().map(|&pt| project(pt).1).sum::<f32>() * 0.25;
            (avg_z, n, c, shd)
        })
        .collect();
    // Pintor: caras traseras primero
    draw_list.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

    let mut verts: Vec<Vertex> = Vec::with_capacity(24);
    let mut indices: Vec<u16> = Vec::with_capacity(36);
    for (_, normal, corners, shade) in draw_list.into_iter().skip(3) {
        let tile = block_tile(block, normal.1);
        let (u0, v0, u1, v1) = tile_uv(tile);
        let r = (shade * tint.r * 255.0).clamp(0.0, 255.0) as u8;
        let g = (shade * tint.g * 255.0).clamp(0.0, 255.0) as u8;
        let b = (shade * tint.b * 255.0).clamp(0.0, 255.0) as u8;
        let a = if block == GLASS { 220u8 } else if block == WATER { 205u8 } else { 255u8 };
        let base = verts.len() as u16;
        for corner in corners {
            let (p2, _) = project(corner);
            let uv = corner_uv(normal, corner, u0, v0, u1, v1);
            verts.push(Vertex {
                position: Vec3::new(p2.x, p2.y, 0.0),
                uv,
                color: [r, g, b, a],
                normal: Vec4::new(0.0, 0.0, 1.0, 0.0),
            });
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    let mesh = Mesh { vertices: verts, indices, texture: Some(atlas.clone()) };
    draw_mesh(&mesh);
}

fn raycast(world: &World, origin: Vec3, dir: Vec3, max_dist: f32) -> Option<(i32,i32,i32,i32,i32,i32)> {
    // DDA voxel traversal (Amanatides & Woo)
    let mut x = origin.x.floor() as i32;
    let mut y = origin.y.floor() as i32;
    let mut z = origin.z.floor() as i32;

    let step_x = if dir.x >= 0.0 { 1 } else { -1 };
    let step_y = if dir.y >= 0.0 { 1 } else { -1 };
    let step_z = if dir.z >= 0.0 { 1 } else { -1 };

    let t_delta_x = if dir.x == 0.0 { f32::INFINITY } else { (1.0 / dir.x).abs() };
    let t_delta_y = if dir.y == 0.0 { f32::INFINITY } else { (1.0 / dir.y).abs() };
    let t_delta_z = if dir.z == 0.0 { f32::INFINITY } else { (1.0 / dir.z).abs() };

    let mut t_max_x = if dir.x == 0.0 { f32::INFINITY } else {
        let boundary = if dir.x > 0.0 { (x + 1) as f32 } else { x as f32 };
        (boundary - origin.x) / dir.x
    };
    let mut t_max_y = if dir.y == 0.0 { f32::INFINITY } else {
        let boundary = if dir.y > 0.0 { (y + 1) as f32 } else { y as f32 };
        (boundary - origin.y) / dir.y
    };
    let mut t_max_z = if dir.z == 0.0 { f32::INFINITY } else {
        let boundary = if dir.z > 0.0 { (z + 1) as f32 } else { z as f32 };
        (boundary - origin.z) / dir.z
    };

    let mut normal: (i32, i32, i32);
    let mut t = 0.0f32;

    // si el origen ya est? dentro de un bloque s?lido
    let b0 = world.get(x,y,z);
    if b0 != AIR && b0 != WATER { return Some((x,y,z, 0,1,0)); }

    while t <= max_dist {
        if t_max_x < t_max_y {
            if t_max_x < t_max_z {
                x += step_x; t = t_max_x; t_max_x += t_delta_x; normal = (-step_x, 0, 0);
            } else {
                z += step_z; t = t_max_z; t_max_z += t_delta_z; normal = (0, 0, -step_z);
            }
        } else {
            if t_max_y < t_max_z {
                y += step_y; t = t_max_y; t_max_y += t_delta_y; normal = (0, -step_y, 0);
            } else {
                z += step_z; t = t_max_z; t_max_z += t_delta_z; normal = (0, 0, -step_z);
            }
        }
        let b = world.get(x,y,z);
        if b != AIR && b != WATER {
            return Some((x,y,z, normal.0, normal.1, normal.2));
        }
    }
    None
}

fn aabb_collides(world: &World, pos: Vec3, hw: f32, height: f32) -> bool {
    let min_x = (pos.x - hw).floor() as i32;
    let max_x = (pos.x + hw - 0.001).floor() as i32;
    let min_y = (pos.y).floor() as i32;
    let max_y = (pos.y + height - 0.001).floor() as i32;
    let min_z = (pos.z - hw).floor() as i32;
    let max_z = (pos.z + hw - 0.001).floor() as i32;
    for x in min_x..=max_x { for y in min_y..=max_y { for z in min_z..=max_z {
        if world.is_solid(x,y,z) { return true; }
    }}}
    false
}

fn has_floor_support(world: &World, pos: Vec3, hw: f32) -> bool {
    let min_x = (pos.x - hw).floor() as i32;
    let max_x = (pos.x + hw - 0.001).floor() as i32;
    let min_z = (pos.z - hw).floor() as i32;
    let max_z = (pos.z + hw - 0.001).floor() as i32;
    let y_below = (pos.y - 0.05).floor() as i32;
    for x in min_x..=max_x { for z in min_z..=max_z {
        if world.is_solid(x, y_below, z) { return true; }
    }}
    false
}

fn save_world(world: &World, pos: &Vec3, yaw: f32, pitch: f32, inventory: &Inventory, creative: bool) -> std::io::Result<()> {
    save_world_to("world.dat", world, pos, yaw, pitch, inventory, creative)
}

fn save_world_to<P: AsRef<std::path::Path>>(path: P, world: &World, pos: &Vec3, yaw: f32, pitch: f32, inventory: &Inventory, creative: bool) -> std::io::Result<()> {
    let mut data: Vec<u8> = Vec::new();
    data.extend_from_slice(b"RCW2");
    data.extend_from_slice(&2u32.to_le_bytes());
    data.extend_from_slice(&world.seed.to_le_bytes());
    data.extend_from_slice(&pos.x.to_le_bytes());
    data.extend_from_slice(&pos.y.to_le_bytes());
    data.extend_from_slice(&pos.z.to_le_bytes());
    data.extend_from_slice(&yaw.to_le_bytes());
    data.extend_from_slice(&pitch.to_le_bytes());
    let count = world.chunks.len() as u32;
    data.extend_from_slice(&count.to_le_bytes());
    for ((cx,cz), chunk) in &world.chunks {
        data.extend_from_slice(&cx.to_le_bytes());
        data.extend_from_slice(&cz.to_le_bytes());
        data.extend_from_slice(&chunk.blocks);
    }
    // Inventario: 36 slots -> flag + (block + count) si hay item
    for slot in &inventory.slots {
        match slot {
            Some(s) => {
                data.push(1);
                data.push(s.block);
                data.extend_from_slice(&s.count.to_le_bytes());
            }
            None => data.push(0),
        }
    }
    // Byte opcional final (compatible con RCW2 anteriores): modo de juego
    data.push(if creative { 1 } else { 0 });
    std::fs::write(path, data)
}

fn load_world() -> Option<(World, Vec3, f32, f32, Inventory, bool)> {
    load_world_from("world.dat")
}

fn load_world_from<P: AsRef<std::path::Path>>(path: P) -> Option<(World, Vec3, f32, f32, Inventory, bool)> {
    let data = std::fs::read(path).ok()?;
    if data.len() < 8 { return None; }
    let chunk_size = (CS*CH*CS) as usize;

    if &data[0..4] == b"RCW2" {
        if data.len() < 36 { return None; }
        let ver = u32::from_le_bytes(data[4..8].try_into().ok()?);
        if ver != 2 { return None; }
        let mut o = 8usize;
        let seed = u32::from_le_bytes(data[o..o+4].try_into().ok()?); o+=4;
        let px = f32::from_le_bytes(data[o..o+4].try_into().ok()?); o+=4;
        let py = f32::from_le_bytes(data[o..o+4].try_into().ok()?); o+=4;
        let pz = f32::from_le_bytes(data[o..o+4].try_into().ok()?); o+=4;
        let yaw = f32::from_le_bytes(data[o..o+4].try_into().ok()?); o+=4;
        let pitch = f32::from_le_bytes(data[o..o+4].try_into().ok()?); o+=4;
        let count = u32::from_le_bytes(data[o..o+4].try_into().ok()?) as usize; o+=4;
        let mut world = World::new(seed);
        world.seed = seed;
        world.noise_table = GradientTable::new(seed);
        for _ in 0..count {
            if o + 8 + chunk_size > data.len() { break; }
            let cx = i32::from_le_bytes(data[o..o+4].try_into().ok()?); o+=4;
            let cz = i32::from_le_bytes(data[o..o+4].try_into().ok()?); o+=4;
            let mut chunk = Chunk::new();
            chunk.blocks.copy_from_slice(&data[o..o+chunk_size]);
            o += chunk_size;
            world.chunks.insert((cx,cz), chunk);
        }
        let mut inventory = Inventory::new();
        for i in 0..INVENTORY_SIZE {
            if o >= data.len() { break; }
            let flag = data[o]; o += 1;
            if flag == 1 {
                if o + 5 > data.len() { break; }
                let block = data[o]; o += 1;
                let count = u32::from_le_bytes(data[o..o+4].try_into().ok()?); o += 4;
                inventory.slots[i] = Some(ItemStack { block, count });
            }
        }
        let creative = if o < data.len() { data[o] != 0 } else { true };
        Some((world, Vec3::new(px,py,pz), yaw, pitch, inventory, creative))
    } else if &data[0..4] == b"RCW1" {
        // Compatibilidad con guardados v1.0 (sin inventario)
        if data.len() < 20 { return None; }
        let mut o = 4usize;
        let px = f32::from_le_bytes(data[o..o+4].try_into().ok()?); o+=4;
        let py = f32::from_le_bytes(data[o..o+4].try_into().ok()?); o+=4;
        let pz = f32::from_le_bytes(data[o..o+4].try_into().ok()?); o+=4;
        let count = u32::from_le_bytes(data[o..o+4].try_into().ok()?) as usize; o+=4;
        let mut world = World::new(world_seed());
        for _ in 0..count {
            if o + 8 + chunk_size > data.len() { break; }
            let cx = i32::from_le_bytes(data[o..o+4].try_into().ok()?); o+=4;
            let cz = i32::from_le_bytes(data[o..o+4].try_into().ok()?); o+=4;
            let mut chunk = Chunk::new();
            chunk.blocks.copy_from_slice(&data[o..o+chunk_size]);
            o += chunk_size;
            world.chunks.insert((cx,cz), chunk);
        }
        Some((world, Vec3::new(px,py,pz), 0.0, -0.15, starter_inventory(), true))
    } else {
        None
    }
}

fn draw_button(rect: Rect, label: &str, enabled: bool) -> bool {
    let (mx,my) = mouse_position();
    let hover = enabled && rect.contains(vec2(mx,my));
    let pressed = is_mouse_button_pressed(MouseButton::Left);
    let bg = if !enabled { Color::new(0.30,0.30,0.30,0.9) } else if hover { Color::new(0.55,0.55,0.55,1.0) } else { Color::new(0.42,0.42,0.42,1.0) };
    let border = if hover && enabled { WHITE } else { Color::new(0.15,0.15,0.15,1.0) };
    let fg = if enabled { WHITE } else { Color::new(0.65,0.65,0.65,1.0) };
    draw_rectangle(rect.x+3.0, rect.y+3.0, rect.w, rect.h, Color::new(0.0,0.0,0.0,0.5));
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, bg);
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 3.0, border);
    let td = measure_text(label, None, 28, 1.0);
    draw_text(label, rect.x + (rect.w-td.width)/2.0, rect.y + (rect.h+td.height)/2.0 - td.offset_y, 28.0, fg);
    enabled && hover && pressed
}

fn draw_title_screen(atlas: &Texture2D) -> &'static str {
    // fondo tileado con textura de tierra
    let tile_sz = 96.0;
    let cols = (screen_width()/tile_sz).ceil() as i32;
    let rows = (screen_height()/tile_sz).ceil() as i32;
    let (u0,v0,u1,v1) = tile_uv(TILE_DIRT);
    let src = Rect::new(u0 * ATLAS_SIZE as f32, v0 * ATLAS_SIZE as f32, (u1-u0)*ATLAS_SIZE as f32, (v1-v0)*ATLAS_SIZE as f32);
    for j in 0..rows { for i in 0..cols {
        draw_texture_ex(atlas, i as f32*tile_sz, j as f32*tile_sz, WHITE, DrawTextureParams {
            source: Some(src), dest_size: Some(Vec2::new(tile_sz, tile_sz)), ..Default::default()
        });
    }}
    draw_rectangle(0.0,0.0,screen_width(),screen_height(), Color::new(0.0,0.0,0.0,0.55));

    let title = "RUSTCRAFT";
    let tsize = 88.0;
    let td = measure_text(title, None, tsize as u16, 1.0);
    let tx = (screen_width()-td.width)/2.0;
    let ty = screen_height()*0.22;
    draw_text(title, tx+4.0, ty+4.0, tsize, Color::new(0.0,0.0,0.0,0.9));
    draw_text(title, tx, ty, tsize, WHITE);

    let splash = "Minecraft 1.8.9 vibes - en Rust";
    let sd = measure_text(splash, None, 24, 1.0);
    draw_text(splash, (screen_width()-sd.width)/2.0, ty + 36.0, 24.0, YELLOW);

    let bw=320.0; let bh=56.0; let gap=16.0;
    let bx=(screen_width()-bw)/2.0; let by=screen_height()*0.45;
    let mut clicked = "";
    if draw_button(Rect::new(bx,by,bw,bh), "Jugar", true) { clicked = "play"; }
    let has_save = std::path::Path::new("world.dat").exists();
    if draw_button(Rect::new(bx,by+bh+gap,bw,bh), "Continuar", has_save) { clicked = "continue"; }
    if draw_button(Rect::new(bx,by+2.0*(bh+gap),bw,bh), "Salir", true) { clicked = "quit"; }

    draw_text("RustCraft 1.1  |  macroquad 0.4  |  F11 fullscreen", 12.0, screen_height()-12.0, 18.0, Color::new(0.85,0.85,0.85,0.9));
    clicked
}

fn draw_pause_overlay() -> &'static str {
    draw_rectangle(0.0,0.0,screen_width(),screen_height(), Color::new(0.0,0.0,0.0,0.60));
    let title="PAUSA"; let tsize=72.0; let td=measure_text(title,None,tsize as u16,1.0);
    let tx=(screen_width()-td.width)/2.0; let ty=screen_height()*0.25;
    draw_text(title, tx+3.0, ty+3.0, tsize, Color::new(0.0,0.0,0.0,0.9));
    draw_text(title, tx, ty, tsize, WHITE);
    let bw=340.0; let bh=56.0; let gap=16.0; let bx=(screen_width()-bw)/2.0; let by=screen_height()*0.45;
    let mut clicked="";
    if draw_button(Rect::new(bx,by,bw,bh), "Continuar", true) { clicked="resume"; }
    if draw_button(Rect::new(bx,by+bh+gap,bw,bh), "Guardar y salir", true) { clicked="save_quit"; }
    if draw_button(Rect::new(bx,by+2.0*(bh+gap),bw,bh), "Salir sin guardar", true) { clicked="quit"; }
    clicked
}

fn block_name(b: u8) -> &'static str {
    BLOCK_NAMES.get(b as usize).copied().unwrap_or("?")
}

fn make_drop_mesh(block: u8, pos: Vec3, age: f32, atlas: &Texture2D) -> Mesh {
    const FACES: [((i32,i32,i32), [[f32;3];4]); 6] = [
        (( 0, 1, 0), [[0.0,1.0,0.0],[1.0,1.0,0.0],[1.0,1.0,1.0],[0.0,1.0,1.0]]),
        (( 0,-1, 0), [[0.0,0.0,1.0],[1.0,0.0,1.0],[1.0,0.0,0.0],[0.0,0.0,0.0]]),
        (( 1, 0, 0), [[1.0,0.0,1.0],[1.0,1.0,1.0],[1.0,1.0,0.0],[1.0,0.0,0.0]]),
        ((-1, 0, 0), [[0.0,0.0,0.0],[0.0,1.0,0.0],[0.0,1.0,1.0],[0.0,0.0,1.0]]),
        (( 0, 0, 1), [[0.0,0.0,1.0],[0.0,1.0,1.0],[1.0,1.0,1.0],[1.0,0.0,1.0]]),
        (( 0, 0,-1), [[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0],[0.0,0.0,0.0]]),
    ];
    let mut verts: Vec<Vertex> = Vec::with_capacity(24);
    let mut indices: Vec<u16> = Vec::with_capacity(36);
    let angle = age * 2.0;
    let (sa, ca) = angle.sin_cos();
    let tile = block_tile(block, 1);
    let (u0, v0, u1, v1) = tile_uv(tile);
    for (normal, corners) in FACES {
        let shade = face_shade(normal);
        let light = (shade * 255.0) as u8;
        let base = verts.len() as u16;
        for corner in corners {
            let lx = corner[0] - 0.5;
            let ly = corner[1] - 0.5;
            let lz = corner[2] - 0.5;
            let rx = lx * ca - lz * sa;
            let rz = lx * sa + lz * ca;
            let p = pos + Vec3::new(rx, ly, rz) * 0.25;
            let uv = corner_uv(normal, corner, u0, v0, u1, v1);
            verts.push(Vertex {
                position: p,
                uv,
                color: [light, light, light, 255],
                normal: Vec4::new(normal.0 as f32, normal.1 as f32, normal.2 as f32, 0.0),
            });
        }
        indices.extend_from_slice(&[base, base+2, base+1, base, base+3, base+2]);
    }
    Mesh { vertices: verts, indices, texture: Some(atlas.clone()) }
}

fn draw_hotbar_hud(selected: usize, inventory: &Inventory, atlas: &Texture2D) {
    let slot = 52.0;
    let gap = 4.0;
    let total = slot * HOTBAR_SLOTS as f32 + gap * (HOTBAR_SLOTS - 1) as f32;
    let start_x = (screen_width() - total) / 2.0;
    let y = screen_height() - slot - 12.0;
    draw_rectangle(start_x-4.0, y-4.0, total+8.0, slot+8.0, Color::new(0.15,0.15,0.15,0.75));
    for i in 0..HOTBAR_SLOTS {
        let x = start_x + i as f32 * (slot + gap);
        let active = i == selected;
        draw_rectangle(x, y, slot, slot, if active { Color::new(0.55,0.55,0.55,0.45) } else { Color::new(0.3,0.3,0.3,0.45) });
        if let Some(stack) = inventory.get(i) {
            draw_block_icon(atlas, stack.block, x+10.0, y+10.0, slot-20.0);
            if stack.count > 1 {
                let label = format!("{}", stack.count);
                let td = measure_text(&label, None, 15, 1.0);
                draw_text(&label, x + slot - td.width - 3.0, y + slot - 3.0, 15.0, Color::new(0.0,0.0,0.0,0.8));
                draw_text(&label, x + slot - td.width - 4.0, y + slot - 4.0, 15.0, WHITE);
            }
        }
        draw_rectangle_lines(x, y, slot, slot, if active { 3.0 } else { 1.0 }, if active { WHITE } else { Color::new(0.1,0.1,0.1,1.0) });
        draw_text(&format!("{}", i+1), x+4.0, y+15.0, 13.0, Color::new(0.9,0.9,0.9,0.9));
    }
    if let Some(stack) = inventory.get(selected) {
        let name = block_name(stack.block);
        let tw = measure_text(name, None, 22, 1.0).width;
        draw_text(name, (screen_width()-tw)/2.0 + 1.0, y - 9.0, 22.0, Color::new(0.0,0.0,0.0,0.7));
        draw_text(name, (screen_width()-tw)/2.0, y - 10.0, 22.0, WHITE);
    }
}

fn draw_creative_palette(atlas: &Texture2D) -> Option<u8> {
    let sw = screen_width();
    let sh = screen_height();
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.0, 0.72));

    let cols = 5usize;
    let rows = (ALL_BLOCKS.len() + cols - 1) / cols;
    let cell = 60.0;
    let gap = 10.0;
    let row_h = cell + 22.0 + gap;
    let total_w = cols as f32 * (cell + gap) - gap;
    let total_h = rows as f32 * row_h - gap;
    let start_x = (sw - total_w) / 2.0;
    let start_y = (sh - total_h) / 2.0 + 14.0;

    draw_rectangle(start_x - 30.0, start_y - 72.0, total_w + 60.0, total_h + 104.0, Color::new(0.15, 0.15, 0.20, 0.96));
    draw_rectangle_lines(start_x - 30.0, start_y - 72.0, total_w + 60.0, total_h + 104.0, 3.0, WHITE);
    let title = "PALETA CREATIVA - clic para equipar en el slot activo | E para cerrar";
    let td = measure_text(title, None, 20, 1.0);
    draw_text(title, (sw - td.width) / 2.0, start_y - 36.0, 20.0, WHITE);

    let mp = mouse_position();
    let clicked = is_mouse_button_pressed(MouseButton::Left);
    for (i, &b) in ALL_BLOCKS.iter().enumerate() {
        let col = i % cols;
        let row = i / cols;
        let x = start_x + col as f32 * (cell + gap);
        let y = start_y + row as f32 * row_h;
        let hover = mp.0 >= x && mp.0 <= x + cell && mp.1 >= y && mp.1 <= y + cell;
        draw_rectangle(x, y, cell, cell, if hover { Color::new(0.35,0.35,0.48,1.0) } else { Color::new(0.22,0.22,0.28,1.0) });
        draw_rectangle_lines(x, y, cell, cell, 2.0, if hover { WHITE } else { Color::new(0.35,0.35,0.40,1.0) });
        draw_block_icon(atlas, b, x+12.0, y+10.0, cell-24.0);
        let name = block_name(b);
        let ntd = measure_text(name, None, 12, 1.0);
        draw_text(name, x + (cell - ntd.width) / 2.0, y + cell + 14.0, 12.0, Color::new(0.85,0.85,0.85,1.0));
        if hover && clicked { return Some(b); }
    }
    None
}

fn draw_inventory_overlay(inventory: &mut Inventory, selected_hotbar: usize, atlas: &Texture2D) -> Option<usize> {
    let sw = screen_width();
    let sh = screen_height();
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.0, 0.75));

    let cols = 9usize;
    let slot = 52.0;
    let gap = 6.0;
    let total_w = cols as f32 * (slot + gap) - gap;
    let total_h = 4.0 * (slot + gap) - gap;
    let start_x = (sw - total_w) / 2.0;
    let start_y = (sh - total_h) / 2.0;

    draw_rectangle(start_x - 24.0, start_y - 60.0, total_w + 48.0, total_h + 96.0, Color::new(0.15, 0.15, 0.20, 0.96));
    draw_rectangle_lines(start_x - 24.0, start_y - 60.0, total_w + 48.0, total_h + 96.0, 3.0, WHITE);
    let title = "INVENTARIO - click: swap con hotbar | E/Esc: cerrar";
    let td = measure_text(title, None, 20, 1.0);
    draw_text(title, (sw - td.width) / 2.0, start_y - 28.0, 20.0, WHITE);

    let mp = mouse_position();
    let clicked = is_mouse_button_pressed(MouseButton::Left);
    for vis in 0..INVENTORY_SIZE {
        let col = vis % cols;
        let row = vis / cols;
        // Fila superior = hotbar (slots 0..9); filas inferiores = storage (slots 9..36)
        let slot_idx = vis;
        let x = start_x + col as f32 * (slot + gap);
        let y = start_y + row as f32 * (slot + gap);
        let hover = mp.0 >= x && mp.0 <= x + slot && mp.1 >= y && mp.1 <= y + slot;
        let is_hotbar = slot_idx < HOTBAR_SLOTS;
        let border = if slot_idx == selected_hotbar {
            Color::new(1.0, 1.0, 0.3, 1.0)
        } else if is_hotbar {
            Color::new(0.6, 0.6, 0.7, 1.0)
        } else {
            Color::new(0.35, 0.35, 0.40, 1.0)
        };
        draw_rectangle(x, y, slot, slot, if hover { Color::new(0.35, 0.35, 0.48, 1.0) } else if is_hotbar { Color::new(0.18, 0.20, 0.26, 1.0) } else { Color::new(0.22, 0.22, 0.28, 1.0) });
        draw_rectangle_lines(x, y, slot, slot, 2.0, border);
        if let Some(stack) = inventory.get(slot_idx) {
            draw_block_icon(atlas, stack.block, x+10.0, y+10.0, slot-20.0);
            let label = format!("{}", stack.count);
            let td = measure_text(&label, None, 14, 1.0);
            draw_text(&label, x + slot - td.width - 4.0, y + slot - 4.0, 14.0, WHITE);
        }
        if hover && clicked {
            if is_hotbar {
                return Some(slot_idx);
            } else {
                inventory.swap_with_hotbar(slot_idx, selected_hotbar);
            }
        }
    }
    draw_text("Fila superior = hotbar (1-9). Click en un slot de abajo para intercambiarlo con el slot activo.", start_x, start_y + total_h + 26.0, 14.0, Color::new(0.75,0.75,0.85,1.0));
    None
}

fn draw_crafting_overlay(inventory: &mut Inventory, atlas: &Texture2D) -> bool {
    let sw = screen_width();
    let sh = screen_height();
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.0, 0.75));

    let panel_w = 540.0;
    let row_h = 66.0;
    let gap = 8.0;
    let total_h = RECIPES.len() as f32 * (row_h + gap) - gap;
    let start_x = (sw - panel_w) / 2.0;
    let start_y = (sh - total_h) / 2.0 - 20.0;

    draw_rectangle(start_x - 20.0, start_y - 60.0, panel_w + 40.0, total_h + 100.0, Color::new(0.15, 0.15, 0.20, 0.96));
    draw_rectangle_lines(start_x - 20.0, start_y - 60.0, panel_w + 40.0, total_h + 100.0, 3.0, WHITE);
    let title = "MESA DE CRAFTEO";
    let td = measure_text(title, None, 28, 1.0);
    draw_text(title, (sw - td.width) / 2.0, start_y - 24.0, 28.0, WHITE);

    let mp = mouse_position();
    let clicked = is_mouse_button_pressed(MouseButton::Left);
    let mut crafted = false;

    for (i, recipe) in RECIPES.iter().enumerate() {
        let y = start_y + i as f32 * (row_h + gap);
        let hover = mp.0 >= start_x && mp.0 <= start_x + panel_w && mp.1 >= y && mp.1 <= y + row_h;
        let can = inventory.can_craft(recipe);
        let bg = if !can { Color::new(0.18,0.18,0.18,1.0) } else if hover { Color::new(0.32,0.42,0.32,1.0) } else { Color::new(0.22,0.28,0.22,1.0) };
        draw_rectangle(start_x, y, panel_w, row_h, bg);
        draw_rectangle_lines(start_x, y, panel_w, row_h, 2.0, if can && hover { WHITE } else { Color::new(0.4,0.4,0.4,1.0) });

        let mut cx = start_x + 12.0;
        for (block, count) in recipe.inputs {
            draw_block_icon(atlas, *block, cx, y + 11.0, 44.0);
            let label = format!("x{}", count);
            draw_text(&label, cx + 2.0, y + 62.0, 13.0, WHITE);
            cx += 52.0;
        }
        cx += 14.0;
        draw_text("->", cx, y + 40.0, 26.0, WHITE);
        cx += 44.0;
        draw_block_icon(atlas, recipe.output_block, cx, y + 11.0, 44.0);
        let out_label = format!("x{}", recipe.output_count);
        draw_text(&out_label, cx + 2.0, y + 62.0, 13.0, WHITE);
        let name = block_name(recipe.output_block);
        draw_text(name, cx + 54.0, y + 40.0, 20.0, if can { WHITE } else { Color::new(0.5,0.5,0.5,1.0) });

        if hover && clicked && can {
            if inventory.craft(recipe) { crafted = true; }
        }
    }
    draw_text("Clic en una receta disponible para fabricar | E/ESC para cerrar", start_x, start_y + total_h + 28.0, 15.0, Color::new(0.8,0.8,0.8,1.0));
    crafted
}

#[macroquad::main("RustCraft")]
async fn main() {
    let atlas = create_atlas();
    let world_materials = create_world_materials();
    let sounds = load_sounds().await;
    let world_seed = WORLD_SEED;
    let mut world = World::new(world_seed);
    let spawn_h = terrain_height(8, 8, world.seed, &world.noise_table) as f32 + 2.0;
    let mut pos = Vec3::new(8.5, spawn_h, 8.5); // pies
    let mut vel_y: f32 = 0.0;
    let mut yaw: f32 = 0.0;
    let mut pitch: f32 = -0.15;
    let base_speed = 4.3;
    let mut creative = true; // Sandbox: creativo por defecto
    let mut flying = false;
    let mut last_space_time: f64 = 0.0;
    let mut on_ground = false;
    let mut sprinting: bool;
    let mut bob: f32 = 0.0;

    let mut inventory = starter_inventory();
    let mut drops: Vec<ItemDrop> = Vec::new();
    let mut selected: usize = 0;
    let mut inventory_open = false;
    let mut crafting_open = false;
    let mut paused = false;
    let mut screen = "title"; // title | playing
    let mut break_cooldown: f32 = 0.0;
    let mut place_cooldown: f32 = 0.0;
    let mut render_dist: i32 = DEFAULT_RENDER_DIST;
    let mut debug_f3 = false;
    let mut fullscreen = false;
    let mut mining_target: Option<(i32,i32,i32)> = None;
    let mut mining_progress: f32 = 0.0;
    let mut mining_hit_timer: f32 = 0.0;
    let mut mining_tick: u32 = 0;
    let mut swing: f32 = 0.0;
    let mut status_msg: String = String::new();
    let mut status_timer: f32 = 0.0;
    let mut step_distance: f32 = 0.0;
    let mut was_grounded = false;
    let mut day_time: f32 = 0.22; // 0..1, 0.22 = manana luminosa
    let mut particles: Vec<Particle> = Vec::new();
    let mut cam_fov: f32 = 75.0;
    let mut cloud_t: f32 = 0.0;
    let mut world_time: f32 = 0.0;

    let mut meshes: HashMap<(i32,i32), (Vec<Mesh>, Vec<Mesh>)> = HashMap::new(); // (opaque, transparent)
    let mut loaded: HashSet<(i32,i32)> = HashSet::new();

    loop {
        let dt = get_frame_time().min(0.05);
        let sw = screen_width();
        let sh = screen_height();

        if screen == "title" {
            set_cursor_grab(false);
            show_mouse(true);
            let action = draw_title_screen(&atlas);
            if action == "play" {
                play_sfx(sounds.as_ref(), |s| &s.click_snd, 0.6);
                world = World::new(world_seed);
                meshes.clear(); loaded.clear();
                let sh_spawn = terrain_height(8,8, world.seed, &world.noise_table) as f32 + 2.0;
                pos = Vec3::new(8.5, sh_spawn, 8.5);
                vel_y = 0.0; yaw = 0.0; pitch = -0.15;
                creative = true; flying = false; last_space_time = 0.0;
                inventory = starter_inventory();
                drops.clear();
                particles.clear();
                selected = 0;
                screen = "playing"; paused = false; inventory_open = false; crafting_open = false;
                set_cursor_grab(true); show_mouse(false);
            } else if action == "continue" {
                play_sfx(sounds.as_ref(), |s| &s.click_snd, 0.6);
                if let Some((nw, np, nyaw, npitch, ninv, ncreative)) = load_world() {
                    world = nw; pos = np; yaw = nyaw; pitch = npitch; inventory = ninv;
                    vel_y = 0.0; creative = ncreative; flying = false; last_space_time = 0.0;
                    mining_target = None; mining_progress = 0.0;
                    drops.clear(); particles.clear();
                    meshes.clear(); loaded.clear();
                    screen = "playing"; paused = false; inventory_open = false; crafting_open = false;
                    set_cursor_grab(true); show_mouse(false);
                }
            } else if action == "quit" {
                play_sfx(sounds.as_ref(), |s| &s.click_snd, 0.6);
                break;
            }
            next_frame().await;
            continue;
        }

        // --- PLAYING / PAUSED ---
        // cargar/generar chunks alrededor del jugador
        let pcx = (pos.x.floor() as i32).div_euclid(CS);
        let pcz = (pos.z.floor() as i32).div_euclid(CS);
        let mut needed: HashSet<(i32,i32)> = HashSet::new();
        for dx in -render_dist..=render_dist {
            for dz in -render_dist..=render_dist {
                if dx*dx + dz*dz > (render_dist+1)*(render_dist+1) { continue; }
                needed.insert((pcx+dx, pcz+dz));
            }
        }
        for &ck in &needed { world.ensure_chunk(ck.0, ck.1); }
        let mut pending: Vec<(i32,i32)> = needed.iter().cloned().filter(|ck| !loaded.contains(ck)).collect();
        pending.sort_by_key(|ck| { let dx = ck.0 - pcx; let dz = ck.1 - pcz; dx*dx + dz*dz });
        let mut newly_loaded: Vec<(i32,i32)> = Vec::new();
        let budget = if loaded.is_empty() { 32 } else if pending.len() > 20 { 8 } else { 4 };
        let mut built_this_frame = 0;
        for ck in pending {
            meshes.insert(ck, build_chunk_mesh(&world, ck.0, ck.1, &atlas));
            loaded.insert(ck);
            newly_loaded.push(ck);
            built_this_frame += 1;
            if built_this_frame >= budget { break; }
        }
        for ck in &newly_loaded {
            for (ddx,ddz) in [(-1i32,0i32),(1,0),(0,-1),(0,1)] {
                let nk = (ck.0+ddx, ck.1+ddz);
                if loaded.contains(&nk) && !newly_loaded.contains(&nk) {
                    meshes.insert(nk, build_chunk_mesh(&world, nk.0, nk.1, &atlas));
                }
            }
        }
        // Fix seams entre chunks cargados en el mismo frame (el primero no vio al segundo)
        for ck in &newly_loaded {
            let mut needs_remesh = false;
            for (ddx,ddz) in [(-1i32,0i32),(1,0),(0,-1),(0,1)] {
                let nk = (ck.0+ddx, ck.1+ddz);
                if newly_loaded.contains(&nk) { needs_remesh = true; break; }
            }
            if needs_remesh {
                meshes.insert(*ck, build_chunk_mesh(&world, ck.0, ck.1, &atlas));
            }
        }
        let to_remove: Vec<(i32,i32)> = loaded.iter().cloned().filter(|c| !needed.contains(c)).collect();
        for c in to_remove { loaded.remove(&c); meshes.remove(&c); }

        // input inventario / crafting / pausa
        if is_key_pressed(KeyCode::E) && !paused {
            if crafting_open {
                crafting_open = false;
                set_cursor_grab(true); show_mouse(false);
            } else {
                inventory_open = !inventory_open;
                if inventory_open { set_cursor_grab(false); show_mouse(true); }
                else { set_cursor_grab(true); show_mouse(false); }
            }
        }
        if is_key_pressed(KeyCode::Escape) {
            if inventory_open {
                inventory_open = false; set_cursor_grab(true); show_mouse(false);
            } else if crafting_open {
                crafting_open = false; set_cursor_grab(true); show_mouse(false);
            } else {
                paused = !paused;
                if paused { set_cursor_grab(false); show_mouse(true); }
                else { set_cursor_grab(true); show_mouse(false); }
            }
        }
        let ui_open = inventory_open || crafting_open;

        if !ui_open && !paused {
            let delta = mouse_delta_position();
            yaw   -= delta.x * 3.0;
            pitch += delta.y * 3.0;
            pitch = pitch.clamp(-1.45, 1.45);
        }

        if !ui_open && !paused {
            let keys = [KeyCode::Key1,KeyCode::Key2,KeyCode::Key3,KeyCode::Key4,KeyCode::Key5,KeyCode::Key6,KeyCode::Key7,KeyCode::Key8,KeyCode::Key9];
            for (i,k) in keys.iter().enumerate() { if is_key_pressed(*k) { selected = i; } }
            let (_sx, sy) = mouse_wheel();
            if sy > 0.0 { selected = (selected + HOTBAR_SLOTS - 1) % HOTBAR_SLOTS; }
            if sy < 0.0 { selected = (selected + 1) % HOTBAR_SLOTS; }
        }
        if is_key_pressed(KeyCode::F) && !ui_open && !paused {
            creative = !creative;
            if !creative { flying = false; last_space_time = 0.0; vel_y = 0.0; }
        }
        // Doble-tap Space -> toggle de vuelo (solo creativo)
        if creative && !ui_open && !paused && is_key_pressed(KeyCode::Space) {
            let now = get_time();
            if now - last_space_time < DOUBLE_TAP_WINDOW {
                flying = !flying;
                vel_y = 0.0;
                last_space_time = 0.0;
            } else {
                last_space_time = now;
            }
        }
        if is_key_pressed(KeyCode::R) { pos = Vec3::new(pos.x, terrain_height(pos.x.floor() as i32, pos.z.floor() as i32, world.seed, &world.noise_table) as f32 + 2.0, pos.z); vel_y = 0.0; }
        if is_key_pressed(KeyCode::F3) { debug_f3 = !debug_f3; }
        if is_key_pressed(KeyCode::F11) { fullscreen = !fullscreen; set_fullscreen(fullscreen); }
        if is_key_pressed(KeyCode::Equal) || is_key_pressed(KeyCode::KpAdd) { render_dist = (render_dist + 1).min(8); loaded.clear(); meshes.clear(); }
        if is_key_pressed(KeyCode::Minus) || is_key_pressed(KeyCode::KpSubtract) { render_dist = (render_dist - 1).max(2); loaded.clear(); meshes.clear(); }
        if is_key_pressed(KeyCode::F5) {
            match save_world(&world, &pos, yaw, pitch, &inventory, creative) {
                Ok(()) => status_msg = "Mundo guardado (world.dat)".to_string(),
                Err(e) => { eprintln!("[save] error: {e}"); status_msg = "Error al guardar".to_string(); }
            }
            status_timer = 2.5;
        }
        if is_key_pressed(KeyCode::F9) {
            if let Some((nw, np, nyaw, npitch, ninv, ncreative)) = load_world() {
                world = nw; pos = np; yaw = nyaw; pitch = npitch; inventory = ninv; creative = ncreative;
                flying = false; mining_target = None; mining_progress = 0.0;
                vel_y = 0.0; drops.clear(); meshes.clear(); loaded.clear();
                status_msg = "Mundo cargado".to_string(); status_timer = 2.5;
            } else {
                status_msg = "No se pudo cargar world.dat".to_string(); status_timer = 2.5;
            }
        }

        let (syaw, cyaw) = (yaw.sin(), yaw.cos());
        let (sp, cp) = (pitch.sin(), pitch.cos());
        let forward = Vec3::new(syaw*cp, sp, -cyaw*cp);
        let horiz_fwd = Vec3::new(syaw, 0.0, -cyaw);
        let right_v = Vec3::new(cyaw, 0.0, syaw);

        let in_water = world.get(pos.x.floor() as i32, pos.y.floor() as i32, pos.z.floor() as i32) == WATER;
        sprinting = is_key_down(KeyCode::LeftControl) && is_key_down(KeyCode::W) && !flying && !in_water;
        let speed = if creative && flying { CREATIVE_WALK_SPEED }
            else if flying { 9.0 }
            else if sprinting { 5.8 }
            else if is_key_down(KeyCode::LeftShift) { 1.35 }
            else { base_speed };
        let mut wish = Vec3::ZERO;
        if is_key_down(KeyCode::W) { wish += horiz_fwd; }
        if is_key_down(KeyCode::S) { wish -= horiz_fwd; }
        if is_key_down(KeyCode::D) { wish += right_v; }
        if is_key_down(KeyCode::A) { wish -= right_v; }
        let speed_mul = if in_water && !flying { 0.5 } else { 1.0 };
        if wish.length() > 0.0 { wish = wish.normalize() * speed * speed_mul; }
        if paused || ui_open { wish = Vec3::ZERO; }

        let sneaking_now = is_key_down(KeyCode::LeftShift) && on_ground && !flying;
        let player_h = 1.8;
        let eye_h = if sneaking_now { 1.54 } else { 1.62 };
        let hw = 0.3;

        let prev_pos = pos;
        if !paused {
            if flying {
                let mut vel = wish * dt;
                let v_speed = if creative { CREATIVE_FLY_VERTICAL } else { speed };
                if !ui_open {
                    if is_key_down(KeyCode::Space)     { vel.y += v_speed * dt; }
                    if is_key_down(KeyCode::LeftShift) { vel.y -= v_speed * dt; }
                }
                if creative {
                    // vuelo creativo ignora colisiones
                    pos += vel;
                    on_ground = false;
                } else {
                    let nx = pos.x + vel.x;
                    let ny = pos.y + vel.y;
                    let nz = pos.z + vel.z;
                    if !aabb_collides(&world, Vec3::new(nx, pos.y, pos.z), hw, player_h) { pos.x = nx; }
                    if !aabb_collides(&world, Vec3::new(pos.x, ny, pos.z), hw, player_h) { pos.y = ny; }
                    if !aabb_collides(&world, Vec3::new(pos.x, pos.y, nz), hw, player_h) { pos.z = nz; }
                    on_ground = false;
                }
            } else {
                if in_water {
                    vel_y -= 6.0 * dt;
                    vel_y = vel_y.clamp(-4.0, 4.0);
                    if is_key_down(KeyCode::Space) { vel_y = 2.5; }
                    if is_key_down(KeyCode::LeftShift) { vel_y = -2.0; }
                } else {
                    vel_y -= 24.0 * dt;
                    vel_y = vel_y.max(-50.0);
                    if on_ground && is_key_down(KeyCode::Space) && !ui_open { vel_y = 8.2; on_ground = false; play_sfx(sounds.as_ref(), |s| &s.jump_snd, 0.5); }
                }
                let sneaking = is_key_down(KeyCode::LeftShift) && on_ground;
                let nx = pos.x + wish.x * dt;
                let try_x = Vec3::new(nx,pos.y,pos.z);
                if !aabb_collides(&world, try_x, hw, player_h) && (!sneaking || has_floor_support(&world, try_x, hw)) { pos.x = nx; }
                let nzp = pos.z + wish.z * dt;
                let try_z = Vec3::new(pos.x,pos.y,nzp);
                if !aabb_collides(&world, try_z, hw, player_h) && (!sneaking || has_floor_support(&world, try_z, hw)) { pos.z = nzp; }
                let ny = pos.y + vel_y * dt;
                if !aabb_collides(&world, Vec3::new(pos.x,ny,pos.z), hw, player_h) {
                    pos.y = ny; on_ground = false;
                } else {
                    if vel_y < 0.0 {
                        pos.y = ny.floor() + 1.0;
                        let mut guard = 0;
                        while aabb_collides(&world, pos, hw, player_h) && guard < 10 { pos.y += 0.2; guard += 1; }
                        on_ground = true;
                    } else {
                        pos.y = (ny + player_h).floor() - player_h - 0.001;
                        if aabb_collides(&world, pos, hw, player_h) { pos.y = ny.floor(); }
                    }
                    vel_y = 0.0;
                }
                if pos.y < -20.0 { pos = Vec3::new(pos.x, 50.0, pos.z); vel_y = 0.0; }
            }
        }

        // pasos y aterrizaje
        let moved_h = ((pos.x - prev_pos.x).powi(2) + (pos.z - prev_pos.z).powi(2)).sqrt();
        if !was_grounded && on_ground && !paused && !flying && !in_water {
            play_sfx(sounds.as_ref(), |s| &s.step_snd, 0.55);
            step_distance = 0.0;
        }
        if on_ground && moved_h > 0.001 && !paused {
            step_distance += moved_h;
            if step_distance >= 2.2 {
                step_distance = 0.0;
                play_sfx(sounds.as_ref(), |s| &s.step_snd, 0.35);
            }
        } else if !on_ground {
            step_distance = 0.0;
        }
        was_grounded = on_ground;

        let eye = pos + Vec3::new(0.0, eye_h + if (wish.length() > 0.01 && (on_ground || flying)) && !paused { bob += dt * if sprinting {8.0} else {6.0}; (bob.sin()*0.03).abs() } else { bob *= 0.9; (bob.sin()*0.03).abs() }, 0.0);
        let hit = raycast(&world, eye, forward, 7.0);

        let mut dirty_chunks: Vec<(i32,i32)> = Vec::new();
        break_cooldown = (break_cooldown - dt).max(0.0);
        place_cooldown = (place_cooldown - dt).max(0.0);
        if !ui_open && !paused {
            if is_mouse_button_down(MouseButton::Left) || is_mouse_button_down(MouseButton::Right) { swing = (swing + dt * 10.0).min(1.0); } else { swing = (swing - dt * 8.0).max(0.0); }
            if let Some((bx,by,bz,nxn,nyn,nzn)) = hit {
                let look_block = world.get(bx,by,bz);
                // --- Romper bloque ---
                if creative {
                    // Creativo: mantener click rompe al instante (20 bloques/seg), sin drops
                    if is_mouse_button_down(MouseButton::Left) && break_cooldown <= 0.0 {
                        if look_block != AIR && look_block != WATER {
                            spawn_break_particles(&mut particles, bx, by, bz, look_block);
                            world.set(bx,by,bz,AIR);
                            dirty_chunks.push(World::chunk_key(bx,bz));
                            let dist = (Vec3::new(bx as f32+0.5, by as f32+0.5, bz as f32+0.5) - eye).length();
                            play_sfx(sounds.as_ref(), |s| &s.break_snd, (0.5 * (1.0 - dist/20.0).max(0.0)).max(0.05));
                        }
                        break_cooldown = BREAK_COOLDOWN;
                        mining_target = None; mining_progress = 0.0;
                    } else if !is_mouse_button_down(MouseButton::Left) {
                        mining_target = None; mining_progress = 0.0;
                    }
                } else if is_mouse_button_down(MouseButton::Left) {
                    // Supervivencia: minado progresivo segun dureza del bloque con grietas
                    if look_block != AIR && look_block != WATER && look_block != BEDROCK {
                        let hardness = block_hardness(look_block);
                        if mining_target != Some((bx, by, bz)) {
                            mining_target = Some((bx, by, bz));
                            mining_progress = 0.0;
                            mining_hit_timer = 0.0;
                        }
                        mining_progress += dt;
                        mining_hit_timer -= dt;
                        if mining_hit_timer <= 0.0 {
                            mining_hit_timer = 0.20;
                            mining_tick = mining_tick.wrapping_add(13);
                            spawn_hit_particles(&mut particles, bx, by, bz, look_block, 3, mining_tick);
                            play_sfx(sounds.as_ref(), |s| &s.step_snd, 0.25);
                        }
                        if mining_progress >= hardness {
                            spawn_break_particles(&mut particles, bx, by, bz, look_block);
                            world.set(bx,by,bz,AIR);
                            dirty_chunks.push(World::chunk_key(bx,bz));
                            let drop_pos = Vec3::new(bx as f32 + 0.5, by as f32 + 0.5, bz as f32 + 0.5);
                            drops.push(ItemDrop::new(drop_pos, look_block, 1));
                            let dist = (drop_pos - eye).length();
                            play_sfx(sounds.as_ref(), |s| &s.break_snd, (0.7 * (1.0 - dist/20.0).max(0.0)).max(0.05));
                            mining_target = None;
                            mining_progress = 0.0;
                            mining_hit_timer = 0.0;
                        }
                    } else {
                        mining_target = None; mining_progress = 0.0; mining_hit_timer = 0.0;
                    }
                } else {
                    mining_target = None; mining_progress = 0.0; mining_hit_timer = 0.0;
                }

                // --- Colocar bloque / abrir mesa de crafteo ---
                if is_mouse_button_pressed(MouseButton::Right) {
                    if look_block == CRAFTING_TABLE {
                        // Right-click sobre la mesa abre las recetas (no coloca bloque contra ella)
                        crafting_open = true;
                        inventory_open = false;
                        set_cursor_grab(false); show_mouse(true);
                    } else if place_cooldown <= 0.0 {
                        let (pxp,pyp,pzp) = (bx+nxn, by+nyn, bz+nzn);
                        let pmin = pos - Vec3::new(hw,0.0,hw);
                        let pmax = pos + Vec3::new(hw,player_h,hw);
                        let bmin = Vec3::new(pxp as f32, pyp as f32, pzp as f32);
                        let bmax = bmin + Vec3::ONE;
                        let overlaps = pmin.x < bmax.x && pmax.x > bmin.x && pmin.y < bmax.y && pmax.y > bmin.y && pmin.z < bmax.z && pmax.z > bmin.z;
                        let target = world.get(pxp,pyp,pzp);
                        if !overlaps && (target == AIR || target == WATER) {
                            let to_place = if creative {
                                inventory.get(selected).map(|s| s.block)
                            } else {
                                inventory.get(selected).filter(|s| s.count > 0).map(|s| s.block)
                            };
                            if let Some(block_id) = to_place {
                                world.set(pxp,pyp,pzp, block_id);
                                dirty_chunks.push(World::chunk_key(pxp,pzp));
                                if !creative { inventory.consume_slot(selected, 1); }
                                place_cooldown = 0.20;
                                let distp = (Vec3::new(pxp as f32+0.5, pyp as f32+0.5, pzp as f32+0.5) - eye).length();
                                play_sfx(sounds.as_ref(), |s| &s.place_snd, (0.6 * (1.0 - distp/20.0).max(0.0)).max(0.05));
                            }
                        }
                    }
                }

                // --- Click medio: pick block ---
                if is_mouse_button_pressed(MouseButton::Middle) {
                    if look_block != AIR && look_block != WATER {
                        if let Some(idx) = (0..HOTBAR_SLOTS).find(|&i| inventory.get(i).map(|s| s.block) == Some(look_block)) {
                            selected = idx;
                        } else if creative {
                            inventory.slots[selected] = Some(ItemStack { block: look_block, count: 1 });
                        }
                    }
                }
            }
        } else {
            swing = (swing - dt * 8.0).max(0.0);
        }
        for ck in dirty_chunks {
            if loaded.contains(&ck) {
                meshes.insert(ck, build_chunk_mesh(&world, ck.0, ck.1, &atlas));
                for (ddx,ddz) in [(-1,0),(1,0),(0,-1),(0,1)] {
                    let nk = (ck.0+ddx, ck.1+ddz);
                    if loaded.contains(&nk) { meshes.insert(nk, build_chunk_mesh(&world, nk.0, nk.1, &atlas)); }
                }
            }
        }

        // --- Drops: física + auto-pickup ---
        if !paused {
            let player_center = pos + Vec3::new(0.0, 0.9, 0.0);
            drops.retain_mut(|drop| {
                drop.update(&world, dt);
                if drop.age > 0.3 {
                    let to_player = player_center - drop.pos;
                    if to_player.length() < PICKUP_RADIUS {
                        let remainder = inventory.add(drop.block, drop.count);
                        if remainder == 0 { return false; }
                        drop.count = remainder;
                    }
                }
                true
            });
        }

        // ciclo dia/noche + color de cielo y niebla
        world_time += dt;
        day_time = (day_time + dt / 180.0).fract();
        let (sky, sun_tint, sun) = sky_and_sun_tint(day_time);
        let eye_in_water = world.get(eye.x.floor() as i32, eye.y.floor() as i32, eye.z.floor() as i32) == WATER;
        let fog_color = if eye_in_water {
            Color::new(0.08, 0.22, 0.42, 1.0)
        } else {
            sky
        };
        let (fog_start, fog_end) = if eye_in_water {
            (4.0_f32, 22.0_f32)
        } else {
            let max_r = (render_dist as f32) * (CS as f32);
            (max_r * 0.45, max_r * 0.96)
        };
        // actualizar partículas
        let mut pi = 0;
        while pi < particles.len() {
            particles[pi].vel.y -= 12.0 * dt;
            let v = particles[pi].vel;
            particles[pi].pos += v * dt;
            particles[pi].life -= dt;
            if particles[pi].life <= 0.0 { particles.swap_remove(pi); } else { pi += 1; }
        }
        // render
        clear_background(fog_color);
        let target_fov = if sprinting { 78.0_f32 } else { 70.0_f32 };
        cam_fov += (target_fov - cam_fov) * (dt * 8.0).min(1.0);
        let cam = Camera3D { position: eye, target: eye+forward, up: Vec3::Y, fovy: cam_fov.to_radians(), projection: Projection::Perspective, ..Default::default() };
        set_camera(&cam);
        // opacos primero (con shader de niebla + tinte solar + AO), transparentes después
        if let Some(mat) = &world_materials.opaque {
            mat.set_uniform("FogColor", vec4(fog_color.r, fog_color.g, fog_color.b, 1.0));
            mat.set_uniform("FogParams", vec4(fog_start, fog_end, sun, world_time));
            mat.set_uniform("CamPos", vec4(eye.x, eye.y, eye.z, 0.0));
            mat.set_uniform("SunTint", vec4(sun_tint.r, sun_tint.g, sun_tint.b, 1.0));
            gl_use_material(mat);
        }
        for (_k, (opaque, _)) in &meshes { for m in opaque { draw_mesh(m); } }
        // drops flotantes (cubos girando con la misma iluminacion y niebla)
        for drop in &drops {
            let bob_d = (drop.age * 3.0).sin() * 0.08;
            let m = make_drop_mesh(drop.block, drop.pos + Vec3::new(0.0, bob_d, 0.0), drop.age, &atlas);
            draw_mesh(&m);
        }
        if world_materials.opaque.is_some() { gl_use_default_material(); }

        if let Some(mat) = &world_materials.transparent {
            mat.set_uniform("FogColor", vec4(fog_color.r, fog_color.g, fog_color.b, 1.0));
            mat.set_uniform("FogParams", vec4(fog_start, fog_end, sun, world_time));
            mat.set_uniform("CamPos", vec4(eye.x, eye.y, eye.z, 0.0));
            mat.set_uniform("SunTint", vec4(sun_tint.r, sun_tint.g, sun_tint.b, 1.0));
            gl_use_material(mat);
        }
        for (_k, (_, trans)) in &meshes { for m in trans { draw_mesh(m); } }
        if world_materials.transparent.is_some() { gl_use_default_material(); }

        // partículas
        for p in &particles {
            let a = (p.life / p.max_life).clamp(0.0, 1.0);
            let mut c = p.color;
            c.r *= sun_tint.r; c.g *= sun_tint.g; c.b *= sun_tint.b;
            c.a = a;
            draw_cube(p.pos, Vec3::splat(p.size), None, c);
        }
        if !ui_open && !paused {
            if let Some((bx,by,bz,_,_,_)) = hit {
                draw_cube_wires(Vec3::new(bx as f32+0.5, by as f32+0.5, bz as f32+0.5), Vec3::splat(1.004), Color::new(0.0, 0.0, 0.0, 0.85));
                if let Some((mx,my,mz)) = mining_target {
                    if mx==bx && my==by && mz==bz && mining_progress > 0.0 {
                        let target = world.get(bx,by,bz);
                        let hardness = block_hardness(target);
                        if hardness.is_finite() {
                            let p = (mining_progress / hardness).clamp(0.0, 0.999);
                            let stage = (p * 8.0) as usize;
                            let crack_mesh = make_crack_mesh(bx, by, bz, stage, &atlas);
                            draw_mesh(&crack_mesh);
                        }
                    }
                }
            }
        }
        // sol/luna
        let sun_angle = day_time * std::f32::consts::TAU;
        let sun_dir = Vec3::new(sun_angle.cos()*120.0, sun_angle.sin()*120.0, -40.0);
        if sun_angle.sin() > -0.15 {
            let sun_pos = eye + sun_dir;
            draw_cube(sun_pos, Vec3::new(12.0,12.0,1.0), None, Color::new(1.0,0.96,0.78,1.0));
            draw_cube(sun_pos + Vec3::new(0.0,0.0,-0.2), Vec3::new(16.0,16.0,0.5), None, Color::new(1.0,0.88,0.45,0.22));
        }
        if sun_angle.sin() < 0.25 {
            let moon_pos = eye + Vec3::new(-sun_dir.x, -sun_dir.y, sun_dir.z);
            draw_cube(moon_pos, Vec3::new(8.0,8.0,1.0), None, Color::new(0.88,0.91,1.0,1.0));
            draw_cube(moon_pos + Vec3::new(1.5,1.0,0.2), Vec3::new(2.5,2.5,0.8), None, Color::new(0.72,0.75,0.86,1.0));
        }

        // estrellas (noche)
        if sun < 0.35 {
            let star_a = ((0.35 - sun) / 0.35).clamp(0.0, 1.0);
            for i in 0..90i32 {
                let h1 = ((i as u32).wrapping_mul(2654435761)) as f32 / u32::MAX as f32;
                let h2 = ((i as u32).wrapping_mul(2246822519)) as f32 / u32::MAX as f32;
                let h3 = ((i as u32).wrapping_mul(3266489917)) as f32 / u32::MAX as f32;
                let ang = h1 * std::f32::consts::TAU;
                let elev = 0.25 + h2 * 0.95;
                let dist = 150.0 + h3 * 30.0;
                let spos = eye + Vec3::new(ang.cos()*dist*0.7, elev*dist*0.7, ang.sin()*dist*0.7);
                let tw = 0.6 + 0.4 * ((day_time * 20.0 + i as f32).sin() * 0.5 + 0.5);
                draw_cube(spos, Vec3::splat(0.7 + h3*0.6), None, Color::new(1.0,1.0,1.0,star_a*tw));
            }
        }

        // nubes (una sola capa movil con volumen y tinte atmosferico)
        cloud_t += dt * 1.4;
        let cloud_y = 54.0f32;
        let cloud_base_x = ((eye.x - cloud_t) / 24.0).floor() as i32;
        let cloud_base_z = (eye.z / 24.0).floor() as i32;
        for gx in -5..=5 {
            for gz in -5..=5 {
                let cxw = cloud_base_x + gx;
                let czw = cloud_base_z + gz;
                let h = hash2_seeded(cxw, czw, world.seed);
                if h % 4 != 0 { continue; }
                let w = 14.0 + (h % 6) as f32 * 3.0;
                let d = 8.0 + ((h >> 4) % 5) as f32 * 2.5;
                let x = cxw as f32 * 24.0 + cloud_t;
                let z = czw as f32 * 24.0 + ((h >> 8) % 9) as f32 * 1.5;
                let cloud_col = Color::new(
                    (0.95 * sun_tint.r + 0.05).clamp(0.15, 1.0),
                    (0.96 * sun_tint.g + 0.04).clamp(0.16, 1.0),
                    (0.98 * sun_tint.b + 0.05).clamp(0.22, 1.0),
                    0.58 + 0.24 * sun,
                );
                let top_col = Color::new(
                    (cloud_col.r * 1.05).min(1.0),
                    (cloud_col.g * 1.05).min(1.0),
                    (cloud_col.b * 1.05).min(1.0),
                    (cloud_col.a * 0.85).min(1.0),
                );
                draw_cube(Vec3::new(x, cloud_y, z), Vec3::new(w, 1.6, d), None, cloud_col);
                draw_cube(Vec3::new(x + 2.0, cloud_y + 1.1, z + 1.0), Vec3::new(w * 0.62, 1.1, d * 0.62), None, top_col);
            }
        }
        set_default_camera();

        // Tinte sutil bajo el agua
        if eye_in_water {
            draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.06, 0.22, 0.45, 0.34));
        }

        // HUD
        let cxh = sw/2.0; let cyh = sh/2.0;
        draw_line(cxh-9.0, cyh, cxh-2.0, cyh, 2.0, Color::new(1.0,1.0,1.0,0.9));
        draw_line(cxh+2.0, cyh, cxh+9.0, cyh, 2.0, Color::new(1.0,1.0,1.0,0.9));
        draw_line(cxh, cyh-9.0, cxh, cyh-2.0, 2.0, Color::new(1.0,1.0,1.0,0.9));
        draw_line(cxh, cyh+2.0, cxh, cyh+9.0, 2.0, Color::new(1.0,1.0,1.0,0.9));
        draw_text(&format!("Minecraft 1.8.9 (RustCraft)  FPS: {}  XYZ: {:.1} / {:.1} / {:.1}", get_fps(), pos.x,pos.y,pos.z), 10.0, 22.0, 20.0, WHITE);
        let target_name = if let Some((bx,by,bz,_,_,_)) = hit { BLOCK_NAMES[world.get(bx,by,bz) as usize] } else { "" };
        let mode_str = if creative {
            if flying { "CREATIVO (volando)" } else { "CREATIVO" }
        } else { "SUPERVIVENCIA" };
        let status_line = format!("{}  |  Chunks: {}  RD:{}  drops:{}  {}{}  {}", mode_str, loaded.len(), render_dist, drops.len(), if sprinting {"SPRINT "} else {""}, if sneaking_now {"SNEAK "} else {""}, if !target_name.is_empty() { format!("Mirando: {}", target_name) } else { String::new() });
        draw_text(&status_line, 10.0, 42.0, 18.0, Color::new(0.9,0.9,0.9,0.9));
        draw_text("WASD | Shift | Space | E paleta/inv | F modo | doble-Space volar | R-click: colocar / mesa crafteo", 10.0, 64.0, 15.0, Color::new(0.8,0.8,0.8,0.85));
        if debug_f3 {
            let biome_h = terrain_height(pos.x.floor() as i32, pos.z.floor() as i32, world.seed, &world.noise_table);
            draw_text(&format!("F3: yaw={:.2} pitch={:.2} velY={:.2} ground={} water={} h_terreno={}", yaw, pitch, vel_y, on_ground, in_water, biome_h), 10.0, 84.0, 17.0, Color::new(0.8,1.0,0.8,1.0));
            draw_text("F5 guardar | F9 cargar | F11 fullscreen | R respawn | +/- render dist", 10.0, 102.0, 15.0, Color::new(0.8,0.8,0.8,0.9));
        }

        // --- Hotbar (slots reales del inventario, 0..9) ---
        if !ui_open && !paused {
            if let Some((bx, by, bz, _, _, _)) = hit {
                if world.get(bx, by, bz) == CRAFTING_TABLE {
                    let tip = "[Click der] Abrir mesa de crafteo";
                    let twt = measure_text(tip, None, 18, 1.0).width;
                    draw_text(tip, (sw - twt) / 2.0 + 1.0, cyh + 33.0, 18.0, Color::new(0.0, 0.0, 0.0, 0.75));
                    draw_text(tip, (sw - twt) / 2.0, cyh + 32.0, 18.0, Color::new(1.0, 0.95, 0.65, 1.0));
                }
            }
        }
        draw_hotbar_hud(selected, &inventory, &atlas);
        if status_timer > 0.0 {
            status_timer = (status_timer - dt).max(0.0);
            let a = (status_timer / 2.5).clamp(0.0, 1.0);
            let tws = measure_text(&status_msg, None, 20, 1.0).width;
            draw_text(&status_msg, (sw-tws)/2.0, sh - 118.0, 20.0, Color::new(1.0,1.0,0.6,a));
        }

        // bloque 3D texturizado en mano
        if !ui_open && !paused {
            if let Some(stack) = inventory.get(selected) {
                draw_held_block_3d(stack.block, &atlas, sw, sh, swing, bob, sun_tint);
            }
        }

        // pausa / crafting / inventario overlays
        if paused {
            let action = draw_pause_overlay();
            if action == "resume" { play_sfx(sounds.as_ref(), |s| &s.click_snd, 0.6); paused = false; set_cursor_grab(true); show_mouse(false); }
            else if action == "save_quit" {
                play_sfx(sounds.as_ref(), |s| &s.click_snd, 0.6);
                if let Err(e) = save_world(&world, &pos, yaw, pitch, &inventory, creative) { eprintln!("[save] error: {e}"); }
                screen = "title"; paused = false; inventory_open = false; crafting_open = false;
                set_cursor_grab(false); show_mouse(true);
            }
            else if action == "quit" {
                play_sfx(sounds.as_ref(), |s| &s.click_snd, 0.6);
                screen = "title"; paused = false; inventory_open = false; crafting_open = false;
                set_cursor_grab(false); show_mouse(true);
            }
        }

        if crafting_open {
            if draw_crafting_overlay(&mut inventory, &atlas) {
                play_sfx(sounds.as_ref(), |s| &s.place_snd, 0.6);
            }
        } else if inventory_open {
            if creative {
                // Creativo: paleta de bloques -> asigna al slot activo
                if let Some(b) = draw_creative_palette(&atlas) {
                    if let Some(s) = &mut inventory.slots[selected] {
                        if s.block == b { s.count = MAX_STACK; } else { *s = ItemStack { block: b, count: MAX_STACK }; }
                    } else {
                        inventory.slots[selected] = Some(ItemStack { block: b, count: MAX_STACK });
                    }
                    inventory_open = false;
                    set_cursor_grab(true); show_mouse(false);
                }
            } else {
                // Supervivencia: inventario real 9x4; click en hotbar selecciona, click en storage intercambia
                if let Some(h) = draw_inventory_overlay(&mut inventory, selected, &atlas) {
                    selected = h;
                    play_sfx(sounds.as_ref(), |s| &s.click_snd, 0.5);
                }
            }
        }

        next_frame().await;
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fbm_range_is_reasonable() {
        let table = GradientTable::new(1337);
        for x in -20..20 {
            for z in -20..20 {
                let v = fbm2d_enhanced(x as f32 * 0.1, z as f32 * 0.1, 1337, 4, &table);
                assert!(v >= -1.0 && v <= 1.0, "fbm out of range: {}", v);
            }
        }
    }

    #[test]
    fn terrain_height_in_bounds() {
        let table = GradientTable::new(1337);
        for x in -100..100 {
            for z in -100..100 {
                let h = terrain_height(x, z, 1337, &table);
                assert!(h >= 3 && h < CH-2, "height out of bounds: {}", h);
            }
        }
    }

    #[test]
    fn inventory_stacking_crafting_and_swap() {
        let mut inv = starter_inventory();
        assert_eq!(inv.count_of(CRAFTING_TABLE), 1);
        assert_eq!(inv.count_of(PLANK), 5);
        assert_eq!(inv.count_of(COAL_ORE), 3);
        assert_eq!(inv.count_of(LOG), 2);

        // Stackea hasta 64 y usa un slot libre para el sobrante
        assert_eq!(inv.add(PLANK, 60), 0);
        assert_eq!(inv.count_of(PLANK), 65);
        assert_eq!(inv.get(1).unwrap().count, MAX_STACK);
        assert_eq!(inv.get(4).unwrap().count, 1);

        // Receta LOG -> 4 PLANK
        assert!(inv.can_craft(&RECIPES[0]));
        assert!(inv.craft(&RECIPES[0]));
        assert_eq!(inv.count_of(LOG), 1);
        assert_eq!(inv.count_of(PLANK), 69);

        // Consumir slot
        assert!(inv.consume_slot(0, 1));
        assert!(inv.get(0).is_none());
        assert!(!inv.consume_slot(0, 1));

        // Swap storage <-> hotbar
        inv.slots[35] = Some(ItemStack { block: SAND, count: 7 });
        inv.swap_with_hotbar(35, 1);
        assert_eq!(inv.get(1).unwrap().block, SAND);
        assert_eq!(inv.get(35).unwrap().block, PLANK);
        // No se puede swapear un slot que ya es hotbar
        let before = inv.slots[2];
        inv.swap_with_hotbar(2, 5);
        assert_eq!(inv.slots[2].map(|s| (s.block, s.count)), before.map(|s| (s.block, s.count)));
    }

    #[test]
    fn save_load_roundtrip() {
        let mut world = World::new(4242);
        world.ensure_chunk(0, 0);
        world.set(5, 10, 7, GOLD_ORE);
        let mut inv = starter_inventory();
        inv.add(DIAMOND_ORE, 12);
        inv.add(TORCH, 70);
        let pos = Vec3::new(1.5, 22.25, -3.75);
        let path = std::env::temp_dir().join(format!("rustcraft_test_{}.dat", std::process::id()));
        save_world_to(&path, &world, &pos, 1.25, -0.33, &inv, false).expect("save");
        let loaded = load_world_from(&path).expect("load");
        let _ = std::fs::remove_file(&path);
        let (w2, p2, yaw2, pitch2, inv2, creative2) = loaded;
        assert_eq!(w2.seed, 4242);
        assert!(!creative2, "el modo supervivencia debe persistir");
        assert!((p2 - pos).length() < 1e-6);
        assert!((yaw2 - 1.25).abs() < 1e-6);
        assert!((pitch2 + 0.33).abs() < 1e-6);
        assert_eq!(w2.get(5, 10, 7), GOLD_ORE);
        assert_eq!(inv2.count_of(CRAFTING_TABLE), 1);
        assert_eq!(inv2.count_of(LOG), 2);
        assert_eq!(inv2.count_of(TORCH), 70);
        for i in 0..INVENTORY_SIZE {
            assert_eq!(
                inv.slots[i].map(|s| (s.block, s.count)),
                inv2.slots[i].map(|s| (s.block, s.count)),
                "slot {} distinto tras cargar",
                i
            );
        }
    }

    #[test]
    fn raycast_hits_ground() {
        let mut world = World::new(1337);
        world.ensure_chunk(0,0);
        let origin = Vec3::new(8.0, 40.0, 8.0);
        let dir = Vec3::new(0.0, -1.0, 0.0);
        let hit = raycast(&world, origin, dir, 80.0);
        assert!(hit.is_some(), "raycast should hit ground");
    }

    #[test]
    fn atlas_hardness_and_ao_basics() {
        assert!(TILE_COUNT <= ATLAS_TILES * ATLAS_TILES);
        assert_eq!(block_tile(GLASS, 0), TILE_GLASS);
        assert_eq!(block_tile(WATER, 1), TILE_WATER);
        assert_eq!(block_tile(BEDROCK, 0), TILE_BEDROCK);
        assert_eq!(block_tile(CACTUS, 1), TILE_CACTUS_TOP);
        assert_eq!(block_tile(CACTUS, 0), TILE_CACTUS);
        assert!(block_hardness(BEDROCK).is_infinite());
        assert!(block_hardness(OBSIDIAN) > block_hardness(STONE));
        assert!(block_hardness(STONE) > block_hardness(DIRT));
        assert!(vertex_ao(true, true, false) < vertex_ao(true, false, false));
        assert!(vertex_ao(false, false, false) == 1.0);
    }

    #[test]
    fn world_generation_spawns_modern_blocks() {
        let mut world = World::new(1337);
        let mut seen = HashSet::new();
        for cx in -3..=3 {
            for cz in -3..=3 {
                world.ensure_chunk(cx, cz);
                if let Some(c) = world.chunks.get(&(cx, cz)) {
                    for &b in &c.blocks { seen.insert(b); }
                }
            }
        }
        assert!(seen.contains(&COAL_ORE), "falta COAL_ORE");
        assert!(seen.contains(&IRON_ORE), "falta IRON_ORE");
        assert!(seen.contains(&GOLD_ORE), "falta GOLD_ORE");
        assert!(seen.contains(&DIAMOND_ORE), "falta DIAMOND_ORE");
    }
}
