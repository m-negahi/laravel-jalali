// Writes the pages of docs/ from en.md, fa.md, and snippets.md. Each "##" heading is a page, and its quote is the summary.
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
    url: site,
    other: { lang: "fa", label: "فارسی" },
    title: "laravel-jalali: Jalali (Shamsi) dates for Laravel Go and Laravel Rust",
    description:
      "Persian calendar dates for Laravel Go and Laravel Rust: model fields, validation rules, queries by Jalali month, views, and formatting.",
    headline: "Jalali dates for Laravel Go and Rust",
    lead: "Your database keeps Gregorian dates. Your models, forms, and pages speak Shamsi. One package with the same names in both languages.",
    groups: {
      "Get started": ["install"],
      "In your application": ["models", "validation", "queries", "views"],
      Dates: ["dates", "formatting", "calendar"],
      Production: ["testing", "reliability"],
    },
    cards: [
      [
        "models",
        "One day, two calendars",
        "A model field holds a Jalali date and stores a Gregorian one. There is no accessor to write.",
        "A brass block that says 1405/10/05 and a cream block that says 2026-12-26, joined by one copper key",
      ],
      [
        "validation",
        "A day that doesn’t exist",
        "Esfand has 29 days in a common year. The rules refuse the thirtieth, with a message in Persian.",
        "A tray with the days 1 to 29. The thirtieth tile lies outside, because the tray has no place for it",
      ],
      [
        "queries",
        "One month of orders",
        "A Jalali month becomes a range of Gregorian dates, so the query still uses the column’s index.",
        "Twelve columns, one for each month. The query picks out the seventh",
      ],
    ],
    skip: "Skip to the content",
    guide: "Guide",
    calendar: "Calendar",
    browse: "Browse the guide",
    start: "Get started",
    read: "Read the page",
    index: "The guide",
    order: "In reading order",
    day: "Pick a day",
    dayLead: "The whole year, counted as the package counts it. Fridays are grey.",
    menu: "Menu",
    search: "Search",
    searchFor: "Search the guide",
    nothing: "Nothing found. Try the name of a method or a rule.",
    theme: "Switch between light and dark",
    onPage: "On this page",
    markdown: "Copy as Markdown",
    previousPage: "Previous",
    nextPage: "Next",
    copy: "Copy",
    copied: "Copied",
    source: "GitHub",
    language: "Code in",
    board: "Pick a day",
    year: "Year",
    month: "Month",
    previous: "Previous year",
    next: "Next year",
    today: "Today",
    convert: "Gregorian date",
    leap: "Leap year: Esfand has 30 days",
    common: "Not a leap year: 30 Esfand is missing",
    footer: "MIT license",
  },
  fa: {
    dir: "rtl",
    url: `${site}fa/`,
    other: { lang: "en", label: "English" },
    title: "laravel-jalali: تاریخ شمسی (جلالی) برای لاراول گو و لاراول راست",
    description: "تاریخ شمسی برای لاراول گو و لاراول راست: فیلد مدل، اعتبارسنجی، کوئری بر اساس ماه شمسی، نما و قالب‌بندی.",
    headline: "تاریخ شمسی برای لاراول گو و راست",
    lead: "پایگاه داده تاریخ میلادی را نگه می‌دارد. مدل‌ها، فرم‌ها و صفحه‌ها شمسی کار می‌کنند. یک پکیج با نام‌های یکسان در هر دو زبان.",
    groups: {
      شروع: ["install"],
      "در برنامهٔ شما": ["models", "validation", "queries", "views"],
      تاریخ: ["dates", "formatting", "calendar"],
      "محیط عملیاتی": ["testing", "reliability"],
    },
    cards: [
      [
        "models",
        "یک روز، دو تقویم",
        "فیلد مدل تاریخ شمسی دارد و میلادی ذخیره می‌کند. لازم نیست accessor بنویسید.",
        "یک قطعهٔ برنجی با تاریخ ۱۴۰۵/۱۰/۰۵ و یک قطعهٔ کرم با 2026-12-26 که یک کلید مسی آن‌ها را به هم وصل می‌کند",
      ],
      [
        "validation",
        "روزی که وجود ندارد",
        "اسفند در سال عادی ۲۹ روز دارد. قانون‌ها روز سی‌ام را با پیام فارسی رد می‌کنند.",
        "یک سینی با روزهای ۱ تا ۲۹. کاشی روز سی‌ام بیرون مانده، چون در سینی جایی ندارد",
      ],
      [
        "queries",
        "سفارش‌های یک ماه",
        "ماه شمسی به بازه‌ای از تاریخ‌های میلادی تبدیل می‌شود، پس کوئری از ایندکس ستون استفاده می‌کند.",
        "دوازده ستون، هر کدام برای یک ماه. کوئری ستون هفتم را انتخاب کرده است",
      ],
    ],
    skip: "رفتن به محتوا",
    guide: "راهنما",
    calendar: "تقویم",
    browse: "مرور راهنما",
    start: "شروع کنید",
    read: "خواندن صفحه",
    index: "راهنما",
    order: "به ترتیب خواندن",
    day: "یک روز را انتخاب کنید",
    dayLead: "همهٔ سال، همان‌طور که پکیج می‌شمارد. جمعه‌ها خاکستری هستند.",
    menu: "فهرست",
    search: "جست‌وجو",
    searchFor: "جست‌وجو در راهنما",
    nothing: "چیزی پیدا نشد. نام یک متد یا قانون را امتحان کنید.",
    theme: "تغییر حالت روشن و تیره",
    onPage: "در این صفحه",
    markdown: "کپی به‌صورت Markdown",
    previousPage: "قبلی",
    nextPage: "بعدی",
    copy: "کپی",
    copied: "کپی شد",
    source: "گیت‌هاب",
    language: "زبان کد",
    board: "یک روز را انتخاب کنید",
    year: "سال",
    month: "ماه",
    previous: "سال قبل",
    next: "سال بعد",
    today: "امروز",
    convert: "تاریخ میلادی",
    leap: "سال کبیسه: اسفند ۳۰ روز دارد",
    common: "سال عادی: ۳۰ اسفند وجود ندارد",
    footer: "مجوز MIT",
  },
};

const escape = (text) => text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

function highlight(name, language) {
  const kind = name === "view" ? "xml" : name === "install" ? "bash" : language;

  return (
    hljs
      .highlight(snippets[name][language], { language: kind })
      // A Persian result reads from right to left inside code that doesn't.
      .value.replace(/(\/\/ (?:=&gt; )?|&lt;!-- )([^<\n]*[\u0600-\u06ff][^<\n]*?)(?= --&gt;|<|\n|$)/g, '$1<bdi dir="rtl">$2</bdi>')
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

const mark = `<svg class="mark" viewBox="0 0 32 32" aria-hidden="true"><path d="M16 3 28 10v12l-12 7L4 22V10zM4 10l12 7 12-7M16 17v12M10 6.5l12 7M22 6.5l-12 7"/><path class="day" d="m16 10 6 3.5-6 3.5-6-3.5z"/></svg>`;
const icon = (path, name = "") => `<svg class="icon ${name}" viewBox="0 0 20 20" aria-hidden="true"><path d="${path}"/></svg>`;
const icons = {
  search: icon("M9 15A6 6 0 1 0 9 3a6 6 0 0 0 0 12Zm4.5-1.5L17 17"),
  theme: icon("M10 17a7 7 0 1 0 0-14v14Zm0 0a7 7 0 0 1 0-14"),
  menu: icon("M3 6h14M3 10h14M3 14h14"),
  copy: icon("M7 7V3h10v10h-4M3 7h10v10H3z"),
  forward: icon("M4 10h12m-5-5 5 5-5 5", "arrow"),
  out: icon("M5 15 15 5M7 5h8v8", "arrow"),
  down: icon("M10 4v12m-5-5 5 5 5-5"),
  crumb: icon("m8 5 5 5-5 5", "arrow"),
};

function board(text) {
  return `<div class="board" data-leap="${text.leap}" data-common="${text.common}">
      <div class="controls">
        <div class="year">
          <button type="button" data-step="-1" aria-label="${text.previous}">−</button>
          <label>${text.year} <input type="number" inputmode="numeric" min="1" max="1699" value="1405" dir="ltr"></label>
          <button type="button" data-step="1" aria-label="${text.next}">+</button>
          <button type="button" class="today">${text.today}</button>
        </div>
        <select aria-label="${text.month}"></select>
        <p class="kind" aria-live="polite"></p>
        <label class="convert">${text.convert} <input type="date" min="0622-03-22" max="2321-03-20"></label>
      </div>
      <div class="picked" aria-live="polite">
        <strong></strong>
        <span class="gregorian" dir="ltr"></span>
        <span class="made"><code class="go" dir="ltr"></code><code class="rust" dir="ltr"></code></span>
      </div>
      <div class="week" aria-hidden="true"></div>
      <div class="days" role="grid" aria-label="${text.board}"></div>
    </div>`;
}

// pagesOf splits a guide at its "##" headings.
function pagesOf(id) {
  const source = fs.readFileSync(path.join(__dirname, `${id}.md`), "utf8");
  const pages = source.split(/^(?=## )/m).map((part) => {
    const [, title, page, summary, body] = part.match(/^## (.*?) \{#([a-z-]+)\}\n\n> (.*)\n([^]*)$/);
    return { id: page, title, summary, body };
  });

  return Object.entries(languages[id].groups).flatMap(([group, members]) =>
    members.map((member) => ({ group, ...pages.find((page) => page.id === member) })),
  );
}

function article(page, text) {
  const contents = [];
  const body = marked
    .parse(page.body)
    .replace(/<h3>(.*?) \{#([a-z-]+)\}<\/h3>/g, (_, title, anchor) => {
      contents.push({ title, anchor });
      return `<h2 id="${anchor}"><a href="#${anchor}">${title}</a></h2>`;
    })
    .replace("<p>{{board}}</p>", board(text))
    .replace(/<p>\{\{([a-z-]+)\}\}<\/p>/g, (_, name) => figure(name, text))
    .replace(/\[\[(.*?) \/ (.*?)\]\]/g, '<code class="go">$1</code><code class="rust">$2</code>')
    .replace(/<table>/g, '<div class="table" tabindex="0"><table>')
    .replace(/<\/table>/g, "</table></div>");
  if (/\{\{[a-z-]+\}\}|\{#|\[\[/.test(body)) {
    throw new Error(`${page.id} has a mark that wasn't replaced`);
  }

  return { contents, body: body.replace(/<code>(?=[^<]*[A-Za-z$%0-9])/g, '<code dir="ltr">') };
}

// markdown is the page for a reader that isn't a browser, with the code of both languages.
function markdown(page) {
  const body = page.body
    .replace("{{board}}\n\n", "")
    .replace(/^### (.*?) \{#[a-z-]+\}$/gm, "## $1")
    .replace(/^\{\{([a-z-]+)\}\}$/gm, (_, name) =>
      ["go", "rust"].map((language) => `\`\`\`${name === "install" ? "sh" : language}\n${snippets[name][language]}\n\`\`\``).join("\n\n"),
    )
    .replace(/\[\[(.*?) \/ (.*?)\]\]/g, "`$1` (Go), `$2` (Rust)")
    .replace(/^<div class="note go">$/gm, "In Go:")
    .replace(/^<\/div>\n\n/gm, "");

  return `# ${page.title}\n\n${page.summary}\n${body}`;
}

// sections are what the search looks through: each part of a page, without its marks.
function sections(page, body) {
  return body
    .split(/(?=<h2 id=")/)
    .map((part) => {
      const heading = part.match(/^<h2 id="([a-z-]+)"><a[^>]*>(.*?)<\/a><\/h2>/);
      const plain = part
        .slice(heading?.[0].length ?? 0)
        .replace(/<div class="board"[^]*?<div class="days"[^>]*><\/div>\s*<\/div>/, "")
        .replace(/<figcaption>.*?<\/figcaption>/g, "")
        .replace(/<\/(p|td|th|li|pre|h2)>|<\/code>(?=<code)/g, " ")
        .replace(/<[^>]+>/g, "")
        .replace(/&lt;/g, "<")
        .replace(/&gt;/g, ">")
        .replace(/&quot;/g, '"')
        .replace(/&#(?:39|x27);/g, "'")
        .replace(/&amp;/g, "&")
        .replace(/\s+/g, " ")
        .trim();
      return {
        page: page.title,
        title: heading?.[2].replace(/<[^>]+>/g, "") ?? "",
        url: `${page.id}/${heading ? `#${heading[1]}` : ""}`,
        text: heading ? plain : `${page.summary} ${plain}`,
      };
    })
    .filter(({ text }) => text);
}

function layout(id, { at = "", title, description, kind, main }) {
  const text = languages[id];
  const up = "../".repeat((id === "fa") + (at !== ""));
  const home = at ? "../" : "./";
  const tabs = `<div class="tabs" role="group" aria-label="${text.language}"><button type="button" data-code="go">Go</button><button type="button" data-code="rust">Rust</button></div>`;

  return `<!doctype html>
<html lang="${id}" dir="${text.dir}" data-code="go">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>${title}</title>
  <meta name="description" content="${escape(description)}">
  <link rel="canonical" href="${text.url}${at}">
  <link rel="alternate" hreflang="en" href="${languages.en.url}${at}">
  <link rel="alternate" hreflang="fa" href="${languages.fa.url}${at}">
  <link rel="alternate" hreflang="x-default" href="${languages.en.url}${at}">
  <meta property="og:type" content="website">
  <meta property="og:title" content="${escape(title)}">
  <meta property="og:description" content="${escape(description)}">
  <meta property="og:url" content="${text.url}${at}">
  <meta property="og:image" content="${site}images/social.jpg">
  <meta name="twitter:card" content="summary_large_image">
  <link rel="icon" href="${up}images/icon.svg" type="image/svg+xml">
  <link rel="preload" href="${up}fonts/${id === "fa" ? "estedad-arabic" : "figtree-latin"}-wght-normal.woff2" as="font" type="font/woff2" crossorigin>
  <link rel="stylesheet" href="${up}style.css">
  <script>try { document.documentElement.dataset.theme = localStorage.getItem("theme") ?? ""; document.documentElement.dataset.code = localStorage.getItem("code") === "rust" ? "rust" : "go"; } catch {}</script>
  <script src="${up}site.js" defer></script>
</head>
<body class="${kind}" data-home="${home}">
  <a class="skip" href="#content">${text.skip}</a>
  <header class="bar">
    <div class="inner">
      <a class="name" href="${home}" dir="ltr">${mark}<span>laravel-jalali</span></a>
      <nav>
        <a href="${home}install/"${kind === "docs" && at !== "calendar/" ? ' aria-current="true"' : ""}>${text.guide}</a>
        <a href="${home}calendar/"${at === "calendar/" ? ' aria-current="true"' : ""}>${text.calendar}</a>
        <a href="${repository}">${text.source}</a>
      </nav>
      <div class="tools">
        <button type="button" class="search" aria-label="${text.search}">${icons.search}<span>${text.search}</span></button>
        <button type="button" class="theme" aria-label="${text.theme}">${icons.theme}</button>
        <a class="other" href="${up}${text.other.lang === "fa" ? "fa/" : ""}${at || (text.other.lang === "fa" ? "" : "./")}" lang="${text.other.lang}" hreflang="${text.other.lang}">${text.other.label}</a>
        <a class="button" href="${home}install/">${text.start}${icons.forward}</a>
      </div>
    </div>
  </header>
${main(tabs)}
  <dialog class="finder" aria-label="${text.searchFor}" data-nothing="${text.nothing}">
    <form method="dialog">${icons.search}<input type="search" placeholder="${text.searchFor}" aria-label="${text.searchFor}" autocomplete="off"><button aria-label="Esc">Esc</button></form>
    <ol></ol>
  </dialog>
</body>
</html>
`;
}

function homePage(id, pages) {
  const text = languages[id];
  const cards = text.cards
    .map(
      ([page, title, line, alt]) => `<a class="card" href="${page}/">
        <img src="${id === "fa" ? "../" : ""}images/${page}.webp" width="880" height="440" alt="${alt}">
        <span class="label">${pages.find((one) => one.id === page).title}</span>
        <h2>${title}</h2>
        <p>${line}</p>
        <span class="go-on">${text.read}${icons.out}</span>
      </a>`,
    )
    .join("\n      ");
  const rows = pages
    .map(
      (page, index) => `<li><a href="${page.id}/">
        <span class="number">${id === "fa" ? new Intl.NumberFormat("fa", { minimumIntegerDigits: 2 }).format(index + 1) : String(index + 1).padStart(2, "0")}</span>
        <span class="about"><strong>${page.title}</strong><span>${page.summary}</span></span>
        <span class="group">${page.group}</span>${icons.out}
      </a></li>`,
    )
    .join("\n      ");
  const install = ["go", "rust"].map((language) => `<code class="${language}">${escape(snippets.install[language])}</code>`).join("");

  return layout(id, {
    title: text.title,
    description: text.description,
    kind: "home",
    main: (tabs) => `  <main class="frame" id="content">
    <section class="hero">
      <div>
        <h1>${text.headline}<span class="dot">.</span></h1>
        <p>${text.lead}</p>
      </div>
      <a class="go-on" href="#guide">${text.browse}${icons.down}</a>
    </section>
    <div class="install">
      ${tabs}
      <div class="command" dir="ltr">${install}<button type="button" class="copy" data-copied="${text.copied}">${text.copy}</button></div>
    </div>
    <section class="cards">
      ${cards}
    </section>
    <section class="day">
      <header><h2>${text.day}</h2><p>${text.dayLead}</p></header>
      ${board(text)}
    </section>
    <section class="index" id="guide">
      <header><h2>${text.index}</h2><span class="label">${text.order}</span></header>
      <ol>
      ${rows}
      </ol>
    </section>
    <footer><span>${text.footer}</span><a href="${repository}">${text.source}</a></footer>
  </main>`,
  });
}

function docsPage(id, pages, index) {
  const text = languages[id];
  const page = pages[index];
  const { contents, body } = article(page, text);
  const menu = Object.keys(text.groups)
    .map((group) => {
      const items = pages
        .filter((one) => one.group === group)
        .map((one) => `<li><a href="../${one.id}/"${one === page ? ' aria-current="page"' : ""}>${one.title}</a></li>`);
      return `<strong>${group}</strong><ul>${items.join("")}</ul>`;
    })
    .join("\n        ");
  const toc = contents.map(({ title, anchor }) => `<li><a href="#${anchor}">${title}</a></li>`).join("");
  const step = (one, label, name) =>
    one ? `<a class="${name}" href="../${one.id}/"><span class="label">${label}</span><strong>${one.title}</strong></a>` : "<span></span>";

  return layout(id, {
    at: `${page.id}/`,
    title: `${page.title} | laravel-jalali`,
    description: page.summary,
    kind: "docs",
    main: (tabs) => `  <div class="subbar"><div class="inner">
    <button type="button" class="menu" aria-expanded="false" aria-controls="menu">${icons.menu}${text.menu}</button>
    ${tabs}
  </div></div>
  <div class="columns">
    <aside id="menu">
      <button type="button" class="search field">${icons.search}<span>${text.search}</span><kbd dir="ltr">⌘K</kbd></button>
      <nav aria-label="${text.guide}">
        ${menu}
      </nav>
    </aside>
    <main id="content">
      <p class="crumbs"><a href="../">laravel-jalali</a>${icons.crumb}<span>${page.group}</span>${icons.crumb}<span aria-current="page">${page.title}</span></p>
      <h1>${page.title}</h1>
      <p class="lead">${page.summary}</p>
      <div class="text">
${body}
      </div>
      <nav class="steps" aria-label="${text.previousPage} / ${text.nextPage}">${step(pages[index - 1], text.previousPage, "previous")}${step(pages[index + 1], text.nextPage, "next")}</nav>
      <footer><span>${text.footer}</span><a href="${repository}">${text.source}</a></footer>
    </main>
    <div class="side">
      <button type="button" class="markdown" data-copied="${text.copied}">${icons.copy}<span>${text.markdown}</span></button>
      ${contents.length > 1 ? `<nav class="toc" aria-label="${text.onPage}"><span class="label">${text.onPage}</span><ul>${toc}</ul></nav>` : ""}
    </div>
  </div>`,
  });
}

const addresses = [];
for (const id of Object.keys(languages)) {
  const root = id === "en" ? docs : path.join(docs, id);
  const pages = pagesOf(id);
  const write = (name, content) => {
    fs.mkdirSync(path.dirname(path.join(root, name)), { recursive: true });
    fs.writeFileSync(path.join(root, name), content);
  };

  write("index.html", homePage(id, pages));
  addresses.push(languages[id].url);
  pages.forEach((page, index) => {
    write(`${page.id}/index.html`, docsPage(id, pages, index));
    write(`${page.id}/index.md`, markdown(page));
    addresses.push(`${languages[id].url}${page.id}/`);
  });
  write("search.json", JSON.stringify(pages.flatMap((page) => sections(page, article(page, languages[id]).body))));
}
fs.writeFileSync(
  path.join(docs, "sitemap.xml"),
  `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
${addresses.map((address) => `  <url><loc>${address}</loc></url>`).join("\n")}
</urlset>
`,
);
