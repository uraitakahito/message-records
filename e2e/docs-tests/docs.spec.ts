// ドキュメントを、本物の browser で見る。build と訳の検査（ci/docs-build.sh・ci/docs-po.sh）では見えない、
// docs/theme/site.js が足す物（検索の枠・言葉の切り替え）と、図（Mermaid）が描けるかを見る。
import { expect, test, type Page } from '@playwright/test';

/** 目次（docs/src/SUMMARY.md）の章。章を足したら、ここにも足す（下の試験が、目次と合っているかを見る）。 */
const CHAPTERS = ['index', 'run', 'cli', 'glossary', 'development', 'release', 'db'];
/** 図（Mermaid）のある章。図を足したら、ここにも足す。 */
const FIGURES = ['db'];
/** 図（Archify で描いた SVG を、ci/docs-figures.pl が埋めた物）のある章。図を足したら、ここにも足す。 */
const ARCHIFY_FIGURES = ['index'];
/** 「API」のページに出る、定義（model/model/message-records.smithy）の操作。定義に操作を足したら、ここにも足す。 */
const OPERATIONS = ['PutMessage', 'ListMessages', 'GetMessageFacets', 'GetHealth'];
/** Redoc の左の欄の下の印（cdn.redoc.ly の画像）を、ページの Content-Security-Policy が止めた時の、console の断りの頭。 */
const REDOCLY_LOGO = 'https://cdn.redoc.ly/redoc/logo-mini.svg';
// CSP が止めた時の console の断り（Chromium の文言）。
const isRedoclyLogoBlocked = (error: string) =>
  error.startsWith(`Loading the image '${REDOCLY_LOGO}' violates the following Content Security Policy directive: "img-src`);
const LANGS = [
  // rules: 「API」のページの頭に入る、手で書いた決まり（docs/api-guide/src/guide.md と、その訳）の見出し。
  { lang: 'ja', root: '/', rules: ['共通の決まり', '新着の知らせ（SSE）', '守りの層'] },
  { lang: 'en', root: '/en/', rules: ['Common rules', 'Push of new arrivals (SSE)', 'Guard layer'] },
];

// mdBook の script（book.js）は、ページを去る時の受け口（unload）を使う。新しい Chromium はこれを止めて、
// console に知らせを出す。ドキュメントの動きには関わらず、この repo では直せない（mdBook の側の物）ので、この 1 つだけ除く。
const KNOWN = ['Permissions policy violation: unload is not allowed in this document.'];

function collectErrors(page: Page): string[] {
  const errors: string[] = [];
  page.on('console', (message) => {
    if (message.type() === 'error' && !KNOWN.includes(message.text())) errors.push(message.text());
  });
  page.on('pageerror', (error) => errors.push(String(error)));
  return errors;
}

/** 検索の枠を開いて語を入れ、当たった章の link を返す。 */
async function search(page: Page, word: string) {
  const dialog = page.locator('dialog.search-dialog');
  if (!(await dialog.isVisible())) await page.locator('button.search-open').click();
  await expect(dialog).toBeVisible();
  const input = dialog.locator('input');
  await input.fill(word);
  // 結果は少し遅れて替わる。この語の結果になったのを待つ（前の語の結果を読まない）。
  await expect(dialog.locator('.pagefind-ui__message')).toContainText(word);
  // 上の字は、探している間（結果の一覧がまだ無い）と、各行の中身を読んでいる間（行は仮の字で、link が無い）にも出る。
  // 行の中身は別々に届くので、みな届くのを待つ。待たないと、初めの link が、1 位の当たりでなく、先に届いた行になる（AI-93）。
  await expect(dialog.locator('.pagefind-ui__results')).toBeAttached();
  await expect(dialog.locator('.pagefind-ui__loading')).toHaveCount(0);
  return dialog.locator('.pagefind-ui__result-link');
}

for (const { lang, root, rules } of LANGS) {
  test(`${lang}: どの章も開き、言葉が合っていて、console に誤りが無い`, async ({ page }) => {
    const errors = collectErrors(page);
    // 目次に出る章が、上の一覧と同じ。
    // toc.html は枠の中に出す用のページなので、browser では開かず、中の link だけを読む。
    const toc = await (await page.request.get(`${root}toc.html`)).text();
    const listed = [...new Set([...toc.matchAll(/href="([a-z-]+)\.html"/g)].map((found) => found[1]))].sort();
    expect(listed).toEqual([...CHAPTERS].sort());
    for (const chapter of CHAPTERS) {
      await page.goto(`${root}${chapter}.html`);
      await expect(page.locator('html')).toHaveAttribute('lang', lang);
      await expect(page.locator('main h1').first()).toBeVisible();
    }
    expect(errors).toEqual([]);
  });

  for (const chapter of FIGURES) {
    test(`${lang}: ${chapter} の図（Mermaid）が描ける`, async ({ page }) => {
      const errors = collectErrors(page);
      await page.goto(`${root}${chapter}.html`);
      const figures = page.locator('pre.mermaid');
      await expect(figures).not.toHaveCount(0);
      for (const figure of await figures.all()) {
        // 描けると、塊の中が svg に替わる。構文の誤りは、誤りの絵（class に error）になる。
        await expect(figure.locator('svg')).toBeVisible();
        await expect(figure.locator('svg[aria-roledescription="error"]')).toHaveCount(0);
      }
      expect(errors).toEqual([]);
    });
  }

  for (const chapter of ARCHIFY_FIGURES) {
    test(`${lang}: ${chapter} の図（Archify）が出る`, async ({ page }) => {
      const errors = collectErrors(page);
      await page.goto(`${root}${chapter}.html`);
      // 差し替えられなかった印（<figure data-archify>）が残っていない。
      await expect(page.locator('figure[data-archify]')).toHaveCount(0);
      const figures = page.locator('figure.archify-figure svg[data-fig="archify"]');
      await expect(figures).not.toHaveCount(0);
      for (const figure of await figures.all()) {
        await expect(figure).toBeVisible();
        // 図の言葉は、ドキュメントの言葉と同じ。
        await expect(figure).toHaveAttribute('lang', lang);
        // 色の変数がドキュメントの色に結ばれている（結ばれていないと、字の色が決まらず黒になる。暗い theme で読めない）。
        const text = figure.locator('text').first();
        await expect(text).toBeVisible();
        expect(await figure.evaluate((svg) => getComputedStyle(svg).getPropertyValue('--line').trim())).not.toBe('');
      }
      expect(errors).toEqual([]);
    });
  }

  test(`${lang}: 「API」のページ（手で書いた決まりと OpenAPI）が描け、外へ取りに行かない`, async ({ page, baseURL }) => {
    // Redoc の左の欄の下の印（img。cdn.redoc.ly）だけは取りに行こうとするが、ページの Content-Security-Policy が止める。
    // そのため request は起きても外へは出ず（requestfailed になる）、console に断りが出る。それだけは除く。
    const errors = collectErrors(page);
    const outside: string[] = [];
    const failed: string[] = [];
    const origin = new URL(baseURL!).origin;
    const isOutside = (href: string) => {
      const url = new URL(href);
      return !['data:', 'blob:'].includes(url.protocol) && url.origin !== origin;
    };
    page.on('request', (request) => {
      if (isOutside(request.url())) outside.push(request.url());
    });
    page.on('requestfailed', (request) => {
      if (isOutside(request.url())) failed.push(request.url());
    });
    // 目次と概要の link から開ける。
    await page.goto(`${root}index.html`);
    await expect(page.locator(`#mdbook-sidebar a[href$="api-reference/index.html"]`).first()).toBeAttached();
    await page.locator('main a[href="api-reference/index.html"]').click();
    await expect(page).toHaveURL(new RegExp(`${root}api-reference/index\\.html$`));
    await expect(page.locator('html')).toHaveAttribute('lang', lang);
    // 手で書いた決まりが、ページの言葉で、左の欄の見出しと本文に出る。
    for (const heading of rules) {
      await expect(page.locator('[data-section-id^="section/"]', { hasText: heading }).first()).toBeVisible();
      await expect(page.locator('#redoc-container')).toContainText(heading);
    }
    // 定義の 4 つの操作が、左の欄と本文に出る。説明の文は定義の日本語のまま（英語のページでも）。
    for (const operation of OPERATIONS) {
      await expect(page.locator(`[data-section-id="operation/${operation}"]`)).toBeVisible();
    }
    await expect(page.locator('#redoc-container')).toContainText('メッセージの記録');
    // 上の帯の言葉の link が、もう一方の言葉のページへ行く。
    await page.locator('a.api-reference-lang').click();
    const other = LANGS.find((found) => found.lang !== lang)!;
    await expect(page.locator('html')).toHaveAttribute('lang', other.lang);
    await expect(page.locator(`[data-section-id="operation/${OPERATIONS[0]}"]`)).toBeVisible();
    await expect(page.locator('#redoc-container')).toContainText(other.rules[0]);
    expect(outside.filter((url) => url !== REDOCLY_LOGO)).toEqual([]);
    await expect.poll(() => failed).toEqual(outside);
    expect(errors.filter((error) => !isRedoclyLogoBlocked(error))).toEqual([]);
  });
}

test('ja: 検索の枠が開き、日本語の語が章に当たる。無い語は当たらない', async ({ page }) => {
  await page.goto('/index.html');
  for (const word of ['置き場', '写し', '起こす']) {
    const hits = await search(page, word);
    await expect(hits.first(), word).toBeVisible();
    // 日本語のドキュメントの検索は、日本語の章だけを出す。
    for (const href of await hits.evaluateAll((links) => links.map((link) => link.getAttribute('href')!))) {
      expect(href).not.toContain('/en/');
    }
  }
  // ドキュメントに無い語（英字の並びは、頭の字が合う語に当たることがあるので、漢字の語で見る）。
  const none = await search(page, '鸚鵡');
  await expect(none).toHaveCount(0);
});

test('ja: 「/」のキーでも検索の枠が開く。当たった章へ行ける', async ({ page }) => {
  await page.goto('/index.html');
  await page.locator('main').press('/');
  await expect(page.locator('dialog.search-dialog')).toBeVisible();
  const hits = await search(page, 'DB の写し');
  // 行き先は、押した当たりの link と比べる（URL の形だけを見ると、移る前の /index.html にも合ってしまう）。
  const href = (await hits.first().getAttribute('href'))!;
  await hits.first().click();
  await expect(page).toHaveURL(href);
  await expect(page.locator('html')).toHaveAttribute('lang', 'ja');
});

test('en: 英語の語が英語の章に当たる。日本語の語は当たらない', async ({ page }) => {
  await page.goto('/en/index.html');
  for (const word of ['backup', 'restore']) {
    const hits = await search(page, word);
    await expect(hits.first(), word).toBeVisible();
    for (const href of await hits.evaluateAll((links) => links.map((link) => link.getAttribute('href')!))) {
      expect(href).toContain('/en/');
    }
  }
  const none = await search(page, '置き場');
  await expect(none).toHaveCount(0);
});

test('言葉の切り替え: 同じ章の、もう一方の言葉へ移る', async ({ page }) => {
  await page.goto('/run.html');
  await page.locator('a.lang-link[lang="en"]').click();
  await expect(page).toHaveURL(/\/en\/run\.html$/);
  await expect(page.locator('html')).toHaveAttribute('lang', 'en');
  // 今の言葉への link は出ない。
  await expect(page.locator('a.lang-link')).toHaveCount(1);
  await page.locator('a.lang-link[lang="ja"]').click();
  await expect(page).toHaveURL(/\/run\.html$/);
  await expect(page).not.toHaveURL(/\/en\//);
  await expect(page.locator('html')).toHaveAttribute('lang', 'ja');
});

for (const { lang, root } of LANGS) {
  test(`${lang}: 前の「API の仕様」の章（api.html）は、「API」のページへ送る`, async ({ page }) => {
    await page.goto(`${root}api.html`);
    await expect(page).toHaveURL(new RegExp(`${root}api-reference/index\\.html$`));
    await expect(page.locator('html')).toHaveAttribute('lang', lang);
    await expect(page.locator(`[data-section-id="operation/${OPERATIONS[0]}"]`)).toBeVisible();
  });
}

for (const { lang, root } of LANGS) {
  test(`${lang}: 手で書いた API の決まりも検索に当たり、「API」のページへ行く`, async ({ page }) => {
    await page.goto(`${root}index.html`);
    // 「broadcast」は、手で書いた決まり（docs/api-guide/src/guide.md の「新着の知らせ」）にだけある語。
    // Pagefind は道の末の index.html を外す（/api-reference/）。
    const hits = await search(page, 'broadcast');
    const reference = new RegExp(`^(http://[^/]+)?${root}api-reference/(index\\.html)?(#.*)?$`);
    await expect(hits.first()).toHaveAttribute('href', reference);
    await hits.first().click();
    await expect(page).toHaveURL(reference);
    await expect(page.locator('html')).toHaveAttribute('lang', lang);
    await expect(page.locator(`[data-section-id="operation/${OPERATIONS[0]}"]`)).toBeVisible();
  });
}
