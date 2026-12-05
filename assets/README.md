# Assets

| File | Size | Used for |
| --- | --- | --- |
| `banner.jpg` | 1280 × 400 | top of both READMEs |
| `social-preview.jpg` | 1280 × 640 | GitHub → Settings → Social preview (must stay under 1 MB) |
| `icon.png` | 512 × 512 | avatar, release pages, anywhere a square is needed |
| `screenshots/*-en.svg`, `*-cs.svg` | 840 × 520 | README screenshots, generated |

The artwork uses the four colours of the interface: black `#0D0C0A`, cream `#E8DFC8`, muted
cream `#A39C8A` and red `#D0342C`, the red only for the REC light. The name is set in
Permanent Marker (Apache License 2.0).

The screenshots are rendered from the real interface by
`cargo test -p melo -- --ignored screenshots`; regenerate them after a change of the look.
