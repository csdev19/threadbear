# 3. Desktop themes are a seed (background and accent per half), not a full palette

Status: accepted, 26 Nov 2026. Not implemented yet; the spec is
[docs/specs/themes.md](../specs/themes.md).

## Context

Cristian asked for a theme gallery in the desktop app's Settings > Appearance,
like T3 Code's. Apps split two ways (researched 26 Nov 2026):

- Full palette: T3 Code (about 80 colour roles per half, in
  `packages/shared/src/themePalettes.ts`), Zed, VS Code, Ghostty. Every colour
  in the app comes from the theme.
- Seed: Linear (base, accent and contrast, the rest derived) and Warp (accent,
  background and terminal colours).

In `desktop/gpui/src/style.rs`, cards, hover fills, hairlines, borders and
secondary text are translucent white (dark) or black (light) drawn over the
window background. About 36 other files still hold fixed colour literals.

The Accent dots and the Pure black switch ([custom-theme.md](../specs/custom-theme.md))
already set an accent and a dark background, one control each.

## Decision

A theme is a name and two halves, light and dark, each a window background and an
accent; `null` means the system's own. Everything else stays derived as today.
Themes replace the Accent dots and the Pure black switch, which no longer exist as
separate controls.

## Alternatives rejected

- Full palette (T3 Code, Zed): every surface, text and border colour a theme
  role. Rejected for now: it means moving the fixed colours to roles across the
  app and an editor with a dozen fields, for a gallery with one user theme.
- Themes beside the dots and the switch: two controls deciding the same colour.
  Cristian passed over it in the mockup review.
- Light and dark as separate themes, picked per mode (Zed, Ghostty, VS Code):
  two choices to make for one look; the Look pictures already pick the mode.

## Consequences

- A theme cannot give the sidebar, text or borders a colour of their own; a
  tinted background tints them all together.
- The theme JSON ignores unknown fields, so roles can be added later without
  breaking saved themes.
- Settings that used the old keys are migrated into a user theme.

## Non-goals

Importing VS Code themes (they need a full palette), syncing themes between
devices, themes for the website or phone apps.

## Reopen when

Someone needs a colour a seed cannot give (a sidebar unlike the window, a text
colour of its own), or importing other apps' themes is wanted. Then add optional
role fields to the same JSON, each falling back to the derived colour.
