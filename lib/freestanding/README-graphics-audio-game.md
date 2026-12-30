# Graphics, audio and game loop primitives (NIR-OS-10 prep)

Allocation-free freestanding slices. No device/MMIO access and no
hosted IO: callers present the front buffer and stream PCM samples
to real hardware. Single instance each, plain cells (not atomic):
synchronize externally. Spellings PROPOSED.

## `framebuffer.nirmal` — module ਫਰੇਮਬਫਰ

64x48 double-buffered RGB888 surface (2 x 3072 ਪੂਰਨ੩੨ cells).
Colour pack/unpack (`ਰੰਗਬਣਾਓ/ਰੰਗਲਾਲ/ਰੰਗਹਰਾ/ਰੰਗਨੀਲਾ`), alpha blend
(`ਰੰਗਮਿਲਾਓ`), clear, clipped pixel/rect/Bresenham-line/filled-circle
drawing returning pixels drawn, `ਪੇਸ਼ਕਰੋ()` copies back to front,
mod-1000003 checksums. Invalid colour/geometry returns ਝੂਠ/-1.

## `audio_mixer.nirmal` — module ਆਵਾਜ਼ਮਿਕਸਰ

1024-sample mono PCM16 buffer. Saturating mix at gain percent
0..200 (never wraps), square/triangle/sine16 tone mixing, seeded
deterministic LFSR noise, linear fade-out, peak and approximate
RMS (scaled by 1/256 before squaring so ਪੂਰਨ੩੨ cannot overflow),
checksum. Bad index returns the -40000 sentinel (outside PCM16).

## `game_loop.nirmal` — module ਖੇਡਚੱਕਰ

Fixed-timestep (16 ms) deterministic simulation of one bouncing
entity on the 64x48 field: input bitmask acceleration (1/2/4/8 =
left/right/up/down, velocity clamped -8..8), wall reflection,
score/frame/bounce counters, accumulator with a 5-step
spiral-of-death guard. Logic only — rendering and beeps are the
caller's job, so there is no presentation dependency.

## Sample app

`game_loop_test.nirmal` is the sample: 600 frames of the game,
drawing a 3x3 ball into the framebuffer each frame and mixing a
sine beep into the PCM buffer on every bounce frame, then exact
final-state, framebuffer-checksum and audio peak/RMS checks.

## Tests

`framebuffer_test.nirmal`, `audio_mixer_test.nirmal` and
`game_loop_test.nirmal` each exit 42 only if every exact value
matches (expected values from an independent Python logic mirror).
Compile each test together with the module(s) it imports, the same
way as `percpu_test.nirmal`; the game test imports all three
modules. Compiler proof (pure kit + stage0) is pending — see the
progress entry; no hardware/display/audio-device claim is made.
