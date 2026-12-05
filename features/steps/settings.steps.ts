// The Settings window (features/settings.feature).
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { Given, Then, When } from '@cucumber/cucumber';
import type { ThreadbearWorld } from '../support/world.ts';

/** The Settings window while it's open, from either app's dump. */
type SettingsInfo = { tab: string; search?: string; searchResults?: string[]; theme?: string; themeName?: string; themes?: { id: string; name: string }[]; accentNow?: string; themeEditor?: { title: string; name: string; canSave: boolean; problem: string | null; lightLine: string; darkLine: string } | null; accentWarning?: boolean; windowBackground?: string; compact?: boolean; keepAwake?: boolean | null; fullSync?: boolean | null; spareWeek?: boolean | null; quietInbox?: boolean | null; modelWeeks?: { switch: string; on: boolean } | null; privateFolders?: string[] | null; labReviewers?: string[] | null; labPanel?: string[] | null };
const shown = (d: unknown) => (d as { settingsWindow?: SettingsInfo | null }).settingsWindow;

When('I open Settings', async function (this: ThreadbearWorld) {
  await this.app.do({ cmd: 'settings' });
  await this.until('the Settings window', (d) => shown(d));
});

When('I open Settings on {string}', async function (this: ThreadbearWorld, tab: string) {
  await this.app.do({ cmd: 'settings', tab });
  await this.until(`Settings on ${tab}`, (d) => shown(d)?.tab === tab);
});

Then('Settings shows {string}', async function (this: ThreadbearWorld, tab: string) {
  await this.until(`Settings on ${tab}`, (d) => shown(d)?.tab === tab);
});

When('I search Settings for {string}', async function (this: ThreadbearWorld, query: string) {
  await this.app.do({ cmd: 'settings', search: query });
  await this.until(`Settings searching "${query}"`, (d) => shown(d)?.search === query);
});

Then('Settings search lists {string}', async function (this: ThreadbearWorld, title: string) {
  await this.until(`Settings search listing "${title}"`, (d) => Boolean(shown(d)?.searchResults?.includes(title)));
});

Then('Settings search is empty', async function (this: ThreadbearWorld) {
  await this.until('Settings search cleared', (d) => (shown(d)?.search ?? '') === '');
});

When('I press {string} in Settings', async function (this: ThreadbearWorld, tip: string) {
  // Tall enough for every section of General: a switch scrolled out of sight
  // can't be clicked, by a script any more than by a person (Sleep went below
  // the window's 620 points as Quitting, Notifications and Instructions came in).
  await this.app.do({ cmd: 'resize', settings: true, w: 880, h: 1600 });
  await this.app.do({ cmd: 'click', tipPrefix: tip, settings: true });
});

Then('Settings says the Mac is kept awake', async function (this: ThreadbearWorld) {
  await this.until('Keep the Mac awake on', (d) => shown(d)?.keepAwake === true);
});

Then("Settings says the Mac isn't kept awake", async function (this: ThreadbearWorld) {
  await this.until('Keep the Mac awake off', (d) => shown(d)?.keepAwake === false);
});

Then('Settings says full sync is off', async function (this: ThreadbearWorld) {
  await this.until('Full sync off', (d) => shown(d)?.fullSync === false);
});

Then('Settings says full sync is on', async function (this: ThreadbearWorld) {
  await this.until('Full sync on', (d) => shown(d)?.fullSync === true);
});

Then('Settings says Quiet inbox is off', async function (this: ThreadbearWorld) {
  await this.until('Quiet inbox off', (d) => shown(d)?.quietInbox === false);
});

Then('Settings says Quiet inbox is on', async function (this: ThreadbearWorld) {
  await this.until('Quiet inbox on', (d) => shown(d)?.quietInbox === true);
});

Then('Settings lists the private folder {string}', async function (this: ThreadbearWorld, folder: string) {
  await this.until(`${folder} kept private`, (d) => shown(d)?.privateFolders?.includes(folder));
});

Then('Settings lists no private folders', async function (this: ThreadbearWorld) {
  await this.until('no private folders', (d) => shown(d)?.privateFolders?.length === 0);
});

// Who reviews code, by provider, in order (Settings > General > Code review).
Then('Settings lists the reviewers {string}', async function (this: ThreadbearWorld, list: string) {
  const want = list.split(',').map((p) => p.trim());
  await this.until(`reviewers ${list}`, (d) => JSON.stringify(shown(d)?.labReviewers) === JSON.stringify(want));
});

// Where the keyboard is in the Settings window: its list of sections, as it opens.
When('I press the {word} arrow in Settings', async function (this: ThreadbearWorld, dir: string) {
  await this.app.do({ cmd: 'arrow', dir, settings: true });
});

// Appearance's spacing, this app's own (GPUI only).
Then('Settings says the spacing is compact', async function (this: ThreadbearWorld) {
  await this.until('Compact spacing', (d) => shown(d)?.compact === true);
});

// Themes (docs/specs/themes.md).
Given('the settings were saved before themes, with a custom accent and Pure black', async function (this: ThreadbearWorld) {
  const home = (await this.app.do({ cmd: 'data-dir' })).replace(/^.*?ok /, '').trim();
  // Written while the app is quit, so it can't write its own over it.
  await this.app.relaunch(() => {
    const file = path.join(home, 'desktop-settings.json');
    const saved = fs.existsSync(file) ? JSON.parse(fs.readFileSync(file, 'utf8')) : {};
    delete saved.theme;
    delete saved.themes;
    fs.writeFileSync(file, JSON.stringify({ ...saved, accent: 'custom', accentCustom: '#e8006a', pureBlack: true }));
  });
  await this.until('the app connected again', (d) => d.connection === 'connected', 30_000);
});

Then('Settings shows the theme {string} selected', async function (this: ThreadbearWorld, name: string) {
  await this.until(`the theme ${name} selected`, (d) => shown(d)?.themeName === name);
});

Then('Settings lists the themes {string}', async function (this: ThreadbearWorld, list: string) {
  const want = list.split(',').map((n) => n.trim());
  await this.until(`themes ${list}`, (d) => JSON.stringify(shown(d)?.themes?.map((t) => t.name)) === JSON.stringify(want));
});

Then('the accent in use is {string}', async function (this: ThreadbearWorld, hex: string) {
  await this.until(`the accent ${hex}`, (d) => shown(d)?.accentNow === hex);
});

When('I set {string} to {string} in the theme editor', async function (this: ThreadbearWorld, field: string, value: string) {
  await this.until('the theme editor open', (d) => Boolean(shown(d)?.themeEditor));
  // The sheet slides in for 250 ms; a press on its Save before it settles
  // lands where the button is going, not where it is, and misses.
  await new Promise((r) => setTimeout(r, 300));
  await this.app.do({ cmd: 'theme-editor-set', field, value, settings: true });
});

Then('the theme editor can save', async function (this: ThreadbearWorld) {
  await this.until('the editor can save', (d) => shown(d)?.themeEditor?.canSave === true);
});

Then('the theme editor cannot save', async function (this: ThreadbearWorld) {
  await this.until('the editor cannot save', (d) => shown(d)?.themeEditor?.canSave === false);
});

Then('the theme editor says the problem is {string}', async function (this: ThreadbearWorld, words: string) {
  await this.until(`the problem "${words}"`, (d) => shown(d)?.themeEditor?.problem?.includes(words));
});

Then("the theme editor's light line says {string}", async function (this: ThreadbearWorld, words: string) {
  await this.until(`the light line "${words}"`, (d) => shown(d)?.themeEditor?.lightLine.includes(words));
});

When('I delete the selected theme in Settings', async function (this: ThreadbearWorld) {
  const id = shown(await this.app.dump())?.theme;
  assert.ok(id && id !== 'default', 'no theme of your own is selected');
  await this.app.do({ cmd: 'theme-delete', id, settings: true });
});

/** What the last import answered, when it was a refusal. */
let refusal: string | null = null;
When('I import this theme in Settings', async function (this: ThreadbearWorld, text: string) {
  refusal = null;
  try {
    const out = await this.app.do({ cmd: 'theme-import', text, settings: true });
    if (!/^(\S+ )?ok\b/.test(out)) refusal = out;
  } catch (e) {
    refusal = (e as Error).message;
  }
});

Then('Settings refused the theme, saying {string}', function (this: ThreadbearWorld, words: string) {
  assert.ok(refusal?.includes(words), `the import answered ${JSON.stringify(refusal)}`);
});

Then('the window background is {string}', async function (this: ThreadbearWorld, hex: string) {
  await this.until(`the window background ${hex}`, (d) => shown(d)?.windowBackground === hex);
});

Then('the window background is not {string}', async function (this: ThreadbearWorld, hex: string) {
  await this.until(`a window background other than ${hex}`, (d) => !!shown(d)?.windowBackground && shown(d)?.windowBackground !== hex);
});

Then('Settings warns that the accent is hard to see', async function (this: ThreadbearWorld) {
  await this.until('the accent warning', (d) => shown(d)?.accentWarning === true);
});

// Settings > General > Usage (features/usage.feature).
Then('Settings says spare week nudges are {word}', async function (this: ThreadbearWorld, state: string) {
  await this.until(`spare week nudges ${state}`, (d) => shown(d)?.spareWeek === (state === 'on'));
});

Then("Settings' {string} switch is {word}", async function (this: ThreadbearWorld, words: string, state: string) {
  await this.until(`"${words}" ${state}`, (d) => shown(d)?.modelWeeks?.switch === words && shown(d)?.modelWeeks?.on === (state === 'on'));
});
