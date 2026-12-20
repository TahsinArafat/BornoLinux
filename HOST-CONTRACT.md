# Linux input contract

```
synthetic replay / future desktop adapter
              │ normalized events
        borno_linux::InputContext (one per editor)
              │ typed key / edit / boundary
         borno_core::Session (portable Rust)
              │ preedit, clear, commit, or no edit
          adapter updates the same editor
```

- Create a separate context per actual editor. It starts inactive. A host must
  retain its own context identity and route any result only to that editor.
  The returned revision is local to a context: use identity **and** revision
  for future asynchronous work, not the revision as a global ID. The API
  has no background tasks.
- Apply the returned action first. On a key with `consumed = false`, forward
  the **original** event unchanged after applying the action. For example, a
  shortcut can finish a prior draft without swallowing the shortcut. Never
  append the key a second time when the engine consumed it.
- Commit replaces the preedit owned by this editor, or inserts when no preedit
  exists. Clear removes only this context's preedit. Never delete neighboring,
  committed, or foreign text. When ownership is already lost, `host_reset`
  forgets the draft without returning a document edit. Exact caret/ownership
  reconciliation is the future adapter's responsibility.
- On focus loss or entry into protected/password input, discard unfinished
  text (don't commit it to the next editor), and apply any clear to the old
  editor only if that editor still owns the preedit. Stop sending key text to
  the engine in a protected field. The blocked mode itself ignores even an
  accidental input event. An explicit layout change commits any literal
  preedit to the same editor first.
- `KeyEvent.evdev_code` is a caller-supplied Linux **evdev** number; e.g.
  A is 30. It is not a keysym. X11-compatible XKB uses an offset of 8; a
  future adapter must normalize its own event convention, with tests.
  Shift and logical Level3/AltGr select the fixed layers. Never interpret
  ordinary Alt or a remapped Compose key as Level3. Ctrl, ordinary Alt,
  Super and other reserved chords remain shortcuts. Releases and physical
  modifiers do not alter the draft; repeats are repeated presses.
- For phonetic layouts `text` is the framework's decoded keystroke, not
  surrounding text or paste contents. Non-translatable text is passed
  through. Fixed layouts ignore decoded text for the 47 ANSI positions;
  unsupported keys remain with the host.
- The library has no log, filesystem, clipboard, device or network
  integration. Source for the numeric input assignments:
  [Linux UAPI v6.12](https://github.com/torvalds/linux/blob/v6.12/include/uapi/linux/input-event-codes.h).
  [libxkbcommon documents the example X11 offset](https://xkbcommon.org/doc/current/xkbcommon_8h.html).

## Replay format

One event per line. Each `TAB` below is a literal tab. Empty lines and lines
beginning with `#` are ignored. Start with `focus<TAB>editable`.

| Input line | Effect |
| --- | --- |
| `focus<TAB>editable`, `focus<TAB>inactive`, or `focus<TAB>protected` | Update focus and discard old preedit if one exists. |
| `layout<TAB>NAME` | Select a layout, committing the old literal preedit first. |
| `text<TAB>a` | A decoded text event without a physical number. |
| `press<TAB>CODE<TAB>MODS<TAB>TEXT` | A normalized key; omit the final tab and text when absent. |
| `repeat` or `release` in place of `press` | A repeat or release. |
| `commit`, `cancel`, or `reset` | Commit, clear, or discard a mark already removed by the host. |

`MODS` is `-`, `shift`, `level3`, `shift+level3` or `shortcut`. Output has
four tab-separated columns: revision, `consumed`/ `pass`, action, and a JSON
string containing only the engine's output text. A synthetic `pass` record
does not inject a key anywhere. The replay rejects malformed input and lines
beyond 4 KiB; the streaming text converter limits individual lines to 8 MiB.
