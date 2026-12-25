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

let saved = null;
try {
  saved = localStorage.getItem("code");
} catch {}
show(saved === "rust" ? "rust" : "go");

document.addEventListener("click", async ({ target }) => {
  if (target.matches("button[data-code]")) {
    // The block that was clicked stays where it is while the ones above it change.
    const top = target.getBoundingClientRect().top;
    show(target.dataset.code);
    scrollBy({ top: target.getBoundingClientRect().top - top, behavior: "instant" });
    try {
      localStorage.setItem("code", target.dataset.code);
    } catch {}
  }
  if (target.matches(".copy")) {
    const label = target.textContent;
    await navigator.clipboard.writeText(target.closest("figure").querySelector(`pre.${root.dataset.code}`).innerText);
    target.textContent = target.dataset.copied;
    setTimeout(() => (target.textContent = label), 1500);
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

const FIRST = unixDays({ year: 1, month: 1, day: 1 });
const LAST = unixDays({ year: 1700, month: 1, day: 1 }) - 1;
const board = document.querySelector(".board");
const days = board.querySelector(".days");
const yearInput = board.querySelector(".year input");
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
dateInput.addEventListener("change", () => {
  const time = Date.parse(dateInput.value);
  if (!Number.isNaN(time) && time / DAY >= FIRST && time / DAY <= LAST) pick(time / DAY);
});
pick(unixDays(today));

// The contents

const contents = document.querySelector(".contents");
if (matchMedia("(max-width: 60rem)").matches) contents.open = false;
const links = new Map([...contents.querySelectorAll("a")].map((link) => [link.hash.slice(1), link]));
const headings = [...document.querySelectorAll("main :is(h2, h3)[id]")];
function mark() {
  const current = headings.findLast((heading) => heading.getBoundingClientRect().top < innerHeight / 3);
  for (const [id, link] of links) {
    if (id === current?.id) link.setAttribute("aria-current", "true");
    else link.removeAttribute("aria-current");
  }
}
addEventListener("scroll", mark, { passive: true });
mark();
