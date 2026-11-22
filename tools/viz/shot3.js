const { chromium } = require('playwright');
(async () => {
  const b = await chromium.launch();
  const html = require('fs').readFileSync('replays.html', 'utf8');
  const p = await b.newPage({ viewport: { width: 1280, height: 1000 }, deviceScaleFactor: 1 });
  await p.setContent(`<!doctype html><html><head><meta charset="utf-8"></head><body>${html}</body></html>`);
  await p.evaluate(() => { location.hash = 'nm_aisle'; });
  await p.waitForTimeout(800);
  await p.evaluate(() => { const s = document.getElementById('scrub'); s.value = 200; s.dispatchEvent(new Event('input')); });
  await p.waitForTimeout(300);
  const el = await p.$('#cv'); await el.screenshot({ path: 'nm_aisle_cv.png' });
  await b.close();
})();
