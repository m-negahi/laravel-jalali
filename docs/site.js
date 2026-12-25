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
  if (target.matches(".command .copy")) copied(target, target.parentElement.querySelector(`.${root.dataset.code}`).innerText);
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

// The board

const board = document.querySelector(".board");
if (board) calendar();

function calendar() {
  const FIRST = unixDays({ year: 1, month: 1, day: 1 });
  const LAST = unixDays({ year: 1700, month: 1, day: 1 }) - 1;
  const days = board.querySelector(".days");
  const yearInput = board.querySelector(".year input");
  const monthInput = board.querySelector("select");
  monthInput.append(...months.map((name, index) => new Option(name, index + 1)));
  board.querySelector(".week").replaceChildren(
    ...weekdays.map((name) => {
      const label = document.createElement("span");
      label.textContent = persian ? name[0] : name.slice(0, 2);
      return label;
    }),
  );
  const dateInput = board.querySelector(".convert input");
  const today = fromUnixDays(Math.floor((Date.now() + 3.5 * 3600000) / DAY));
  let picked = today;
  let drawn = null;

  function draw(year) {
    days.replaceChildren(
      ...months.map((name, index) => {
        const month = index + 1;
        const row = document.createElement("div");
        row.className = "month";
        row.style.setProperty("--first", weekday(unixDays({ year, month, day: 1 })) + 1);
        row.setAttribute("role", "row");
        const label = document.createElement("span");
        label.setAttribute("role", "rowheader");
        label.textContent = name;
        row.append(label);
        for (let day = 1; day <= monthDays(year, month); day++) {
          const date = { year, month, day };
          const button = document.createElement("button");
          button.type = "button";
          button.setAttribute("role", "gridcell");
          button.setAttribute("aria-label", words(date));
          button.dataset.days = unixDays(date);
          button.textContent = digits(day);
          button.tabIndex = -1;
          button.classList.toggle("friday", weekday(unixDays(date)) === 6);
          button.classList.toggle("now", unixDays(date) === unixDays(today));
          row.append(button);
        }
        if (month === 12 && !isLeap(year)) {
          const missing = document.createElement("span");
          missing.className = "missing";
          row.append(missing);
        }
        return row;
      }),
    );
    board.querySelector(".kind").textContent = isLeap(year) ? board.dataset.leap : board.dataset.common;
    yearInput.value = year;
    drawn = year;
  }

  function pick(number, focus = false) {
    picked = fromUnixDays(Math.min(Math.max(number, FIRST), LAST));
    if (picked.year !== drawn) draw(picked.year);
    number = unixDays(picked);

    monthInput.value = picked.month;
    [...days.children].forEach((row, index) => row.classList.toggle("current", index + 1 === picked.month));
    const before = days.querySelector("[aria-selected=true]");
    before?.setAttribute("aria-selected", "false");
    if (before) before.tabIndex = -1;
    const button = days.querySelector(`[data-days="${number}"]`);
    button.setAttribute("aria-selected", "true");
    button.tabIndex = 0;
    if (focus) button.focus();

    const gregorian = new Date(number * DAY);
    const { year, month, day } = picked;
    board.querySelector(".picked strong").textContent = words(picked);
    board.querySelector(".gregorian").textContent = gregorian.toLocaleDateString("en-GB", {
      weekday: "long",
      day: "numeric",
      month: "long",
      year: "numeric",
      timeZone: "UTC",
    });
    board.querySelector(".picked .go").textContent = `jalali.MustDate(${year}, ${month}, ${day})`;
    board.querySelector(".picked .rust").textContent = `JalaliDate::new(${year}, ${month}, ${day})?`;
    dateInput.value = gregorian.toISOString().slice(0, 10);
  }

  function inYear(year) {
    const month = picked.month;
    pick(unixDays({ year, month, day: Math.min(picked.day, monthDays(year, month)) }));
  }

  days.addEventListener("click", ({ target }) => target.dataset.days && pick(Number(target.dataset.days)));
  days.addEventListener("keydown", (event) => {
    const forward = persian ? "ArrowLeft" : "ArrowRight";
    const back = persian ? "ArrowRight" : "ArrowLeft";
    const step = { [forward]: 1, [back]: -1, ArrowDown: 30, ArrowUp: -30 }[event.key];
    if (!step) return;
    event.preventDefault();
    if (Math.abs(step) === 1) return pick(unixDays(picked) + step, true);
    const month = picked.month + Math.sign(step);
    if (month >= 1 && month <= 12) {
      pick(unixDays({ year: picked.year, month, day: Math.min(picked.day, monthDays(picked.year, month)) }), true);
    }
  });
  board.querySelector(".year").addEventListener("click", ({ target }) => {
    if (target.dataset.step) inYear(Math.min(Math.max(picked.year + Number(target.dataset.step), 1), 1699));
    if (target.matches(".today")) pick(unixDays(today));
  });
  yearInput.addEventListener("change", () => {
    const year = Math.trunc(Number(yearInput.value));
    if (year >= 1 && year <= 1699) inYear(year);
    else yearInput.value = picked.year;
  });
  monthInput.addEventListener("change", () => {
    const month = Number(monthInput.value);
    pick(unixDays({ year: picked.year, month, day: Math.min(picked.day, monthDays(picked.year, month)) }));
  });
  dateInput.addEventListener("change", () => {
    const time = Date.parse(dateInput.value);
    if (!Number.isNaN(time) && time / DAY >= FIRST && time / DAY <= LAST) pick(time / DAY);
  });
  pick(unixDays(today));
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
