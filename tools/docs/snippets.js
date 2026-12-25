// Reads snippets.md: { name: { go: "…", rust: "…" } }.
const fs = require("fs");
const path = require("path");

const snippets = {};
let name = null;
let language = null;
for (const line of fs.readFileSync(path.join(__dirname, "snippets.md"), "utf8").split("\n")) {
  if (language) {
    if (line === "```") {
      snippets[name][language] = snippets[name][language].join("\n");
      language = null;
    } else {
      snippets[name][language].push(line);
    }
  } else if (line.startsWith("## ")) {
    name = line.slice(3);
    snippets[name] = {};
  } else if (line.startsWith("```")) {
    language = line.slice(3);
    snippets[name][language] = [];
  }
}

exports.snippets = snippets;
