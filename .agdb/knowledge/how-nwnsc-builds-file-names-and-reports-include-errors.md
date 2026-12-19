---
type: Gotcha
title: How nwnsc builds file names and reports include errors
description: "Why nwnsc 1.1.5 needs relative inputs, and which script owns a diagnostic from an include."
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T03:09:43Z }
touches: ["crates/mg-module/src/external_compiler.rs:collect_messages", "crates/mg-module/src/external_compiler.rs:compile", "crates/mg-script/src/compiler.rs:location"]
asks:
  - Why does nwnsc make no compiled script with the old command line?
  - How does a diagnostic in an include find its caller in Compile All?
  - Why refuse dots or wildcards in script names passed to nwnsc?
fingerprint: v3-e1948c88b342b163.df611d37b0ef8213.574019e576780512.742cc100900685e9
created: 2026-12-19
author: august
---
The upstream 1.1.5 compiler appends the input path to the output folder. With the full scratch paths and -b the old default produced no .ncs even for a valid script. Run in src, use {relative_files}, and protect leading - and @ with a current-directory prefix. Keep {files} for custom commands and nwn_script_comp. If a user copied the old default into Its arguments, they must clear it or edit it.

Do not pass -q by default. In a batch the Compiling line names the caller. A later error names the included file, which can itself be in the batch. Keep the file and line for the jump and charge the error to the caller. Parse stdout and stderr separately for every process. An old heading must never claim a different stream's error. A diagnostic beginning with a file name can contain spaces.

In a scratch run test.dots.nss wrote test.ncs even while test.nss failed. An a*b or x? input also compiled other matching scripts in src. Refuse these arguments individually in the default nwnsc command. Keep dotted includes available as source. Checked with the upstream Linux executable, with and without debug output, and a mixed batch using the Windows executable under Wine. Native Windows remains unverified.
