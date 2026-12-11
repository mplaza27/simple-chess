import * as fs from 'fs';
import * as path from 'path';
import type { Page } from '@playwright/test';
import { test, expect } from './fixtures';
import { gotoSetup, waitForGameScreen, PACKS, selectPack } from './helpers';

// Free play never offers a line listed in assets/openings/excluded.tsv. The random variation
// picker only sees `excluded::fetch_playable_entries`, which drops those rows at load time.

const DIR = path.resolve(__dirname, '../../assets/openings');
const START = (page: Page) => page.getByRole('button', { name: '▶ Start Opening' });
const pack = (name: string) => PACKS.find(p => p.name === name)!;

type Row = { eco: string; row: number; name: string };
function dataset(): Row[] {
  const out: Row[] = [];
  for (const f of ['a', 'b', 'c', 'd', 'e']) {
    fs.readFileSync(path.join(DIR, `${f}.tsv`), 'utf8').split('\n').slice(1).forEach((l, i) => {
      const [eco, name] = l.split('\t');
      if (eco && name) out.push({ eco, row: i + 1, name });
    });
  }
  return out;
}
const idOf = (r: { eco: string; row: number }) => `${r.eco} #${String(r.row).padStart(4, '0')}`;

function shippedExcluded(): Set<string> {
  const rows = fs.readFileSync(path.join(DIR, 'excluded.tsv'), 'utf8').split('\n').slice(1).filter(Boolean);
  return new Set(rows.map(l => { const [eco, row] = l.split('\t'); return idOf({ eco, row: Number(row) }); }));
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

test.describe('Excluded lines are never offered', () => {
  test('shipped excluded.tsv: a pack draw is never one of its rows', async ({ page }) => {
    const excluded = shippedExcluded();
    expect(excluded.size).toBeGreaterThan(50);
    const names = ["Queen's Gambit", 'Modern Defense', 'Pirc Defense', "King's Indian Defense"];
    for (let i = 0; i < 12; i++) {
      const id = await drawLine(page, names[i % names.length]);
      expect(excluded.has(id), `${id} is excluded but was drawn`).toBe(false);
    }
  });

  test('every Modern line but one excluded: the draw is always that one line', async ({ page }) => {
    const modern = dataset().filter(r => r.name.startsWith('Modern Defense'));
    const keep = modern.find(r => r.name === 'Modern Defense')!; // the pack root
    const body = 'eco\trow\treason\n' + modern.filter(r => r !== keep)
      .map(r => `${r.eco}\t${r.row}\tE1`).join('\n') + '\n';
    await page.route('**/openings/excluded.tsv', route =>
      route.fulfill({ status: 200, contentType: 'text/tab-separated-values', body }));
    for (let i = 0; i < 4; i++) {
      expect(await drawLine(page, 'Modern Defense')).toBe(idOf(keep));
    }
  });

  test('a missing excluded.tsv excludes nothing and the pack still starts', async ({ page }) => {
    await page.route('**/openings/excluded.tsv', route => route.fulfill({ status: 404, body: 'nope' }));
    const id = await drawLine(page, 'Pirc Defense');
    expect(dataset().some(r => idOf(r) === id)).toBe(true);
  });
});
