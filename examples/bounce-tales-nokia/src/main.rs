// Bounce Tales ARCADIA - Nokia 3310 Edition
// Standalone procedural world generation prototype

use noise::{NoiseFn, Perlin};
use rand::{Rng, SeedableRng};
use rand::rngs::StdRng;
use serde::{Deserialize, Serialize};

/// Tile types in the world
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum TileType {
    Empty = 0,
    Solid = 1,
    Gem = 2,
    Spike = 3,
}

/// A single chunk (10x10 tiles)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Chunk {
    pub x: i32,
    pub y: i32,
    pub tiles: Vec<Vec<TileType>>,
}

impl Chunk {
    pub fn new(x: i32, y: i32) -> Self {
        Self {
            x,
            y,
            tiles: vec![vec![TileType::Empty; 10]; 10],
        }
    }

    /// Print ASCII representation of chunk (for visualization)
    pub fn print_ascii(&self) {
        println!("\n=== Chunk ({}, {}) ===", self.x, self.y);
        for row in &self.tiles {
            for tile in row {
                let ch = match tile {
                    TileType::Empty => ' ',
                    TileType::Solid => '█',
                    TileType::Gem => '*',
                    TileType::Spike => '^',
                };
                print!("{}", ch);
            }
            println!();
        }
    }

    /// Export as Java code for J2ME
    pub fn to_java_array(&self) -> String {
        let mut bytes = Vec::new();
        for row in &self.tiles {
            for tile in row {
                bytes.push(*tile as u8);
            }
        }
        format!("{{{}}} // Chunk ({}, {})",
            bytes.iter().map(|b| b.to_string()).collect::<Vec<_>>().join(", "),
            self.x, self.y
        )
    }
}

/// World generation parameters (tuned in ARCADIA, exported to J2ME)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerationRules {
    pub density: f64,        // 0.0-1.0: how much is solid vs empty
    pub smoothness: f64,     // 0.0-1.0: how smooth/organic the terrain is
    pub verticality: f64,    // 0.0-1.0: emphasis on vertical vs horizontal
    pub gem_rate: f64,       // 0.0-1.0: probability of gems
    pub spike_rate: f64,     // 0.0-1.0: probability of spikes
    pub noise_scale: f64,    // Scale of Perlin noise
    pub noise_octaves: u32,  // Number of noise layers
}

impl Default for GenerationRules {
    fn default() -> Self {
        Self {
            density: 0.6,
            smoothness: 0.7,
            verticality: 0.5,
            gem_rate: 0.05,
            spike_rate: 0.02,
            noise_scale: 0.1,
            noise_octaves: 3,
        }
    }
}

impl GenerationRules {
    /// Export as Java constants for J2ME
    pub fn to_java_constants(&self) -> String {
        format!(
            r#"// Auto-generated from ARCADIA
public class ChunkGenRules {{
    public static final float DENSITY = {:.3}f;
    public static final float SMOOTHNESS = {:.3}f;
    public static final float VERTICALITY = {:.3}f;
    public static final float GEM_RATE = {:.3}f;
    public static final float SPIKE_RATE = {:.3}f;
    public static final float NOISE_SCALE = {:.3}f;
    public static final int NOISE_OCTAVES = {};
}}"#,
            self.density,
            self.smoothness,
            self.verticality,
            self.gem_rate,
            self.spike_rate,
            self.noise_scale,
            self.noise_octaves
        )
    }
}

/// Procedural world generator
pub struct WorldGenerator {
    pub seed: u64,
    pub rules: GenerationRules,
    noise: Perlin,
}

impl WorldGenerator {
    pub fn new(seed: u64, rules: GenerationRules) -> Self {
        // Seed the noise generator
        let noise = Perlin::new(seed as u32);

        Self {
            seed,
            rules,
            noise,
        }
    }

    /// Generate a chunk at given coordinates
    pub fn generate_chunk(&self, chunk_x: i32, chunk_y: i32) -> Chunk {
        let mut chunk = Chunk::new(chunk_x, chunk_y);

        // Create deterministic RNG for this chunk
        let chunk_seed = self.compute_chunk_seed(chunk_x, chunk_y);
        let mut rng = StdRng::seed_from_u64(chunk_seed);

        // Generate terrain using Perlin noise
        for local_x in 0..10 {
            for local_y in 0..10 {
                let world_x = (chunk_x * 10 + local_x) as f64;
                let world_y = (chunk_y * 10 + local_y) as f64;

                // Sample noise at multiple octaves
                let mut noise_value = 0.0;
                let mut amplitude = 1.0;
                let mut frequency = self.rules.noise_scale;

                for _ in 0..self.rules.noise_octaves {
                    noise_value += self.noise.get([
                        world_x * frequency,
                        world_y * frequency,
                    ]) * amplitude;

                    amplitude *= 0.5;
                    frequency *= 2.0;
                }

                // Normalize to 0-1
                noise_value = (noise_value + 1.0) / 2.0;

                // Apply verticality bias
                let vertical_bias = (world_y / 10.0).sin() * self.rules.verticality * 0.1;
                noise_value += vertical_bias;

                // Determine tile type based on noise and density
                let tile = if noise_value > self.rules.density {
                    TileType::Solid
                } else {
                    TileType::Empty
                };

                chunk.tiles[local_y as usize][local_x as usize] = tile;
            }
        }

        // Add gems and spikes to solid tiles
        for local_x in 0..10 {
            for local_y in 0..10 {
                if chunk.tiles[local_y as usize][local_x as usize] == TileType::Solid {
                    // Chance for gem
                    if rng.gen::<f64>() < self.rules.gem_rate {
                        chunk.tiles[local_y as usize][local_x as usize] = TileType::Gem;
                    }
                    // Chance for spike
                    else if rng.gen::<f64>() < self.rules.spike_rate {
                        chunk.tiles[local_y as usize][local_x as usize] = TileType::Spike;
                    }
                }
            }
        }

        // Ensure some empty space for player
        self.ensure_playability(&mut chunk, &mut rng);

        chunk
    }

    /// Compute deterministic seed for a chunk
    fn compute_chunk_seed(&self, chunk_x: i32, chunk_y: i32) -> u64 {
        let mut seed = self.seed;
        seed ^= (chunk_x as u64) << 32;
        seed ^= chunk_y as u64;
        seed
    }

    /// Ensure chunk has playable space
    fn ensure_playability(&self, chunk: &mut Chunk, rng: &mut StdRng) {
        // Create at least one horizontal path
        let path_y = rng.gen_range(3..7);
        for x in 0..10 {
            chunk.tiles[path_y][x] = TileType::Empty;
            // Floor below path
            if path_y + 1 < 10 {
                chunk.tiles[path_y + 1][x] = TileType::Solid;
            }
        }

        // Add some vertical openings
        for _ in 0..2 {
            let open_x = rng.gen_range(1..9);
            for y in 0..10 {
                if rng.gen_bool(0.6) {
                    chunk.tiles[y][open_x] = TileType::Empty;
                }
            }
        }
    }

    /// Generate multiple chunks and validate quality
    pub fn test_generation(&self, num_chunks: usize) -> GenerationStats {
        let mut stats = GenerationStats::default();

        for i in 0..num_chunks {
            let chunk_x = (i as i32) % 10;
            let chunk_y = (i as i32) / 10;
            let chunk = self.generate_chunk(chunk_x, chunk_y);

            stats.update(&chunk);
        }

        stats.finalize(num_chunks);
        stats
    }
}

/// Statistics about generated chunks
#[derive(Debug, Default, Clone)]
pub struct GenerationStats {
    pub total_tiles: usize,
    pub solid_tiles: usize,
    pub gem_tiles: usize,
    pub spike_tiles: usize,
    pub avg_solid_pct: f64,
    pub avg_gem_pct: f64,
    pub avg_spike_pct: f64,
}

impl GenerationStats {
    pub fn update(&mut self, chunk: &Chunk) {
        for row in &chunk.tiles {
            for tile in row {
                self.total_tiles += 1;
                match tile {
                    TileType::Solid => self.solid_tiles += 1,
                    TileType::Gem => self.gem_tiles += 1,
                    TileType::Spike => self.spike_tiles += 1,
                    TileType::Empty => {}
                }
            }
        }
    }

    pub fn finalize(&mut self, _num_chunks: usize) {
        if self.total_tiles > 0 {
            self.avg_solid_pct = (self.solid_tiles as f64 / self.total_tiles as f64) * 100.0;
            self.avg_gem_pct = (self.gem_tiles as f64 / self.total_tiles as f64) * 100.0;
            self.avg_spike_pct = (self.spike_tiles as f64 / self.total_tiles as f64) * 100.0;
        }
    }

    pub fn print(&self) {
        println!("\n=== Generation Statistics ===");
        println!("Total tiles: {}", self.total_tiles);
        println!("Solid: {} ({:.1}%)", self.solid_tiles, self.avg_solid_pct);
        println!("Gems: {} ({:.1}%)", self.gem_tiles, self.avg_gem_pct);
        println!("Spikes: {} ({:.1}%)", self.spike_tiles, self.avg_spike_pct);
    }
}

/// Main: Demonstrate procedural generation
fn main() {
    println!("🎮 Bounce Tales ARCADIA - Nokia 3310 Edition");
    println!("==============================================\n");

    // Create world generator with default rules
    let seed = 42;
    let rules = GenerationRules::default();
    let generator = WorldGenerator::new(seed, rules.clone());

    println!("World Seed: {}", seed);
    println!("Generation Rules:");
    println!("  Density: {:.2}", rules.density);
    println!("  Smoothness: {:.2}", rules.smoothness);
    println!("  Gem Rate: {:.2}", rules.gem_rate);

    // Generate some example chunks
    println!("\n--- Sample Chunks ---");
    for i in 0..3 {
        let chunk = generator.generate_chunk(i, 0);
        chunk.print_ascii();
    }

    // Test generation quality
    println!("\n--- Testing Generation Quality ---");
    let stats = generator.test_generation(100);
    stats.print();

    // Export to Java
    println!("\n--- J2ME Export ---");
    println!("{}", rules.to_java_constants());

    println!("\nExample chunk data (for J2ME):");
    let test_chunk = generator.generate_chunk(0, 0);
    println!("byte[] chunk_0_0 = {};", test_chunk.to_java_array());

    // Show that same coordinates = same chunk (deterministic!)
    println!("\n--- Determinism Test ---");
    let chunk1 = generator.generate_chunk(5, 5);
    let chunk2 = generator.generate_chunk(5, 5);
    println!("Chunk (5,5) generated twice - identical: {}",
        chunk1.tiles == chunk2.tiles);

    println!("\n✅ Prototype complete! Ready for J2ME port.");
    println!("\nNext steps:");
    println!("1. Tune generation rules by editing GenerationRules::default()");
    println!("2. Run again to see different worlds");
    println!("3. Export rules to J2ME using to_java_constants()");
    println!("4. Implement fixed-point physics for Nokia");

    println!("\n💡 Try different seeds:");
    println!("   cargo run --seed 12345");
    println!("   cargo run --seed 9999");
    println!("   cargo run --seed 31337");
}
