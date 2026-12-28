use macroquad::prelude::*;

const GRID_W: usize = 160;
const GRID_H: usize = 120;
const CELL_SIZE: f32 = 5.0;

#[derive(Clone, Copy, PartialEq)]
enum Element {
    Empty,
    Sand,
    Water,
    Stone,
    Wood,
    Fire,
}

impl Element {
    fn color(&self) -> Color {
        match self {
            Element::Empty => Color::from_hex(0x0f1115),
            Element::Sand => Color::from_hex(0xe6c229),
            Element::Water => Color::from_hex(0x2b82d9),
            Element::Stone => Color::from_hex(0x6c757d),
            Element::Wood => Color::from_hex(0x6f4e37),
            Element::Fire => Color::from_hex(0xff4d00),
        }
    }

    fn name(&self) -> &str {
        match self {
            Element::Empty => "Eraser",
            Element::Sand => "Sand",
            Element::Water => "Water",
            Element::Stone => "Stone",
            Element::Wood => "Wood",
            Element::Fire => "Fire",
        }
    }
}

struct World {
    grid: Vec<Element>,
}

impl World {
    fn new() -> Self {
        Self {
            grid: vec![Element::Empty; GRID_W * GRID_H],
        }
    }

    fn get(&self, x: usize, y: usize) -> Element {
        self.grid[y * GRID_W + x]
    }

    fn set(&mut self, x: usize, y: usize, el: Element) {
        self.grid[y * GRID_W + x] = el;
    }

    fn swap(&mut self, x1: usize, y1: usize, x2: usize, y2: usize) {
        let a = self.get(x1, y1);
        let b = self.get(x2, y2);
        self.set(x1, y1, b);
        self.set(x2, y2, a);
    }

    fn update(&mut self) {
        for y in (0..GRID_H - 1).rev() {
            let left_to_right = rand::gen_range(0, 2) == 0;
            for i in 0..GRID_W {
                let x = if left_to_right { i } else { GRID_W - 1 - i };
                let el = self.get(x, y);

                match el {
                    Element::Sand => {
                        if self.get(x, y + 1) == Element::Empty || self.get(x, y + 1) == Element::Water {
                            self.swap(x, y, x, y + 1);
                        } else if x > 0 && (self.get(x - 1, y + 1) == Element::Empty || self.get(x - 1, y + 1) == Element::Water) {
                            self.swap(x, y, x - 1, y + 1);
                        } else if x + 1 < GRID_W && (self.get(x + 1, y + 1) == Element::Empty || self.get(x + 1, y + 1) == Element::Water) {
                            self.swap(x, y, x + 1, y + 1);
                        }
                    }
                    Element::Water => {
                        if self.get(x, y + 1) == Element::Empty {
                            self.swap(x, y, x, y + 1);
                        } else {
                            let dir: isize = if rand::gen_range(0, 2) == 0 { -1 } else { 1 };
                            let nx = (x as isize + dir) as usize;
                            if nx < GRID_W && self.get(nx, y) == Element::Empty {
                                self.swap(x, y, nx, y);
                            }
                        }
                    }
                    Element::Fire => {
                        if rand::gen_range(0, 15) == 0 {
                            self.set(x, y, Element::Empty);
                            continue;
                        }
                        if y > 0 && self.get(x, y - 1) == Element::Empty && rand::gen_range(0, 3) == 0 {
                            self.swap(x, y, x, y - 1);
                        }
                        let neighbors = [(-1, 0), (1, 0), (0, -1), (0, 1)];
                        for (dx, dy) in neighbors {
                            let nx = x as isize + dx;
                            let ny = y as isize + dy;
                            if nx >= 0 && nx < GRID_W as isize && ny >= 0 && ny < GRID_H as isize {
                                let target = self.get(nx as usize, ny as usize);
                                if target == Element::Wood && rand::gen_range(0, 20) == 0 {
                                    self.set(nx as usize, ny as usize, Element::Fire);
                                } else if target == Element::Water {
                                    self.set(x, y, Element::Empty);
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Rust Sand Simulator".to_owned(),
        window_width: (GRID_W as f32 * CELL_SIZE) as i32,
        window_height: (GRID_H as f32 * CELL_SIZE) as i32 + 50,
        window_resizable: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut world = World::new();
    let mut current_el = Element::Sand;
    let brush_radius: isize = 3;

    let palette = [
        (Element::Sand, KeyCode::Key1),
        (Element::Water, KeyCode::Key2),
        (Element::Stone, KeyCode::Key3),
        (Element::Wood, KeyCode::Key4),
        (Element::Fire, KeyCode::Key5),
        (Element::Empty, KeyCode::Key6),
    ];

    loop {
        clear_background(Color::from_hex(0x0a0c10));

        for (el, key) in palette {
            if is_key_pressed(key) {
                current_el = el;
            }
        }

        if is_key_pressed(KeyCode::C) {
            world = World::new();
        }

        if is_mouse_button_down(MouseButton::Left) {
            let (mx, my) = mouse_position();
            let gx = (mx / CELL_SIZE) as isize;
            let gy = ((my - 50.0) / CELL_SIZE) as isize;

            for dy in -brush_radius..=brush_radius {
                for dx in -brush_radius..=brush_radius {
                    if dx * dx + dy * dy <= brush_radius * brush_radius {
                        let nx = gx + dx;
                        let ny = gy + dy;
                        if nx >= 0 && nx < GRID_W as isize && ny >= 0 && ny < GRID_H as isize {
                            world.set(nx as usize, ny as usize, current_el);
                        }
                    }
                }
            }
        }

        world.update();

        for y in 0..GRID_H {
            for x in 0..GRID_W {
                let el = world.get(x, y);
                if el != Element::Empty {
                    draw_rectangle(
                        x as f32 * CELL_SIZE,
                        y as f32 * CELL_SIZE + 50.0,
                        CELL_SIZE,
                        CELL_SIZE,
                        el.color(),
                    );
                }
            }
        }

        draw_rectangle(0.0, 0.0, screen_width(), 50.0, Color::from_hex(0x161b22));
        draw_text(
            &format!(
                "[1] Sand  [2] Water  [3] Stone  [4] Wood  [5] Fire  [6] Eraser  [C] Clear   |   Active: {}",
                current_el.name()
            ),
            16.0,
            30.0,
            18.0,
            if current_el == Element::Empty { WHITE } else { current_el.color() },
        );

        next_frame().await;
    }
}
