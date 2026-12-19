<script lang="ts">
  // Muse'un küp animasyonu (~/Desktop/Kup-Animasyon) — uygulama sürümü.
  type CubeState = "idle" | "thinking" | "working" | "done";
  let { mode = "idle", size = 140 }: { mode?: CubeState; size?: number } = $props();
  const FRAME = 256, COLS = 28;
  const ROWS = { idle: 0, thinking: 1, working: 2, done: 3 };
  const STATES = {
    idle: { frames: 16, ms: 90, loop: true },
    thinking: { frames: 28, ms: 70, loop: true },
    working: { frames: 16, ms: 60, loop: true },
    done: { frames: 20, ms: 70, loop: false },
  };
  let frame = $state(0);
  $effect(() => {
    const s = STATES[mode];
    frame = 0;
    let raf = 0, last = 0, acc = 0;
    const tick = (now: number) => {
      if (last) {
        acc += now - last;
        while (acc >= s.ms) {
          acc -= s.ms;
          if (frame + 1 < s.frames) frame++;
          else if (s.loop) frame = 0;
          else { acc = 0; break; }
        }
      }
      last = now;
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
  });
  
</script>

<div
  class="cube-anim"
  role="img"
  aria-label="Savant-Harness"
  style="width:{size}px;height:{size}px;background-image:url(/cube/spritesheet-transparent.png);background-size:{COLS * size}px {4 * size}px;background-position:{-frame * size}px {-ROWS[mode] * size}px"
></div>

<style>
  .cube-anim { background-repeat: no-repeat; image-rendering: auto; }
</style>
