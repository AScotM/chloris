// SPDX-License-Identifier: GPL-3.0-only
//! Chloris: a procedural botanical laboratory.
use crossterm::{cursor, event::{self, Event, KeyCode, KeyEventKind}, execute, terminal};
use std::{io::{self, Write}, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};
use std::f64::consts::PI;

type Rgb = (u8, u8, u8);
const PALETTES: [(&str, Rgb, Rgb); 5] = [
    ("emerald", (28, 100, 57), (183, 255, 140)),
    ("moonlight", (48, 77, 128), (216, 235, 255)),
    ("autumn", (125, 53, 22), (255, 203, 100)),
    ("abyss", (12, 86, 100), (95, 255, 221)),
    ("winter", (65, 92, 113), (240, 250, 255)),
];

struct Random(u64);
impl Random {
    fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    let channel = |x: u8, y: u8| (x as f64 + (y as f64 - x as f64) * t) as u8;
    (channel(a.0,b.0), channel(a.1,b.1), channel(a.2,b.2))
}

// Each terminal cell contains a 2 by 4 Braille pixel grid.
#[derive(Clone, Copy, Default)]
struct Cell { dots: u8, light: f64 }
struct Canvas { cols: usize, rows: usize, cells: Vec<Cell> }
impl Canvas {
    fn new(cols: usize, rows: usize) -> Self {
        Self { cols, rows, cells: vec![Cell::default(); cols * rows] }
    }
    fn dot(&mut self, x: f64, y: f64, light: f64) {
        let x = x.round() as i32;
        let y = y.round() as i32;
        if x < 0 || y < 0 || x >= (self.cols * 2) as i32 || y >= (self.rows * 4) as i32 { return; }
        let bits = [[1, 8], [2, 16], [4, 32], [64, 128]];
        let cell = &mut self.cells[y as usize / 4 * self.cols + x as usize / 2];
        cell.dots |= bits[y as usize % 4][x as usize % 2];
        cell.light = cell.light.max(light);
    }
    fn line(&mut self, a: (f64,f64), b: (f64,f64), light: f64) {
        let steps = ((b.0-a.0).abs().max((b.1-a.1).abs()).ceil() as usize).max(1);
        for i in 0..=steps {
            let t = i as f64 / steps as f64;
            self.dot(a.0+(b.0-a.0)*t, a.1+(b.1-a.1)*t, light);
        }
    }
    fn render(&self, out: &mut String, dark: Rgb, bright: Rgb) {
        use std::fmt::Write as _;
        for y in 0..self.rows {
            let _ = write!(out, "\x1b[{};1H", y+3);
            let mut last = None;
            for x in 0..self.cols {
                let c = self.cells[y*self.cols+x];
                if c.dots == 0 { out.push(' '); continue; }
                let color = mix(dark,bright,(c.light*15.0).round()/15.0);
                if last != Some(color) {
                    let _ = write!(out,"\x1b[38;2;{};{};{}m",color.0,color.1,color.2);
                    last = Some(color);
                }
                out.push(char::from_u32(0x2800+c.dots as u32).unwrap_or(' '));
            }
        }
    }
}

struct Branch { parent: Option<usize>, angle: f64, length: f64, depth: u8, phase: f64 }
struct Plant { x: f64, age: f64, lifespan: f64, scale: f64, branches: Vec<Branch> }
impl Plant {
    fn new(rng: &mut Random, x: f64) -> Self {
        let mut plant = Self { x, age: rng.unit()*18.0, lifespan: 55.0+rng.unit()*65.0,
            scale: 0.65+rng.unit()*0.55, branches: Vec::new() };
        plant.branch(rng,None,-PI/2.0,1.0,0);
        plant
    }
    fn branch(&mut self, rng: &mut Random, parent: Option<usize>, angle: f64, length: f64, depth: u8) {
        let index = self.branches.len();
        self.branches.push(Branch { parent, angle, length, depth, phase: rng.unit()*2.0*PI });
        if depth >= 5 { return; }
        for side in [-1.0,1.0] {
            let turn = 0.23+rng.unit()*0.43;
            let shrink = 0.65+rng.unit()*0.13;
            self.branch(rng,Some(index),angle+side*turn,length*shrink,depth+1);
        }
    }
    fn draw(&self, canvas: &mut Canvas, time: f64, nutrient: f64) {
        let w = (canvas.cols*2) as f64;
        let h = (canvas.rows*4) as f64;
        let base = (self.x*w,h-2.0);
        let mut ends = Vec::with_capacity(self.branches.len());
        let fade = ((self.lifespan-self.age)/12.0).clamp(0.0,1.0);
        for branch in &self.branches {
            let start = branch.parent.map(|p| ends[p]).unwrap_or(base);
            let growth = ((self.age-branch.depth as f64*2.0)/7.0).clamp(0.0,1.0);
            let sway = (time*0.65+branch.phase).sin()*0.08*(branch.depth as f64+1.0);
            let angle = branch.angle+sway;
            let length = h*0.29*self.scale*branch.length*growth*(0.75+nutrient*0.25);
            let end = (start.0+angle.cos()*length,start.1+angle.sin()*length);
            ends.push(end);
            if growth <= 0.0 { continue; }
            let light = (0.25+branch.depth as f64*0.09)*fade;
            canvas.line(start,end,light);
            if branch.depth == 5 && growth > 0.8 {
                let glow = (0.75+0.25*(time*1.8+branch.phase).sin())*fade;
                canvas.dot(end.0,end.1,glow);
                if glow > 0.8 { canvas.dot(end.0+1.0,end.1,glow*0.6); }
            }
        }
    }
}

struct Spore { x: f64, y: f64, phase: f64, speed: f64 }
struct Garden { plants: Vec<Plant>, spores: Vec<Spore>, nutrients: Vec<f64>, rng: Random, births: u64, time: f64 }
impl Garden {
    fn new(seed: u64) -> Self {
        let mut rng = Random(seed.max(1));
        let plants = (0..13).map(|i| Plant::new(&mut rng,(i as f64+0.5)/13.0)).collect();
        let spores = (0..110).map(|_| Spore { x:rng.unit(), y:rng.unit(), phase:rng.unit()*2.0*PI, speed:0.012+rng.unit()*0.025 }).collect();
        let nutrients = (0..64).map(|_| 0.4+rng.unit()*0.6).collect();
        Self { plants, spores, nutrients, rng, births:13, time:0.0 }
    }
    fn update(&mut self, dt: f64) {
        self.time += dt;
        // One-dimensional diffusion and slow replenishment in the soil.
        let old = self.nutrients.clone();
        for i in 0..old.len() {
            let left = old[i.saturating_sub(1)];
            let right = old[(i+1).min(old.len()-1)];
            self.nutrients[i] = (old[i]+dt*(0.8*(left+right-2.0*old[i])+0.025*(1.0-old[i]))).clamp(0.0,1.0);
        }
        for plant in &mut self.plants {
            let i = (plant.x*63.0) as usize;
            plant.age += dt*(0.65+0.35*self.nutrients[i]);
            self.nutrients[i] = (self.nutrients[i]-dt*0.009).max(0.0);
            if plant.age >= plant.lifespan {
                *plant = Plant::new(&mut self.rng,plant.x);
                plant.age = 0.0;
                self.births += 1;
            }
        }
        for spore in &mut self.spores {
            spore.y = (spore.y-dt*spore.speed).rem_euclid(1.0);
            spore.x = (spore.x+dt*0.009*(self.time*0.7+spore.phase).sin()).rem_euclid(1.0);
        }
    }
    fn draw(&self, canvas: &mut Canvas) {
        for plant in &self.plants { plant.draw(canvas,self.time,self.nutrients[(plant.x*63.0) as usize]); }
        for spore in &self.spores {
            let light = 0.25+0.45*(self.time*1.4+spore.phase).sin().powi(2);
            canvas.dot(spore.x*(canvas.cols*2-1) as f64,spore.y*(canvas.rows*4-1) as f64,light);
        }
        for x in 0..canvas.cols*2 {
            let nutrient = self.nutrients[x*64/(canvas.cols*2)];
            if nutrient > 0.2 { canvas.dot(x as f64,(canvas.rows*4-1) as f64,nutrient*0.35); }
        }
    }
}

struct Config { seed: u64, fps: u64, palette: usize, seasonal: bool, frames: Option<u64> }
fn config() -> Result<Option<Config>,String> {
    let mut c = Config { seed:SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos() as u64,
        fps:24,palette:0,seasonal:false,frames:None };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => { println!("Chloris 0.1.0\n--seed N --fps 1..60 --palette emerald|moonlight|autumn|abyss|winter\n--seasonal --fullscreen --frames N\nKeys: q/Esc quit, space pause, p palette, r restart, s seasons"); return Ok(None); }
            "--seed" => c.seed = args.next().ok_or("missing seed")?.parse().map_err(|_|"invalid seed")?,
            "--fps" => { c.fps = args.next().ok_or("missing fps")?.parse().map_err(|_|"invalid fps")?; if !(1..=60).contains(&c.fps) { return Err("fps must be 1..60".into()); } }
            "--palette" => { let name = args.next().ok_or("missing palette")?; c.palette = PALETTES.iter().position(|p|p.0==name).ok_or("unknown palette")?; }
            "--seasonal" => c.seasonal = true,
            "--fullscreen" => {}, // The alternate screen is always used.
            "--frames" => c.frames = Some(args.next().ok_or("missing frame count")?.parse().map_err(|_|"invalid frame count")?),
            _ => return Err(format!("unknown argument: {arg}")),
        }
    }
    Ok(Some(c))
}

// Restore terminal state even if rendering returns an error or unwinds.
struct TerminalGuard;
impl TerminalGuard {
    fn enter() -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        let guard = Self;
        execute!(io::stdout(),terminal::EnterAlternateScreen,cursor::Hide,terminal::Clear(terminal::ClearType::All))?;
        Ok(guard)
    }
}
impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = write!(io::stdout(),"\x1b[0m");
        let _ = execute!(io::stdout(),cursor::Show,terminal::LeaveAlternateScreen);
        let _ = terminal::disable_raw_mode();
    }
}
fn run(mut config: Config) -> io::Result<()> {
    let _guard = TerminalGuard::enter()?;
    let mut out = io::stdout().lock();
    let mut garden = Garden::new(config.seed);
    let mut paused = false;
    let mut frame = 0u64;
    let mut previous_size = (0,0);
    let period = Duration::from_secs_f64(1.0/config.fps as f64);
    loop {
        if config.frames.is_some_and(|n|frame>=n) { break; }
        let start = Instant::now();
        let (cols,rows) = terminal::size()?;
        let mut buffer = String::new();
        if previous_size != (cols,rows) { buffer.push_str("\x1b[2J"); previous_size=(cols,rows); }
        if cols >= 32 && rows >= 8 {
            let mut canvas = Canvas::new((cols as usize-1).min(300),(rows as usize-4).min(150));
            if !paused { garden.update(period.as_secs_f64()); }
            garden.draw(&mut canvas);
            let index = if config.seasonal {(config.palette+(garden.time/25.0) as usize)%PALETTES.len()} else {config.palette};
            let (name,dark,bright) = PALETTES[index];
            use std::fmt::Write as _;
            let header = format!("C H L O R I S  /  {}{}",name,if paused {" [paused]"} else {""});
            let _ = write!(buffer,"\x1b[1;1H\x1b[0m\x1b[38;2;{};{};{}m{}\x1b[K",bright.0,bright.1,bright.2,header.chars().take(cols as usize-1).collect::<String>());
            canvas.render(&mut buffer,dark,bright);
            let vitality = garden.nutrients.iter().sum::<f64>()/garden.nutrients.len() as f64*100.0;
            let status = format!("Plants {} | Births {} | Soil {:.0}% | Seed {}",garden.plants.len(),garden.births,vitality,config.seed);
            let _ = write!(buffer,"\x1b[0m\x1b[{};1H{}\x1b[K\x1b[{};1H{}\x1b[K",rows-1,status.chars().take(cols as usize-1).collect::<String>(),rows,"q quit | space pause | p palette | r reset | s seasons".chars().take(cols as usize-1).collect::<String>());
        } else { buffer.push_str("\x1b[1;1HTerminal too small\x1b[K"); }
        out.write_all(buffer.as_bytes())?; out.flush()?;
        frame += 1;
        while event::poll(period.saturating_sub(start.elapsed()))? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press { continue; }
                match key.code {
                    KeyCode::Esc | KeyCode::Char('q') => return Ok(()),
                    KeyCode::Char('c') if key.modifiers.contains(event::KeyModifiers::CONTROL) => return Ok(()),
                    KeyCode::Char(' ') => paused = !paused,
                    KeyCode::Char('p') => { config.palette=(config.palette+1)%PALETTES.len(); config.seasonal=false; },
                    KeyCode::Char('r') => garden=Garden::new(config.seed),
                    KeyCode::Char('s') => config.seasonal=!config.seasonal,
                    _ => {},
                }
            }
            if start.elapsed() >= period { break; }
        }
    }
    Ok(())
}
fn main() {
    match config() {
        Ok(Some(c)) => if let Err(e)=run(c) { eprintln!("chloris: {e}"); std::process::exit(1); },
        Ok(None) => {},
        Err(e) => { eprintln!("chloris: {e}"); std::process::exit(2); }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn braille_bits() { let mut c=Canvas::new(1,1); c.dot(0.0,0.0,0.5); c.dot(1.0,3.0,0.8); assert_eq!(c.cells[0].dots,129); }
    #[test] fn deterministic_seed() { let mut a=Random(42); let mut b=Random(42); assert_eq!(a.unit(),b.unit()); }
    #[test] fn bounded_soil() { let mut g=Garden::new(42); for _ in 0..1000 { g.update(0.05); } assert!(g.nutrients.iter().all(|n|(0.0..=1.0).contains(n))); }
    #[test] fn palette_endpoints() { assert_eq!(mix((0,0,0),(255,255,255),1.0),(255,255,255)); }
}
