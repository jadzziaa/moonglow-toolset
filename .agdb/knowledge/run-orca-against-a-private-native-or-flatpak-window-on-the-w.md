---
type: Gotcha
title: Run Orca against a private native or Flatpak window on the workbench
description: "What makes a real speech check work with AT-SPI 2.62 and Flatpak, and why XkbSetMap errors alone do not diagnose the app."
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T09:11:16Z }
touches: ["crates/mg-ui/tests/desktop_windows.rs:main"]
asks:
  - How can I hear Moonglow in a private KWin session?
  - Why does desktop_windows lack DISPLAY in the Wayland Flatpak?
  - Does the Orca XkbSetMap error come from AccessKit?
fingerprint: v2-925fa926fd8ee58c
created: 2026-12-19
author: august
---
Use an isolated KWin session, accessibility bus and XDG runtime. Set org.a11y.Status.IsEnabled. Start a private Speech Dispatcher with an eSpeak NG output module and a dummy ALSA device writing PCM to the scratch folder. Start Orca before the window. Look for spoken strings and nonzero audio in addition to reading the AT-SPI tree. Orca 51.2 read Module Properties, Snap to Grid with its state and Quick Open through AT-SPI 2.62.2 on Wayland and XWayland, both native and with the test binary inside a local Flatpak. This is a test of speech production, not an assessment by a user.

Flatpak removes DISPLAY with fallback-x11 and Wayland. The test expects the offscreen display's real name as a guard even on Wayland. Pass that validated name under a different variable and export DISPLAY inside the test shell. Leave sockets alone. Use only the virtual session and bus, with the game bound read-only and no host home or network.

The XkbSetMap BadValue at Orca shutdown reproduced by handing xkbcomp the original virtual X key map with neither Orca nor Moonglow running. Check the utterances and the control run separately.
