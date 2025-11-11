# 🎮 Bounce Tales ARCADIA - Quick Start Guide

## What You're Building

A **Bounce Tales-style game** for **Nokia 3310** with:
- ♾️ Infinite procedurally generated worlds
- 🎯 Exploration-based gameplay (world generates as you explore)
- 🧠 AI-powered generation (ARCADIA designs it, Nokia runs it)
- 💾 Runs on 16MB device with <2KB RAM usage!

## The Magic Formula

```
ARCADIA (Your Computer)        Nokia 3310
      ↓                              ↓
  Design & Test      →→→       Lightweight Runtime
  Full Graphics                 Fixed-Point Math
  AI Generation                 Seed-Based Gen
  Rule Tuning                   <100KB JAR
```

## Step-by-Step Guide

### 1️⃣ Run the ARCADIA Prototype

```bash
cd examples/bounce-tales-nokia
cargo run
```

**What you'll see:**
- ASCII visualization of generated chunks
- Statistics about generation quality
- Java code export for Nokia
- Determinism verification

**Output example:**
```
=== Chunk (0, 0) ===
   ███
 █████ █
███*███ ██
██████████
 █████████

=== Generation Statistics ===
Solid: 6127 (61.3%)
Gems: 312 (3.1%)
Spikes: 98 (1.0%)
```

### 2️⃣ Tune Generation Parameters

**Edit `src/main.rs`:**

```rust
let rules = GenerationRules {
    density: 0.6,      // ← Try 0.5 for more open space
    smoothness: 0.7,   // ← Try 0.9 for smoother terrain
    verticality: 0.5,  // ← Try 0.8 for more vertical gameplay
    gem_rate: 0.05,    // ← Try 0.10 for more gems
    spike_rate: 0.02,  // ← Try 0.05 for more challenge
    noise_scale: 0.1,
    noise_octaves: 3,
};
```

**Run again to see changes:**
```bash
cargo run
```

### 3️⃣ Export to Java (for Nokia)

```bash
cargo run > nokia_rules.txt
```

This generates Java constants:
```java
public class ChunkGenRules {
    public static final float DENSITY = 0.600f;
    public static final float SMOOTHNESS = 0.700f;
    public static final float GEM_RATE = 0.050f;
    // ... copy to J2ME project
}
```

### 4️⃣ Try Different Seeds

**Change the seed in `src/main.rs`:**
```rust
let seed = 12345;  // ← Try different numbers!
```

Each seed = completely different world!
- Seed 42: Cave-like with lots of platforms
- Seed 9999: Open with vertical shafts
- Seed 31337: Dense maze-like structure

### 5️⃣ Validate Quality

The prototype automatically tests 100 chunks:
```
✅ Check: Solid % is 60-70% (good balance)
✅ Check: Gems appear in ~3-5% of tiles
✅ Check: Always has playable paths
✅ Check: Deterministic (same seed = same world)
```

## Understanding the Output

### ASCII Visualization
```
Symbol  Meaning
──────────────────
  ·     Empty space (you can move here)
  █     Solid block (platform/wall)
  *     Gem (collectible)
  ^     Spike (hazard)
```

### Statistics
```
Solid: 61.3%  → Good! (50-70% is ideal)
Gems: 3.1%    → Good! (3-5% is ideal)
Spikes: 1.0%  → Good! (0.5-2% is ideal)
```

### Java Export
```java
// This goes into your J2ME project
public static final float DENSITY = 0.600f;
// Nokia uses these exact values!
```

## What's Happening Under the Hood

### ARCADIA Phase (Design)
```rust
1. Create world generator with seed
2. Use Perlin noise for organic terrain
3. Apply density threshold (solid vs empty)
4. Add collectibles probabilistically
5. Ensure always playable (path finding)
6. Visualize and validate
7. Export rules to Java
```

### J2ME Phase (Runtime on Nokia)
```java
1. Load exported rules (constants)
2. Player starts at (0, 0)
3. Generate 3×3 chunks around player
4. Player moves → unload old, load new chunks
5. Same chunk coordinates → same terrain (deterministic!)
6. Only 9 chunks in RAM at once (~2KB)
```

## Testing Different Scenarios

### Scenario 1: Cave Explorer
```rust
let rules = GenerationRules {
    density: 0.7,      // Dense
    smoothness: 0.8,   // Organic
    verticality: 0.4,  // Horizontal emphasis
    gem_rate: 0.06,
    ..Default::default()
};
```

### Scenario 2: Sky Platformer
```rust
let rules = GenerationRules {
    density: 0.4,      // Sparse
    smoothness: 0.6,   // Some variation
    verticality: 0.8,  // Vertical emphasis
    gem_rate: 0.08,    // More collectibles
    ..Default::default()
};
```

### Scenario 3: Challenging Maze
```rust
let rules = GenerationRules {
    density: 0.65,     // Moderate
    smoothness: 0.5,   // Irregular
    verticality: 0.6,  // Mixed
    spike_rate: 0.05,  // More hazards!
    ..Default::default()
};
```

## Common Questions

### Q: How does it fit in 16MB?
**A:** The world doesn't exist in memory! We generate it on-demand from a seed.
- World data: <2KB (only 9 chunks loaded)
- Code: <100KB
- Graphics: <10KB

### Q: Is it really infinite?
**A:** Yes! The seed can generate billions of unique chunks.
- 32-bit coordinates = 4 billion × 4 billion chunks
- Each chunk = 10×10 tiles
- Total: ~160 quintillion tiles!

### Q: Can I share worlds with friends?
**A:** Yes! Share the seed number.
- "Try seed 12345!"
- Same seed = identical world
- Perfect for speedrun competitions

### Q: Will it run smoothly on Nokia 3310?
**A:** Yes, if optimized properly:
- Fixed-point math (no floating point)
- Chunk caching (don't regenerate)
- Bit-packed tiles (4 tiles per byte)
- Target: 30 FPS minimum

## Next Steps

### For Development
1. ✅ Run prototype (you're here!)
2. ⏭️ Tune rules until it feels great
3. ⏭️ Learn J2ME development
4. ⏭️ Port to Java ME
5. ⏭️ Test on Nokia emulator
6. ⏭️ Deploy to real device

### For Learning
- Read [Technical Approach](TECHNICAL_APPROACH.md) for deep dive
- Study `src/main.rs` to understand generation
- Experiment with different seeds
- Try modifying the noise algorithm

### For Deployment
- Set up J2ME development environment
- Copy generated Java constants
- Implement fixed-point physics
- Create sprite graphics (2-bit color)
- Build .jar file for sideloading

## Resources

### Documentation
- 📖 [Project Design](PROJECT_DESIGN.md) - Full vision & architecture
- 🔧 [Technical Approach](TECHNICAL_APPROACH.md) - Implementation details
- 🚀 [ARCADIA Docs](../../README.md) - Main framework docs

### Tools Needed
- **For ARCADIA**: Rust 1.75+
- **For Nokia**: J2ME SDK, Java 8
- **Optional**: Nokia 3310 emulator

### Community
- Discord: [ARCADIA Community](#)
- GitHub: [Issues & Discussions](#)
- Examples: Check `examples/` directory

## Pro Tips

### 🎯 Tuning for Fun
- **Too hard?** Lower `density`, increase `gem_rate`
- **Too easy?** Increase `spike_rate`, lower `gem_rate`
- **Boring?** Adjust `noise_scale` for different feature sizes
- **Too random?** Increase `smoothness` for coherent terrain

### ⚡ Performance Tips
- Lower `noise_octaves` (3 is good, 1 is faster)
- Simple noise functions for J2ME (pre-calculated tables)
- Chunk generation cache (don't regenerate same chunk)
- Bit-pack tiles (2 bits per tile = 4× memory savings)

### 🐛 Debugging
- Print chunks to console: `chunk.print_ascii()`
- Test determinism: Generate same chunk twice
- Validate stats: Run `test_generation(1000)`
- Check Java output: Compare constants to Rust values

## Success Checklist

Before moving to J2ME port:
- [ ] Prototype compiles and runs
- [ ] Chunks look interesting and varied
- [ ] Statistics show good balance (50-70% solid)
- [ ] Same seed produces same chunks (deterministic)
- [ ] Playability guaranteed (always paths)
- [ ] Java export contains correct constants
- [ ] Tested multiple seeds (variety)
- [ ] Generation quality validated (100+ chunks)

---

**Ready to build the most advanced game for a retro device? Let's go! 🚀**

*Questions? Check the [Technical Approach](TECHNICAL_APPROACH.md) or open an issue on GitHub.*
