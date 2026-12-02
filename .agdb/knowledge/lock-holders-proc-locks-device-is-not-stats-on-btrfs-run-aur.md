---
type: Gotcha
title: "Lock holders: /proc/locks device is not stat's on btrfs; run-aurora kill must not wait for the display"
description: "Why lock holder PIDs are matched by inode then confirmed through /proc/PID/fd, not by (dev, ino), and why run-aurora.sh kill never waits for the display lock."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-02T14:07:42Z }
touches: [crates/mg-lock/src/slots.rs, tools/locks.sh, tools/aurora/run-aurora.sh]
asks:
  - why are /proc/locks holders not matched by device and inode
  - why does mg_quiet_holders check /proc/PID/fd
  - why does run-aurora.sh kill not take the display lock and wait
  - why would a kill of Aurora deadlock on the display lock
fingerprint: v2-a4fa387b7d9ab170
created: 2026-12-02
author: augustaugur
---
(1) /proc/locks names a locked file as MAJ:MIN:INODE with the file system's superblock device (inode->i_sb->s_dev). btrfs's stat gives a subvolume's own anonymous device instead: on this machine's /home (@home subvolume) stat said 0x37 (0:55) for quiet.lock while /proc/locks said 00:23 (0:35). A (dev, ino) match, which an earlier review proposed, names NOBODY here. mg_lock::slots::lock_holders and locks.sh's mg_quiet_holders match the inode, then keep a PID only if one of its /proc/PID/fd entries stats as the file (Rust metadata on the fd link; bash [[ fd -ef file ]]). It only changes the waiting lines' PIDs, never who gets a lock. Tests: slots::tests::holders_are_those_with_the_file_open and quiet_tests::the_script_names_the_holders_on_the_repositorys_disk, both on the repo's own disk (not /tmp, a tmpfs where the devices agree). (2) run-aurora.sh run takes the display lock and execs wine, so Wine (wineserver) inherits the descriptor and holds the lock for Aurora's life. A run-aurora.sh kill that waited for the display lock would wait for the very Aurora it is meant to end (30 min, then refuse). So kill does not wait: it proceeds under an ancestor's hold (MOONGLOW_LOCKS_HELD has display), a free lock (flock -n, held for the kill), or Aurora's own hold (holder line contains ', run-aurora.sh run, in '), and refuses at once with status 2 under anyone else's. dxc.sh/fxc.sh moved to their own prefix (wineprefix-dx12) because wineserver -k ends every Wine program of a prefix.
