use rand::Rng;

#[derive(Debug, Clone)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: f32,
    pub max_life: f32,
    pub size: f32,
    pub color: [u8; 3],
}

#[derive(Debug, Clone)]
pub struct FloatingText {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub color: [u8; 3],
    pub life: f32,
}

#[derive(Debug, Default)]
pub struct VfxState {
    pub particles: Vec<Particle>,
    pub floating_texts: Vec<FloatingText>,
    pub screen_shake: f32,
}

impl VfxState {
    pub fn step(&mut self, dt: f32) {
        self.screen_shake = (self.screen_shake - dt * 24.0).max(0.0);

        for pt in &mut self.particles {
            pt.x += pt.vx * dt;
            pt.y += pt.vy * dt;
            pt.vx *= 0.96;
            pt.vy *= 0.96;
            pt.life -= dt;
        }
        self.particles.retain(|pt| pt.life > 0.0);

        for ft in &mut self.floating_texts {
            ft.y -= 28.0 * dt;
            ft.life -= dt;
        }
        self.floating_texts.retain(|ft| ft.life > 0.0);
    }

    pub fn spawn_burst(
        &mut self,
        x: f32,
        y: f32,
        color: [u8; 3],
        count: usize,
        speed: f32,
        rng: &mut impl Rng,
    ) {
        for _ in 0..count {
            let a = rng.random_range(0.0..std::f32::consts::TAU);
            let s = rng.random_range(speed * 0.25..speed);
            let life = rng.random_range(0.35..0.95);
            self.particles.push(Particle {
                x,
                y,
                vx: a.cos() * s,
                vy: a.sin() * s,
                life,
                max_life: life,
                size: rng.random_range(2.5..6.5),
                color,
            });
        }
    }

    pub fn add_float_text(&mut self, x: f32, y: f32, text: impl Into<String>, color: [u8; 3]) {
        self.floating_texts.push(FloatingText {
            x,
            y,
            text: text.into(),
            color,
            life: 1.8,
        });
    }

    pub fn add_shake(&mut self, amount: f32) {
        self.screen_shake = self.screen_shake.max(amount);
    }
}
