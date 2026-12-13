# PNG interoperability fixtures

`tiny-skia-polygon.png` and `tiny-skia-clip-quad.png` are unchanged independently
authored test images from tiny-skia **0.11.4**, `tests/images/fill/polygon.png`
and `tests/images/fill/clip-quad.png`. They were copied from the already installed
Cargo package cache; no new dependency or image download was performed.
Upstream recorded by the cached package: <https://github.com/RazrFalcon/tiny-skia>.
The original BSD license is preserved as `LICENSE.tiny-skia`.

| File | SHA-256 |
| --- | --- |
| tiny-skia-polygon.png | `7197231e75bcf5935f369d2cba20fa78bfbbd60a2d52ac497fdbdbd3a1e3e3f3` |
| tiny-skia-clip-quad.png | `5565de6b13e9c21959d23ccfec5824844ac8b89840d7692386138d3ae0c1654c` |

Both are 100 × 100 one-bit indexed PNG images with transparency. The native
codec expands their source palettes; Pillow independently checks every RGBA
sample before and after native re-encoding. They are codec evaluation evidence,
not acquisition examples, Character assets, OCR labels or training material.

`scripts/run_control_native_png.py` additionally creates new deterministic pixel
fields in RGBA, RGB, L, LA, 1-bit grayscale and palette formats through the
independent installed Pillow encoder. Rust regression vectors separately cover
all five PNG row filters, bounds, hashes, chunk ordering and corruption.

Normative format reference: [W3C PNG 3, 24 June 2025](https://www.w3.org/TR/2025/REC-png-3-20250624/),
sections 5, 6, 9, 10 and 11. The implemented profile is explicit and bounded:
static noninterlaced images, 1/2/4-bit grayscale/indexed samples or 8-bit samples,
straight alpha, supported metadata preserved, no implicit color conversion.
Unsupported color profiles, animation, interlace and 16-bit samples are refused.
