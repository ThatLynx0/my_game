use macroquad::prelude::*;

#[macroquad::main("MyGame")]
async fn main() {
    let mut player = vec2(200.0, 300.0);

    loop {
        clear_background(BLACK);

        for touch in touches() {
            player = touch.position;
        }

        draw_circle(player.x, player.y, 35.0, SKYBLUE);
        draw_text("Drag your finger!", 20.0, 40.0, 32.0, WHITE);

        next_frame().await;
    }
}
