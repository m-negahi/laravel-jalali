// Writes docs/index.html and docs/fa/index.html from en.md, fa.md, and snippets.md.
const fs = require("fs");
const path = require("path");
const hljs = require("highlight.js");
const { marked } = require("marked");
const { snippets } = require("./snippets");

const docs = path.join(__dirname, "../../docs");
const site = "https://m-negahi.github.io/laravel-jalali/";
const repository = "https://github.com/m-negahi/laravel-jalali";

const languages = {
  en: {
    dir: "ltr",
    base: "",
    url: site,
    other: { href: "fa/", lang: "fa", label: "فارسی" },
    title: "laravel-jalali: Jalali (Shamsi) dates for Laravel Go and Laravel Rust",
    description:
      "Persian calendar dates for Laravel Go and Laravel Rust: model fields, validation rules, queries by Jalali month, views, and formatting. What Verta does for Laravel PHP.",
    headline: "Jalali dates for Laravel Go and Laravel Rust",
    lead: "Your database keeps Gregorian dates. Your models, forms, and pages speak Shamsi. It does what Verta does for Laravel PHP, in both languages.",
    skip: "Skip to the guide",
    contents: "Contents",
    copy: "Copy",
    copied: "Copied",
    source: "GitHub",
    language: "Code in",
    board: "Pick a day",
    year: "Year",
    previous: "Previous year",
    next: "Next year",
    today: "Today",
    convert: "Gregorian date",
    leap: "Leap year: Esfand has 30 days",
    common: "Not a leap year: 30 Esfand is missing",
    footer: "MIT license. Thanks to Verta, whose names of months and weekdays this package uses.",
  },
  fa: {
    dir: "rtl",
    base: "../",
    url: `${site}fa/`,
    other: { href: "../", lang: "en", label: "English" },
    title: "laravel-jalali: تاریخ شمسی (جلالی) برای لاراول گو و لاراول راست",
    description:
      "تاریخ شمسی برای لاراول گو و لاراول راست: فیلد مدل، اعتبارسنجی، کوئری بر اساس ماه شمسی، نما و قالب‌بندی. همان کاری که ورتا برای لاراول PHP می‌کند.",
    headline: "تاریخ شمسی برای لاراول گو و لاراول راست",
    lead: "پایگاه داده تاریخ میلادی را نگه می‌دارد. مدل‌ها، فرم‌ها و صفحه‌ها شمسی کار می‌کنند. همان کاری که ورتا برای لاراول PHP می‌کند، در هر دو زبان.",
    skip: "رفتن به راهنما",
    contents: "فهرست",
    copy: "کپی",
    copied: "کپی شد",
    source: "گیت‌هاب",
    language: "زبان کد",
    board: "یک روز را انتخاب کنید",
    year: "سال",
    previous: "سال قبل",
    next: "سال بعد",
    today: "امروز",
    convert: "تاریخ میلادی",
    leap: "سال کبیسه: اسفند ۳۰ روز دارد",
    common: "سال عادی: ۳۰ اسفند وجود ندارد",
    footer: "مجوز MIT. با سپاس از ورتا که نام ماه‌ها و روزهای این پکیج از آن آمده است.",
  },
};

const escape = (text) => text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

function highlight(name, language) {
  const kind = name === "view" ? "xml" : name === "install" ? "bash" : language;

  return (
    hljs
      .highlight(snippets[name][language], { language: kind })
      // A Persian result reads from right to left inside code that doesn't.
      .value.replace(/(\/\/ (?:=&gt; )?|&lt;!-- )([^<\n]*[\u0600-\u06ff][^<\n]*?)(?= --&gt;|<|\n|$)/g, "$1<bdi dir=\"rtl\">$2</bdi>")
      .replace(/=&gt; /g, "")
  );
}

function figure(name, text) {
  const tabs = [
    ["go", "Go"],
    ["rust", "Rust"],
  ].map(([id, label]) => `<button type="button" data-code="${id}">${label}</button>`);
  const panels = ["go", "rust"].map((id) => `<pre class="${id}" tabindex="0"><code>${highlight(name, id)}</code></pre>`);

  return `<figure class="code" dir="ltr"><figcaption>${tabs.join("")}<button type="button" class="copy" data-copied="${text.copied}">${text.copy}</button></figcaption>${panels.join("")}</figure>`;
}

function render(id) {
  const text = languages[id];
  const source = fs.readFileSync(path.join(__dirname, `${id}.md`), "utf8");
  const contents = [];

  let body = marked
    .parse(source)
    .replace(/<h([23])>(.*?) \{#([a-z-]+)\}<\/h\1>/g, (_, level, title, anchor) => {
      contents.push({ level, title, anchor });
      return `<h${level} id="${anchor}"><a href="#${anchor}">${title}</a></h${level}>`;
    })
    .replace(/<p>\{\{([a-z-]+)\}\}<\/p>/g, (_, name) => figure(name, text))
    .replace(/\[\[(.*?) \/ (.*?)\]\]/g, '<code class="go">$1</code><code class="rust">$2</code>')
    .replace(/<table>/g, '<div class="table" tabindex="0"><table>')
    .replace(/<\/table>/g, "</table></div>");
  if (/\{\{[a-z-]+\}\}|\{#|\[\[/.test(body)) {
    throw new Error(`${id}.md has a mark that wasn't replaced`);
  }
  body = body.replace(/<code>(?=[^<]*[A-Za-z$%0-9])/g, '<code dir="ltr">');

  const links = contents
    .map(({ level, title, anchor }) => `<li class="level-${level}"><a href="#${anchor}">${title}</a></li>`)
    .join("\n          ");

  return `<!doctype html>
<html lang="${id}" dir="${text.dir}" data-code="go">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>${text.title}</title>
  <meta name="description" content="${escape(text.description)}">
  <link rel="canonical" href="${text.url}">
  <link rel="alternate" hreflang="en" href="${languages.en.url}">
  <link rel="alternate" hreflang="fa" href="${languages.fa.url}">
  <link rel="alternate" hreflang="x-default" href="${languages.en.url}">
  <meta property="og:type" content="website">
  <meta property="og:title" content="${escape(text.title)}">
  <meta property="og:description" content="${escape(text.description)}">
  <meta property="og:url" content="${text.url}">
  <meta property="og:image" content="${site}images/social.png">
  <meta name="twitter:card" content="summary_large_image">
  <meta name="color-scheme" content="light dark">
  <link rel="icon" href="${text.base}images/icon.svg" type="image/svg+xml">
  <link rel="preload" href="${text.base}fonts/lalezar-${id === "fa" ? "arabic" : "latin"}-400-normal.woff2" as="font" type="font/woff2" crossorigin>
  <link rel="stylesheet" href="${text.base}style.css">
  <script src="${text.base}site.js" defer></script>
</head>
<body>
  <a class="skip" href="#install">${text.skip}</a>
  <header class="bar">
    <a class="name" href="#top" dir="ltr">laravel-jalali</a>
    <div class="switch" role="group" aria-label="${text.language}">
      <button type="button" data-code="go">Go</button>
      <button type="button" data-code="rust">Rust</button>
    </div>
    <nav>
      <a href="${text.other.href}" lang="${text.other.lang}" hreflang="${text.other.lang}">${text.other.label}</a>
      <a href="${repository}">${text.source}</a>
    </nav>
  </header>
  <section class="hero" id="top">
    <div class="intro">
      <h1>${text.headline}</h1>
      <p>${text.lead}</p>
    </div>
    <div class="board" data-leap="${text.leap}" data-common="${text.common}">
      <div class="controls">
        <div class="year">
          <button type="button" data-step="-1" aria-label="${text.previous}">−</button>
          <label>${text.year} <input type="number" inputmode="numeric" min="1" max="1699" value="1405" dir="ltr"></label>
          <button type="button" data-step="1" aria-label="${text.next}">+</button>
          <button type="button" class="today">${text.today}</button>
        </div>
        <p class="kind" aria-live="polite"></p>
        <label class="convert">${text.convert} <input type="date" min="0622-03-22" max="2321-03-20"></label>
      </div>
      <div class="picked" aria-live="polite">
        <strong></strong>
        <span class="gregorian" dir="ltr"></span>
        <span class="made"><code class="go" dir="ltr"></code><code class="rust" dir="ltr"></code></span>
      </div>
      <div class="days" role="grid" aria-label="${text.board}"></div>
    </div>
  </section>
  <div class="guide">
    <details class="contents" open>
      <summary>${text.contents}</summary>
      <nav aria-label="${text.contents}">
        <ul>
          ${links}
        </ul>
      </nav>
    </details>
    <main>
${body}
    </main>
  </div>
  <footer>
    <p>${text.footer}</p>
    <p><a href="${repository}">${text.source}</a> <a href="https://github.com/hekmatinasser/verta">Verta</a></p>
  </footer>
</body>
</html>
`;
}

for (const id of Object.keys(languages)) {
  fs.writeFileSync(path.join(docs, id === "en" ? "index.html" : `${id}/index.html`), render(id));
}
fs.writeFileSync(
  path.join(docs, "sitemap.xml"),
  `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
  <url><loc>${languages.en.url}</loc></url>
  <url><loc>${languages.fa.url}</loc></url>
</urlset>
`,
);
