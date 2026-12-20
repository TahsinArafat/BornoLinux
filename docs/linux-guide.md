# Borno Guide for Ubuntu

The standalone Guide includes six interactive layouts and offline practice. The optional Direct GTK4 keyboard can type in supported desktop text fields. Opening the Guide, exploring layouts, or installing the package does not change your input method.

## Install and open

This source snapshot does not add a new installer. If you already have a
separately verified Borno package, use only one for your Ubuntu version and
processor with matching release checksums. Open the `.deb` with your package manager. In Terminal, the same action is `sudo apt install ./FILE.deb`, with `FILE.deb` replaced by the download’s exact filename. Find **Borno Guide** in the application menu, or run `borno-guide`.

## Optional Direct GTK4 setup

1. In **Borno Guide → Preferences**, select one of the six typing layouts. For phonetics, leave an ordinary Roman keyboard selected in GNOME.
2. Open **Set Up**. The Guide checks that Ubuntu 24.04 GNOME can load the installed Direct GTK4 module. This check does not route any keys or change an input setting. **Enable Direct GTK4** appears only when the check succeeds.
3. Click **Enable Direct GTK4** and review the confirmation. Borno backs up your current per-user GNOME GTK input setting before changing it. Your previous choice is retained as a fallback for GTK apps that cannot load Borno.
4. Close and reopen the affected GTK4 app. With **Borno Phonetic** selected, type `ami bangla` and press Space in a blank, ordinary text field. Expect **আমি বাংলা**. This is a GTK preference for your account; Direct GTK4 does not register a Borno entry in the Input Sources list.

Use this route only with GTK4 apps covered by the release’s compatibility notes. GTK3, Qt, Electron, browsers and sandboxed distributions do not gain Borno support from this switch. Some GTK4 applications may also use a different input path. The switch is not a test of every field or a system-wide keyboard. No external app or setting is touched by practice.

To undo it, choose **Set Up → Restore previous GTK setting**, confirm, then reopen affected apps. Borno restores exactly the prior user setting, including no override, only if it still owns the current value. If another app changed it, Borno leaves that change alone. If an earlier test set GTK to IBus, use the same restore button before opting into Direct GTK4.

## Practice all six layouts

- **Borno Phonetic, Avro Phonetic, Khipro Classic:** pick a layout, click an example, or type Roman keys to practice. The same Rust engine renders the result locally.
- **National (XKB Jatiya) and Probhat (XKB):** practice with clickable keycaps or physical US-ANSI key positions in the exercise field. Explore **Base**, **Shift**, **Right Alt (AltGr)** and **Shift + Right Alt**. The screen controls change the displayed/clickable layer; use the physical modifier when typing.
- **Latin pass-through** leaves text unchanged.

The positional samples **f h Shift+Q Shift+V h** in National and **b a Shift+L l a** in Probhat both type **বাংলা**. The Guide’s practice layout does not change the live typing layout. To switch back to Roman text in compatible apps without undoing the route, choose **Latin pass-through** in **Preferences**.

## Suggestions and emoji

Use **Preferences** to turn word or emoji suggestions off. Disabling word suggestions temporarily suppresses both. Alternatives are offered in supported composing layouts, not in the fixed or Latin layouts.

The first candidate represents your existing spelling. **Space** or ordinary **Enter** keeps it. Use **Down** or **Up** to highlight a different candidate, then **Enter** to choose it. Use **Escape** to exit candidate browsing. Try `kanna` in Borno Phonetic for the 😢 example. Nothing is selected automatically.

No practice text, typing history, candidate history or clipboard contents are saved. The small preference file is usually `~/.config/borno/preferences.ini`. Bornomala is bundled privately, not installed as a system font. Font: Codepotro/Jayed Ahsan Saad under SIL OFL 1.0; see the package notices.

## Uninstall

1. If Borno Guide changed your GTK preference, open **Set Up → Restore previous GTK setting** and confirm first.
2. Close the Guide. Remove the installed Borno package with your package manager, then reopen your GTK apps.
3. Leave Borno’s preference file in place if you may reinstall. If an earlier IBus test separately added desktop input sources, remove those old entries in GNOME **Settings → Keyboard → Input Sources**; the Direct GTK4 Guide never adds them.
