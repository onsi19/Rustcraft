use macroquad::prelude::*;
use macroquad::models::{Mesh, Vertex, draw_mesh, MaterialParams};

const WX: i32 = 32;
const WY: i32 = 16;
const WZ: i32 = 32;

const AIR: u8   = 0;
const GRASS: u8 = 1;
const DIRT: u8  = 2;
const STONE: u8 = 3;
const SAND: u8  = 4;

struct World { blocks: Vec<u8> }

impl World {
    fn new() -> Self {
        let mut blocks = vec![AIR; (WX*WY*WZ) as usize];
        for x in 0..WX {
            for z in 0..WZ {
                let h = (((x as f32 * 0.2).sin() + (z as f32 * 0.2).cos()) * 2.0 + 6.0) as i32;
                for y in 0..h.max(0).min(WY) {
                    let b = if y == h - 1 { GRASS }
                        else if y > h - 4 { DIRT }
                        else { STONE };
                    blocks[Self::idx(x, y, z)] = b;
                }
            }
        }
        World { blocks }
    }
    fn idx(x: i32, y: i32, z: i32) -> usize {
        (y * WX * WZ + z * WX + x) as usize
    }
    fn get(&self, x: i32, y: i32, z: i32) -> u8 {
        if x < 0 || x >= WX || y < 0 || y >= WY || z < 0 || z >= WZ { AIR }
        else { self.blocks[Self::idx(x, y, z)] }
    }
    fn set(&mut self, x: i32, y: i32, z: i32, b: u8) {
        if x < 0 || x >= WX || y < 0 || y >= WY || z < 0 || z >= WZ { return; }
        self.blocks[Self::idx(x, y, z)] = b;
    }

    // Construye UN mesh con todas las caras visibles (solo bloques junto a aire)
    fn build_mesh(&self) -> Mesh {
        let mut verts: Vec<Vertex> = Vec::new();
        let mut indices: Vec<u16> = Vec::new();

        // (normal, normal_f32, 4 esquinas del quad)
        let faces: [((i32,i32,i32), [f32;3], [[f32;3];4]); 6] = [
            ((0, 1, 0), [0.0, 1.0, 0.0], [[0.0,1.0,0.0],[1.0,1.0,0.0],[1.0,1.0,1.0],[0.0,1.0,1.0]]),
            ((0,-1, 0), [0.0,-1.0,0.0], [[0.0,0.0,1.0],[1.0,0.0,1.0],[1.0,0.0,0.0],[0.0,0.0,0.0]]),
            ((1, 0, 0), [1.0, 0.0, 0.0], [[1.0,0.0,1.0],[1.0,1.0,1.0],[1.0,1.0,0.0],[1.0,0.0,0.0]]),
            ((-1,0, 0), [-1.0,0.0, 0.0], [[0.0,0.0,0.0],[0.0,1.0,0.0],[0.0,1.0,1.0],[0.0,0.0,1.0]]),
            ((0, 0, 1), [0.0, 0.0, 1.0], [[0.0,0.0,1.0],[0.0,1.0,1.0],[1.0,1.0,1.0],[1.0,0.0,1.0]]),
            ((0, 0,-1), [0.0, 0.0,-1.0], [[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0],[0.0,0.0,0.0]]),
        ];

        for x in 0..WX {
            for y in 0..WY {
                for z in 0..WZ {
                    let b = self.get(x, y, z);
                    if b == AIR { continue; }
                    let c = block_color(b);
                    let (fx, fy, fz) = (x as f32, y as f32, z as f32);
                    for ((nx, ny, nz), normal, corners) in faces.iter() {
                        if self.get(x + nx, y + ny, z + nz) != AIR { continue; }
                        // límite de u16 indices
                        if verts.len() + 4 > 65536 { continue; }
                        let base = verts.len() as u16;
                        for corner in corners {
                            verts.push(Vertex {
                                position: Vec3::new(fx + corner[0], fy + corner[1], fz + corner[2]),
                                uv: Vec2::new(0.5, 0.5),
                                color: [c[0], c[1], c[2], 1.0],
                                normal: Vec3::new(normal[0], normal[1], normal[2]),
                            });
                        }
                        indices.extend_from_slice(&[
                            base, base + 1, base + 2,
                            base, base + 2, base + 3,
                        ]);
                    }
                }
            }
        }
        let white = Texture2D::from_rgb(1, 1, &[255, 255, 255]);
        Mesh { vertices: verts, indices, texture: Some(white) }
    }
}

fn block_color(b: u8) -> [f32; 3] {
    match b {
        GRASS => [0.30, 0.75, 0.25],
        DIRT  => [0.55, 0.40, 0.25],
        STONE => [0.55, 0.55, 0.55],
        SAND  => [0.90, 0.85, 0.60],
        _     => [1.0, 0.0, 1.0],
    }
}

// Raycast ingenuo por pasos (suficiente para demo)
fn raycast(w: &World, o: Vec3, d: Vec3, max: f32)
    -> Option<(i32, i32, i32, i32, i32, i32)>
{
    let step = 0.02;
    let mut t = 0.0;
    let mut prev = (o.x.floor() as i32, o.y.floor() as i32, o.z.floor() as i32);
    while t < max {
        let p = o + d * t;
        let cur = (p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32);
        if cur != prev {
            if w.get(cur.0, cur.1, cur.2) != AIR {
                return Some((cur.0, cur.1, cur.2,
                             prev.0 - cur.0, prev.1 - cur.1, prev.2 - cur.2));
            }
            prev = cur;
        }
        t += step;
    }
    None
}

#[macroquad::main("RustCraft")]
async fn main() {
    let mut world = World::new();
    let mut mesh = world.build_mesh();
    let white = Texture2D::from_rgb(1, 1, &[255, 255, 255]);

    let mut cam_pos = Vec3::new(WX as f32 / 2.0, 12.0, WZ as f32 / 2.0);
    let mut yaw = 0.0f32;
    let mut pitch = 0.0f32;
    let sensitivity = 0.0025;
    let speed = 8.0;

    loop {
        let dt = get_frame_time().min(0.1);

        // Mouse look con recentrado del cursor (hack para "capturar" el mouse)
        let center = vec2(screen_width() / 2.0, screen_height() / 2.0);
        let (mx, my) = mouse_position();
        let (dx, dy) = (mx - center.x, my - center.y);
        if dx.abs() > 1.0 || dy.abs() > 1.0 {
            yaw   += dx * sensitivity;
            pitch -= dy * sensitivity;
            pitch = pitch.clamp(-1.5, 1.5);
            set_mouse_position(center.x as i32, center.y as i32);
        }

        let (sy, cy) = (yaw.sin(), yaw.cos());
        let (sp, cp) = (pitch.sin(), pitch.cos());
        let forward   = Vec3::new(sy * cp, sp, -cy * cp); // para raycast
        let horiz_fwd = Vec3::new(sy, 0.0, -cy);          // para WASD
        let right     = Vec3::new(cy, 0.0,  sy);

        let mut vel = Vec3::ZERO;
        if is_key_down(KeyCode::W) { vel += horiz_fwd; }
        if is_key_down(KeyCode::S) { vel -= horiz_fwd; }
        if is_key_down(KeyCode::D) { vel += right;     }
        if is_key_down(KeyCode::A) { vel -= right;     }
        if vel.length() > 0.0 { vel = vel.normalize() * speed * dt; }
        if is_key_down(KeyCode::Space)      { vel.y += speed * dt; }
        if is_key_down(KeyCode::LeftShift)  { vel.y -= speed * dt; }
        cam_pos += vel;

        // Romper / colocar bloques
        if let Some((bx, by, bz, nx, ny, nz)) = raycast(&world, cam_pos, forward, 6.0) {
            if is_mouse_button_pressed(MouseButton::Left) {
                world.set(bx, by, bz, AIR);
                mesh = world.build_mesh();
            }
            if is_mouse_button_pressed(MouseButton::Right) {
                world.set(bx + nx, by + ny, bz + nz, STONE);
                mesh = world.build_mesh();
            }
        }

        // Render
        clear_background(SKYBLUE);

        let mut cam = Camera3D::perspective(70.0, screen_width() / screen_height());
        cam.position = cam_pos;
        cam.target   = cam_pos + forward;
        cam.up       = Vec3::Y;
        set_camera(&cam);

        draw_mesh(&mesh, &white, MaterialParams::default(), Mat4::IDENTITY);

        set_default_camera();

        // HUD
        let cx = screen_width() / 2.0;
        let cy_ = screen_height() / 2.0;
        draw_line(cx - 8.0, cy_, cx + 8.0, cy_, 2.0, WHITE);
        draw_line(cx, cy_ - 8.0, cx, cy_ + 8.0, 2.0, WHITE);
        draw_text(&format!("Pos: {:.1},{:.1},{:.1}", cam_pos.x, cam_pos.y, cam_pos.z),
                  10.0, 24.0, 22.0, WHITE);
        draw_text("WASD mover | Space/Shift subir/bajar | Mouse mirar",
                  10.0, 48.0, 20.0, WHITE);
        draw_text("Click izq: romper | Click der: colocar",
                  10.0, 72.0, 20.0, WHITE);

        next_frame().await;
    }
}