# Branding assets still needed for SnipeSound

Generated during the SoundCraft → SnipeSound rebrand. The functional icon set is in place
(`SNIPEsound-icon.png` / `SNIPESOUND-WORD.png` masters); these items carry upstream-derived art or
missing derivation steps:

- `assets/app-icon/icon.svg`, `assets/app-icon/hicolor/scalable/apps/com.snipebrowser.snipesound.svg`,
  `docs/brand/snipe-mark.png`, `docs/brand/snipe-logo*.svg` — SVG wrappers embedding the PNG masters.
  Replace with true vector traces when they exist.
- `assets/app-icon/snipesound-nightly*.{png,ico,icns}` — same art as stable; upstream's Nightly
  badge/deeper-field derivation is not reproducible from the raster masters. Re-render when the
  nightly variant art exists.
- `docs/images/` — screenshots still show SoundCraft UI; retake from a SnipeSound build.
- `docs/brand/` — the 8 upstream `artcraft-*` files were removed; `snipe-*` files are wrappers over
  raster masters pending vector originals.
