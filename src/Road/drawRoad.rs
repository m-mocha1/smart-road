extern crate sdl2;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::{event::Event, image::LoadTexture};
use std::collections::HashSet;
use std::env;
use std::time::{Duration, Instant};
// use std::time::Duration;

use crate::Road::syara;

use super::syara::{CarTextures, Direction, Syara};

pub fn open_window() -> Result<(), String> {
    let sdl_context = sdl2::init().map_err(|e| e.to_string())?;
    println!("SDL2 initialized successfully!");
    let video_subsystem = sdl_context.video()?;

    let window = video_subsystem
        .window("Smart Intersection", 1000, 1000)
        .position(2500, 10)
        // .position_centered()
        // .position(900, 80)
        // .position(1500, 80)
        .build()
        .map_err(|e| e.to_string())?;
    println!("Window created successfully!");

    let mut canvas = window.into_canvas().build().map_err(|e| e.to_string())?;
    // cars img
    let texture_creator = canvas.texture_creator();

    let mut path = env::current_dir().unwrap();
    println!("Current working dir: {:?}", env::current_dir());

    path.push("img");
    // C:/Users/admar/Desktop/smart-road/target/debug/cars/Police.png
    let soar = CarTextures {
        left: texture_creator.load_texture(path.join("left.png"))?,
        right: texture_creator.load_texture(path.join("right.png"))?,
        up: texture_creator.load_texture(path.join("up.png"))?,
        down: texture_creator.load_texture(path.join("down.png"))?,
    };

    let mut event_pump = sdl_context.event_pump()?;
    let mut syarat: Vec<Syara> = Vec::new();
    let mut last_spawn_time = Instant::now() - Duration::from_secs(7); // So the first keypress works

    'running: loop {
        for event in event_pump.poll_iter() {
            match event {
                //if window closed
                Event::Quit { .. }
                //esc key
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => break 'running,
                //make syaratS
                Event::KeyDown{
                    keycode: Some(Keycode::Left),
                    ..
                } => {
                    let now = Instant::now();
    if now.duration_since(last_spawn_time) >= Duration::from_secs(1) {
                    let dir=Direction::Going_left;
                    let (mslk,mok3)=random_lane_and_pos(&dir);
                    let syara = Syara::new(
                        mok3,
                        dir,
                        mslk,
                        100.0,
                    );
                    syarat.push(syara);
                    last_spawn_time = now;
                }
                }
                Event::KeyDown{
                    keycode: Some(Keycode::UP),
                    ..
                } => {
                    let now = Instant::now();
                    if now.duration_since(last_spawn_time) >= Duration::from_secs(1) {
                    let dir=Direction::Going_up;
                    let (mslk,mok3)=random_lane_and_pos(&dir);
                    let syara = Syara::new(
                        mok3,
                        dir,
                        mslk,
                        100.0,
                    );
                    syarat.push(syara);
                    last_spawn_time = now;
                }
                }
                Event::KeyDown{
                    keycode: Some(Keycode::Right),
                    ..
                } => {
                    let now = Instant::now();
                    if now.duration_since(last_spawn_time) >= Duration::from_secs(1) {
                    let dir=Direction::Going_right;
                    let (mslk,mok3)=random_lane_and_pos(&dir);
                    let syara = Syara::new(
                        mok3,
                        dir,
                        mslk,
                        100.0,
                    );
                    syarat.push(syara);
                    last_spawn_time = now;
                }
                }
                Event::KeyDown{
                    keycode: Some(Keycode::Down),
                    ..
                } => {
                    let now = Instant::now();
                    if now.duration_since(last_spawn_time) >= Duration::from_secs(1) {
                    let dir=Direction::Going_down;
                    let (mslk,mok3)=random_lane_and_pos(&dir);
                    let syara = Syara::new(
                        mok3,
                        dir,
                        mslk,
                        100.0,
                    );
                    syarat.push(syara);
                    last_spawn_time = now;
                }
                }




                _ => {}
            }
        }

        let safety_distance = 100.0;
        let stop_distance = 100.0;
        let max_speed = 100.0;
        let min_speed = 10.0;
        let deceleration = 80.0; // pixels/sec²
        let acceleration = 100.0; // pixels/sec²
        let dt = 1.0 / 60.0;

        for car in &mut syarat {
            car.update_position(dt);
        }

        draw_intersection(&mut canvas, &syarat)?;
        for car in &syarat {
            car.render(&mut canvas, &soar);
        }
        canvas.present();
        std::thread::sleep(Duration::from_millis(16));
    }

    Ok(())
}

pub fn draw_intersection(
    canvas: &mut sdl2::render::Canvas<sdl2::video::Window>,
    syrat: &Vec<Syara>,
) -> Result<(), String> {
    const SCREEN_SIZE: u32 = 1000;
    const LANE: u32 = 47;
    const ROAD_WIDTH: u32 = LANE * 6;
    const MID_WIDTH: i32 = ((SCREEN_SIZE / 2) - 140) as i32;

    let top_lines = (SCREEN_SIZE - 640) as u32;

    let mid = (SCREEN_SIZE / 2) as i32;
    let half_road = (ROAD_WIDTH / 2) as i32;

    // Background
    canvas.set_draw_color(Color::RGB(30, 30, 30));
    canvas.clear();

    //Road color
    canvas.set_draw_color(Color::RGB(60, 60, 60));

    // Vertical road
    canvas.fill_rect(Rect::new(mid - half_road, 0, ROAD_WIDTH, SCREEN_SIZE))?;

    // Horizontal road
    canvas.fill_rect(Rect::new(0, MID_WIDTH, SCREEN_SIZE, ROAD_WIDTH))?;

    // Lane markings - optional: yellow/white lines
    canvas.set_draw_color(Color::RGB(255, 255, 0));
    let occupied = build_occupancy_set(&syrat);
    const GRID_ROWS: i32 = 6;
    const GRID_COLS: i32 = 6;
    let grid_w = GRID_COLS * LANE as i32; // 94
    let grid_h = GRID_ROWS * LANE as i32; // 94
    let origin_x = mid - grid_w / 2; // 453
    let origin_y = mid - grid_h / 2; // 453
    canvas.set_draw_color(Color::RGB(128, 0, 128)); // purple
    for row in 0..GRID_ROWS {
        for col in 0..GRID_COLS {
            let x = origin_x + col * LANE as i32;
            let y = origin_y + row * LANE as i32;

            // Outline
            canvas.set_draw_color(Color::RGB(128, 0, 128));
            canvas.draw_rect(Rect::new(x, y, LANE, LANE))?;

            // Fill if occupied
            if occupied.contains(&(row as usize, col as usize)) {
                canvas.set_draw_color(Color::RGBA(128, 0, 128, 96));
                canvas.fill_rect(Rect::new(x, y, LANE, LANE))?;
            }
        }
    }
    for i in 0..7 {
        // Vertical markings
        let offset = i * LANE;
        if i == 0 || i == 6 {
            canvas.fill_rect(Rect::new(
                mid - half_road + offset as i32 - 1,
                0,
                2,
                SCREEN_SIZE,
            ))?;
        } else if i == 3 {
            canvas.set_draw_color(Color::RGB(255, 255, 255));
            canvas.fill_rect(Rect::new(
                mid - half_road + offset as i32 - 1,
                mid + half_road,
                2,
                top_lines,
            ))?;
            canvas.fill_rect(Rect::new(
                mid - half_road + offset as i32 - 1,
                0,
                2,
                top_lines,
            ))?;
        } else {
            // top lines
            canvas.set_draw_color(Color::RGB(255, 255, 0));
            canvas.fill_rect(Rect::new(
                mid - half_road + offset as i32 - 1,
                0,
                2,
                top_lines,
            ))?;
            canvas.fill_rect(Rect::new(
                mid - half_road + offset as i32 - 1,
                mid + half_road,
                2,
                top_lines,
            ))?;
        }

        // Horizontal markings
        if i == 0 || i == 6 {
            canvas.fill_rect(Rect::new(
                0,
                mid - half_road + offset as i32 - 1,
                SCREEN_SIZE,
                2,
            ))?;
        }
        canvas.fill_rect(Rect::new(
            0,
            mid - half_road + offset as i32 - 1,
            top_lines,
            2,
        ))?;

        canvas.fill_rect(Rect::new(
            mid + half_road,
            mid + half_road - offset as i32 + 1,
            top_lines,
            2,
        ))?;
    }

    Ok(())
}
fn random_lane_and_pos(direction: &Direction) -> (super::syara::Lane, (f32, f32)) {
    use super::syara::{Direction, Lane};
    use rand::prelude::*;

    let mut rng = thread_rng();
    let lanes = [Lane::Left, Lane::Right, Lane::Do5ry];
    let lane = *lanes.choose(&mut rng).unwrap();

    let pos = match (&lane, direction) {
        (Lane::Left, Direction::Going_right) => (0.0, 484.0),
        (Lane::Right, Direction::Going_right) => (0.0, 578.0),
        (Lane::Do5ry, Direction::Going_right) => (0.0, 530.0),

        (Lane::Left, Direction::Going_up) => (485.0, 980.0),
        (Lane::Right, Direction::Going_up) => (580.0, 980.0),
        (Lane::Do5ry, Direction::Going_up) => (530.0, 980.0),

        (Lane::Left, Direction::Going_left) => (980.0, 440.0),
        (Lane::Right, Direction::Going_left) => (980.0, 345.0),
        (Lane::Do5ry, Direction::Going_left) => (900.0, 390.0),

        (Lane::Left, Direction::Going_down) => (440.0, 0.0),
        (Lane::Right, Direction::Going_down) => (345.0, 0.0),
        (Lane::Do5ry, Direction::Going_down) => (391.0, 0.0),
    };

    (lane, pos)
}
fn grid_cell(pos: (f32, f32)) -> Option<(usize, usize)> {
    const SCREEN: u32 = 1000;
    const LANE: u32 = 47;
    const GRID_ROWS: usize = 7;
    const GRID_COLS: usize = 7;

    let mid = (SCREEN / 2) as i32;
    let grid_w = GRID_COLS as i32 * LANE as i32;
    let grid_h = GRID_ROWS as i32 * LANE as i32;
    let origin_x = mid - grid_w / 2;
    let origin_y = mid - grid_h / 2;

    let x = pos.0 as i32;
    let y = pos.1 as i32;

    if x < origin_x || x >= origin_x + grid_w || y < origin_y || y >= origin_y + grid_h {
        return None;
    }

    let col = ((x - origin_x) / LANE as i32) as usize;
    let row = ((y - origin_y) / LANE as i32) as usize;
    Some((row, col))
}

fn build_occupancy_set(cars: &[Syara]) -> HashSet<(usize, usize)> {
    let mut s = HashSet::new();
    for car in cars {
        if let Some(cell) = grid_cell(car.position) {
            s.insert(cell);
        }
    }
    s
}
