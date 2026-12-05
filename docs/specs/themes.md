# Themes (desktop Appearance)

## In one minute

Settings > General > Appearance gets a **Themes** gallery under the three look
pictures (Same as the Mac, Light, Dark). A theme is a named pair: a light half and
a dark half, each a window background and an accent. Picking a card applies it at
once. **Create theme** opens an editor; **Import** takes a theme someone copied.
The Accent dots and the Pure black switch from
[custom-theme.md](custom-theme.md) go away: a theme now owns both, so one place
decides the colour. Only **Default** ships in the code; a user's own themes, such
as Cristian's cs-dev, are saved on that device.

Mockups (dark): [gallery](../themes-design/1-gallery.png),
[editor](../themes-design/2-editor.png). The Spacing, Text size and Font rows in
the gallery mockup are placeholders; those rows keep their current controls.

| Decision | Why | ADR |
| --- | --- | --- |
| A theme is a background and an accent per half, not a full palette | The app's surfaces, borders and secondary text are translucent white or black over the window background, so a tinted background tints all of them; a full palette means moving about 36 files of fixed colours to theme roles | [themes-are-a-seed](../adr/0003-themes-are-a-seed-not-a-full-palette.md) |
| Themes replace the Accent dots and the Pure black switch | Two controls picking the same colour confuse: pick Default and the dots still paint it pink (Cristian picked this, review of 26 Nov 2026) | same ADR |
| Every theme has both halves | No rule needed for a missing half; the Look pictures pick which half shows | none |
| Create theme is an in-app editor; Copy and Import move a theme as JSON | A file nobody can find is no editor; JSON on the clipboard carries a theme to another Mac without sync | none |
| Only Default is built in; user themes live in `desktop-settings.json` | This repo is a fork: a personal theme in the code shows in every copy (AGENTS.md, docs/forking.md) | none |
| The update turns today's accent and Pure black into a user theme, "My theme", and selects it | Nobody's colours change on the update | none |
| No experiment flag | The migration keeps every look as it was; keeping both UIs behind a flag costs more than it protects | none |

Defaults applied where Cristian picked the layout but did not answer: a theme is
background and accent (question 1, a); cs-dev has a light half (question 3, b);
Create theme is an in-app editor with Copy and Import as JSON (question 4, a);
themes are per device, only Default built in (question 5).

Open questions: none blocking. cs-dev's light half starts as `#fff4f8` with
`#e8006a`, as in the mockup; Cristian can change it in the editor.

Out of scope: a full palette (sidebar, text or border colours of their own),
importing VS Code or other apps' themes, more built-in themes, syncing themes
through Convex, the website and the phone apps, the frozen Swift app (`app/`),
per-thread or per-project themes.

## Detail

### What a theme is

```json
{
  "threadbearTheme": 1,
  "name": "cs-dev",
  "light": { "background": "#fff4f8", "accent": "#e8006a" },
  "dark": { "background": "#000000", "accent": "#e8006a" }
}
```

- `background` and `accent` are `#rrggbb`, or `null` (or missing) for the system's
  own: the system window background, and the Mac's accent (blue elsewhere), which
  keeps following System Settings live.
- **Default** is every field `null`: exactly today's look with the System accent.
- Unknown fields are ignored on read, so a later format can add fields (see the
  ADR's reopen condition) without breaking a theme saved now.

### What a half paints

- `background` becomes the kit theme's `background` and `sidebar`, as
  `write_window_colours` does today. Popovers: the background itself in light,
  `lift(background, 0.06)` in dark (Pure black's `#111111` becomes `#0f0f0f`).
- `accent` drives everything `style::accent` and `style::control_accent` paint
  today: buttons, ticks, the needs-you outline, the message tint, focus rings,
  the kit's `primary`. Text on it keeps the white or near-black rule.
- Cards, hover fills, hairlines and quiet text stay translucent white (dark) or
  black (light), so they follow a tinted background with no new values.
- Increase Contrast keeps strengthening text and borders on top.

### The gallery

- A row "Themes" with **Create theme** and **Import** on its right, then a grid of
  cards, three across. Each card: a light orb and a dark orb (a radial blend of
  the half's accent into its background, drawn as stacked circles since GPUI has
  no radial gradient, with a sun and a moon badge), the name,
  and "Built in" or "Yours, this Mac".
- The selected card has a 2px accent outline and outlined orbs. A click applies it
  at once and saves it (`theme: "<id>"`); there is nothing slow to wait on.
- Card actions, each with a tooltip: Default has **Duplicate** ("Make an editable
  copy of this theme"). A user theme has **Edit**, **Duplicate** and a **⋯** menu
  with **Copy theme** (its JSON to the clipboard) and **Delete**. Deleting the
  selected theme selects Default. Delete asks once, naming the theme.
- The Look pictures preview the selected theme's halves.

### The editor

- A sheet over Settings, titled "New theme" or "Edit theme". Create theme and
  Duplicate start from a copy of the selected (or duplicated) theme, named
  "<name> copy".
- A Name field (required, trimmed, unique among the user's themes; "Default" is
  taken), then two columns, Light and Dark. Each has a small preview of the app in
  that half, and rows **Background** and **Accent**.
- Background and Accent each have a **System** chip and a field showing the hex
  (lowercase, exactly as saved) that opens the vendored ColorPicker (palette,
  sliders and hex field). Under Accent, a row of the bear colours (Fur, Honey,
  Berry, Rose, Plum, Sky, Moss, Slate, from Wayne Sutton's fork), each a dot with
  its name as tooltip. The picker's popover can't host a System choice or named
  swatches, so they sit beside it rather than inside (built 27 Nov 2026). A
  colour the user doesn't touch is saved exactly as it was: the picker's own
  rounding (`#fff4f8` comes back as `#fef3f7`) is never taken as a change.
- Under each column, one line on contrast: the accent against its background
  ("Pink on black: 4.64:1, easy to see", or "Hard to see on this background"
  under 3:1, which does not block), and text: a light half whose background
  leaves black text under 4.5:1, or a dark half leaving white text under 4.5:1,
  says "Text would be hard to read" and turns off **Save theme**.
- The preview changes as you pick; the app itself changes only on Save. Cancel
  and Escape discard. Save of a new theme selects it.

### Import

- **Import** opens a small sheet with a text box, filled from the clipboard when
  the clipboard holds a theme. Import is on only for valid JSON in the format
  above; any field that is not a hex colour or null is refused with the field
  named. A name already taken gets " 2" (then " 3"). A theme whose text would be
  hard to read in either half is refused, naming the half.

### Settings file and the update

- New keys in `desktop-settings.json`: `themes` (the user's themes, each the JSON
  above plus an `id`) and `theme` (the selected id, `"default"` when absent).
- On the first launch that has no `theme` key: if `accent` is not `"system"` or
  `pureBlack` is true, create "My theme" (light: system background and the
  accent; dark: `#000000` if `pureBlack`, else system, and the accent; a preset
  accent becomes its hex, `"custom"` becomes `accentCustom`) and select it.
  Otherwise select Default. Cristian renames his to cs-dev.
- The old `accent`, `accentCustom` and `pureBlack` keys are left as they are, so
  an older build still reads them; the new build ignores them once `theme` exists.
- The section's description loses "the first accent is the Mac's own", keeps
  Wayne Sutton's credit for the bear colours.

### Acceptance criteria

- AC1: with `accent: "custom"`, `accentCustom: "#e8006a"`, `pureBlack: true` and
  no `theme`, the first launch shows "My theme" selected, and the window looks as
  before (black dark background, pink accent).
- AC2: picking Default gives the system background and accent; picking My theme
  again gives the pink and black back, and survives a relaunch.
- AC3: a dark half with background `#2a0a18` tints cards and hover fills (they are
  translucent over it) with no other change.
- AC4: the editor refuses to save a light half on `#202020` (black text under
  4.5:1) and says why; an accent under 3:1 warns but saves.
- AC5: Copy theme then Import on another device creates the same theme; a taken
  name gets " 2"; an invalid hex is refused with the field named.
- AC6: deleting the selected theme selects Default.
- AC7: the Accent row and Pure black switch are gone; every new control has a
  tooltip through the tip helper.
- AC8: `features/settings.feature` covers AC1, AC2, AC4 and AC6; `docs/guide.md`'s
  "Light and dark, accent, spacing and font" describes themes instead of the dots
  and the switch.
