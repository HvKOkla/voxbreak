use macroquad::prelude::*;

#[macroquad::main("Voxbreak")]
async fn main() {
    loop {
        clear_background(BLACK);
        draw_text("Voxbreak - skeleton", 20.0, 30.0, 30.0, WHITE);
        next_frame().await;
    }
}