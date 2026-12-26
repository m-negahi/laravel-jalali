// Writes the pages of docs/ from en.md, fa.md, and snippets.md. Each "##" heading is a page, and its quote is the summary.
const fs = require("fs");
const path = require("path");
const hljs = require("highlight.js");
const { marked } = require("marked");
const { snippets } = require("./snippets");
const official = require("../../holidays.json");

const docs = path.join(__dirname, "../../docs");
const site = "https://m-negahi.github.io/laravel-jalali/";
const person = "https://github.com/m-negahi";
const repository = `${person}/laravel-jalali`;

const languages = {
  en: {
    dir: "ltr",
    url: site,
    other: { lang: "fa", label: "فارسی" },
    title: "Laravel Jalali Date: Shamsi calendar for PHP, Golang, and Rust",
    description:
      "Jalali date package for Laravel PHP, Laravel Go (Golang), and Laravel Rust. Shamsi (Persian) dates in models, validation, queries, and views, and Gregorian conversion.",
    titles: {
      install: "Install Laravel Jalali in PHP, Go, or Rust",
      go: "Jalali dates in Golang with Laravel Go",
      rust: "Jalali dates in Rust with Laravel Rust",
      php: "Jalali dates in Laravel for PHP",
      models: "Jalali date fields in Laravel models",
      validation: "Validate Jalali dates in Laravel",
      queries: "Query by Jalali month, week, or year",
      views: "Show Jalali dates in Laravel views",
      dates: "Work with Jalali dates in PHP, Golang, and Rust",
      formatting: "Format Jalali dates in PHP, Golang, and Rust",
      holidays: "Iran's public holidays and working days in Laravel",
      convert: "Convert Gregorian to Jalali dates in PHP, Golang, and Rust",
      calendar: "Jalali calendar and date converter",
      testing: "Test Jalali dates in Laravel",
      reliability: "Reliability and edge cases of Jalali dates",
      ai: "Use Laravel Jalali with AI agents",
      questions: "Common questions about Jalali dates in Laravel",
    },
    headline: "Jalali dates for Laravel in Go, Rust, and PHP",
    startWith: "Start with",
    lead: "Shamsi in your models, forms, and pages. Gregorian in your database.",
    groups: {
      "Get started": ["go", "rust", "php", "install"],
      "In your application": ["models", "validation", "queries", "views"],
      Dates: ["dates", "formatting", "holidays", "convert", "calendar"],
      Reference: ["testing", "reliability", "ai", "questions"],
    },
    skip: "Skip to the content",
    guide: "Guide",
    calendar: "Calendar",
    does: "What it does",
    features: [
      ["models", "Fields that need no accessor", "Shamsi in your code, an ordinary Gregorian column in the database."],
      ["validation", "19 validation rules", "Real dates, ranges, working days, and ages, with Persian messages."],
      ["queries", "Queries by Jalali month", "Or by day, week, season, and year, with the column’s index in use."],
      ["holidays", "Iran’s official holidays", "Count working days, and change the list when a year’s calendar does."],
      ["formatting", "Any layout, eight languages", "PHP’s date letters, Persian digits, and dates in words."],
      ["convert", "Gregorian to Jalali and back", "One line each way. A day that doesn’t exist is an error."],
    ],
    index: "The guide",
    day: "Pick a day",
    dayLead: "See it in both calendars, and copy its code.",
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
    choose: "Choose your language. Every example follows it.",
    board: "Pick a day",
    year: "Year",
    month: "Month",
    previousMonth: "Previous month",
    nextMonth: "Next month",
    today: "Today",
    convert: "Go to a date",
    example: "1405/10/05 or 2026-12-26",
    show: "Show",
    code: "Code",
    stored: "Database",
    long: "Text",
    holiday: "Holiday",
    missing: "That day isn’t in the calendar.",
    unread: "Write a date such as 1405/10/05 or 2026-12-26.",
    author: "Morteza Negahi",
    made: "Made by",
    contribute: "Contribute",
  },
  fa: {
    dir: "rtl",
    url: `${site}fa/`,
    other: { lang: "en", label: "English" },
    title: "پکیج تاریخ شمسی لاراول برای PHP، Golang و Rust | Laravel Jalali",
    description:
      "پکیج تاریخ شمسی (جلالی) برای لاراول PHP، لاراول گو (Golang) و لاراول راست (Rust): فیلد مدل، اعتبارسنجی، کوئری ماه شمسی، نمایش در صفحه و تبدیل تاریخ میلادی به شمسی.",
    titles: {
      install: "نصب پکیج تاریخ شمسی در لاراول PHP، Go و Rust",
      go: "تاریخ شمسی در گولنگ (Golang) با لاراول گو",
      rust: "تاریخ شمسی در راست (Rust) با لاراول راست",
      php: "تاریخ شمسی در لاراول PHP",
      models: "تاریخ شمسی در مدل لاراول",
      validation: "اعتبارسنجی تاریخ شمسی در لاراول",
      queries: "کوئری بر اساس ماه و سال شمسی در لاراول",
      views: "نمایش تاریخ شمسی در صفحه‌های لاراول",
      dates: "کار با تاریخ شمسی در PHP، Golang و Rust",
      formatting: "قالب‌بندی تاریخ شمسی در PHP، Golang و Rust",
      holidays: "تعطیلات رسمی و روز کاری در لاراول",
      convert: "تبدیل تاریخ میلادی به شمسی در PHP، Golang و Rust",
      calendar: "تقویم شمسی و مبدل تاریخ",
      testing: "تست تاریخ شمسی در لاراول",
      reliability: "اطمینان‌پذیری و لبه‌های تقویم شمسی",
      ai: "استفاده از پکیج با هوش مصنوعی",
      questions: "پرسش‌های رایج دربارهٔ تاریخ شمسی در لاراول",
    },
    headline: "تاریخ شمسی برای لاراول گو، راست و PHP",
    startWith: "شروع با",
    lead: "مدل‌ها، فرم‌ها و صفحه‌ها شمسی کار می‌کنند و پایگاه داده میلادی می‌ماند.",
    groups: {
      شروع: ["go", "rust", "php", "install"],
      "در برنامهٔ شما": ["models", "validation", "queries", "views"],
      تاریخ: ["dates", "formatting", "holidays", "convert", "calendar"],
      مرجع: ["testing", "reliability", "ai", "questions"],
    },
    skip: "رفتن به محتوا",
    guide: "راهنما",
    calendar: "تقویم",
    does: "امکانات",
    features: [
      ["models", "فیلد شمسی بدون accessor", "در کد شمسی، در پایگاه داده همان ستون میلادی معمولی."],
      ["validation", "۱۹ قانون اعتبارسنجی", "تاریخ واقعی، بازه، روز کاری و سن، با پیام فارسی."],
      ["queries", "کوئری ماه شمسی", "یا روز، هفته، فصل و سال، با استفاده از ایندکس ستون."],
      ["holidays", "تعطیلات رسمی ایران", "روزهای کاری را بشمارید و فهرست هر سال را خودتان تغییر دهید."],
      ["formatting", "هر قالب، به هشت زبان", "حروف date در PHP، رقم‌های فارسی و تاریخ به حروف."],
      ["convert", "تبدیل میلادی و شمسی", "هر کدام با یک خط. روزی که وجود ندارد خطا می‌دهد."],
    ],
    index: "راهنما",
    day: "یک روز را انتخاب کنید",
    dayLead: "آن را در هر دو تقویم ببینید و کدش را کپی کنید.",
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
    choose: "زبان خود را انتخاب کنید. همهٔ مثال‌ها با همان زبان نشان داده می‌شوند.",
    board: "یک روز را انتخاب کنید",
    year: "سال",
    month: "ماه",
    previousMonth: "ماه قبل",
    nextMonth: "ماه بعد",
    today: "امروز",
    convert: "رفتن به تاریخ",
    example: "1405/10/05 یا \u200e2026-12-26",
    show: "نمایش",
    code: "کد",
    stored: "پایگاه داده",
    long: "متن",
    holiday: "تعطیل رسمی",
    missing: "این روز در تقویم وجود ندارد.",
    unread: "تاریخ را مثل \u20661405/10/05\u2069 یا \u20662026-12-26\u2069 بنویسید.",
    author: "مرتضی نگهی",
    made: "ساختهٔ",
    contribute: "مشارکت",
  },
};

// The languages of the code, in the order of their tabs.
const codes = { go: "Go", rust: "Rust", php: "PHP" };

const escape = (text) => text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

function highlight(name, language) {
  const kind = name === "view" ? "xml" : name === "install" ? "bash" : language;

  return (
    hljs
      .highlight(snippets[name][language], { language: kind })
      // A Persian result reads from right to left inside code that doesn't.
      .value.replace(/(\/\/ (?:=&gt; )?|&lt;!-- )([^<\n]*[\u0600-\u06ff][^<\n]*?)(?= --&gt;|<|\n|$)/g, '$1<bdi dir="rtl">$2</bdi>')
      .replace(/(\/\/ )=&gt; /g, "$1")
  );
}

const copyButton = (text) => `<button type="button" class="copy" aria-label="${text.copy}" title="${text.copy}">${icons.copy}</button>`;

// figure shows a snippet in the chosen language, or in the only one that the page is about.
function figure(name, text, only) {
  const panels = (only ? [only] : Object.keys(codes)).map((id) => `<pre class="${id}" tabindex="0"><code>${highlight(name, id)}</code></pre>`);

  return `<figure class="code" dir="ltr">${panels.join("")}${copyButton(text)}</figure>`;
}

// languageSwitch chooses the language of all the code. It is the only one on a page.
function languageSwitch(text, label = "") {
  const button = (id, name) => `<button type="button" data-code="${id}">${label}${name}</button>`;

  return `<div class="switch" role="group" aria-label="${text.language}" dir="ltr">${Object.entries(codes).map(([id, name]) => button(id, name)).join("")}</div>`;
}

const mark = `<svg class="mark" viewBox="0 0 32 32" aria-hidden="true"><path d="M16 3 28 10v12l-12 7L4 22V10zM4 10l12 7 12-7M16 17v12M10 6.5l12 7M22 6.5l-12 7"/><path class="day" d="m16 10 6 3.5-6 3.5-6-3.5z"/></svg>`;
const icon = (path, name = "") => `<svg class="icon ${name}" viewBox="0 0 20 20" aria-hidden="true"><path d="${path}"/></svg>`;
const icons = {
  search: icon("M9 15A6 6 0 1 0 9 3a6 6 0 0 0 0 12Zm4.5-1.5L17 17"),
  theme: icon("M10 17a7 7 0 1 0 0-14v14Zm0 0a7 7 0 0 1 0-14"),
  menu: icon("M3 6h14M3 10h14M3 14h14"),
  copy: icon("M7 7V3h10v10h-4M3 7h10v10H3z"),
  forward: icon("M4 10h12m-5-5 5 5-5 5", "arrow"),
  crumb: icon("m8 5 5 5-5 5", "arrow"),
  back: icon("m12 5-5 5 5 5", "arrow"),
};

function board(text) {
  const output = (name, label, value = "") =>
    `<button type="button" class="output" data-output="${name}"><span>${label}</span>${value || "<b></b>"}${icons.copy}</button>`;

  return `<div class="board" data-holiday="${text.holiday}" data-holidays="${escape(JSON.stringify(holidays(text.dir === "rtl" ? "fa" : "en")))}" data-missing="${text.missing}" data-unread="${text.unread}">
      <div class="where">
        <div class="month">
          <button type="button" data-month="-1" aria-label="${text.previousMonth}">${icons.back}</button>
          <select aria-label="${text.month}"></select>
          <input type="text" inputmode="numeric" maxlength="4" value="1405" dir="ltr" aria-label="${text.year}">
          <button type="button" data-month="1" aria-label="${text.nextMonth}">${icons.crumb}</button>
          <button type="button" class="today">${text.today}</button>
        </div>
        <form class="find" novalidate>
          <div><input id="find" type="text" dir="ltr" placeholder="${text.example}" autocomplete="off" aria-label="${text.convert}" aria-describedby="find-error"><button>${text.show}</button></div>
          <p id="find-error" role="alert"></p>
        </form>
      </div>
      <div class="sheet">
        <div class="days" role="grid" aria-label="${text.board}"></div>
        <div class="picked">
          <div aria-live="polite"><strong></strong><span class="gregorian" dir="ltr"></span></div>
          <dl></dl>
          <div class="outputs">
            ${output("code", text.code, Object.keys(codes).map((id) => `<b class="${id}"></b>`).join(""))}
            ${output("long", text.long)}
            ${output("stored", text.stored)}
          </div>
        </div>
      </div>
    </div>`;
}

// holidays has the names of the package's holidays, by "month-day" or by date.
function holidays(language) {
  const days = {};
  for (const occasion of official.every_year) days[occasion.day] = occasion[language];
  for (const occasion of official.by_year) for (const day of occasion.days) days[day] = occasion[language];

  return days;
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
    .replace("<p>{{board}}</p>", () => board(text))
    .replace(/<p>\{\{([a-z-]+)(?: (go|rust|php))?\}\}<\/p>/g, (_, name, only) => figure(name, text, only))
    .replace(/\[\[(.*?)\]\]/g, (_, names) => names.split(" / ").map((name, i) => `<code class="${Object.keys(codes)[i]}">${name}</code>`).join(""))
    // Text to paste somewhere, such as a prompt.
    .replace(
      /<pre><code class="language-text">([^]*?)<\/code><\/pre>/g,
      (_, prompt) =>
        `<figure class="code prompt" dir="ltr"><pre tabindex="0"><code>${prompt.trim()}</code></pre>${copyButton(text)}</figure>`,
    )
    .replace(/<table>/g, '<div class="table" tabindex="0"><table>')
    .replace(/<\/table>/g, "</table></div>");
  if (/\{\{[a-z-]+\}\}|\{#|\[\[/.test(body)) {
    throw new Error(`${page.id} has a mark that wasn't replaced`);
  }

  return { contents, body: body.replace(/<code>(?=[^<]*[A-Za-z$%0-9])/g, '<code dir="ltr">') };
}

// markdown is the page for a reader that isn't a browser, with the code of every language.
function markdown(page, text) {
  return `# ${text.titles[page.id]}\n\n${page.summary}\n${written(page.body)}`;
}

// written has the code in the place of each mark.
function written(source) {
  return source
    .replace("{{board}}\n\n", "")
    .replace(/^### (.*?) \{#[a-z-]+\}$/gm, "## $1")
    .replace(/^\{\{([a-z-]+)(?: (go|rust|php))?\}\}$/gm, (_, name, only) =>
      (only ? [only] : Object.keys(codes))
        .map((language) => `\`\`\`${name === "install" ? "sh" : language}\n${snippets[name][language]}\n\`\`\``)
        .join("\n\n"),
    )
    .replace(/\[\[(.*?)\]\]/g, (_, names) => names.split(" / ").map((name, i) => `\`${name}\` (${Object.values(codes)[i]})`).join(", "))
    .replace(/^<div class="note (go|rust|php)">$/gm, (_, language) => `In ${codes[language]}:`)
    .replace(/^<\/div>\n\n/gm, "");
}

// sections are what the search looks through: each part of a page, without its marks.
function sections(page, body) {
  return body
    .split(/(?=<h2 id=")/)
    .map((part) => {
      const heading = part.match(/^<h2 id="([a-z-]+)"><a[^>]*>(.*?)<\/a><\/h2>/);
      const plain = part
        .slice(heading?.[0].length ?? 0)
        .replace(/<div class="board"[^]*?<div class="outputs">[^]*?(?:<\/div>\s*){4}/, "")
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

// linked is what search engines read about a page: https://schema.org in JSON-LD.
function linked(id, at, title, description) {
  const text = languages[id];
  const author = {
    "@type": "Person",
    "@id": `${person}#person`,
    name: languages.en.author,
    alternateName: languages.fa.author,
    url: person,
  };
  const source = {
    "@type": "SoftwareSourceCode",
    "@id": `${site}#package`,
    name: "laravel-jalali",
    alternateName: ["Laravel Jalali", "Laravel Shamsi", "تاریخ شمسی لاراول"],
    description: languages.en.description,
    url: site,
    codeRepository: repository,
    programmingLanguage: Object.values(codes),
    license: "https://opensource.org/license/mit",
    image: `${site}images/social.jpg`,
    author,
  };
  const graph = at
    ? [
        {
          "@type": "TechArticle",
          headline: title,
          description,
          inLanguage: id,
          url: `${text.url}${at}`,
          image: `${site}images/social.jpg`,
          author,
          about: { "@id": source["@id"] },
          isPartOf: { "@id": `${text.url}#site` },
        },
        {
          "@type": "BreadcrumbList",
          itemListElement: [
            { "@type": "ListItem", position: 1, name: "laravel-jalali", item: text.url },
            { "@type": "ListItem", position: 2, name: title, item: `${text.url}${at}` },
          ],
        },
      ]
    : [
        { "@type": "WebSite", "@id": `${text.url}#site`, name: "laravel-jalali", alternateName: text.title, url: text.url, inLanguage: id },
        source,
      ];

  return JSON.stringify({ "@context": "https://schema.org", "@graph": graph }).replace(/</g, "\\u003c");
}

// footer has the author, and the ways into the project.
function footer(id) {
  const text = languages[id];

  return `<footer><span>${text.made} <a href="${person}" rel="author">${text.author}</a></span><a href="${repository}">${text.source}</a><a href="${repository}/blob/main/CONTRIBUTING${id === "fa" ? ".fa" : ""}.md">${text.contribute}</a><a href="${repository}/blob/main/LICENSE">MIT</a></footer>`;
}

// A page about one language has it as its code, whatever the reader chose before.
const about = (at) => at.match(/^(go|rust|php)\/$/)?.[1];

function layout(id, { at = "", title, headline = title, description, kind, main }) {
  const text = languages[id];
  const up = "../".repeat((id === "fa") + (at !== ""));
  const home = at ? "../" : "./";

  return `<!doctype html>
<html lang="${id}" dir="${text.dir}" data-code="${about(at) ?? "go"}"${about(at) ? " data-about" : ""}>
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>${title}</title>
  <meta name="description" content="${escape(description)}">
  <meta name="author" content="${text.author}">
  <link rel="canonical" href="${text.url}${at}">
  <link rel="alternate" hreflang="en" href="${languages.en.url}${at}">
  <link rel="alternate" hreflang="fa" href="${languages.fa.url}${at}">
  <link rel="alternate" hreflang="x-default" href="${languages.en.url}${at}">
  <meta name="robots" content="max-image-preview:large">
  <meta property="og:type" content="${at ? "article" : "website"}">
  <meta property="og:site_name" content="laravel-jalali">
  <meta property="og:locale" content="${id === "fa" ? "fa_IR" : "en_US"}">
  <meta property="og:locale:alternate" content="${id === "fa" ? "en_US" : "fa_IR"}">
  <meta property="og:title" content="${escape(title)}">
  <meta property="og:description" content="${escape(description)}">
  <meta property="og:url" content="${text.url}${at}">
  <meta property="og:image" content="${site}images/social.jpg">
  <meta property="og:image:width" content="1280">
  <meta property="og:image:height" content="640">
  <meta property="og:image:alt" content="${escape(languages[id].title)}">
  <meta name="twitter:card" content="summary_large_image">
${at ? "" : '  <meta name="google-site-verification" content="MrIwEZ8HVPPnLLpPC4iU3G0feBYr8rqGeX7zXVyw69U">\n'}  <link rel="alternate" type="text/markdown" href="${text.url}${at}index.md">
  <script type="application/ld+json">${linked(id, at, headline, description)}</script>
  <link rel="icon" href="${up}images/icon.svg" type="image/svg+xml">
  <link rel="preload" href="${up}fonts/${id === "fa" ? "estedad-arabic" : "figtree-latin"}-wght-normal.woff2" as="font" type="font/woff2" crossorigin>
  <link rel="stylesheet" href="${up}style.css">
  <script>try { document.documentElement.dataset.theme = localStorage.getItem("theme") ?? ""; const code = ("about" in document.documentElement.dataset ? document.documentElement.dataset.code : (new URLSearchParams(location.search).get("code") ?? localStorage.getItem("code"))); document.documentElement.dataset.code = ${JSON.stringify(Object.keys(codes)).replace(/"/g, "'")}.includes(code) ? code : "go"; } catch {}</script>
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
        <div class="code-in"><span>${text.language}</span>${languageSwitch(text)}</div>
        <button type="button" class="theme" aria-label="${text.theme}">${icons.theme}</button>
        <a class="other" href="${up}${text.other.lang === "fa" ? "fa/" : ""}${at || (text.other.lang === "fa" ? "" : "./")}" lang="${text.other.lang}" hreflang="${text.other.lang}">${text.other.label}</a>
        ${kind === "docs" ? `<button type="button" class="menu" aria-expanded="false" aria-controls="menu" aria-label="${text.menu}">${icons.menu}</button>` : ""}
      </div>
    </div>
  </header>
${main}
  <p class="unseen" role="status" data-copied="${text.copied}"></p>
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
  const guide = Object.keys(text.groups)
    .map((group) => {
      const items = pages.filter((page) => page.group === group).map((page) => `<li><a href="${page.id}/">${page.title}</a></li>`);
      return `<div><h3>${group}</h3><ul>${items.join("")}</ul></div>`;
    })
    .join("\n        ");
  const features = text.features
    .map(([page, name, line]) => `<li><a href="${page}/"><strong>${name}</strong><span>${line}</span></a></li>`)
    .join("\n        ");
  const install = Object.keys(codes).map((language) => `<code class="${language}">${escape(snippets.install[language])}</code>`).join("");

  return layout(id, {
    title: text.title,
    description: text.description,
    kind: "home",
    main: `  <main id="content">
    <section class="hero">
      <div class="promise">
        <h1>${text.headline}</h1>
        <p>${text.lead}</p>
        ${Object.entries(codes).map(([language, name]) => `<a class="button ${language}" href="${language}/">${text.startWith} Laravel ${name}${icons.forward}</a>`).join("")}
      </div>
      <div class="try">
        <p>${text.choose}</p>
        ${languageSwitch(text, "Laravel ")}
        <div class="command" dir="ltr">${install}${copyButton(text)}</div>
        ${figure("model", text)}
      </div>
    </section>
    <section class="day">
      <h2>${text.day}</h2>
      <p>${text.dayLead}</p>
      ${board(text)}
    </section>
    <section class="does">
      <h2>${text.does}</h2>
      <ul>
        ${features}
      </ul>
    </section>
    <section class="index" id="guide">
      <h2>${text.index}</h2>
      <div>
        ${guide}
      </div>
    </section>
    ${footer(id)}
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
    one ? `<a class="${name}" href="../${one.id}/"><span>${label}</span><strong>${one.title}</strong></a>` : "<span></span>";

  return layout(id, {
    at: `${page.id}/`,
    title: `${text.titles[page.id]} | Laravel Jalali`,
    headline: text.titles[page.id],
    description: page.summary,
    kind: "docs",
    main: `  <div class="columns">
    <aside id="menu">
      <nav aria-label="${text.guide}">
        ${menu}
      </nav>
    </aside>
    <main id="content">
      <h1>${text.titles[page.id]}</h1>
      <p class="lead">${page.summary}</p>
      <div class="text">
${body}
      </div>
      <nav class="steps" aria-label="${text.previousPage} / ${text.nextPage}">${step(pages[index - 1], text.previousPage, "previous")}${step(pages[index + 1], text.nextPage, "next")}</nav>
      ${footer(id)}
    </main>
    <div class="side">
      <button type="button" class="markdown">${icons.copy}<span>${text.markdown}</span></button>
      ${contents.length > 1 ? `<nav class="toc" aria-label="${text.onPage}"><strong>${text.onPage}</strong><ul>${toc}</ul></nav>` : ""}
    </div>
  </div>`,
  });
}

const addresses = [];
const index = [];
for (const id of Object.keys(languages)) {
  const text = languages[id];
  const root = id === "en" ? docs : path.join(docs, id);
  const pages = pagesOf(id);
  const write = (name, content) => {
    fs.mkdirSync(path.dirname(path.join(root, name)), { recursive: true });
    fs.writeFileSync(path.join(root, name), content);
  };
  const list = pages.map((page) => `- [${text.titles[page.id]}](${text.url}${page.id}/index.md): ${page.summary}`).join("\n");

  write("index.html", homePage(id, pages));
  write("index.md", `# ${text.title}\n\n${text.description}\n\n${text.lead}\n\n${list}\n`);
  addresses.push("");
  pages.forEach((page, at) => {
    write(`${page.id}/index.html`, docsPage(id, pages, at));
    write(`${page.id}/index.md`, markdown(page, text));
    if (id === "en") addresses.push(`${page.id}/`);
  });
  index.push(`## ${text.index}\n\n${list}`);
  write("search.json", JSON.stringify(pages.flatMap((page) => sections(page, article(page, text).body))));
}
addresses.pop();

// The skill teaches the package to an agent that works on an application: https://agentskills.io
const skill = path.join(__dirname, "../../.agents/skills/laravel-jalali/SKILL.md");
fs.mkdirSync(path.dirname(skill), { recursive: true });
fs.writeFileSync(skill, written(fs.readFileSync(path.join(__dirname, "skill.md"), "utf8")));

// llms-full.txt is the English guide in one file.
fs.writeFileSync(
  path.join(docs, "llms-full.txt"),
  pagesOf("en")
    .map((page) => markdown(page, languages.en).trim())
    .join("\n\n---\n\n") + "\n",
);

// llms.txt lists the pages for language models, as https://llmstxt.org describes.
fs.writeFileSync(
  path.join(docs, "llms.txt"),
  `# laravel-jalali\n\n> ${languages.en.description}\n\n${index.join("\n\n")}\n\n## Source\n\n- [The whole guide in one file](${site}llms-full.txt)\n- [Skill for coding agents](https://raw.githubusercontent.com/m-negahi/laravel-jalali/main/.agents/skills/laravel-jalali/SKILL.md)\n- [Repository](${repository})\n- Author: ${languages.en.author}\n`,
);

const alternates = (at) =>
  [
    ["en", languages.en.url],
    ["fa", languages.fa.url],
    ["x-default", languages.en.url],
  ]
    .map(([language, url]) => `    <xhtml:link rel="alternate" hreflang="${language}" href="${url}${at}"/>`)
    .join("\n");
fs.writeFileSync(
  path.join(docs, "sitemap.xml"),
  `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">
${Object.values(languages)
  .flatMap(({ url }) => addresses.map((at) => `  <url>\n    <loc>${url}${at}</loc>\n${alternates(at)}\n  </url>`))
  .join("\n")}
</urlset>
`,
);

// GitHub Pages shows 404.html at any depth, so its links are whole addresses.
fs.writeFileSync(
  path.join(docs, "404.html"),
  `<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <meta name="robots" content="noindex">
  <title>Page not found | Laravel Jalali</title>
  <link rel="icon" href="${site}images/icon.svg" type="image/svg+xml">
  <link rel="stylesheet" href="${site}style.css">
</head>
<body class="lost">
  <main>
    <h1>This page isn’t in the calendar<span class="dot">.</span></h1>
    <p><a class="button" href="${site}">Go to the first page${icons.forward}</a></p>
    <p lang="fa" dir="rtl"><a href="${languages.fa.url}">این صفحه وجود ندارد. رفتن به صفحهٔ اول</a></p>
  </main>
</body>
</html>
`,
);
