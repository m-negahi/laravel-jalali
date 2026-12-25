// Writes ../../testdata/nowruz.csv from the Persian calendar of ICU, which Node.js includes:
// a Jalali year, the Gregorian date of its 1 Farvardin, and its number of days.
//
//     node record.js
//
// It stops at 1501, because the 33-year cycle makes 1502 a leap year, and ICU makes 1503 one.
const fs = require("fs");
const path = require("path");

const persian = new Intl.DateTimeFormat("en-u-ca-persian-nu-latn", {
  year: "numeric",
  month: "numeric",
  day: "numeric",
  timeZone: "UTC",
});
const DAY = 24 * 60 * 60 * 1000;

const starts = [];
for (let at = Date.UTC(1821, 0, 1); at < Date.UTC(2124, 0, 1); at += DAY) {
  const parts = Object.fromEntries(persian.formatToParts(at).map((part) => [part.type, part.value]));
  if (parts.month === "1" && parts.day === "1") {
    starts.push({ year: Number(parts.year), at });
  }
}

const rows = starts
  .slice(0, -1)
  .map(({ year, at }, i) => [year, new Date(at).toISOString().slice(0, 10), (starts[i + 1].at - at) / DAY].join(","));
fs.writeFileSync(path.join(__dirname, "../../testdata/nowruz.csv"), rows.join("\n") + "\n");
