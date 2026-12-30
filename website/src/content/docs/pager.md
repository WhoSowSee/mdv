---
title: "Pager and editor"
description: "Complete navigation, search, outline, selection, refresh and editor controls."
slug: "pager"
group: "Reading"
order: 11
---

## Open the built-in pager

```sh
mdv --pager README.md
```

A bare `--pager` uses `MDV_PAGER` when it is set, otherwise the default backend. Select the built-in backend explicitly with:

```sh
mdv --pager=builtin README.md
```

The status bar follows the document theme. This preview uses `catppuccin`. To change just the status bar colors, edit the [pager palette](../theme-reference/) in your theme.

<div data-mdv-preview="builtin-pager"></div>

## Find your way around

| Key | Action |
| --- | --- |
| `?` | Open or close help. |
| `/` or `Ctrl+F` | Search forward. |
| `Ctrl+R` or `Alt+/` | Search backward. |
| `t` | Toggle the table of contents. |
| `:` | Jump to a Markdown source line. |
| `l` | Cycle line-number modes. |
| `r` | Refresh the current file. |
| `Esc` | Close the current panel or mode before exiting. |
| `k` / `Up`, `j` / `Down` | One row up/down. |
| `b` / `PageUp`, `f` / `PageDown` | One page up/down. |
| `u` / `Ctrl+U`, `d` / `Ctrl+D` | Half a page up/down. |
| `g` / `Home`, `G` / `End` | Top/bottom of the document. |
| `h` / `Left`, `Right` | Horizontal scrolling; `l` is reserved for line numbers in mdv. |
| `n` | Follow the search direction. |
| `N` or `p` | Move in the opposite direction. |
| `q` | Exit the pager. |

The help panel shows the available controls for the current view.
[Key bindings](../configuration/#customize-keys) can be changed in `keybindings.yaml`.

Type a number before a movement key to set the distance for that command.
For example, `10j` scrolls down ten rows and `5k` scrolls up five.
After confirming a search, `2n` moves two matches in the search direction and `2p` moves two in the opposite direction.
With the outline open, `1` through `9` select sections instead.

## Copy text

Select rendered text, then use `c`, `Ctrl+C` or right-click to copy it. `Ctrl+A` selects the whole rendered document, including content outside the viewport.

Copied text excludes terminal color and hyperlink escape sequences.

## Open your editor

Press `e` to open the current file in your editor. Set `MDV_EDITOR` or `EDITOR` to choose the editor command; `MDV_EDITOR` takes priority.

File actions are available for file-backed documents. A document read from standard input has no source file to open or refresh.

## Use an external pager

```sh
mdv --pager="less -R" README.md
```

An external pager receives rendered content and uses its own controls. Color-preserving options such as `less -R` belong to the external pager command.

## Search behavior

The built-in pager accepts regular expressions and previews matches while you type.
The search starts at the top row visible when you open the prompt and wraps around the document.

- `Find ↓:` selects the first match on that row or below it.
- `Find ↑:` selects the last match on that row or above it.

If the selected match was visible when you opened the search prompt, the pager keeps
your reading position as you type and when you press Enter to confirm.

For documents with more than 5,000 lines of rendered text, previews are available
when the text fits in 1 MiB including color codes and takes up at most 20,000 rows
after wrapping. Press Enter to search the entire document even without a preview.

The footer arrow shows which way `n` moves.
For example, `↑ 3/5` means the third match in document order is active. Pressing `n` selects
the second match, while `N` or `p` selects the fourth.

Search ignores case when the pattern contains literal characters and none are uppercase.
For example, `rust` finds `Rust` and `RUST`, while `Rust` matches only `Rust`.

The `S` in `error\S*` is part of the regex syntax, so the pattern also matches `ERROR_42`.
Uppercase letters in ranges such as `[A-Z]` count as literals. Use `(?i)Rust` to ignore
case explicitly or `(?-i)rust` to match lowercase only.

- Reopening search restores and selects the previous query.
- Esc keeps the draft and previewed position. Cancelling a nonempty query or entering an invalid regex preserves the previous search direction and active match.
- Outside the prompt, Esc clears search highlighting. Press Esc again to exit.
- Explicitly clearing the query prevents it from being restored.
- Drag with the left mouse button to select text, then copy; without a nonempty selection, copy leaves the clipboard unchanged.

## Table of contents

`t` toggles the outline.

- A unique top-level title is omitted; the next two distinct heading levels form sections and subsections.
- `J`/`K` or Shift+Down/Up move between sections.
- Alt+Up/Down selects adjacent entries.
- `1` through `9` select or cycle section groups.
- `D`/`U` or Alt+Shift+Down/Up scroll the outline independently.
- Clicking selects an entry; the wheel over the outline scrolls it.
- At 72 terminal columns or more the outline reserves space beside the document, otherwise it overlays the document.
- Search and source-line prompts close it.

## Reloading and source positions

Type `:N` and press Enter to highlight Markdown source line `N`. Line numbers start at 1.
If 100 is the highest source line number in the rendered document, `:9999` jumps
to line 100 and the footer shows `:100`. An empty entry, zero or a missing number
within that range produces `Line not found`.

- Esc restores the numbering view selected by `l`.
- A file-backed document can be refreshed with `r`; source changes are also watched in the built-in view.
- Reload preserves numbering and outline visibility while clearing obsolete selections and navigation highlights.
- A failed reload keeps the current document.

## Editor modes and backend selection

`MDV_EDITOR` takes precedence over `EDITOR`.

- Known GUI editors launch asynchronously; terminal editors wait for exit.
- `MDV_EDITOR_MODE=tui` forces waiting, while `gui` allows asynchronous launch for unknown commands but is rejected for known terminal editors.
- Invalid quoting, modes or commands report an error without launching.
- After editor return the document can refresh.
- [Environment variables](../environment/) describe these controls in full.

The backend is selected in order: an explicit `--pager=COMMAND`, then `MDV_PAGER`, then the built-in pager.

- `default` selects the default backend (currently built-in), and `builtin` explicitly selects it.
- `MDV_PAGER` alone does not enable paging for ordinary output.
- Empty, malformed or recursive mdv commands are errors, even when a CLI backend overrides the environment.
- External commands run directly without shell expansion and need their own color-preserving arguments.
- Redirected stdout disables paging.
- `--color never` disables decorative colors and hyperlinks while retaining navigation, selection, copying and refresh.
