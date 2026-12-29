# Quickening brand guide

Quickening is a room in **the estate**, the shared visual theme across [vixygrey](https://github.com/vixygrey)'s repositories.
Each project has its own glyph, room, and motif.
All of them share one palette, one type system, and one voice, set in the estate's [master guide](https://github.com/vixygrey/muniment/blob/main/.assets/BRAND.md).

## Identity

| | |
| --- | --- |
| **Name** | Quickening |
| **Room** | *the nursery* |
| **Glyph** | 🌱 |
| **Hook** | Every room on the estate begins as a seedling. |

**Motif.** A single seedling in a clay pot on a nursery windowsill, under a crescent moon, with one petal resting on the sill.

**Why.** The nursery is where every room on the estate starts out. "Quickening" is an old word for the first stirring of new life, which is what the tool gives a project.

## Assets

The artwork lives in `.assets/`.
[Gildframe](https://github.com/vixygrey/gildframe) draws it with `gildframe frame --motif quickening`.

| File | Size | Use |
| --- | --- | --- |
| `quickening-masthead.png` | 2400×600 (4:1, 2× density) | Top of the README |
| `quickening-social-preview.png` | 1280×640 (2:1) | Repository settings, social preview |
| `quickening-masthead.svg`, `quickening-social-preview.svg` | Sources | What `frame` draws |

Redraw them, from the repository's root, with:

```sh
gildframe frame --motif quickening --name Quickening --room "the nursery" --tagline "Every room on the estate begins as a seedling." > .assets/quickening-masthead.svg
gildframe frame --motif quickening --name Quickening --room "the nursery" --tagline "Every room on the estate begins as a seedling." --png > .assets/quickening-masthead.png
gildframe frame --size social --motif quickening --name Quickening --room "the nursery" --tagline "Every room on the estate begins as a seedling." > .assets/quickening-social-preview.svg
gildframe frame --size social --motif quickening --name Quickening --room "the nursery" --tagline "Every room on the estate begins as a seedling." --png > .assets/quickening-social-preview.png
```

The palette, typography, and layout rules live only in the master guide.
Don't copy them here, so they can't drift.

## Voice

- The GitHub description starts with 🌱, then a short gothic hook, then a plain sentence saying what quickening actually is.
- Keep it dry and witty rather than edgy.
- Never let the theme hide technical facts, and follow the master guide's [Theme rules](https://github.com/vixygrey/muniment/blob/main/.assets/BRAND.md#theme-rules).
