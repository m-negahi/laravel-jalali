# Use Laravel Jalali with AI agents

Teach a coding agent, such as Claude Code, Cursor, or Codex, to use the package without guessing.

## Add the skill

Laravel Go and Laravel Rust applications keep instructions for agents in `AGENTS.md` and `.agents/skills`. This package has a skill for that folder. Paste this into your agent:

```text
Download https://raw.githubusercontent.com/m-negahi/laravel-jalali/main/.agents/skills/laravel-jalali/SKILL.md into .agents/skills/laravel-jalali/SKILL.md, list `laravel-jalali` under the Skills section of AGENTS.md if it isn't already there, and use it for every Jalali date in this application.
```

The skill has the rules of the package and its code in both languages, which the tests compile.

## Give it the whole guide

- [llms.txt](https://m-negahi.github.io/laravel-jalali/llms.txt) lists the pages, each with a Markdown copy.
- [llms-full.txt](https://m-negahi.github.io/laravel-jalali/llms-full.txt) has the whole guide in one file, for an assistant without access to your project.

Every page also has a "Copy as Markdown" button on a wide screen.

## Change the package with an agent

The repository's [AGENTS.md](https://github.com/m-negahi/laravel-jalali/blob/main/AGENTS.md) explains its layout, checks, and rules. The [contribution guide](https://github.com/m-negahi/laravel-jalali/blob/main/CONTRIBUTING.md) says how a change gets in.

