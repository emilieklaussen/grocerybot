const { chromium } = require('playwright');
(async () => {
  const b = await chromium.launch();
  const html = require('fs').readFileSync(process.argv[2], 'utf8');
  for (const [hash, w] of [["nm_aisle", 1280], ["nm_nocoll", 390], ["nm_pbs", 1280]]) {
    const p = await b.newPage({ viewport: { width: w, height: 900 } });
    const errs = []; p.on('pageerror', e => errs.push(e.message));
    await p.setContent(`<!doctype html><html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"></head><body>${html}</body></html>`);
    await p.evaluate(h => { location.hash = h; }, hash);
    await p.waitForTimeout(800);
    const title = await p.evaluate(() => document.getElementById('bTitle').textContent);
    const ov = await p.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    await p.screenshot({ path: hash + '.png' });
    console.log(hash, 'title', title, 'overflow', ov, 'errors', errs);
  }
  await b.close();
})();
