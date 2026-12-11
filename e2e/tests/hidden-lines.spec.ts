import * as fs from 'fs';
import * as path from 'path';
import type { Page } from '@playwright/test';
import { test, expect } from './fixtures';
import { gotoSetup, waitForGameScreen, PACKS, selectPack } from './helpers';

// Free play never offers a line with is_hidden=1 in assets/lines/lines.tsv. The random variation
// picker only sees `openings::fetch_playable_entries`, which drops those rows at load time.

const FILE = path.resolve(__dirname, '../../assets/lines/lines.tsv');
const START = (page: Page) => page.getByRole('button', { name: '▶ Start Opening' });
const pack = (name: string) => PACKS.find(p => p.name === name)!;

const text = () => fs.readFileSync(FILE, 'utf8');
const col = (header: string[], name: string) => header.indexOf(name);
type Row = { id: string; name: string; hidden: boolean };
function dataset(): Row[] {
  const [head, ...rows] = text().split('\n').filter(Boolean).map(l => l.split('\t'));
  const [iId, iSrc, iName, iHid] = ['id', 'source', 'name', 'is_hidden'].map(c => col(head, c));
  return rows.filter(r => r[iSrc] === 'dataset').map(r => ({ id: r[iId], name: r[iName], hidden: r[iHid] === '1' }));
}

/** The shipped file with every dataset row matching `hide` flipped to hidden (E1). */
function withHidden(hide: (r: Row) => boolean): string {
  const lines = text().split('\n');
  const head = lines[0].split('\t');
  const [iId, iSrc, iName, iHid, iWhy] = ['id', 'source', 'name', 'is_hidden', 'hidden_reason'].map(c => col(head, c));
  return lines.map((l, i) => {
    if (i === 0 || !l) return l;
    const r = l.split('\t');
    if (r[iSrc] === 'dataset' && hide({ id: r[iId], name: r[iName], hidden: r[iHid] === '1' })) {
      r[iHid] = '1'; r[iWhy] = 'E1';
    }
    return r.join('\t');
  }).join('\n');
}

/** Starts the pack and returns the drawn line's ID ("D35 #0412"). */
async function drawLine(page: Page, name: string): Promise<string> {
  await gotoSetup(page);
  await selectPack(page, pack(name));
  await START(page).click();
  await waitForGameScreen(page);
  const text = (await page.getByTestId('line-id').innerText()).trim();
  return text.replace(/^Line /, '');
}

test.describe('Hidden lines are never offered', () => {
  test('shipped lines.tsv: a pack draw is never a hidden row', async ({ page }) => {
    const hidden = new Set(dataset().filter(r => r.hidden).map(r => r.id));
    expect(hidden.size).toBeGreaterThan(50);
    const names = ["Queen's Gambit", 'Modern Defense', 'Pirc Defense', "King's Indian Defense"];
    for (let i = 0; i < 12; i++) {
      const id = await drawLine(page, names[i % names.length]);
      expect(hidden.has(id), `${id} is hidden but was drawn`).toBe(false);
    }
  });

  test('every Modern line but one hidden: the draw is always that one line', async ({ page }) => {
    const keep = dataset().find(r => r.name === 'Modern Defense')!; // the pack root
    const body = withHidden(r => r.name.startsWith('Modern Defense') && r.id !== keep.id);
    await page.route('**/lines/lines.tsv', route =>
      route.fulfill({ status: 200, contentType: 'text/tab-separated-values', body }));
    for (let i = 0; i < 4; i++) {
      expect(await drawLine(page, 'Modern Defense')).toBe(keep.id);
    }
  });

  test('a missing lines.tsv shows the load alert instead of the setup data', async ({ page }) => {
    await page.route('**/lines/lines.tsv', route => route.fulfill({ status: 404, body: 'nope' }));
    await page.goto('/');
    await expect(page.getByRole('alert').filter({ hasText: "Couldn't load the opening data" })).toBeVisible({ timeout: 15000 });
    await expect(page.locator('[data-loaded="true"]')).toHaveCount(0);
  });
});
