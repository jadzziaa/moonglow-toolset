---
type: Decision
title: "Area view picture for project commands, and area views held while a command has the haks closed"
description: "view_picture = true reads back the area view's own resolved color target (no second render), waits for the view to be drawn whole, and is written before run_steps closes the haks; release_haks used to reload every area view without the haks (grid only on a hak tileset) until areas_held kept the pictures."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-05T16:31:26Z }
touches: [crates/mg-ui/src/project_commands.rs, crates/mg-ui/src/area_view.rs, crates/mg-ui/src/lib.rs, crates/mg-ui/tests/app/view_picture.rs]
asks:
  - Why does the area view show only the grid while a project command runs?
  - "How does a project command get a PNG of the area view, and why is MOONGLOW_VIEW_PNG unset instead of empty?"
  - Why did my UI test hang when a project command waits for a file the test writes?
  - "How do I know an area view's picture is fully drawn, not waiting for textures?"
fingerprint: v2-b220a553028abe50
created: 2026-12-05
author: augustaugur
---
## Decided
- `view_picture = true` on a `[commands]` entry: `project_commands::start` reads the shown area view (`commands::shown_area`) with `AreaView::read_picture` (gpu.try_read_rgba of `targets.color`, the resolved Rgba8Unorm texture egui shows; COPY_SRC already set; alpha forced to 255; rows top first, as png::write_rgba wants), capped at 1920 wide by mg_image::adjust::resize, to `own_scratch_dir()/view.png` (one file, overwritten; not settings.scratch_dir, which is To Scratch's folder and opens a dialog when unset). Brightness matches the window's picture of the view.
- Unset, never empty, when there is no picture (Command::env_remove): `if defined` in cmd and `-n` in sh, and nothing inherited leaks.
- The capture happens in `start`, before `run_steps` calls `release_haks`. A view still being drawn (`AreaView::being_drawn`: reading, or targets held and `waits`, the renderer's pending counts recorded only on frames the view itself drew, since `vp.renderer.drawn` is shared) makes `run` park the command in `view_wait`; `view_wait_frame` runs it when whole or after 20 s without a picture.
- No plugin call: plugins can't read a path or send a file, so a path is useless to them; API stays 0.14.

## Cause of the grid-only view during a command
- A command without `writes = false` (TDoD's submit) -> `run_steps` -> `Moonglow::release_haks` -> `game_data_changed` let go of every area view's targets and reloaded it without the haks: an area on a hak tileset logged 'tileset ... not found' and drew only its grid until the command ended (reproduced with TDoD's haks). Fix: `Moonglow::areas_held` (set in release_haks) skips the area views' reload, target drop and redraw, and the draw shows the kept picture (`held` forces `kept` and skips size_targets); `hold_areas_end` in `reopened` reloads them. Safe because a job takes the window's input.

## Watch out
- Tests run jobs synchronously (`background_jobs` false): a command that waits for a file the test writes deadlocks inside start_job_on/finish_job. Set `app.background_jobs = true`.
- The job window covers the view's middle and dims the whole window: sample above it, and compare against black rather than the before picture.
- A ProjectCommand pushed in the same frame as OpenTab sees no view yet (no picture): step twice first.
