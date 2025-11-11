# Bounce Tales ARCADIA - Technical Deep Dive

## The Magic: How It Works

### Problem: 16MB Device, Infinite World
**Solution**: Never store the world - **generate it on-demand from a seed!**

## Seed-Based Procedural Generation

### The Concept
```
World Seed: 42
           ↓
Chunk (0,0) = hash(42 XOR 0) → generates specific terrain
Chunk (1,0) = hash(42 XOR 1) → generates different terrain
Chunk (0,1) = hash(42 XOR 256) → generates another terrain
```

**Key Insight**: Same seed + same coordinates = **always same chunk**
- You can "throw away" chunks and regenerate them later
- Only keep 9 chunks in memory (3×3 around player)
- Infinite world with <2KB memory!

## Memory Budget Breakdown

### Nokia 3310 Available Memory: ~1MB

```
Component                    Size        Notes
─────────────────────────────────────────────────────────────
Game Code (JAR)              80KB       Compressed bytecode
Sprites & Graphics           5KB        2-bit color, packed
Sound Effects                3KB        Nokia MIDI format

RUNTIME MEMORY:
─────────────────────────────────────────────────────────────
World Data (9 chunks)        1.4KB      900 tiles × 1 byte
                                        + item arrays
Ball State                   32 bytes   Position, velocity, state
Camera State                 16 bytes   Position, bounds
Particle Effects             512 bytes  32 particles × 16 bytes
Score & UI                   256 bytes  Text, numbers
RNG State                    12 bytes   Seed + state
─────────────────────────────────────────────────────────────
TOTAL RUNTIME                ~2.2KB     Fits easily!
```

**We use <0.3% of available RAM!**

## Procedural Generation Pipeline

### ARCADIA Design Phase (Your Computer)

```rust
// 1. Define world generation DNA
let dna = CodeDNA {
    theme: "cave_exploration",
    systems: {
        terrain: {
            density: 0.6,      // 60% solid
            smoothness: 0.7,   // Organic shapes
            verticality: 0.5,  // Balance horizontal/vertical
        },
        items: {
            gem_rate: 0.05,    // 5% of tiles have gems
        }
    }
};

// 2. Generate and visualize thousands of chunks
for test_seed in 0..1000 {
    let world = WorldGenerator::new(dna, test_seed);
    for chunk_pos in test_area {
        let chunk = world.generate(chunk_pos);
        validate_playability(chunk);  // Is it fun?
        visualize(chunk);              // Show it
    }
}

// 3. Tune parameters until it feels great
// 4. Export rules as simple math
export_to_java(dna);  // → ChunkGenerator.java
```

### J2ME Runtime (Nokia 3310)

```java
// Lightweight implementation of ARCADIA's rules
class ChunkGenerator {
    // Copy of ARCADIA-tuned parameters
    static final float DENSITY = 0.6f;
    static final float SMOOTHNESS = 0.7f;
    static final float GEM_RATE = 0.05f;

    int worldSeed;

    byte[] generateChunk(int chunkX, int chunkY) {
        // Deterministic seed for THIS chunk
        long seed = worldSeed;
        seed ^= ((long)chunkX << 32);
        seed ^= (long)chunkY;

        byte[] tiles = new byte[100];  // 10×10 tiles

        // Generate using ARCADIA's proven algorithm
        for (int i = 0; i < 100; i++) {
            int x = i % 10;
            int y = i / 10;

            // Perlin-like noise (simplified)
            int worldX = chunkX * 10 + x;
            int worldY = chunkY * 10 + y;
            int noise = perlin2D(worldX, worldY, seed);

            // Apply ARCADIA's density threshold
            if (noise > (int)(DENSITY * 255)) {
                tiles[i] = TILE_SOLID;
            } else {
                tiles[i] = TILE_EMPTY;
            }
        }

        // Add gems based on ARCADIA's rate
        addGems(tiles, seed);

        return tiles;
    }
}
```

## Exploration-Based Loading

### The Player's Perspective
```
Player starts at (0, 0)
│
├─ Load chunks: (-1,-1) to (1,1) = 9 chunks
│
Player moves right to chunk boundary
│
├─ Unload chunks: x=-1 column (3 chunks)
├─ Load chunks: x=2 column (3 chunks)
│
Still only 9 chunks in memory!
```

### Smart Loading Strategy
```java
class ChunkManager {
    Chunk[][] activeChunks = new Chunk[3][3];  // 3×3 grid
    int centerChunkX, centerChunkY;

    void updateForPlayerPosition(int playerX, int playerY) {
        int newCenterX = playerX / CHUNK_SIZE;
        int newCenterY = playerY / CHUNK_SIZE;

        if (newCenterX != centerChunkX || newCenterY != centerChunkY) {
            // Player moved to new chunk!
            // Shift the 3×3 grid
            shiftChunks(newCenterX - centerChunkX,
                       newCenterY - centerChunkY);

            centerChunkX = newCenterX;
            centerChunkY = newCenterY;
        }
    }

    void shiftChunks(int dx, int dy) {
        // Sliding window: keep what's still visible,
        // regenerate what's new
        if (dx == 1) {
            // Moved right: unload left column, load right column
            for (int y = 0; y < 3; y++) {
                activeChunks[0][y] = activeChunks[1][y];
                activeChunks[1][y] = activeChunks[2][y];
                activeChunks[2][y] = generator.generate(
                    centerChunkX + 1, centerChunkY + y - 1
                );
            }
        }
        // Similar for other directions...
    }
}
```

## Physics System (Fixed-Point Math)

### Why Fixed-Point?
Nokia 3310 has **no floating-point unit** - float math is SLOW!

### Fixed-Point Format: 16.16
```
int32_t value = integer_part << 16 | fractional_part

Example: 3.5
= 3 << 16 | (0.5 * 65536)
= 196608 | 32768
= 229376

Math operations:
  Add/Sub: normal (a + b)
  Multiply: (a * b) >> 16
  Divide: (a << 16) / b
```

### Ball Physics Implementation

```java
class Ball {
    // Fixed-point 16.16 format
    int posX, posY;      // Position (16.16)
    int velX, velY;      // Velocity (16.16)

    static final int GRAVITY = 642;      // 0.0098 * 65536
    static final int BOUNCE = 58982;     // 0.9 * 65536
    static final int FRICTION = 62259;   // 0.95 * 65536
    static final int ONE = 65536;        // 1.0 in 16.16

    void update() {
        // Apply gravity
        velY += GRAVITY;

        // Apply velocity
        posX += velX;
        posY += velY;

        // Check collision with ground
        if (isOnGround()) {
            // Bounce (fixed-point multiply)
            velY = -(velY * BOUNCE >> 16);

            // Friction on ground
            velX = (velX * FRICTION >> 16);

            // Stop if moving too slowly
            if (abs(velY) < 100) {  // Threshold
                velY = 0;
            }
        }

        // Cap maximum velocity
        if (abs(velX) > MAX_VEL) {
            velX = (velX < 0) ? -MAX_VEL : MAX_VEL;
        }
    }

    // Convert to screen pixels
    int getScreenX() {
        return posX >> 16;  // Remove fractional part
    }
}
```

## Rendering Pipeline

### Nokia 3310 Display: 240×320 pixels

```java
class Renderer {
    Graphics g;  // J2ME Graphics
    Camera camera;

    void render() {
        // Clear screen
        g.setColor(0xC7F0D8);  // Light green background
        g.fillRect(0, 0, 240, 320);

        // Render world (only visible chunks)
        renderWorld();

        // Render ball (always centered)
        renderBall();

        // Render UI
        renderScore();
    }

    void renderWorld() {
        int camX = camera.x >> 16;
        int camY = camera.y >> 16;

        // Calculate visible tile range
        int startTileX = camX / TILE_SIZE - 1;
        int endTileX = (camX + 240) / TILE_SIZE + 1;
        int startTileY = camY / TILE_SIZE - 1;
        int endTileY = (camY + 320) / TILE_SIZE + 1;

        // Only render visible tiles
        for (int tileX = startTileX; tileX <= endTileX; tileX++) {
            for (int tileY = startTileY; tileY <= endTileY; tileY++) {
                byte tile = getTileAt(tileX, tileY);
                if (tile != TILE_EMPTY) {
                    int screenX = tileX * TILE_SIZE - camX;
                    int screenY = tileY * TILE_SIZE - camY;
                    drawTile(tile, screenX, screenY);
                }
            }
        }
    }

    void drawTile(byte type, int x, int y) {
        // Ultra-simple rendering (or sprite lookup)
        g.setColor(getTileColor(type));
        g.fillRect(x, y, TILE_SIZE, TILE_SIZE);
    }
}
```

## ARCADIA → J2ME Workflow

### Step-by-Step Process

#### 1. Design in ARCADIA (Rust)
```bash
cd arcadia-prototype
cargo run --example bounce-visualizer
```
- See generation in real-time
- Tune parameters interactively
- Test with different seeds
- Validate playability

#### 2. Export Generation Rules
```rust
// In ARCADIA
let rules = world_generator.export_rules();
rules.to_java_code("../j2me-runtime/src/ChunkGen.java");
rules.to_json("generation_rules.json");
```

Output:
```java
// Auto-generated from ARCADIA
public class ChunkGen {
    // Tuned in ARCADIA, proven fun!
    static final float DENSITY = 0.617f;
    static final float SMOOTHNESS = 0.724f;
    // ... more parameters
}
```

#### 3. Implement J2ME Runtime
```bash
cd j2me-runtime
# Copy generated ChunkGen.java
# Implement game loop
# Test in emulator
ant build
```

#### 4. Deploy to Nokia
```bash
# Copy BounceTales.jar to phone
# Install and play!
```

## Performance Optimization Tricks

### 1. Chunk Generation Cache
```java
// Don't regenerate same chunk multiple times
class ChunkCache {
    Chunk[] cache = new Chunk[9];
    long[] seeds = new long[9];

    Chunk get(int chunkX, int chunkY) {
        long seed = computeSeed(chunkX, chunkY);
        for (int i = 0; i < 9; i++) {
            if (seeds[i] == seed) {
                return cache[i];  // Cache hit!
            }
        }
        // Cache miss, generate
        return generate(chunkX, chunkY);
    }
}
```

### 2. Tile Bit-Packing
```java
// Instead of 1 byte per tile (8 bits)
// Use 2 bits per tile (4 tiles per byte)
byte[] tiles = new byte[25];  // 100 tiles / 4 = 25 bytes

byte getTile(int x, int y) {
    int idx = y * 10 + x;
    int byteIdx = idx / 4;
    int bitIdx = (idx % 4) * 2;
    return (tiles[byteIdx] >> bitIdx) & 0x3;
}
```
**Saves 75% memory!** 900 bytes → 225 bytes

### 3. Sprite Sharing
```java
// Don't store separate images for each tile type
// Use 1 sprite sheet with regions
Image spriteSheet = Image.createImage("/sprites.png");
drawRegion(spriteSheet, tileX*24, tileY*24, 24, 24, x, y);
```

## Gameplay Loop

```java
class GameLoop implements Runnable {
    Ball ball;
    ChunkManager chunks;
    Renderer renderer;

    public void run() {
        while (running) {
            long frameStart = System.currentTimeMillis();

            // 1. Input
            handleInput();

            // 2. Update
            ball.update();
            chunks.updateForPosition(ball.posX, ball.posY);
            camera.followBall(ball);
            checkCollisions();
            updateScore();

            // 3. Render
            renderer.render();

            // 4. Frame timing (target 30 FPS)
            long frameTime = System.currentTimeMillis() - frameStart;
            if (frameTime < 33) {
                Thread.sleep(33 - frameTime);
            }
        }
    }
}
```

## What Makes This Special

### 1. **Infinite Exploration**
- World never ends
- Always something new to discover
- Every seed is a new adventure

### 2. **Deterministic Generation**
- Share seeds with friends: "Try seed 12345!"
- Speedrun leaderboards per seed
- Reproducible for debugging

### 3. **AI-Designed Gameplay**
- ARCADIA's advanced systems design the fun
- Procedural generation that feels hand-crafted
- Difficulty curves that adapt perfectly

### 4. **Nostalgia Meets Innovation**
- Classic Nokia game aesthetic
- Modern procedural generation tech
- Best of both worlds

## Next Steps

1. **Build ARCADIA Prototype**
   - Implement bounce physics
   - Create chunk generation
   - Visualize and tune

2. **Test Generation Rules**
   - Generate thousands of chunks
   - Ensure always playable
   - Verify no dead ends

3. **Create J2ME Port**
   - Implement fixed-point physics
   - Port generation algorithm
   - Optimize for Nokia

4. **Polish & Deploy**
   - Add sounds
   - Create UI
   - Package for sideloading

---

**Ready to build the most advanced game for a 16MB device? Let's do it! 🚀**
