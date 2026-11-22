const { chromium } = require('playwright');
(async () => {
  const b = await chromium.launch();
  const html = require('fs').readFileSync(process.argv[2], 'utf8');
  for (const [hash, w, scheme, out] of [["medium", 1280, "light", "a.png"], ["nightmare", 400, "dark", "b.png"]]) {
    const p = await b.newPage({ viewport: { width: w, height: 900 }, colorScheme: scheme });
    const errs = []; p.on('pageerror', e => errs.push(e.message)); p.on('console', m => m.type() === 'error' && errs.push(m.text()));
    await p.setContent(`<!doctype html><html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"></head><body>${html}</body></html>`);
    await p.evaluate(h => { location.hash = h; }, hash);
    await p.waitForTimeout(800);
    await p.evaluate(() => { document.getElementById('scrub').value = 150; document.getElementById('scrub').dispatchEvent(new Event('input')); });
    await p.waitForTimeout(300);
    const ov = await p.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    await p.screenshot({ path: out, fullPage: true });
    console.log(hash, 'overflow', ov, 'errors', errs);
  }
  await b.close();
})();
