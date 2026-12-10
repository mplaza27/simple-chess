// usage: node shots.mjs <tag> <baseUrl> [noLearn]
import { chromium } from '@playwright/test';
const [tag, url, base] = process.argv.slice(2);
const out = '../.agents/shots';
const b = await chromium.launch();
for (const [vn,vp] of [['desktop',{width:1280,height:800}],['phone',{width:390,height:844}]]) {
  const mk = async (seen=true) => {
    const ctx = await b.newContext({viewport:vp, deviceScaleFactor:1});
    if (seen) await ctx.addInitScript(()=>{localStorage.setItem('simple-chess.tutorial.v1','1')});
    const p = await ctx.newPage();
    await p.goto(url); await p.waitForSelector('[data-loaded="true"]', {state:'attached'}); await p.waitForTimeout(500);
    return [ctx,p];
  };
  let [ctx,p] = await mk();
  await p.screenshot({path:`${out}/${tag}-${vn}-1-setup.png`, fullPage:true});
  await (base ? p.getByText("★ Queen's Gambit") : p.getByRole('button',{name:/Queen's Gambit/}).first()).click();
  await p.getByText(/Start Opening/).click();
  await p.waitForTimeout(1500);
  await p.screenshot({path:`${out}/${tag}-${vn}-2-game.png`, fullPage:true});
  await ctx.close();
  if (!base) {
    [ctx,p] = await mk();
    await p.getByRole('button',{name:/Continue Drill/}).first().click();
    await p.waitForTimeout(1500);
    await p.screenshot({path:`${out}/${tag}-${vn}-3-learn-drill.png`, fullPage:true});
    await ctx.close();
    [ctx,p] = await mk(false);
    await p.waitForTimeout(800);
    await p.screenshot({path:`${out}/${tag}-${vn}-4-tutorial.png`});
    await ctx.close();
  }
}
await b.close();
