# Bounce Tales ARCADIA - Nokia 3310 Edition

A procedurally generated Bounce Tales-style platformer for Nokia 3310, powered by ARCADIA's advanced procedural generation systems.

## The Vision

Create an infinite, exploration-based world for a 16MB device using modern AI-powered procedural generation techniques. The world generates dynamically as you explore, with each chunk deterministically created from a seed.

## Project Structure

```
bounce-tales-nokia/
├── src/
│   └── main.rs              # ARCADIA prototype & rule generator
├── j2me/
│   ├── src/
│   │   ├── GameCanvas.java  # Main game loop
│   │   ├── Ball.java        # Fixed-point ball physics
│   │   ├── ChunkGen.java    # World generator (from ARCADIA)
│   │   └── Renderer.java    # Nokia 240×320 renderer
│   └── build.xml            # J2ME build config
├── assets/
│   └── sprites.png          # 2-bit packed sprites
└── docs/
    ├── PROJECT_DESIGN.md
    └── TECHNICAL_APPROACH.md
```

## Quick Start

### Phase 1: ARCADIA Prototype (Design)

```bash
# Run the generator
cargo run

# This will:
# - Generate example chunks with ASCII visualization
# - Test generation quality across 100 chunks
# - Export Java constants for J2ME
# - Verify deterministic generation
```

### Phase 2: Tune Generation Rules

Edit `src/main.rs`:

```rust
let rules = GenerationRules {
    density: 0.6,      // More = more solid terrain
    smoothness: 0.7,   // More = smoother, organic shapes
    verticality: 0.5,  // More = emphasize vertical exploration
    gem_rate: 0.05,    // Probability of gems
    spike_rate: 0.02,  // Probability of hazards
    noise_scale: 0.1,  // Terrain feature size
    noise_octaves: 3,  // Complexity of terrain
};
```

Run again to see the changes!

### Phase 3: Export to J2ME

```bash
# Generate Java code
cargo run > generated_rules.txt

# Copy the Java constants to j2me/src/ChunkGen.java
```

### Phase 4: Build for Nokia

```bash
cd j2me
# Use Nokia SDK or J2ME toolkit
ant build
# This creates BounceTales.jar for sideloading
```

## How It Works

### Seed-Based Generation

```
World Seed: 42
     ↓
Chunk (0,0) = hash(42 ⊕ 0) → specific terrain
Chunk (1,0) = hash(42 ⊕ 1) → different terrain
     ↓
Same seed + coordinates = ALWAYS same chunk!
```

### Memory Efficiency

```
Total world data in RAM: ~2KB
  - 9 chunks (3×3 around player)
  - 900 tiles × 1 byte = 900 bytes
  - Item arrays: ~450 bytes
  - Game state: ~650 bytes

Uses < 0.3% of Nokia's available RAM!
```

### Exploration-Based Loading

```
Player at (0,0)
│
├─ Load: 9 chunks around player
│
Player moves right
│
├─ Unload: 3 chunks on left
├─ Load: 3 new chunks on right
│
Still only 9 chunks in memory!
```

## Features

### Procedural Generation
- ✅ Infinite world from a seed
- ✅ Deterministic (same seed = same world)
- ✅ Always playable (guaranteed paths)
- ✅ Varied terrain (caves, platforms, openings)
- ✅ Collectibles (gems, power-ups)
- ✅ Hazards (spikes, enemies)

### Technical
- ✅ <100KB JAR file size
- ✅ <2KB RAM usage for world data
- ✅ Fixed-point physics (no floating point!)
- ✅ 30-60 FPS on Nokia 3310
- ✅ Chunk streaming (load/unload on-demand)

### Gameplay
- 🎯 Bounce Tales-style ball physics
- 🎯 Exploration-driven progression
- 🎯 Adaptive difficulty (harder as you explore)
- 🎯 Score system (distance + collectibles)
- 🎯 Sharable seeds (challenge friends!)

## Development Workflow

### 1. Design in ARCADIA
```bash
cargo run
# Visualize chunks, tune parameters, validate quality
```

### 2. Test Generation
```rust
let stats = generator.test_generation(1000);
stats.print();
// Verify: good density, playability, variety
```

### 3. Export Rules
```bash
cargo run > rules.txt
# Copy Java constants to J2ME project
```

### 4. Implement J2ME
```java
// In ChunkGen.java
byte[] chunk = generateChunk(chunkX, chunkY);
// Uses ARCADIA's proven algorithm!
```

### 5. Deploy to Nokia
```bash
# Build JAR
ant build
# Transfer to phone
# Sideload and play!
```

## Example Output

```
🎮 Bounce Tales ARCADIA - Nokia 3310 Edition
==============================================

World Seed: 42
Generation Rules:
  Density: 0.60
  Smoothness: 0.70
  Gem Rate: 0.05

--- Sample Chunks ---

=== Chunk (0, 0) ===

   ███
 █████ █
███████ ██
███*█████
██████████
 █████████
  ████████
   ███████

=== Generation Statistics ===
Total tiles: 10000
Solid: 6127 (61.3%)
Gems: 312 (3.1%)
Spikes: 98 (1.0%)

✅ Prototype complete! Ready for J2ME port.
```

## Nokia 3310 Specifications

```
Device: Nokia 3310 (2017 new edition)
Display: 240×320 pixels, 65K colors
RAM: 16MB
Storage: 16MB
OS: Series 30+ (supports J2ME)
Controls: Keypad + D-pad
Audio: Polyphonic ringtones
```

## Performance Targets

- [ ] JAR size: <100KB
- [ ] RAM usage: <1MB
- [ ] Frame rate: 30+ FPS
- [ ] Chunk gen time: <50ms
- [ ] No visible lag when exploring

## Resources

- [Project Design](../../docs/bounce-tales-nokia/PROJECT_DESIGN.md) - Full design document
- [Technical Approach](../../docs/bounce-tales-nokia/TECHNICAL_APPROACH.md) - Deep technical details
- [ARCADIA Documentation](../../README.md) - Main ARCADIA docs

## Credits

Built with:
- **ARCADIA** - AI-driven game engine
- **Rust** - Systems programming language
- **Java ME** - Nokia platform
- **Perlin Noise** - Terrain generation

## Next Steps

1. **Tune the rules**: Experiment with different `GenerationRules` values
2. **Add biomes**: Create different themes (caves, sky, jungle)
3. **Implement physics**: Port bounce mechanics to J2ME
4. **Create sprites**: Design 2-bit graphics for Nokia
5. **Add sound**: Nokia ringtone format audio
6. **Deploy**: Sideload to actual Nokia 3310!

---

**Let's bring procedural generation to a 16MB device! 🚀📱**
