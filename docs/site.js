"use strict";

const root = document.documentElement;
const persian = root.lang === "fa";
const DAY = 86400000;

// The language of the code

function show(language) {
  root.dataset.code = language;
  for (const button of document.querySelectorAll("button[data-code]")) {
    button.setAttribute("aria-pressed", button.dataset.code === language);
  }
}

show(root.dataset.code);

document.addEventListener("click", ({ target }) => {
  if (target.matches("button[data-code]")) {
    // The block that was clicked stays where it is while the ones above it change.
    const top = target.getBoundingClientRect().top;
    show(target.dataset.code);
    scrollBy({ top: target.getBoundingClientRect().top - top, behavior: "instant" });
    try {
      localStorage.setItem("code", target.dataset.code);
    } catch {}
  }
  const output = target.closest?.(".output");
  if (output) copied(output, [...output.querySelectorAll("b")].find((value) => value.offsetParent).innerText);
  else if (target.matches(".command .copy")) copied(target, target.parentElement.querySelector(`.${root.dataset.code}`).innerText);
  else if (target.matches(".copy")) copied(target, target.closest("figure").querySelector(`pre.${root.dataset.code}`).innerText);
});

async function copied(button, text) {
  const label = button.querySelector("span") ?? button;
  const before = label.textContent;
  if (before === button.dataset.copied) return;
  await navigator.clipboard.writeText(text);
  label.textContent = button.dataset.copied;
  setTimeout(() => (label.textContent = before), 1500);
}

document.querySelector(".markdown")?.addEventListener("click", async ({ currentTarget }) => {
  copied(currentTarget, await (await fetch("index.md")).text());
});

// Light and dark

document.querySelector(".theme").addEventListener("click", () => {
  const dark = root.dataset.theme ? root.dataset.theme === "dark" : matchMedia("(prefers-color-scheme: dark)").matches;
  root.dataset.theme = dark ? "light" : "dark";
  try {
    localStorage.setItem("theme", root.dataset.theme);
  } catch {}
});

// The menu of a narrow screen

const menu = document.querySelector(".menu");
function toggle(open) {
  document.body.classList.toggle("opened", open);
  menu.setAttribute("aria-expanded", open);
}
menu?.addEventListener("click", () => toggle(!document.body.classList.contains("opened")));

// The search

const finder = document.querySelector(".finder");
const query = finder.querySelector("input");
const found = finder.querySelector("ol");
let entries = null;

// A search finds Persian text however its letters and digits were typed.
const plain = (text) =>
  text
    .toLowerCase()
    .replace(/[۰-۹]/g, (digit) => "۰۱۲۳۴۵۶۷۸۹".indexOf(digit))
    .replace(/ي/g, "ی")
    .replace(/ك/g, "ک")
    .replace(/\u200c/g, " ");

async function find() {
  finder.showModal();
  query.select();
  entries ??= await (await fetch(`${document.body.dataset.home}search.json`)).json();
  search();
}

function search() {
  const words = plain(query.value).split(/\s+/).filter(Boolean);
  const results = entries
    .map((entry, order) => {
      const title = plain(`${entry.page} ${entry.title}`);
      const text = plain(entry.text);
      const score = words.reduce((sum, word) => (title.includes(word) ? sum + 10 : text.includes(word) ? sum + 1 : -Infinity), 0);
      return { entry, order, text, score };
    })
    .filter(({ score, entry }) => (words.length ? score > 0 : entry.title === "" || entry.url.endsWith("/")))
    .sort((one, other) => other.score - one.score || one.order - other.order)
    .slice(0, 12);

  found.replaceChildren(
    ...results.map(({ entry, text }, index) => {
      const link = document.createElement("a");
      link.href = document.body.dataset.home + entry.url;
      link.setAttribute("aria-selected", index === 0);
      const title = document.createElement("strong");
      title.textContent = entry.title ? `${entry.page}: ${entry.title}` : entry.page;
      const line = document.createElement("span");
      const at = words.length ? text.indexOf(words[0]) : -1;
      const from = Math.max(0, at - 30);
      if (at < 0) line.textContent = entry.text.slice(0, 120);
      else {
        const match = document.createElement("mark");
        match.textContent = entry.text.slice(at, at + words[0].length);
        line.append((from ? "… " : "") + entry.text.slice(from, at), match, entry.text.slice(at + words[0].length, at + 120));
      }
      link.append(title, line);
      const item = document.createElement("li");
      item.append(link);
      return item;
    }),
  );
  if (!results.length) {
    const none = document.createElement("li");
    none.className = "none";
    none.textContent = finder.dataset.nothing;
    found.append(none);
  }
}

for (const button of document.querySelectorAll("button.search")) button.addEventListener("click", find);
query.addEventListener("input", () => entries && search());
finder.addEventListener("click", ({ target }) => {
  if (target === finder || target.closest("li a")) finder.close();
});
finder.addEventListener("keydown", (event) => {
  const links = [...found.querySelectorAll("a")];
  const at = links.findIndex((link) => link.getAttribute("aria-selected") === "true");
  // Escape would only empty the field at first.
  if (event.key === "Escape") finder.close();
  if (event.key === "Enter" && event.target === query) {
    event.preventDefault();
    links[at]?.click();
  }
  const step = { ArrowDown: 1, ArrowUp: -1 }[event.key];
  if (!step || !links.length) return;
  event.preventDefault();
  const next = links[(at + step + links.length) % links.length];
  links[at].setAttribute("aria-selected", "false");
  next.setAttribute("aria-selected", "true");
  next.scrollIntoView({ block: "nearest" });
});
document.addEventListener("keydown", (event) => {
  if (event.key === "Escape" && document.body.classList.contains("opened")) toggle(false);
  if (event.code === "KeyK" && (event.metaKey || event.ctrlKey)) {
    event.preventDefault();
    if (!finder.open) find();
  } else if (event.key === "/" && !event.target.matches("input, select") && !finder.open) {
    event.preventDefault();
    find();
  }
});

// The calendar, which counts as the packages do

const yearDays = (year) => 365 * (year - 1) + Math.floor((8 * year + 21) / 33);
const isLeap = (year) => yearDays(year + 1) - yearDays(year) === 366;
const monthDays = (year, month) => (month <= 6 ? 31 : month <= 11 || isLeap(year) ? 30 : 29);
const unixDays = ({ year, month, day }) => yearDays(year) + day - 1 - 492268 + (month <= 7 ? 31 * (month - 1) : 30 * (month - 1) + 6);

function fromUnixDays(days) {
  days += 492268;
  let year = 1 + Math.floor((33 * days + 3) / 12053);
  while (yearDays(year) > days) year--;
  while (yearDays(year + 1) <= days) year++;
  days -= yearDays(year);

  return days < 186
    ? { year, month: Math.floor(days / 31) + 1, day: (days % 31) + 1 }
    : { year, month: Math.floor((days - 186) / 30) + 7, day: ((days - 186) % 30) + 1 };
}

const months = persian
  ? ["فروردین", "اردیبهشت", "خرداد", "تیر", "مرداد", "شهریور", "مهر", "آبان", "آذر", "دی", "بهمن", "اسفند"]
  : ["Farvardin", "Ordibehesht", "Khordad", "Tir", "Mordad", "Shahrivar", "Mehr", "Aban", "Azar", "Dey", "Bahman", "Esfand"];
const weekdays = persian
  ? ["شنبه", "یکشنبه", "دوشنبه", "سه‌شنبه", "چهارشنبه", "پنجشنبه", "جمعه"]
  : ["Saturday", "Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday"];
const weekday = (days) => (((days + 5) % 7) + 7) % 7;
const digits = (number) => (persian ? String(number).replace(/\d/g, (digit) => "۰۱۲۳۴۵۶۷۸۹"[digit]) : String(number));
const words = (date) => `${weekdays[weekday(unixDays(date))]} ${digits(date.day)} ${months[date.month - 1]} ${digits(date.year)}`;

// The calendar: one month at a time, and what the package makes of the picked day

const board = document.querySelector(".board");
if (board) calendar();

function calendar() {
  const FIRST = unixDays({ year: 1, month: 1, day: 1 });
  const LAST = unixDays({ year: 1700, month: 1, day: 1 }) - 1;
  const $ = (selector) => board.querySelector(selector);
  const today = Math.floor((Date.now() + 3.5 * 3600000) / DAY);
  const days = $(".days");
  const yearInput = $(".year input");
  const field = $(".find input");
  const problem = $("#find-error");
  const facts = $(".picked dl");
  const gregorianText = (number, options) => new Date(number * DAY).toLocaleDateString("en-GB", { ...options, timeZone: "UTC" });
  let picked = today;
  let view = fromUnixDays(today);

  const tabs = months.map((name, index) => {
    const button = document.createElement("button");
    button.type = "button";
    button.textContent = name;
    button.addEventListener("click", () => look(view.year, index + 1));
    return button;
  });
  $(".months").append(...tabs);

  function cell(role, text = "") {
    const span = document.createElement("span");
    span.setAttribute("role", role);
    span.textContent = text;
    return span;
  }

  function row(cells) {
    const line = document.createElement("div");
    line.setAttribute("role", "row");
    line.append(...cells);
    return line;
  }

  // As in the packages, a holiday is on a fixed day of the year, or on one date.
  const holidays = JSON.parse(board.dataset.holidays);
  function holiday(number) {
    const { year, month, day } = fromUnixDays(number);
    const fixed = `${String(month).padStart(2, "0")}-${String(day).padStart(2, "0")}`;
    return [holidays[fixed], holidays[`${year}-${fixed}`]].filter(Boolean).join(persian ? "، " : ", ");
  }

  function look(year, month) {
    if (year < 1 || year > 1699) return;
    view = { year, month };
    const first = unixDays({ year, month, day: 1 });
    const length = monthDays(year, month);
    const cells = Array.from({ length: weekday(first) }, () => cell("gridcell"));
    // The day that the Tab key reaches: the picked one, or the first of another month.
    const reached = picked >= first && picked < first + length ? picked : first;

    for (let number = first; number < first + length; number++) {
      const date = fromUnixDays(number);
      const button = document.createElement("button");
      button.type = "button";
      button.dataset.days = number;
      button.setAttribute("role", "gridcell");
      const off = holiday(number);
      const label = [words(date), gregorianText(number, { day: "numeric", month: "long", year: "numeric" }), off];
      button.setAttribute("aria-label", label.filter(Boolean).join(", "));
      button.title = off;
      button.classList.toggle("holiday", off !== "");
      button.setAttribute("aria-selected", number === picked);
      if (number === today) button.setAttribute("aria-current", "date");
      button.tabIndex = number === reached ? 0 : -1;
      button.classList.toggle("friday", weekday(number) === 6);
      const small = document.createElement("small");
      small.textContent = new Date(number * DAY).getUTCDate();
      button.append(digits(date.day), small);
      cells.push(button);
    }
    if (month === 12 && length === 29) {
      const missing = cell("gridcell", digits(30));
      missing.className = "missing";
      missing.title = board.dataset.missing;
      cells.push(missing);
    }
    while (cells.length % 7) cells.push(cell("gridcell"));

    const heading = row(weekdays.map((name) => cell("columnheader", persian ? name[0] : name.slice(0, 3))));
    days.replaceChildren(heading, ...Array.from({ length: cells.length / 7 }, (_, week) => row(cells.slice(week * 7, week * 7 + 7))));
    $(".head h3").textContent = `${months[month - 1]} ${digits(year)}`;
    const ends = [first, first + length - 1].map((number) => gregorianText(number, { month: "short", year: "numeric" }));
    $(".head .span").textContent = ends[0] === ends[1] ? ends[0] : ends.join(" – ");
    $(".kind").textContent = isLeap(year) ? board.dataset.leap : board.dataset.common;
    yearInput.value = year;
    tabs.forEach((tab, index) => tab.setAttribute("aria-pressed", index + 1 === month));
    // On a narrow screen the months scroll sideways.
    const strip = $(".months");
    const tab = tabs[month - 1];
    strip.scrollLeft += tab.getBoundingClientRect().left + tab.offsetWidth / 2 - strip.getBoundingClientRect().left - strip.clientWidth / 2;
  }

  function pick(number, focus = false) {
    picked = Math.min(Math.max(number, FIRST), LAST);
    const date = fromUnixDays(picked);
    const { year, month, day } = date;
    look(year, month);
    if (focus) days.querySelector("[aria-selected=true]").focus();

    const pad = (value, length = 2) => String(value).padStart(length, "0");
    const ordinal = picked - unixDays({ year, month: 1, day: 1 }) + 1;
    const week = Math.floor((ordinal + weekday(unixDays({ year, month: 1, day: 1 })) + 6) / 7);
    const distance = picked - today;
    const names = ["شنبه", "یکشنبه", "دوشنبه", "سه شنبه", "چهارشنبه", "پنج شنبه", "جمعه"];
    const persianMonths = ["فروردین", "اردیبهشت", "خرداد", "تیر", "مرداد", "شهریور", "مهر", "آبان", "آذر", "دی", "بهمن", "اسفند"];

    $(".picked strong").textContent = words(date);
    $(".gregorian").textContent = gregorianText(picked, { weekday: "long", day: "numeric", month: "long", year: "numeric" });
    facts.replaceChildren(
      ...(persian
        ? [
            ["روز سال", digits(ordinal)],
            ["هفتهٔ سال", digits(week)],
            ["فصل", ["بهار", "تابستان", "پاییز", "زمستان"][Math.ceil(month / 3) - 1]],
            ["تا امروز", distance ? `${digits(Math.abs(distance))} روز ${distance > 0 ? "بعد" : "قبل"}` : "امروز"],
          ]
        : [
            ["Day of year", ordinal],
            ["Week", week],
            ["Season", ["Spring", "Summer", "Autumn", "Winter"][Math.ceil(month / 3) - 1]],
            [
              "From today",
              distance ? `${Math.abs(distance)} ${Math.abs(distance) === 1 ? "day" : "days"} ${distance > 0 ? "later" : "ago"}` : "Today",
            ],
          ]
      )
        .concat(holiday(picked) ? [[board.dataset.holiday, holiday(picked)]] : [])
        .map(([name, value]) => {
          const pair = document.createElement("div");
          const term = document.createElement("dt");
          const detail = document.createElement("dd");
          term.textContent = name;
          detail.textContent = value;
          pair.append(term, detail);
          if (name === board.dataset.holiday) pair.className = "whole";
          return pair;
        }),
    );
    $("[data-output=code] .go").textContent = `jalali.D(${year}, ${month}, ${day})`;
    $("[data-output=code] .rust").textContent = `jalali!(${year}/${month}/${day})`;
    $("[data-output=short] b").textContent = `${pad(year, 4)}/${pad(month)}/${pad(day)}`;
    $("[data-output=long] b").textContent = `${names[weekday(picked)]} ${day} ${persianMonths[month - 1]} ${year}`;
    $("[data-output=stored] b").textContent = new Date(picked * DAY).toISOString().slice(0, 10);
  }

  // read takes a date of either calendar, in any digits. A year from 1700 is Gregorian, as in the packages.
  function read(text) {
    const latin = text.replace(/[۰-۹]/g, (digit) => "۰۱۲۳۴۵۶۷۸۹".indexOf(digit)).replace(/[٠-٩]/g, (digit) => "٠١٢٣٤٥٦٧٨٩".indexOf(digit));
    const match = latin.trim().match(/^(\d{1,4})\s*[-/.]\s*(\d{1,2})\s*[-/.]\s*(\d{1,2})$/);
    if (!match) return { error: board.dataset.unread };
    const [year, month, day] = match.slice(1).map(Number);
    if (year >= 1700) {
      const date = new Date(Date.UTC(year, month - 1, day));
      const number = date.getTime() / DAY;
      return date.getUTCMonth() === month - 1 && number <= LAST ? { number } : { error: board.dataset.missing };
    }
    const real = year >= 1 && month >= 1 && month <= 12 && day >= 1 && day <= monthDays(year, month);
    return real ? { number: unixDays({ year, month, day }) } : { error: board.dataset.missing };
  }

  $(".find").addEventListener("submit", (event) => {
    event.preventDefault();
    const { number, error = "" } = read(field.value);
    problem.textContent = error;
    field.setAttribute("aria-invalid", error !== "");
    if (error) field.focus();
    else pick(number);
  });
  field.addEventListener("input", () => {
    problem.textContent = "";
    field.removeAttribute("aria-invalid");
  });

  const step = (count) => {
    const month = view.year * 12 + view.month - 1 + count;
    look(Math.floor(month / 12), (month % 12) + 1);
  };
  board.addEventListener("click", ({ target }) => {
    const button = target.closest("button");
    if (button?.dataset.days) pick(Number(button.dataset.days), true);
    else if (button?.dataset.month) step(Number(button.dataset.month));
    else if (button?.dataset.year) step(12 * Number(button.dataset.year));
    else if (button?.matches(".today")) pick(today);
  });
  yearInput.addEventListener("change", () => {
    const year = Number(yearInput.value.replace(/[۰-۹]/g, (digit) => "۰۱۲۳۴۵۶۷۸۹".indexOf(digit)));
    if (Number.isInteger(year) && year >= 1 && year <= 1699) look(year, view.month);
    else yearInput.value = view.year;
  });
  days.addEventListener("keydown", (event) => {
    const at = Number(event.target.dataset.days);
    const side = persian ? -1 : 1;
    const date = fromUnixDays(at);
    const sameDay = (count) => {
      const month = date.year * 12 + date.month - 1 + count;
      const to = { year: Math.floor(month / 12), month: (month % 12) + 1 };
      return unixDays({ ...to, day: Math.min(date.day, monthDays(to.year, to.month)) });
    };
    const to = {
      ArrowRight: () => at + side,
      ArrowLeft: () => at - side,
      ArrowDown: () => at + 7,
      ArrowUp: () => at - 7,
      Home: () => at - weekday(at),
      End: () => at + 6 - weekday(at),
      PageDown: () => sameDay(1),
      PageUp: () => sameDay(-1),
    }[event.key];
    if (!to || !at) return;
    event.preventDefault();
    pick(to(), true);
  });
  pick(today);
}

// The part of the page that is being read

const links = new Map([...document.querySelectorAll(".toc a")].map((link) => [link.hash.slice(1), link]));
const headings = [...document.querySelectorAll(".text h2[id]")];
function mark() {
  const end = scrollY + innerHeight >= root.scrollHeight - 4;
  const current = end
    ? headings.at(-1)
    : (headings.findLast((heading) => heading.getBoundingClientRect().top < innerHeight / 3) ?? headings[0]);
  for (const [id, link] of links) {
    if (id === current.id) link.setAttribute("aria-current", "true");
    else link.removeAttribute("aria-current");
  }
}
if (links.size) {
  addEventListener("scroll", mark, { passive: true });
  mark();
}
