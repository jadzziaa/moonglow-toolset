//! `mg`: Moonglow's command-line tool for inspecting and converting game
//! files and the resources a game install provides.

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

mod added;
mod bake;
mod claims;
mod diff;
mod edits;
mod lock;
mod lsp;
mod merge;
mod nui;
mod nwsync_read;
mod plugins;
mod search;
mod serve;
mod test;
mod texture;
mod tlk_alloc;
mod twoda_set;
mod usage;
mod watch;

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use mg_core::{Codepage, ResType, StrRef};
use mg_erf::Erf;
use mg_gff::Gff;
use mg_module::{Module, ModuleLocation};
use mg_resman::{GameInstall, ResKey, ResMan};

#[derive(Parser)]
#[command(name = "mg", version, about = "Moonglow Toolset command-line tools")]
struct Cli {
    /// Game install (default: $NWN_ROOT or the usual Steam location).
    #[arg(long, global = true)]
    root: Option<PathBuf>,
    /// NWN user directory (default: $NWN_HOME or the platform default).
    #[arg(long, global = true)]
    user_dir: Option<PathBuf>,
    /// Ignore the user directory (base game only).
    #[arg(long, global = true)]
    no_user_dir: bool,
    /// Read the haks the user directory's userpatch.ini names, as the game
    /// does (under the module and its haks, over override/), as Options ›
    /// General's switch has the window read them.
    #[arg(long, global = true)]
    userpatch: bool,
    /// Read the Steam Workshop items subscribed to, as the game started
    /// through Steam does (each one's override/ under the user's, its hak/
    /// and tlk/ searched), as Options › General's switch has the window
    /// read them.
    #[arg(long, global = true)]
    workshop: bool,
    /// Don't follow the user directory's nwn.ini folder aliases (HAK=,
    /// TLK=…): its own hak/, tlk/ and the rest, as Options › Folders'
    /// switch has the window read them.
    #[arg(long, global = true)]
    no_aliases: bool,
    /// Print the result as one JSON object, for scripts and build
    /// pipelines (warnings in its "notes"; an error as {"error": …}).
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// List the contents of an ERF archive (mod, hak, erf, nwm, sav): each
    /// resource's size and name.
    Ls {
        archive: PathBuf,
        /// Each resource's SHA-256 too (read whole: a hak of gigabytes
        /// takes seconds).
        #[arg(long)]
        sha256: bool,
    },
    /// Unpack an ERF archive into a directory.
    Unpack { archive: PathBuf, out: PathBuf },
    /// Pack a directory's files into an ERF archive (type from the extension).
    Pack {
        dir: PathBuf,
        archive: PathBuf,
        /// Compile the models kept as text (ASCII .mdl) on the way in:
        /// each against its supermodel, from the directory or the game
        /// (found as for the other commands; without one, only the
        /// directory's). A model that doesn't compile, or whose
        /// supermodel isn't found, goes in as the text it is, and is named.
        #[arg(long)]
        compile_models: bool,
    },
    /// Convert GFF to JSON (neverwinter.nim / nasher format, written in
    /// `nwn_gff`'s notation), or JSON to GFF.
    Gff {
        input: PathBuf,
        /// Output file (default: stdout for JSON).
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// The module (.mod, folder or nasher project) the file is of: its
        /// text is read and written by the module's `encoding.2da` (in its
        /// haks, found through the game install). Without one, and without
        /// a table, Windows-1252.
        #[arg(long)]
        module: Option<PathBuf>,
        /// Name what a field's number stands for, as the window's fields
        /// view does: "row" beside its "value" ("Human" of
        /// racialtypes.2da; an item property's subtype and value by the
        /// tables its other fields name, an animation, a talk-table
        /// string, a faction of --module's), and "__row" on each item of
        /// a list whose items stand for something (a creature's skills, a
        /// store's pages). Read from the game's 2DAs; `mg gff` reads such
        /// a file back, the names set aside.
        #[arg(long)]
        names: bool,
    },
    /// Show where a resource comes from in the game's load order: the
    /// layer the game reads it from, then every layer whose copy that
    /// overrides, highest first.
    Which {
        /// `name.ext`, e.g. `classes.2da`.
        resource: String,
        /// A module (.mod, folder or nasher project) whose haks, and the
        /// module itself, are in the load order too.
        #[arg(long)]
        module: Option<PathBuf>,
        #[command(flatten)]
        added: added::Added,
    },
    /// Print a resource from the game's load order to stdout; or, with
    /// --to, write many into a folder, each with the layer it came from,
    /// its size and its SHA-256 (one run reads every archive once).
    /// Fails if a resource is found nowhere (with --to, once the rest are
    /// written).
    Cat {
        /// `name.ext`, e.g. `classes.2da`; with --to, as many as needed.
        #[arg(value_name = "RESOURCE", required_unless_present = "list")]
        resources: Vec<String>,
        /// With --to: more names from a file, a line each (`-`: standard
        /// input; blank lines and lines beginning with `#` passed over).
        #[arg(long, value_name = "FILE", requires = "to")]
        list: Option<PathBuf>,
        /// Write each resource into this folder (made if missing) by its
        /// name, rather than to standard output.
        #[arg(long, value_name = "FOLDER")]
        to: Option<PathBuf>,
        /// With --to: write over files of the same names in the folder.
        #[arg(long, requires = "to")]
        force: bool,
        /// With --to: say what would be written (and its size and
        /// SHA-256); write nothing.
        #[arg(long, requires = "to")]
        dry_run: bool,
        /// A compiled model (.mdl) as the text it compiles from.
        #[arg(long)]
        text: bool,
        /// A module (.mod, folder or nasher project) whose haks, and the
        /// module itself, are in the load order too.
        #[arg(long)]
        module: Option<PathBuf>,
        #[command(flatten)]
        added: added::Added,
    },
    /// List the resource layers in load order with their sizes.
    Layers,
    /// Print talk-table strings by StrRef.
    Tlk { strrefs: Vec<u32> },
    /// Check a module: references to resources that exist nowhere, and its
    /// custom content's problems (tilesets, 2DAs, materials, objects naming
    /// rows that don't exist). Exits with an error if there are errors.
    Verify {
        /// A module archive, folder or nasher project.
        module: PathBuf,
        /// Also list module resources nothing references.
        #[arg(long)]
        unused: bool,
        /// Run these plugins' checks too: a plugin's folder, or a folder
        /// of plugins.
        #[arg(long)]
        plugins: Vec<PathBuf>,
        /// Leave something out: it isn't checked (repeatable, or several
        /// separated by commas). A group (references, tilesets, models,
        /// 2das, objects, module or plugins), one check by its id (`mg
        /// checks` lists them; a plugin's as its findings name it), a
        /// category of missing references (references:creatures, as Build
        /// Module's Missing Resources has them), a hak (hak:NAME or
        /// NAME.hak), override, development, one resource (a tileset,
        /// ttr01.set, with its tiles' models; a 2DA; a model), or the
        /// resources a glob matches on their whole name, whatever the case
        /// (ashto_*.mdl, [tz]cn01.set, c_horse_pack?.mdl, {a,b}.2da: the
        /// glob rule of moonglow.toml's [used]). A hak's name takes the
        /// same globs (hak:cep2*). Added to the project's [verify] skip. A word that leaves nothing out is warned of.
        #[arg(long, value_name = "WHAT", value_parser = verify_skip)]
        skip: Vec<String>,
        /// Make the fixes of this check's findings and save (repeatable):
        /// a check's id, as a finding's "check" with --json says it
        /// (`tag-unique`, `area-variables`, `var-runtime`,
        /// `static-transform`, `example.tag-conventions/tag-case`). Only the
        /// findings that offer a fix (with --json, a finding's "fix").
        #[arg(long, value_name = "CHECK")]
        fix: Vec<String>,
        /// With --fix, print the fixes it would make; change nothing.
        #[arg(long, requires = "fix")]
        dry_run: bool,
        /// Run the checks of every script plugin the project comes with
        /// (its `plugins/`), not only those you allowed in Moonglow: for a
        /// build pipeline, where nobody is asked. Without it, a project's
        /// plugin runs only as you allowed it (`.moonglow/user.toml`), and
        /// one not allowed is said. It never allows an external program,
        /// which runs with your rights: `mg plugin allow PROJECT ID
        /// --external` answers for one, by itself.
        #[arg(long)]
        allow_project_plugins: bool,
        /// Print how long each part of the check took, to stderr.
        #[arg(long)]
        timings: bool,
        #[command(flatten)]
        pins: plugins::Pins,
    },
    /// Plugins: list them, check them, run one's command on a module. A script
    /// plugin is sandboxed. An external program (API 0.17) is not: it runs with
    /// your rights, so it is allowed by itself and never by a broad answer
    /// (--yes, --allow-project-plugins, `plugin allow` of the project's scripts).
    Plugin {
        #[command(subcommand)]
        cmd: PluginCmd,
    },
    /// NUI windows, as the NUI Creator makes them: add one to a module,
    /// check one, write and compile one's scripts.
    Nui {
        #[command(subcommand)]
        cmd: nui::NuiCmd,
    },
    /// List the checks `verify` makes of custom content: each one's id (a
    /// finding's "check" with --json) and what it holds to be true.
    Checks,
    /// The variables a project describes (`variables.toml` beside its
    /// `moonglow.toml`): each one's type, what it goes on, its values (a
    /// script's constants and a table's rows read) and its help. `verify`
    /// holds the module's variables to them.
    Vars {
        /// The module: a folder or a nasher project.
        module: PathBuf,
        /// Only those that go on this kind of object (`placeable`,
        /// `creature`, `area`, `module`...).
        #[arg(long)]
        on: Option<String>,
        /// The module's variables that no description names, in place of
        /// the descriptions: each name with its types, what it is on and
        /// where, and the described name it may be a typo of.
        #[arg(long)]
        undescribed: bool,
        /// Only this variable (or those a glob names).
        name: Option<String>,
    },
    /// Show, set or take out your builder code in a project: the ResRefs
    /// the window proposes for new areas, blueprints and copies begin with
    /// it (by the team's `[resrefs] pattern`). It is kept in the project's
    /// `.moonglow/user.toml`, which version control leaves out.
    BuilderCode {
        /// The project: a module folder, a nasher project's folder or its
        /// nasher.cfg.
        project: PathBuf,
        /// The code to set (letters, digits and _, at most 8).
        code: Option<String>,
        /// Take the code out.
        #[arg(long, conflicts_with = "code")]
        clear: bool,
    },
    /// What `mg verify --unused` and Build Module's Unused count as used
    /// though nothing in the module names them (moonglow.toml's `[used]`;
    /// beside a .mod, NAME.moonglow.toml): scripts ExecuteScript runs by a
    /// name made as it runs, and blueprints and conversations so used.
    /// Lists them; adds or takes out names and globs (`ai_*`).
    Used {
        /// A module archive, folder or nasher project.
        module: PathBuf,
        /// Count this name or glob as used (repeatable).
        #[arg(long)]
        add: Vec<String>,
        /// No longer count this name or glob as used (repeatable).
        #[arg(long)]
        remove: Vec<String>,
        /// What the names are of: scripts, conversations or blueprints.
        #[arg(long, default_value = "scripts", value_parser = ["scripts", "conversations", "blueprints"])]
        kind: String,
    },
    /// The project's claims table (moonglow.toml's `[claims] file`): who
    /// is building which area. Lists every area of the table and the
    /// module, whose each is; claims areas by your builder code, releases
    /// your claims or hands them to another builder, or marks areas merged
    /// (in the game: their Tag, recorded in the table, and ResRef are
    /// kept). The table is a file of the checkout: commit it.
    Claims {
        /// The project: a module folder, a nasher project's folder or its
        /// nasher.cfg.
        project: PathBuf,
        /// list, claim, release, hand or merged.
        #[arg(value_enum, default_value = "list")]
        action: claims::Action,
        /// The areas (their ResRefs).
        areas: Vec<String>,
        /// Claim, release or hand on an area another builder holds.
        #[arg(long)]
        force: bool,
        /// The builder's code `hand` gives the areas to.
        #[arg(long)]
        to: Option<String>,
    },
    /// Report the resources a module's haks provide, their conflicts and the
    /// base-game resources they override.
    Haks {
        module: PathBuf,
        /// Which of each hak's resources the module reaches (its areas'
        /// tilesets and tiles, its objects' and blueprints' models, parts,
        /// portraits and sounds, its scripts and what they name, and the
        /// textures, materials and supermodels' files of every model), and which
        /// nothing reaches: a line a hak, used of all and bytes used of
        /// all. With --json, each resource used with the module resource
        /// that reached it first, and those unused. The manual's Modules
        /// chapter says what is followed and what is not.
        #[arg(long)]
        usage: bool,
    },
    /// Export resources and their dependencies from a module to an ERF; or,
    /// with --files, the resources named as loose files in a folder (for
    /// the game's `development` or `override`, or to hand on).
    Export {
        module: PathBuf,
        /// Resources to export (`name.ext`; an area brings its .git/.gic).
        #[arg(required = true)]
        resources: Vec<String>,
        /// The ERF to write; with --files, the folder to write into.
        #[arg(short, long)]
        output: PathBuf,
        /// Write the resources named as files (`name.ext`) in the folder
        /// OUTPUT, each with what goes with it (a script's compiled .ncs
        /// and .ndb, an area's .git and .gic), as they are in the module;
        /// not what they depend on.
        #[arg(long)]
        files: bool,
        /// Description stored in the ERF. What the export was made from
        /// follows it there: the module's git commit (and whether files
        /// had changes not committed), Moonglow's version and the module's
        /// name, which `mg import` reads back.
        #[arg(long, default_value = "")]
        comment: String,
        /// Keep custom factions instead of resetting them to their parents.
        #[arg(long)]
        keep_factions: bool,
    },
    /// Compile a module's scripts and save it (Build › Compile).
    Compile {
        module: PathBuf,
        /// Only scripts without a compiled version.
        #[arg(long)]
        uncompiled: bool,
        /// Every script, also those that are as they were when last
        /// compiled (by `mg compile` or in the window: both remember, in
        /// Moonglow's data folder, what they compiled).
        #[arg(long, conflicts_with = "uncompiled")]
        all: bool,
        /// Make each compiled script's debug file (.ndb) too; a compiled
        /// script that has none is compiled again for it.
        #[arg(long)]
        ndb: bool,
    },
    /// Run a command holding one of the machine's locks (docs/locks.md),
    /// as tools/locks.sh does: `mg lock hold quiet -- CMD` (the machine
    /// alone, for a timing run), `mg lock share quiet -- CMD` (an ordinary
    /// heavy run), `mg lock hold display -- CMD` (the off-screen display),
    /// `mg lock hold gpu -- CMD` (one GPU slot), or a lock file by its name
    /// (`mg lock share --file PATH --name library -- CMD`).
    /// It waits while the lock is held, saying so, up to
    /// MOONGLOW_LOCK_WAIT seconds, and refuses past that with status 2;
    /// the command is told what is held (MOONGLOW_LOCKS_HELD).
    Lock(lock::LockArgs),
    /// Run a module in the game's dedicated server (nwserver), privately
    /// unless --public, in a scratch user directory unless --dir. Read
    /// its logs here. On Linux, type server commands here too. On Windows
    /// the server has its own window. Type `/restart` to start it again
    /// or `/quit` to stop. With --json, each line is one JSON event.
    Serve {
        /// A .mod, a module folder or a nasher project (packed for the
        /// server, which loads an archive only).
        module: PathBuf,
        /// Allow --dir to be your own NWN folder (the module is served
        /// there as NAME.moonglow.mod, never over your own).
        #[arg(long)]
        real_user_dir: bool,
        /// The port (default: a free one).
        #[arg(long)]
        port: Option<u16>,
        /// List the server publicly (default: not listed).
        #[arg(long)]
        public: bool,
        /// The server's name.
        #[arg(long, default_value = "Moonglow test server")]
        name: String,
        #[command(flatten)]
        passwords: serve::Passwords,
        /// Mark the log lines containing this text (an event of their own
        /// with --json); may be given more than once.
        #[arg(long)]
        marker: Vec<String>,
        /// Stop the server once a log line contains this text.
        #[arg(long)]
        until: Option<String>,
        /// Stop after this many seconds (a failure if --until was not
        /// seen).
        #[arg(long)]
        timeout: Option<f64>,
        /// Start the server again when the module's file changes.
        #[arg(long)]
        restart_on_change: bool,
        #[command(flatten)]
        server: serve::ServerArgs,
    },
    /// Run a module's NWScript tests in the game's server: its scripts
    /// named test_*, each with a main(), that include "mg_test" and call
    /// Assert(), AssertEqualInt()… (`mg test --include` prints it). They
    /// run in a scratch copy of the module, which gets a driver as its
    /// OnModuleLoad script; the module itself is not changed. Fails if a
    /// test fails or does not run to its end.
    Test {
        /// A .mod, a module folder or a nasher project.
        module: Option<PathBuf>,
        /// Only the tests whose name has this text (`*` for any run of
        /// characters: `test_rules_*`).
        #[arg(long)]
        filter: Option<String>,
        /// A folder of more test scripts (.nss), added to the copy; may be
        /// given more than once.
        #[arg(long)]
        tests: Vec<PathBuf>,
        /// `none`: the module runs its tests itself (from NWNX, say) and
        /// calls TestsDone(); nothing is put into the copy.
        #[arg(long, default_value = "mg", value_parser = ["mg", "none"])]
        driver: String,
        /// Seconds to wait after the last test was started, for what tests
        /// assert later (DelayCommand). The run stops before then once
        /// every test has called TestFinished().
        #[arg(long, default_value_t = 0.0)]
        settle: f32,
        /// Give up after this many seconds.
        #[arg(long, default_value_t = 120.0)]
        timeout: f64,
        /// Also write the results as a JUnit report (XML).
        #[arg(long)]
        junit: Option<PathBuf>,
        /// Print the server's log as it comes (to standard error).
        #[arg(long)]
        log: bool,
        /// Print the assertion include (mg_test.nss) and do nothing else.
        #[arg(long)]
        include: bool,
        #[command(flatten)]
        server: serve::ServerArgs,
    },
    /// What differs between two 2DA tables, by row number and column
    /// name. With --base (the table both were made from), the two merged:
    /// what either changed is taken, and a cell both changed, each to
    /// something else, is a conflict, which fails unless --prefer.
    #[command(name = "2da-diff")]
    TwodaDiff {
        a: PathBuf,
        b: PathBuf,
        /// The table A and B were both made from: merge them.
        #[arg(long)]
        base: Option<PathBuf>,
        /// Write the merged table here.
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Write an edit file for `mg apply` that sets the table in a
        /// module to B (or, with --base, to the merged table).
        #[arg(long)]
        edits: Option<PathBuf>,
        /// Whose value a conflict takes: a or b.
        #[arg(long)]
        prefer: Option<String>,
        /// The table's name in the edit file (default: B's file name).
        #[arg(long)]
        resource: Option<String>,
    },
    /// Check builders' own 2DAs against their descriptions: a file
    /// `name.2da.toml` beside `name.2da` that says what each column holds
    /// (a whole number in a range, one of a list of values, a set of
    /// flags, a row of another table, a talk-table string) and whose rows
    /// the table's are. Lists may be a script's constants, read from the
    /// script. Each path is a table, or a folder: every table in it (and
    /// in the folders in it) that has a description. Scripts and tables a
    /// description names are looked for in the folder (or --beside),
    /// then in the game. Fails if a cell is wrong or a description cannot
    /// be read. The format: the manual's Modules chapter, "A table's
    /// description"
    #[command(name = "2da-check")]
    TwodaCheck {
        /// Tables (.2da) or folders.
        #[arg(required = true)]
        paths: Vec<PathBuf>,
        /// A folder whose scripts and tables the descriptions may name
        /// (default: the folder given; for a table, the repository or
        /// nasher project it is in, else its own folder)
        #[arg(long)]
        beside: Option<PathBuf>,
        /// The talk table (a .tlk, or a nasher project's .tlk.json) a
        /// strref column's custom strings (16777216 and on) are held to
        /// (default: the folder's own, where it has one; with none, they
        /// are not looked up)
        #[arg(long)]
        tlk: Option<PathBuf>,
    },
    /// Set cells of a 2DA file and save it as it is laid out (its columns'
    /// widths, its rows' labels, its line ends): in the row of a number,
    /// the one row whose column has a value, or a row added at the end.
    /// Each cell `COLUMN=VALUE` (`COLUMN=` or `COLUMN=****`: empty).
    #[command(name = "2da-set")]
    TwodaSet {
        table: PathBuf,
        /// `COLUMN=VALUE`, as many as needed.
        #[arg(value_name = "COLUMN=VALUE", required = true)]
        cells: Vec<String>,
        /// The row by its number.
        #[arg(long, conflicts_with_all = ["matching", "append"])]
        row: Option<usize>,
        /// The row whose column has this value (one row must).
        #[arg(long = "where", value_name = "COLUMN=VALUE", conflicts_with = "append")]
        matching: Option<String>,
        /// A row added at the end, its other cells empty.
        #[arg(long)]
        append: bool,
        /// Write the table here rather than over the file.
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Say what would change; write nothing.
        #[arg(long)]
        dry_run: bool,
    },
    /// What differs between two talk tables (.tlk), by line. With --base
    /// (the table both were made from), the two merged, as `mg 2da-diff`
    /// merges.
    TlkDiff {
        a: PathBuf,
        b: PathBuf,
        /// The table A and B were both made from: merge them.
        #[arg(long)]
        base: Option<PathBuf>,
        /// Write the merged table here.
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Write the lines that differ as a file for `mg tlk-import`
        /// (.json): B's (or, with --base, the merged table's where it
        /// differs from the base).
        #[arg(long)]
        lines: Option<PathBuf>,
        /// Whose line a conflict takes: a or b.
        #[arg(long)]
        prefer: Option<String>,
    },
    /// Merge two copies of a GFF resource (an area's .git and .are,
    /// module.ifo, a blueprint, a conversation), both made from BASE: a
    /// value one side changed is taken, the same change on both is one,
    /// and two different changes are a conflict, each named by its path
    /// (the merge fails and OURS is left as it was, unless --prefer takes
    /// a side; the edits that make OURS the merge, theirs' side of each
    /// conflict among them, are written beside the file, --path's or
    /// OURS's, as NAME.conflicts, for `mg apply`). Lists merge by item: an
    /// area's placed objects by object (added by both: both kept), the
    /// area list as a union, variables by name and type, feats, classes,
    /// spells, haks and journal entries by what they are, a conversation's
    /// lines both sides added both kept (theirs numbered after ours); other
    /// lists by place. Each file is a GFF, nasher's JSON,
    /// or NWNT of one, told by its contents. The merge is written over OURS (or -o),
    /// in OURS's form, and a merge that is OURS leaves the file as it was:
    /// git's merge driver (`mg merge-gff %O %A %B --path %P`; the manual's
    /// Modules chapter, "Merging in git", has the lines for .gitattributes
    /// and .git/config)
    #[command(name = "merge-gff")]
    MergeGff {
        /// The file both were made from (git's %O).
        base: PathBuf,
        /// Ours (git's %A): the merge is written here.
        ours: PathBuf,
        /// Theirs (git's %B).
        theirs: PathBuf,
        /// Whose value a conflict takes: ours or theirs (then the merge
        /// is written, and succeeds).
        #[arg(long)]
        prefer: Option<String>,
        /// Write the merge here instead of over OURS.
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// The file's path in the repository (git's %P): its name in the
        /// report, and where its nasher project is looked for (the float
        /// places and codepage JSON and NWNT are written with; default:
        /// OURS's folder, then the working folder).
        #[arg(long)]
        path: Option<PathBuf>,
        /// The nasher project whose settings those are, where it isn't
        /// above the file (a folder with a nasher.cfg).
        #[arg(long, value_name = "DIR")]
        project: Option<PathBuf>,
    },
    /// Merge two copies of a project's claims table (moonglow.toml's
    /// `[claims] file`), both made from BASE, row by row by their Area:
    /// what one side changed of an area (claimed, released, handed on,
    /// merged, taken out) is taken, both sides' new areas are kept (theirs
    /// after ours, numbered on), and an area both changed, each its own way,
    /// is a conflict (the merge fails and nothing is written, unless
    /// --prefer takes a side). Written over OURS (or -o): git's merge
    /// driver (`mg merge-claims %O %A %B --path %P`; the manual's Modules
    /// chapter, "Merging in git", has the lines for .gitattributes and
    /// .git/config). Two builders each claiming a new area add a line under
    /// the same number, which git's own merge calls a conflict
    #[command(name = "merge-claims")]
    MergeClaims {
        /// The table both were made from (git's %O).
        base: PathBuf,
        /// Ours (git's %A): the merge is written here.
        ours: PathBuf,
        /// Theirs (git's %B).
        theirs: PathBuf,
        /// Whose row an area both changed takes: ours or theirs (then the
        /// merge is written, and succeeds).
        #[arg(long)]
        prefer: Option<String>,
        /// Write the merge here instead of over OURS.
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// The table's path in the repository (git's %P): its name in the
        /// report.
        #[arg(long)]
        path: Option<PathBuf>,
    },
    /// Write a custom talk table from strings kept by name (a .toml or
    /// .json file: `key = "text"`, in groups if you like), each on a line
    /// that stays its own: a map kept beside the names file says which. A
    /// new key gets the next line that was never anyone's; a key taken
    /// away keeps its line reserved.
    TlkAlloc {
        /// The talk table (made if it isn't there).
        table: PathBuf,
        /// The strings by name.
        #[arg(long)]
        from: PathBuf,
        /// The map of keys to lines (default: the names file's name with
        /// `.strrefs.json`). Keep it with the project.
        #[arg(long)]
        map: Option<PathBuf>,
        /// Write the keys as constants with the game's numbers
        /// (16777216 and up): an NWScript include (.nss) or .json.
        #[arg(long)]
        constants: Option<PathBuf>,
        /// What a constant's name begins with.
        #[arg(long, default_value = "STRREF_")]
        prefix: String,
        /// The first line new keys may take.
        #[arg(long, default_value_t = 0)]
        start: u32,
        /// Write nothing: fail unless the table, the map and the
        /// constants are as they would be written.
        #[arg(long)]
        check: bool,
        /// An older map (the main branch's, say): fail if a key has
        /// another line now than there.
        #[arg(long)]
        against: Option<PathBuf>,
        /// The project whose lines for text typed in the window
        /// (`moonglow.toml`'s `[talk]`) new keys pass over (default: the
        /// one in the names file's folder or a folder above it).
        #[arg(long)]
        project: Option<PathBuf>,
    },
    /// Follow a module kept as files (a nasher project or a module
    /// folder) while you edit it: a changed script is compiled, with the
    /// scripts that include it, and put into a development folder with
    /// changed blueprints and conversations, where a running server
    /// takes them up at their next use. With --serve the module is also
    /// run in the server, which is started again, on the module built
    /// anew, when something changes that it reads only at its start (a
    /// 2DA, an area, module.ifo).
    #[command(group(
        clap::ArgGroup::new("serving")
            .args(["dir", "port", "player_password", "dm_password", "admin_password",
                "server_args"])
            .multiple(true)
            .requires("serve")
    ))]
    // (The server's environment and NWNX: the served module's, or the
    // tests' server's.)
    #[command(group(
        clap::ArgGroup::new("a_server").args(["serve", "test"]).multiple(true)
    ))]
    #[command(group(
        clap::ArgGroup::new("environment")
            .args(["env", "preload", "nwnx", "no_nwnx"])
            .multiple(true)
            .requires("a_server")
    ))]
    Watch {
        project: PathBuf,
        /// The nasher project's target to follow (default: the target
        /// that packs a module).
        #[arg(long)]
        target: Option<String>,
        /// The development folder to write into (default with --serve:
        /// the server's own, which then is not a link to yours).
        #[arg(long)]
        dev_dir: Option<PathBuf>,
        /// Run the module's tests (`test_*` scripts, as `mg test` does,
        /// in a server of their own) at the start and after every change.
        #[arg(long)]
        test: bool,
        /// With --test: only the tests whose name has this text (`*` for
        /// any run of characters).
        #[arg(long, value_name = "TEXT", requires = "test")]
        test_filter: Option<String>,
        /// Also build the module to this file (.mod), at the start and
        /// after every change.
        #[arg(long, value_name = "FILE")]
        r#mod: Option<PathBuf>,
        /// Make each compiled script's debug file (.ndb) too, for the
        /// game's script debugger.
        #[arg(long)]
        ndb: bool,
        /// Run the module in the server too, as `mg serve` does.
        #[arg(long)]
        serve: bool,
        /// With --serve: the port (default: a free one).
        #[arg(long)]
        port: Option<u16>,
        // (With --serve: the server's passwords, as `mg serve` takes them,
        // kept when the server is started again.)
        #[command(flatten)]
        passwords: serve::Passwords,
        #[command(flatten)]
        server: serve::ServerArgs,
    },
    /// An NWScript language server (the Language Server Protocol on standard
    /// input and output) for VS Code, Neovim and other editors: errors as you
    /// type, definitions, references, rename, hover, completion, outline.
    Lsp {
        /// The codepage scripts are read in, as the game reads their text:
        /// cp1252, cp1250 (Polish) or cp1251. Default: the game's own
        /// setting in the user directory's settings.tml (its codepage, else
        /// its language's), else cp1252.
        #[arg(long)]
        codepage: Option<String>,
        /// The module (.mod, folder or nasher project) the scripts are of:
        /// read in the table of its `encoding.2da` (in its haks, found
        /// through the game install), where it has one. `--codepage`
        /// comes first.
        #[arg(long)]
        module: Option<PathBuf>,
    },
    /// Where a resource (or, with --tag, a tag) is used in a module, and the
    /// script strings that spell it.
    Refs {
        module: PathBuf,
        /// `name.ext`, e.g. `guard_spawn.nss`, `keep.are`, `guard.utc`.
        name: String,
        /// Look for a tag instead of a resource.
        #[arg(long)]
        tag: bool,
    },
    /// Rename a script, area, conversation or blueprint everywhere in a
    /// module and save it: what names it follows, scripts whose source
    /// changed are compiled again. A NUI window (NAME.jui) goes with its
    /// settings and its two scripts, the scripts that open it follow, and
    /// it is built again under its new name, as the NUI Creator's Rename…
    /// does (a script that opens it and does not compile then is printed,
    /// and the command fails, the rename saved).
    Rename {
        module: PathBuf,
        /// `name.ext` of the resource to rename.
        from: String,
        /// The new name (without extension).
        to: String,
        /// Also change script strings that spell the old name.
        #[arg(long)]
        strings: bool,
    },
    /// Write conversations as plain text, CSV, Twine (Twee) or Ink: one to
    /// a file, by its extension (.txt, .csv, .twee, .ink: `mg
    /// dialog-export MODULE greet.dlg greet.ink`); or several into a folder
    /// with --to, each as NAME.ink (or .twee, .txt, .csv) after its name
    /// (`mg dialog-export MODULE greet.dlg guard.dlg --to stories --format
    /// ink`; --all for every one), as the window's Export writes them.
    DialogExport {
        module: PathBuf,
        /// The conversations, `name.dlg`. Without --to: one, then the file
        /// to write it to.
        #[arg(value_name = "NAME.dlg")]
        names: Vec<String>,
        /// The folder to write each conversation into (made if missing).
        #[arg(long, value_name = "FOLDER")]
        to: Option<PathBuf>,
        /// With --to: what to write them as (ink, twine, text, csv).
        #[arg(long, requires = "to", value_parser = ["ink", "twine", "text", "csv"])]
        format: Option<String>,
        /// With --to: every conversation of the module.
        #[arg(long, requires = "to")]
        all: bool,
        /// With --to: write over files of the same names in the folder.
        #[arg(long, requires = "to")]
        force: bool,
        /// A CSV's column for a language to translate into (`fr`, `de`,
        /// `it`, `es`, `pl`), though no line has text in it yet; more than
        /// once for several. The languages lines have text in have theirs.
        #[arg(long = "language", value_name = "CODE")]
        languages: Vec<String>,
    },
    /// Read a Twine (.twee) or Ink (.ink) story into a module as a
    /// conversation and save (one of the same name is replaced only with
    /// --force); or, from a .csv export, read back the text of the
    /// conversation's lines.
    DialogImport {
        module: PathBuf,
        file: PathBuf,
        /// The conversation's name (default: the file's).
        #[arg(long)]
        name: Option<String>,
        /// A story: replace the conversation of that name, if the module
        /// has one (what the story does not say of it, its end scripts
        /// among them, stays as that one has it).
        #[arg(long)]
        force: bool,
    },
    /// Write a talk table (a .tlk file) as JSON, as nwn_tlk writes it, or as
    /// CSV (a row a line: StrRef, text, the feminine table's text if a
    /// table named with an added `f` lies beside it, sound, its length),
    /// by the output's extension (.json, .csv). A CSV's StrRefs are a
    /// custom table's, as a module's files name its lines: 16777216 and
    /// up (line 131 is 16777347). For the game's own dialog.tlk, --base
    /// writes each line's own number. (JSON has the line's number either
    /// way, as nwn_tlk does.)
    TlkExport {
        table: PathBuf,
        output: PathBuf,
        /// CSV: number the lines from 0, as the game's dialog.tlk's are
        /// named, not as a custom table's (`mg tlk-import` reads both)
        #[arg(long)]
        base: bool,
        /// The module the table is for: its text read by the module's
        /// `encoding.2da` (in its haks), where it has one.
        #[arg(long)]
        module: Option<PathBuf>,
    },
    /// Read a .json or .csv file of talk-table lines into a talk table (a
    /// .tlk file, made if it isn't there) and save it: the lines the file
    /// has are set, the others stay. Nothing is written unless every line
    /// can be read.
    TlkImport {
        table: PathBuf,
        file: PathBuf,
        /// Say what would change, and write nothing.
        #[arg(long)]
        dry_run: bool,
        /// The language of a table the import makes (`en`, `fr`, `de`,
        /// `it`, `es`, `pl`): by default a JSON file's own `language`,
        /// else English.
        #[arg(long, value_name = "CODE")]
        language: Option<String>,
        /// The module the table is for: its text written by the module's
        /// `encoding.2da` (in its haks), where it has one.
        #[arg(long)]
        module: Option<PathBuf>,
    },
    /// Replace text in a module's names, descriptions, conversation lines
    /// and journal (every language they're written in) and save; prints
    /// each string changed. With `--only`, in its tags, resrefs,
    /// variables and other text fields too.
    Replace {
        module: PathBuf,
        find: String,
        /// What it becomes: with `--regex`, `$1` (or `${name}`) is what a
        /// group found.
        with: String,
        #[arg(long)]
        match_case: bool,
        /// Only where it isn't part of a longer word.
        #[arg(long)]
        whole_word: bool,
        /// FIND is a regular expression (`^kz_(\w+)$`; without
        /// `--match-case`, A to Z in either case).
        #[arg(long)]
        regex: bool,
        /// Only these kinds (comma-separated): names, descriptions,
        /// conversations, journal, other (the text players read, which is
        /// all of them where none is given); tags, resrefs (fields that
        /// name a resource: a resource isn't renamed, `mg rename` does
        /// that), variables (names and string values), fields (the other
        /// text fields); all.
        #[arg(long, value_delimiter = ',')]
        only: Vec<String>,
        /// List what would change; change nothing.
        #[arg(long)]
        dry_run: bool,
    },
    /// List a module's areas, or set properties of several at once and
    /// save. Which areas: those named, narrowed by the filters (all that are
    /// given must hold). With `--set`, `--var`, `--remove-var` or the
    /// grass options, each change is made to each of them: all of the
    /// changes, or none if one cannot be made.
    Areas {
        module: PathBuf,
        /// Only these areas (ResRefs); none: every area.
        areas: Vec<String>,
        /// Areas with this text in their name, tag or ResRef.
        #[arg(long = "match")]
        text: Option<String>,
        /// Areas of this tileset (its ResRef, e.g. `tdc01`).
        #[arg(long)]
        tileset: Option<String>,
        #[arg(long, conflicts_with = "exterior")]
        interior: bool,
        #[arg(long)]
        exterior: bool,
        #[arg(long, conflicts_with = "above_ground")]
        underground: bool,
        #[arg(long)]
        above_ground: bool,
        #[arg(long, conflicts_with = "artificial")]
        natural: bool,
        #[arg(long)]
        artificial: bool,
        /// `FIELD` or `FIELD=VALUE`: areas with a field of their ARE or of
        /// their GIT's ambient sounds and music of this value (`*` as in
        /// tags, case ignored: `--where 'Fog*=0'`, `--where
        /// OnEnter=kz_*`); a field that holds a row takes the row's label
        /// or name too (`--where MusicDay=mus_cave`).
        #[arg(long = "where", value_name = "FIELD=VALUE")]
        wheres: Vec<String>,
        /// `NAME` or `NAME=VALUE`: areas with this variable (`*` as in
        /// tags), of this value if given.
        #[arg(long, value_name = "NAME=VALUE")]
        where_var: Vec<String>,
        /// Areas whose music by day, by night or in battle is this
        /// ambientmusic.2da row (its number, label or name).
        #[arg(long, value_name = "ROW")]
        music: Option<String>,
        /// `FIELD=VALUE`: a field of the area (`SunFogAmount=5`,
        /// `MoonAmbientColor=0x402010`, `OnEnter=my_script`), of its
        /// ambient sounds and music (`MusicDay=57`), or a flag
        /// (`Interior`, `Underground`, `Natural`: `yes` or `no`). A field
        /// keeps its type; a number may be hexadecimal (`0x…`).
        #[arg(long = "set")]
        sets: Vec<String>,
        /// `NAME=VALUE` or `NAME:int=VALUE` (`int`, `float`, `string`): a
        /// scripting variable to set on each area, which keeps its others.
        #[arg(long = "var")]
        vars: Vec<String>,
        /// A scripting variable to delete from each area.
        #[arg(long)]
        remove_var: Vec<String>,
        /// Make each area's placeables static, where nothing is lost by
        /// it: not those that are Useable, are tilted, scaled or moved by
        /// a visual transform, have a script, a conversation, a trap, an
        /// inventory or an animation switched on, or are flickering lights
        /// Moonglow made. The game loads and
        /// draws static placeables more cheaply.
        #[arg(long, conflicts_with = "dynamic_placeables")]
        static_placeables: bool,
        /// Make every static placeable of each area dynamic.
        #[arg(long)]
        dynamic_placeables: bool,
        /// `MATERIAL:TEXTURE:DENSITY:HEIGHT[:R,G,B[:R,G,B]]`: grass of
        /// each area's own on a surface material (a surfacemat.2da row, by
        /// number or label: `Dirt:grass:3:0.5`), in place of what grows
        /// there, as `SetAreaGrassOverride` sets it, with an ambient and a
        /// diffuse color (0 to 1; the diffuse the ambient's when left out,
        /// both the game's grass color when neither is given). Kept in the
        /// GIT's AreaProperties, where the game reads it.
        #[arg(long = "grass", value_name = "GRASS")]
        grass: Vec<String>,
        /// A surface material (number or label) to take each area's own
        /// grass off.
        #[arg(long, value_name = "MATERIAL")]
        remove_grass: Vec<String>,
        /// `yes` or `no`: the tileset's grass grows on grass faces or not
        /// (`SetAreaDefaultGrassDisabled`).
        #[arg(long, value_name = "YES_OR_NO")]
        tileset_grass: Option<String>,
        /// A lighting scheme (an environment.2da row, by number, label or
        /// name: `Crypt`), as Area Properties' Lighting Scheme gives it:
        /// the area's sun and moon, fog, shadows, day and night and
        /// weather, and each tile's lights picked at random from the
        /// scheme's colors. Reads the game's data (and the module's haks).
        /// `--set` changes made with it are made after it.
        #[arg(long, value_name = "SCHEME")]
        lighting_scheme: Option<String>,
        /// Lighting kept under a name in Moonglow (Area Properties ›
        /// Visual › Saved Lighting: `Dusk`), or its file
        /// (`dusk.lighting.json`), as Saved Lighting gives it: the Visual
        /// page's fields it keeps; the tiles' lights are left as they are
        /// unless `--tile-lights`. After `--lighting-scheme`, before
        /// `--set`.
        #[arg(long, value_name = "NAME_OR_FILE")]
        lighting: Option<String>,
        /// With `--lighting`: each tile's lights picked at random from the
        /// colors kept with the lighting, too.
        #[arg(long, requires = "lighting")]
        tile_lights: bool,
        /// The tiles' lights of `--lighting-scheme` or `--lighting` picked
        /// as with this number (printed by a run without it, `--dry-run`
        /// too): the same number, the same picks.
        #[arg(long, value_name = "NUMBER")]
        seed: Option<u64>,
        /// Change every area of the module (needed when no area is named
        /// and no filter given).
        #[arg(long)]
        all: bool,
        /// List what would change; change nothing.
        #[arg(long)]
        dry_run: bool,
        /// Show the row a changed field's number stands for beside it (a
        /// tune of ambientmusic.2da: `57 (Cave)`), as the window does.
        /// (`--set` takes a row's label or name in place of its number
        /// either way: `MusicDay=mus_cave`.)
        #[arg(long)]
        names: bool,
    },
    /// Make the objects placed from blueprints again from them, where they
    /// stand (Aurora's Update Instances), and save: their tags, names,
    /// scripts and variables become the blueprints'.
    UpdateInstances {
        module: PathBuf,
        /// `name.ext` of each blueprint, e.g. `guard.utc`; none: every
        /// blueprint in the module.
        blueprints: Vec<String>,
        /// Only in this area.
        #[arg(long)]
        area: Option<String>,
    },
    /// Bake placed placeables' walkmeshes to their visual transforms
    /// (the area view's Position › Bake Walkmesh to Transform): each gets a
    /// copy of its model whose walkmesh is moved as the model is drawn, in
    /// the project's hak (moonglow.toml's [bake]), and a placeables.2da row
    /// in the project's rows file, which the project's build adds to the
    /// table; its Appearance names that row, and the module is saved. The
    /// same model and transform share one bake. With --unbake, each goes
    /// back to the row it copies.
    BakeWalkmesh {
        module: PathBuf,
        /// The area (its ResRef).
        #[arg(long)]
        area: String,
        /// A placeable of the area: its number in the area's placeables,
        /// from 0 (`mg find MODULE --type utp --area AREA` gives it).
        /// Repeatable.
        #[arg(long, required = true)]
        object: Vec<usize>,
        /// Set each back to the row its bake copies.
        #[arg(long)]
        unbake: bool,
        /// Say what would be made; write nothing.
        #[arg(long)]
        dry_run: bool,
        /// Plugins whose handlers look at what is saved, as for `mg set`.
        #[arg(long)]
        plugins: Vec<PathBuf>,
        /// A plugin's warning of the save stops it too, as a refusal does.
        #[arg(long)]
        strict: bool,
        #[command(flatten)]
        pins: plugins::Pins,
    },
    /// Build a nasher project's module: compile its scripts and pack its
    /// target as nasher does (filters, modName and the rest). Fails if a
    /// script doesn't compile, unless --keep-going. A target that packs a
    /// talk table (a .tlk) makes it of its <name>.tlk.json, as nasher and
    /// nwn_tlk do.
    Build {
        /// The project's folder (with its nasher.cfg).
        project: PathBuf,
        /// The target to pack (default: the target that packs a module).
        #[arg(long)]
        target: Option<String>,
        /// Where to write it (default: the target's file in the project).
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Pack even if scripts fail to compile (as nasher does by default).
        #[arg(long)]
        keep_going: bool,
        /// Make each compiled script's debug file (.ndb) too, packed with
        /// it.
        #[arg(long)]
        ndb: bool,
        /// Don't compile the scripts: pack the sources as they are, the
        /// compiled scripts the project keeps among them too, as `nasher
        /// pack --noCompile` does. No game install is needed (models kept
        /// as text that the project file asks compiled go in as text).
        /// Warns of the scripts that go in without a compiled script.
        #[arg(long, conflicts_with_all = ["keep_going", "ndb"])]
        no_compile: bool,
    },
    /// Take a module or hak saved in another editor (Aurora) back into its
    /// nasher project, as `nasher unpack --removeDeleted` does: only files
    /// whose contents changed are written, new ones go where nasher.cfg's
    /// rules put them, and the files of resources the module no longer has
    /// are deleted. Compiled scripts (.ncs, .ndb) are not taken.
    UpdateProject {
        /// The module or hak the other editor saved.
        module: PathBuf,
        /// The project's folder (with its nasher.cfg). For a hak, by default
        /// the source that `[haks]` links it to, in the moonglow.toml of the
        /// current folder or the nearest folder above it.
        project: Option<PathBuf>,
        /// The module as it was packed. Only what changed between it and
        /// MODULE is taken; files changed in the project since are kept.
        #[arg(long)]
        base: Option<PathBuf>,
        /// The target to unpack into (default: the target that packs a file
        /// of MODULE's name; for a module where none does, the target that
        /// packs a module).
        #[arg(long)]
        target: Option<String>,
    },
    /// Put a module into a nasher project: its resources as source files
    /// (GFF as JSON), with a nasher.cfg like `nasher init` writes unless the
    /// folder has one.
    Init {
        /// A module archive or folder.
        module: PathBuf,
        /// The project's folder.
        project: PathBuf,
    },
    /// Attach haks and a talk table to a module: copies them into the user
    /// folder's hak and tlk (where the game looks), lists the haks at the
    /// top of the module's hak list in the order given, names the talk
    /// table, and saves the module.
    Attach {
        module: PathBuf,
        /// .hak and .tlk files, highest priority first (a .zip, .7z or .rar
        /// archive's haks and talk table, taken from it, in its order by
        /// name).
        #[arg(required = true)]
        files: Vec<PathBuf>,
        /// Replace a different file of the same name in the user folder.
        #[arg(long)]
        replace: bool,
    },
    /// Write an area's minimap as a PNG: each tile's picture, turned as the
    /// tile is, as the game's map shows it; with --map-notes, its enabled
    /// map notes marked as the game's map marks them. With --to, several
    /// areas' (or --all), each NAME.png in a folder.
    Minimap {
        module: PathBuf,
        /// The areas' resrefs. Without --to: one, then the PNG to write.
        #[arg(value_name = "AREA")]
        names: Vec<String>,
        /// The folder to write each area's minimap into (made if missing).
        #[arg(long, value_name = "FOLDER")]
        to: Option<PathBuf>,
        /// With --to: every area of the module.
        #[arg(long, requires = "to")]
        all: bool,
        /// With --to: write over files of the same names in the folder.
        #[arg(long, requires = "to")]
        force: bool,
        /// Mark the map notes the game's map shows (waypoints whose map note
        /// is enabled), as it marks them; their text and where each is are
        /// in --json's output (`map_notes`).
        #[arg(long)]
        map_notes: bool,
        /// Pixels a tile, 1 to 1024 (default: the pictures' size, 16 to
        /// 256); the picture is at most 256 MiB (8192 by 8192 pixels).
        #[arg(long)]
        size: Option<u32>,
    },
    /// Find a module's blueprints and the objects placed in its areas, by
    /// type, tag, name, resref, area or field values.
    Find {
        module: PathBuf,
        /// Blueprint types: utc, utd, ute, uti, utp, uts, utm, utt, utw
        /// (comma-separated; default all).
        #[arg(long = "type", value_delimiter = ',')]
        types: Vec<String>,
        /// The tag (`*` matches any run of characters; case ignored).
        #[arg(long)]
        tag: Option<String>,
        /// Words the name contains.
        #[arg(long)]
        name: Option<String>,
        /// The blueprint's resref (a placed object's blueprint); `*` as in tags.
        #[arg(long)]
        resref: Option<String>,
        /// Only objects placed in this area.
        #[arg(long)]
        area: Option<String>,
        /// Only placed objects.
        #[arg(long, conflicts_with = "blueprints")]
        placed: bool,
        /// Only blueprints.
        #[arg(long)]
        blueprints: bool,
        /// A field and its value, `Label=Value` (`*` as in tags), or `Label`
        /// for any value; repeatable.
        #[arg(long = "where")]
        fields: Vec<String>,
        /// The blueprints of a palette grouping's group (the project
        /// file's `[palette.*]`): `kind/Tables`, `kind/Other` for those no
        /// group takes; the grouping by its id or its title. The built-in
        /// Source grouping is in every project: `Source:Game` (or `/`),
        /// `Source:Haks`, `Source:Module`, `Source:Override`. Those of the
        /// standard palettes (the game's and the haks') and the module's
        /// custom ones it is offered in; --type, --name and --resref narrow
        /// them. Given several times, as the palette's Filter: in one of the
        /// groups of a grouping (`kind/Tables --palette-group kind/Seats`),
        /// and in every grouping named (`kind/Tables --palette-group
        /// size/Large`).
        #[arg(long = "palette-group", conflicts_with_all = ["tag", "area", "placed", "fields"])]
        palette_group: Vec<String>,
    },
    /// Find a module's blueprints, placed objects, areas and the rest by
    /// what they hold: variables, item properties, classes, feats, spells,
    /// skills, appearances, scripts, or any field's label or value.
    Search(search::Args),
    /// What a module is: its name, tag, areas, haks, talk table and
    /// resources by type.
    Info { module: PathBuf },
    /// Write the files the game draws something with into a folder: its
    /// models, their walkmeshes (.pwk, .dwk, .wok), textures, materials
    /// (.mtr, .txi), the models its emitters throw and the model its
    /// animations come from, from the haks and wherever else in the load
    /// order they are; a blueprint with itself and its row of the table its
    /// look is chosen by (placeables.2da-row-N.txt); an area with its .are
    /// and .git, its tileset, its tiles and skybox and what is placed in
    /// it. The game's own files are left out, unless all are the game's.
    /// What is named and found nowhere is said.
    ModelFiles {
        /// A model's name (plc_a08), a blueprint (chest.utp; also .utd,
        /// .uti, .utc and a waypoint's .utw, its flag) or an area
        /// (tavern.are), in the module if one is given, else in the game.
        what: String,
        /// The folder to write into (made if missing).
        out: PathBuf,
        /// The module whose haks (and blueprints) to look in.
        #[arg(long)]
        module: Option<PathBuf>,
        #[command(flatten)]
        added: added::Added,
        /// The game's own files too.
        #[arg(long)]
        all: bool,
        /// Write over files of the same names in the folder.
        #[arg(long)]
        force: bool,
        /// Only list the files; write nothing.
        #[arg(long)]
        dry_run: bool,
    },
    /// One model file: compile its text (ASCII) into a binary model, or
    /// write a binary model as the text it compiles from.
    Model {
        #[command(subcommand)]
        cmd: ModelCmd,
    },
    /// Textures: convert between TGA, PNG and DDS; their facts; PLTs
    /// split into PNGs and joined again.
    Texture {
        #[command(subcommand)]
        cmd: texture::TextureCmd,
    },
    /// Check that Moonglow keeps a module as it is: saves a copy (the
    /// module is not touched), opens it again and compares every resource
    /// byte for byte; then writes every GFF and 2DA anew and compares what
    /// it reads back. Exits with an error if anything differs.
    Roundtrip {
        /// A .mod file or a module folder.
        module: PathBuf,
        /// Keep the copy here (a .mod file) rather than a temporary one.
        #[arg(long)]
        keep: Option<PathBuf>,
    },
    /// Make a tileset's palette (<tileset>palstd.itp) from its .set: its
    /// groups, features, terrains and crossers, as the painter offers them.
    TilesetPalette {
        /// The .set file.
        set: PathBuf,
        /// Where to write it (default: beside the .set).
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Publish a module's haks and talk table for NWSync: write a manifest
    /// and its data into a repository folder, for a web server to serve and
    /// nwserver to name (-nwsyncurl), as nwn_nwsync_write does.
    Nwsync {
        module: PathBuf,
        /// The repository folder (made if missing).
        repository: PathBuf,
        /// The module's own resources too, for single-player distribution
        /// (not for persistent worlds).
        #[arg(long)]
        with_module: bool,
        /// The module's UUID, with --with-module (default: its own, or a
        /// new one).
        #[arg(long)]
        uuid: Option<String>,
        /// The name players see (default with --with-module: the module's).
        #[arg(long)]
        name: Option<String>,
        /// The description players see (default with --with-module: the
        /// module's).
        #[arg(long)]
        description: Option<String>,
        /// For servers sharing a repository: the game removes a group's
        /// older downloads.
        #[arg(long, default_value_t = 0)]
        group_id: u32,
        /// Don't point `latest` at the new manifest.
        #[arg(long)]
        no_latest: bool,
        /// The largest file allowed, in megabytes (0: no limit).
        #[arg(long, default_value_t = 15)]
        limit_file_size: u64,
        /// Write data files that are there already again.
        #[arg(long)]
        force: bool,
        /// Work it out; write nothing.
        #[arg(long)]
        dry_run: bool,
        /// The zstd level the data files are compressed at, 1 (fastest) to
        /// 22 (smallest); 3, the default, is `nwn_nwsync_write`'s.
        #[arg(long, default_value_t = 3, value_parser = clap::value_parser!(i32).range(1..=22))]
        level: i32,
        /// Write the manifest's origins file too (manifests/<sha1>.origin,
        /// as nwn_nwsync_write --write-origins): each hak and file a
        /// resource came from, by its file's name, with the resources it
        /// gave, so that a reader knows which of a module's haks the
        /// manifest holds.
        #[arg(long)]
        write_origins: bool,
        /// Then send the repository to the web server: run this command
        /// (default: the project's [nwsync] upload) in the repository's
        /// folder once for each part, the data, then the manifests, then
        /// latest, each after the one before succeeded ({part} the part's
        /// name, {folder} the folder): `--upload "rsync -a {part}
        /// you@host:/srv/nwsync/"`.
        #[arg(long, value_name = "COMMAND", num_args = 0..=1)]
        upload: Option<Option<String>>,
    },
    /// Tidy an NWSync repository, as nwn_nwsync_prune does: remove the
    /// data files no manifest names (once older than --min-age), the
    /// folders they leave empty and the metadata of manifests taken away;
    /// say what it can't mend (`latest` naming no manifest, a manifest
    /// without its metadata, data a manifest needs that is missing). Take
    /// away the manifests you no longer serve first.
    NwsyncPrune {
        /// The repository folder.
        repository: PathBuf,
        /// Keep unused data files written within this many seconds (two
        /// weeks, as nwn_nwsync_prune: a publish under way keeps its own).
        #[arg(long, default_value_t = mg_module::nwsync::PRUNE_MIN_AGE)]
        min_age: u64,
        /// Say what would go; remove nothing.
        #[arg(long)]
        dry_run: bool,
        /// Then send the repository to the web server, as `mg nwsync
        /// --upload` does, the manifests before the data (a command that
        /// takes away what the folder no longer has, rsync's --delete,
        /// takes a manifest away before the data it names).
        #[arg(long, value_name = "COMMAND")]
        upload: Option<String>,
    },
    /// Say what of a module's NWSync content is here: the manifest of the
    /// server its project names ([nwsync] source), where it was found, and
    /// how many of its data files the game's NWSync storage has (read
    /// only), how many Moonglow's cache has and how many neither. Asks
    /// no server unless --online.
    NwsyncStatus {
        #[command(flatten)]
        source: nwsync_read::Source,
        /// Ask the server for its latest manifest first (and download it,
        /// not its data).
        #[arg(long)]
        online: bool,
    },
    /// Download a module's NWSync content: the server's latest manifest
    /// (or the one pinned) and the data files neither the game's NWSync
    /// storage nor Moonglow's cache has, into the cache (never into the
    /// game's storage), each checked against its SHA-1. What was
    /// downloaded stays: run it again to go on. Offline, the newest
    /// manifest here is used, with a warning.
    NwsyncPull {
        #[command(flatten)]
        source: nwsync_read::Source,
        /// How many data files are downloaded at once.
        #[arg(long, default_value_t = mg_nwsync::fetch::JOBS)]
        jobs: usize,
        /// At most this many data files (a sample, to try a server).
        #[arg(long, value_name = "N")]
        sample: Option<usize>,
    },
    /// Write a module's haks (and talk table) from its NWSync content, as
    /// mg serve does for its server: those the server hands out, from the
    /// game's NWSync storage and Moonglow's cache (mg nwsync-pull first
    /// for what neither has), each hak as the manifest's origins file
    /// names its resources, or the resources spread over the module's
    /// haks where the server publishes none. Kept in the cache: a hak
    /// written before is not written again. With --out, put in DIR/hak
    /// and DIR/tlk (hard links where they can be, else copies), for a
    /// server of your own.
    NwsyncHaks {
        #[command(flatten)]
        source: nwsync_read::Source,
        /// Put the haks in DIR/hak and the talk table in DIR/tlk (a
        /// server's user directory, or any folder; not your own NWN
        /// folder).
        #[arg(long, value_name = "DIR")]
        out: Option<PathBuf>,
        /// Every hak the origins file names, not only the module's.
        #[arg(long)]
        all: bool,
        /// Copies in --out, not hard links.
        #[arg(long)]
        copy: bool,
        /// How many haks are written at once.
        #[arg(long, default_value_t = 4)]
        jobs: usize,
    },
    /// Take out of Moonglow's NWSync cache what no manifest kept needs:
    /// data files, written haks, manifests. Kept: the module's manifest
    /// (where a module is given), the newest each server named, and the
    /// last used (--keep). The game's NWSync storage is never touched.
    /// (Not mg nwsync-prune, which prunes a server's repository.)
    NwsyncCachePrune {
        #[command(flatten)]
        args: nwsync_read::PruneArgs,
    },
    /// Import an ERF, or loose files and folders, into a module and save
    /// it. What an ERF was made from (stamped by Moonglow's export) is
    /// said, with a warning when the module's git checkout is at another
    /// commit now: the ERF was made from older work, and copying it in
    /// undoes what changed since. Files are resources by their names
    /// (`guard.utc`), a folder's with those of the folders in it, as
    /// `mg export --files` writes them; what is no resource of a module's
    /// (no ResRef, no type, a GFF that doesn't read as its type, a
    /// resource given twice, module.ifo, an archive) is refused and
    /// named. A script that comes without its compiled script is compiled,
    /// with the module's scripts that include it.
    Import {
        module: PathBuf,
        /// An `.erf` (alone), or files and folders.
        #[arg(required = true, num_args = 1..)]
        paths: Vec<PathBuf>,
        /// Overwrite resources the module already has (without it, those
        /// are skipped and named).
        #[arg(long)]
        overwrite: bool,
        /// Say what would be imported; change and save nothing.
        #[arg(long)]
        dry_run: bool,
    },
    /// Set fields of one of a module's resources and save: each
    /// `FIELD=VALUE`, the field a path from the resource's root (`Tag`,
    /// `/ClassList[0]/ClassLevel`). A field keeps its type; one the
    /// resource lacks takes the game's for it, or the one given
    /// (`FIELD:TYPE=VALUE`).
    Set {
        module: PathBuf,
        /// `name.ext`, e.g. `guard.utc`.
        resource: String,
        /// `FIELD=VALUE`, or `FIELD:TYPE=VALUE`.
        fields: Vec<String>,
        /// Remove this field.
        #[arg(long)]
        remove: Vec<String>,
        /// Check the change and print it; change nothing.
        #[arg(long)]
        dry_run: bool,
        /// Plugins whose handlers look at what is saved (`resource-saving`:
        /// a refusal stops the save, a warning is said; `resource-saved`,
        /// after): a plugin's folder, or a folder of plugins. The project's
        /// own plugins do too, as you allowed them.
        #[arg(long)]
        plugins: Vec<PathBuf>,
        /// A plugin's warning of the save stops it too, as a refusal does.
        #[arg(long)]
        strict: bool,
        #[command(flatten)]
        pins: plugins::Pins,
    },
    /// Apply a file of edits (JSON: fields set and removed, list items
    /// inserted and removed, resources written and removed) to a module and
    /// save: all of them, or none if one does not apply. `-` reads standard
    /// input.
    Apply {
        module: PathBuf,
        edits: PathBuf,
        /// Check that the edits apply; change nothing.
        #[arg(long)]
        dry_run: bool,
        /// Plugins whose handlers look at what is saved, as for `mg set`.
        #[arg(long)]
        plugins: Vec<PathBuf>,
        /// A plugin's warning of the save stops it too, as a refusal does.
        #[arg(long)]
        strict: bool,
        #[command(flatten)]
        pins: plugins::Pins,
    },
}

/// `mg model`'s commands.
#[derive(Subcommand)]
enum ModelCmd {
    /// Compile a model kept as text into the binary model the game loads,
    /// as the game's compiler makes it: its supermodel (whose part numbers
    /// its nodes take) and the materials (.mtr) its meshes name are looked
    /// for beside it, then in the game. Prints the compiler's notes.
    Compile {
        /// The model's text (.mdl).
        input: PathBuf,
        /// The binary model to write.
        output: PathBuf,
    },
    /// Write a binary model as the text it compiles from (as `cat --text`
    /// does a resource of the game's).
    Decompile {
        /// The binary model (.mdl).
        input: PathBuf,
        /// The text to write.
        output: PathBuf,
    },
    /// A model's facts: its nodes by kind, faces (all, and those of the
    /// meshes the game draws), vertices, the box its drawn meshes fill at
    /// rest, its skins with their faces and the bones their weights move
    /// (and the bones of all of them), the textures and
    /// materials it names, its supermodel and its own animations with
    /// their lengths. Text or compiled alike; a text's faces the game's
    /// compiler leaves out are counted apart, with the reader's notes.
    Info {
        /// A model's file, or a model's name (`plc_a01`, `plc_a01.mdl`)
        /// found in the game's load order.
        model: String,
        /// A module (.mod, folder or nasher project) whose haks, and the
        /// module itself, are in the load order too.
        #[arg(long)]
        module: Option<PathBuf>,
        #[command(flatten)]
        added: added::Added,
    },
}

/// `mg plugin`'s commands.
// (Parsed once, from the command line: Run's many arguments cost nothing.)
#[allow(clippy::large_enum_variant)]
#[derive(Subcommand)]
enum PluginCmd {
    /// List plugins and what each adds, including commands, checks,
    /// material previews and settings. Give a plugin's folder or one
    /// containing several plugins. For an external program the list gives
    /// the digest of its files for `--allow-external ID=sha256:DIGEST`.
    List {
        folders: Vec<PathBuf>,
        /// Also the plugins this project comes with (a module folder, a
        /// nasher project's folder or its nasher.cfg): each with whether
        /// you allowed it, and its settings' values in the project.
        #[arg(long)]
        project: Option<PathBuf>,
    },
    /// Allow a project's own plugins to run, as they are now (or, with
    /// --deny, keep them off), as Moonglow asks when the project is opened.
    /// The answer is kept in Moonglow's own folder, by the project, the
    /// plugin and a digest of its files (a changed plugin is asked about
    /// again), never in the project.
    Allow {
        /// The project: a module folder, a nasher project's folder or its
        /// nasher.cfg.
        #[arg(required_unless_present = "prune")]
        project: Option<PathBuf>,
        /// The plugins' ids (`mg plugin list --project` shows them); none:
        /// every one of the project's scripts (never an external program).
        ids: Vec<String>,
        /// Keep them off.
        #[arg(long)]
        deny: bool,
        /// Answer for ONE external program of the project (name its id): it
        /// is not sandboxed and runs with your rights, so it is allowed by
        /// itself, for its files, its interpreter and this project, kept
        /// apart from the scripts' answers. Without this, an external
        /// program is never allowed, not by naming it, and not among
        /// "every one".
        #[arg(long)]
        external: bool,
        /// Instead, take out the answers kept for projects no longer on
        /// disk (a removed checkout or worktree), and list them. A project
        /// on a drive not mounted is not on disk either: mount it first.
        #[arg(long, conflicts_with_all = ["project", "ids", "deny", "external"])]
        prune: bool,
    },
    /// Check plugins: the manifest reads, and the code registers what it
    /// declares. Exits with an error if one does not. A file is a
    /// plugin's archive: checked as the installer checks it, and its code
    /// as it is in the archive.
    Check { folders: Vec<PathBuf> },
    /// Tidy what is kept of plugins' settings, where it is not as their
    /// manifests declare: a value not of its kind, or of a setting none
    /// declares, taken out (the default is used, as it was); one in the
    /// other file than its scope's moved there. For the project's own
    /// plugins and those named, in the project's files and Moonglow's own
    /// (of scope user). Another plugin's table is left alone.
    Tidy {
        /// The project: a module folder, a nasher project's folder or its
        /// nasher.cfg.
        project: PathBuf,
        /// More plugins' folders (installed ones, say), whose settings the
        /// project's files keep too.
        plugins: Vec<PathBuf>,
        /// Say what would be done, and do nothing.
        #[arg(long)]
        dry_run: bool,
    },
    /// Run a plugin's command on a module and save: its edits applied as
    /// one command, all or none. The plugin runs sandboxed, as in the
    /// window.
    Run {
        module: PathBuf,
        /// The plugin's folder.
        plugin: PathBuf,
        /// The command's id (`mg plugin list` shows them); with --event,
        /// the id of what the plugin does by itself.
        command: String,
        /// Run what the plugin does by itself when a module is opened or
        /// saved (its event of this id), as the window would then.
        #[arg(long)]
        event: bool,
        /// With --event: a resource that changed (a module saved), that a
        /// save writes (a resource saving or saved) or that was made
        /// (`guard.utc`), as often as needed. None named: all of them (a
        /// save's: those that differ from --was).
        #[arg(long, value_name = "NAME", requires = "event")]
        changed: Vec<String>,
        /// What the command is run on, as if selected in the window
        /// (`ctx.selection`), as often as needed: a blueprint or an area
        /// (`guard.utc`, `tavern.are`), or an object placed in an area as
        /// its GIT and its place there (`tavern.git/Placeable List[3]`).
        /// With --event, the objects placed or pasted.
        #[arg(long, value_name = "NAME[/PATH]")]
        select: Vec<String>,
        /// With --event, for a resource saving or saved: the module as it
        /// was before (its resources the old ones; those that differ are
        /// what the save writes). None: each resource as it is.
        #[arg(long, value_name = "MODULE", requires = "event")]
        was: Option<PathBuf>,
        /// With --event: what made the objects or resources
        /// (`ctx.event.by`: wizard, paste, palette…).
        #[arg(long, requires = "event")]
        by: Option<String>,
        /// What is open in front, as in the window (`ctx.open`): named as
        /// with --select, or any resource of the module (`old.nss`), or a
        /// copy of a resource as one layer of the load order has it, as
        /// the resource browser opens an overridden copy
        /// (`nw_chest.utp@key:nwn_base`; `mg layers` names the layers).
        #[arg(long, value_name = "NAME[/PATH]", conflicts_with = "event")]
        open: Option<String>,
        /// A form's field, `ID=VALUE` (the others take their defaults).
        #[arg(long)]
        answer: Vec<String>,
        /// A JSON file of forms' fields' values by id (`{ "sell": 140 }`),
        /// under the --answer given.
        #[arg(long, value_name = "FILE")]
        answers: Option<PathBuf>,
        /// A file or folder for the plugin where it asks for one, in the
        /// order it asks.
        #[arg(long)]
        file: Vec<PathBuf>,
        /// Where the haks it writes go (else the user folder's `hak`).
        #[arg(long)]
        hak_dir: Option<PathBuf>,
        /// Answer yes where the plugin asks to confirm, or to write a hak
        /// (else: no).
        #[arg(long)]
        yes: bool,
        /// A setting of the plugin for this run, `ID=VALUE` (repeatable),
        /// over what the project's files and saved user plugin settings hold,
        /// above the defaults. What the plugin sets itself is kept in the
        /// project's files (or in `plugin-settings.json` for scope "user").
        #[arg(long, value_name = "ID=VALUE")]
        setting: Vec<String>,
        /// Print the edits it would make; change nothing.
        #[arg(long)]
        dry_run: bool,
        #[command(flatten)]
        pins: plugins::Pins,
    },
    /// Run a plugin's exporter on a module (API 0.6), as File › Export ›
    /// (its title) does: it writes the file OUT, or into the folder OUT
    /// for an exporter to a folder (made if it isn't there). The module is
    /// not changed; nothing else is written.
    Export {
        module: PathBuf,
        /// The plugin's folder.
        plugin: PathBuf,
        /// The exporter's id (`mg plugin list` shows them).
        exporter: String,
        /// The file (or the folder) to write.
        out: PathBuf,
        #[command(flatten)]
        job: plugins::JobArgs,
    },
    /// Run a plugin's importer on a module (API 0.6), as File › Import ›
    /// (its title) does: it reads SOURCE, a file or a folder, and its edits
    /// are applied as one command, all or none, and saved.
    Import {
        module: PathBuf,
        /// The plugin's folder.
        plugin: PathBuf,
        /// The importer's id (`mg plugin list` shows them).
        importer: String,
        /// The file (or the folder) it reads.
        source: PathBuf,
        #[command(flatten)]
        job: plugins::JobArgs,
    },
    /// Run a plugin's wizard on a module (API 0.6): each page answered
    /// from --answers and --answer (by field id; the rest take their
    /// defaults), then its Finish, whose edits are applied as one command
    /// and saved. A page whose check objects is an error, and nothing is
    /// saved.
    Wizard {
        module: PathBuf,
        /// The plugin's folder.
        plugin: PathBuf,
        /// The wizard's id (`mg plugin list` shows them).
        wizard: String,
        #[command(flatten)]
        job: plugins::JobArgs,
    },
    /// Run a plugin's own tests: the files `tests/*.toml` in its folder,
    /// each naming a fixture module and the checks, commands and events to
    /// run on it, with what is to come of each (the findings and their
    /// fixes, the fields after the edits, the log). Nothing is written to
    /// the fixture. Exits with an error if a test fails, or there are none.
    /// The format: the manual's Writing Plugins chapter, "A plugin's own
    /// tests".
    Test {
        /// The plugin's folder.
        plugin: PathBuf,
        /// The fixture module for every test (a module folder, a .mod or
        /// a nasher project), in place of those the test files name.
        #[arg(long)]
        module: Option<PathBuf>,
        #[command(flatten)]
        pins: plugins::Pins,
    },
    /// Pack a plugin's folder into an archive to hand around (a zip that
    /// Install Plugin from File and `mg plugin install` take). Hidden
    /// files are left out; the plugin is checked first.
    Pack {
        /// The plugin's folder.
        plugin: PathBuf,
        /// The archive to write (default: ID-VERSION.zip, here).
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Install a plugin from its archive into a folder of plugins, as
    /// Install Plugin from File does: the archive is checked, and none of
    /// the plugin runs.
    Install {
        /// The plugin's archive (a zip).
        file: PathBuf,
        /// The folder of plugins to install into.
        folder: PathBuf,
        /// Install over the same plugin installed from an archive before.
        #[arg(long)]
        replace: bool,
    },
    /// Remove a plugin that was installed from an archive from a folder of
    /// plugins. One put there by hand is left alone: delete its folder.
    Remove {
        /// The plugin's id (`mg plugin list` shows it).
        id: String,
        /// The folder of plugins.
        folder: PathBuf,
    },
}

/// `mg vars`: the project's described variables.
fn vars(
    cli: &Cli,
    path: &Path,
    on: Option<&str>,
    undescribed: bool,
    name: Option<&str>,
) -> Result<Output> {
    use mg_module::var_desc::{ModuleLookup, Owner, type_label};
    use serde_json::json;
    let m = crate::open_module(path)?;
    let owner = match on {
        Some(o) => Some(Owner::from_name(o).ok_or_else(|| {
            let all: Vec<&str> = Owner::ALL.iter().map(|o| o.name()).collect();
            anyhow::anyhow!("--on {o}: one of {}", all.join(", "))
        })?),
        None => None,
    };
    let p = &m.project_file;
    let mut out = Output::default();
    project_file_notes(&m, &mut out);
    if !p.variables_found {
        // (Beside a .mod, the module's own: `krezk.variables.toml`.)
        let file = match &m.location {
            Some(ModuleLocation::Archive(a)) => mg_module::project_file::Place::beside(a)
                .and_then(|p| Some(p.variables().file_name()?.to_string_lossy().into_owned()))
                .map(|f| format!("{f} beside it")),
            _ => None,
        };
        let file = file.unwrap_or_else(|| {
            format!("{} beside its moonglow.toml", mg_module::var_desc::FILE_NAME)
        });
        out.note(format!("{} describes no variables: write a {file}", path.display()));
    }
    if undescribed {
        undescribed_vars(&m, owner, name, &mut out);
        return Ok(out);
    }
    // (The game's tables and scripts, and the module's haks', where a
    // description names them; a hak not found is said, as Verify says it.)
    let rm = install(cli).ok().and_then(|gi| {
        let mut rm = ResMan::for_game(&gi).ok()?;
        let (missing, wrong) = m.stack_onto(&mut rm, &gi);
        for hak in missing {
            out.note(format!("warning: {}", gi.hak_not_found(&hak)));
        }
        if let Some(e) = wrong {
            out.note(format!("warning: the module's haks: {e}"));
        }
        Some(rm)
    });
    let lookup = ModuleLookup::new(&m, rm.as_ref());
    let mut rows = Vec::new();
    for d in &p.variables.described {
        // (`--on`: what goes on one, as the Variables window offers it,
        // never one the scripts alone set.)
        if owner.is_some_and(|o| d.runtime || !d.belongs_on(o)) {
            continue;
        }
        if let Some(n) = name
            && !(d.name == n || d.matches(n))
        {
            continue;
        }
        let c = d.choices(&lookup);
        let values: Vec<serde_json::Value> =
            c.list.iter().map(|x| json!({ "value": x.value, "note": x.note })).collect();
        let mut line = format!("{}\t{}", d.name, d.words());
        if !c.list.is_empty() {
            let shown: Vec<String> = c
                .list
                .iter()
                .take(12)
                .map(|x| match &x.note {
                    Some(n) => format!("{} ({n})", x.value),
                    None => x.value.clone(),
                })
                .collect();
            let more = if c.list.len() > shown.len() { ", …" } else { "" };
            line.push_str(&format!("\t{}{more}", shown.join(", ")));
        }
        if let Some(h) = &d.help {
            line.push_str(&format!("\t{h}"));
        }
        out.line(line);
        if let Some(problem) = &c.problem {
            out.note(format!("{}: {problem}", d.name));
        }
        rows.push(json!({
            "name": d.name,
            "line": d.line,
            "type": d.var_type.map(type_label),
            "on": d.on.iter().map(|o| o.name()).collect::<Vec<_>>(),
            "min": d.min,
            "max": d.max,
            "other": d.other,
            "runtime": d.runtime,
            "values": values,
            "help": d.help,
            "default": d.default,
            "bool": d.boolean,
            "form": d.form,
            "tag": d.tag.map(|o| o.name()),
            "resref": d.resref.and_then(|r| r.extension()),
            "label": d.label,
        }));
    }
    out.json = json!({ "undescribed": p.variables.undescribed, "variables": rows });
    Ok(out)
}

/// `mg vars --undescribed`: the module's variables that no description
/// names (on `owner`, of the names `name` takes), a line a name: its
/// types, what it is on, where (the first places), and what of the
/// descriptions it is near: one in another case, or the nearest name of
/// those named as the project's are (`undescribed`), a typo most likely.
fn undescribed_vars(
    m: &Module,
    owner: Option<mg_module::var_desc::Owner>,
    name: Option<&str>,
    out: &mut Output,
) {
    use mg_module::var_desc::{Unknown, glob_takes, module_variables, type_label};
    use serde_json::json;
    let p = &m.project_file;
    let found: Vec<_> = module_variables(m)
        .into_iter()
        .filter(|f| owner.is_none_or(|o| f.owner == o))
        .filter(|f| name.is_none_or(|n| glob_takes(n, &f.name)))
        .collect();
    let mut rows = Vec::new();
    let mut gffs = std::collections::HashMap::new();
    for (var, places) in p.variables.undescribed_of(&found) {
        let mut types: Vec<&str> = Vec::new();
        let mut on: Vec<&str> = Vec::new();
        for f in &places {
            let t = f.var_type.map_or("?", type_label);
            if !types.contains(&t) {
                types.push(t);
            }
            if !on.contains(&f.owner.name()) {
                on.push(f.owner.name());
            }
        }
        let at: Vec<String> = places
            .iter()
            .map(|f| {
                let gff = gffs.entry(f.key).or_insert_with(|| m.gff(&f.key).and_then(Result::ok));
                let place = mg_module::rename::describe(
                    f.key,
                    gff.as_ref(),
                    &mg_module::var_desc::table_path(&f.path),
                );
                // (A blueprint's place begins with its name.)
                match place.starts_with(&f.key.to_string()) {
                    true => place,
                    false => format!("{} {place}", f.key),
                }
            })
            .collect();
        let (case, pattern, nearest) = match p.variables.unknown(var) {
            Some(Unknown::OtherCase(d)) => (Some(d.name.as_str()), None, None),
            Some(Unknown::Undescribed { pattern, nearest }) => (None, Some(pattern), nearest),
            None => (None, None, None),
        };
        let mut line = format!("{var}\t{}\ton {}\t", types.join(", "), on.join(", "));
        let shown = at.iter().take(3).cloned().collect::<Vec<_>>().join("; ");
        line.push_str(&shown);
        if at.len() > 3 {
            line.push_str(&format!("; and {} more", at.len() - 3));
        }
        if let Some(d) = case {
            line.push_str(&format!(
                "\tdescribed as {d}, in another case (the game tells them apart)"
            ));
        } else if let Some(pattern) = pattern {
            line.push_str(&format!("\tnamed as {pattern} are, which are to be described"));
            if let Some(n) = nearest {
                line.push_str(&format!(": {n}?"));
            }
        }
        out.line(line);
        rows.push(json!({
            "name": var,
            "types": types,
            "on": on,
            "places": places.iter().zip(&at).map(|(f, at)| json!({
                "resource": f.key.to_string(),
                "path": f.path.to_string(),
                "index": f.index,
                "at": at,
                "value": f.value,
            })).collect::<Vec<_>>(),
            "other_case": case,
            "pattern": pattern,
            "nearest": nearest,
        }));
    }
    let n = rows.len();
    out.note(match n {
        0 => "every variable of the module is described".to_string(),
        1 => "1 variable of the module no description names".to_string(),
        _ => format!("{n} variables of the module no description names"),
    });
    out.json = json!({ "undescribed": p.variables.undescribed, "not_described": rows });
}

/// `mg used`: the project file's `[used]`, listed after the changes asked
/// for.
fn used(module: &Path, add: &[String], remove: &[String], kind: &str) -> Result<Output> {
    use mg_module::project_file::ProjectFile;
    let mut m = crate::open_module(module)?;
    if !add.is_empty() || !remove.is_empty() {
        let place = m
            .location
            .as_ref()
            .and_then(ProjectFile::place_to_write)
            .context("the module has no folder to keep a project file in")?;
        for (pattern, on) in add.iter().map(|p| (p, true)).chain(remove.iter().map(|p| (p, false)))
        {
            ProjectFile::set_used(&place, kind, pattern, on)
                .with_context(|| format!("{}: [used] {kind}", place.team_name()))?;
        }
        m.reread_project_file();
    }
    let mut out = Output::default();
    project_file_notes(&m, &mut out);
    let used = &m.project_file.used;
    let mut json = serde_json::Map::new();
    for key in ["scripts", "conversations", "blueprints"] {
        let globs = used.of(key).map(|p| p.globs.clone()).unwrap_or_default();
        for g in &globs {
            out.line(format!("{key}\t{g}"));
        }
        json.insert(key.into(), serde_json::json!(globs));
    }
    json.insert("file".into(), serde_json::json!(m.project_file.path.as_deref().map(path_text)));
    out.json = serde_json::Value::Object(json);
    if used.is_empty() {
        out.note("nothing is counted as used beyond what the module names");
    }
    Ok(out)
}

/// What the module's project file (`moonglow.toml`) said that wasn't
/// understood, as notes.
fn project_file_notes(m: &Module, out: &mut Output) {
    let p = &m.project_file;
    for line in p.errors.iter().chain(&p.warnings) {
        out.note(line.clone());
    }
}

/// What a command produced: its result as JSON, and the same for people
/// as lines of standard output and notes (warnings, summaries) on
/// standard error.
#[derive(Default)]
struct Output {
    json: serde_json::Value,
    text: Vec<String>,
    notes: Vec<String>,
    /// Found errors (verify): printed, then a failing exit.
    failed: bool,
    /// Written already (cat's bytes, the language server).
    done: bool,
    /// The JSON is a document (a GFF's, which `mg gff` reads back), not a
    /// report: the notes go to standard error with `--json` too, and not
    /// among its fields.
    document: bool,
}

impl Output {
    fn new(json: serde_json::Value) -> Output {
        Output { json, ..Default::default() }
    }

    fn line(&mut self, s: impl Into<String>) {
        self.text.push(s.into());
    }

    fn note(&mut self, s: impl Into<String>) {
        self.notes.push(s.into());
    }

    /// Prints it as text, or as JSON with the notes in "notes" (with
    /// those of the modules opened, [`open_module`]).
    fn print(mut self, json: bool) -> io::Result<()> {
        let opened = std::mem::take(&mut *OPENED.lock().unwrap_or_else(|e| e.into_inner()));
        for n in opened {
            if !self.notes.contains(&n) {
                self.notes.push(n);
            }
        }
        if self.done {
            self.notes.iter().for_each(|n| eprintln!("{n}"));
            return Ok(());
        }
        let mut out = io::stdout().lock();
        if json {
            if self.document {
                self.notes.iter().for_each(|n| eprintln!("{n}"));
            } else if let serde_json::Value::Object(o) = &mut self.json
                && !self.notes.is_empty()
            {
                o.insert("notes".into(), self.notes.into());
            }
            let text = serde_json::to_string_pretty(&self.json).map_err(io::Error::other)?;
            writeln!(out, "{text}")?;
        } else {
            for l in &self.text {
                writeln!(out, "{l}")?;
            }
            for n in &self.notes {
                eprintln!("{n}");
            }
        }
        Ok(())
    }
}

/// What was said of the modules opened ([`open_module`]), for the output
/// to carry.
static OPENED: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// Sends an NWSync repository to the web server: the builder's command
/// `template` run in the repository's folder for each of `parts` it has,
/// in turn, each only after the one before succeeded
/// (`mg_module::nwsync::upload_command`), by the system's shell. Its
/// output goes to standard error (standard output is mg's own: the JSON),
/// and it reads the terminal, so a password it asks for is answered there.
/// Which part it sends, and how, is said as it starts (with `--json`, in
/// the notes). Returns the parts sent.
fn nwsync_upload(
    repository: &Path,
    template: &str,
    parts: &[mg_module::nwsync::Part],
    project: Option<&Path>,
    json: bool,
    out: &mut Output,
) -> Result<Vec<&'static str>> {
    use mg_module::nwsync::{upload_command, upload_parts};
    let parts = upload_parts(repository, parts).map_err(anyhow::Error::msg)?;
    let mut sent = Vec::new();
    for part in parts {
        let text = upload_command(template, repository, part);
        let said = format!("sending {}: {text}", part.name());
        if json {
            out.note(said);
        } else {
            eprintln!("mg: {said}");
        }
        #[cfg(windows)]
        let mut c = {
            use std::os::windows::process::CommandExt;
            let mut c = std::process::Command::new("cmd");
            // (As typed: cmd reads its own quotes. With /S it takes off
            // exactly the pair the text is put in here: after /C alone, a
            // text beginning with a quoted program that has another quoted
            // argument, `"C:\My Tools\send.cmd" "{folder}"`, lost its first
            // and last quote. The window's commands are run the same way:
            // `mg_ui::project_commands::shell`.)
            c.arg("/S").arg("/C").raw_arg(format!("\"{text}\""));
            c
        };
        #[cfg(not(windows))]
        let mut c = {
            let mut c = std::process::Command::new("sh");
            c.arg("-c").arg(&text);
            c
        };
        c.current_dir(repository)
            .stdout(std::process::Stdio::from(io::stderr()))
            .env("MOONGLOW_NWSYNC_FOLDER", repository)
            .env("MOONGLOW_NWSYNC_PART", part.name());
        if let Some(root) = project {
            c.env("MOONGLOW_PROJECT", root);
        }
        // (This mg, for a script that runs it, as the window gives its own.)
        if let Ok(mg) = std::env::current_exe().and_then(std::fs::canonicalize) {
            c.env("MOONGLOW_MG", mg);
        }
        let status = c.status().with_context(|| format!("running {text}"))?;
        if !status.success() {
            let before = if sent.is_empty() {
                "nothing was sent".to_string()
            } else {
                format!("{} sent before it, nothing after", sent.join(", "))
            };
            bail!(
                "the upload command failed sending {} ({status}): {before}; the web server \
                 serves what it did before",
                part.name()
            );
        }
        sent.push(part.name());
    }
    Ok(sent)
}

/// Opens a module, as every command does. A `.mod` with its module
/// folder beside it (Aurora's module directory, which the window asks
/// about) is the `.mod`, as the game's server reads it: the output says
/// so, once, and that the folder is left as it is.
pub(crate) fn open_module(path: &Path) -> std::result::Result<Module, mg_module::ModuleError> {
    let m = Module::open(path)?;
    if let Some(folder) = mg_module::folder::beside_mod(path) {
        let note = format!(
            "note: {} has its module folder beside it ({}): this is the .mod, as the game's \
             server reads it, and the folder is left as it is (name the folder to work on it)",
            path.display(),
            folder.display()
        );
        said_of_opened(note);
    }
    Ok(m)
}

/// A note of a module opened, said once with the output however often
/// it is opened ([`OPENED`]).
pub(crate) fn said_of_opened(note: String) {
    let mut said = OPENED.lock().unwrap_or_else(|e| e.into_inner());
    if !said.contains(&note) {
        said.push(note);
    }
}

/// Whether [`said_of_opened`] has this note (the tests').
#[cfg(test)]
pub(crate) fn opened_notes() -> Vec<String> {
    OPENED.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// A file's extension, lower case.
fn extension(path: &Path) -> String {
    path.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default()
}

/// The talk table in the file at `path`, with the feminine table beside
/// it (the same name with an `f` added) if there is one; a new, empty
/// one (English) where the file isn't there and `make` allows.
fn talk_table(path: &Path, make: bool) -> Result<mg_module::talk::Table> {
    use mg_module::talk::{Found, Source, Table, feminine};
    let name = path.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    if !path.is_file() && make {
        let dir = path.parent().map(Path::to_path_buf).unwrap_or_default();
        let mut t = Table::create(&name, &dir, mg_core::Language::ENGLISH, false);
        t.source = Source::File(path.to_path_buf());
        return Ok(t);
    }
    let found = |p: &Path| -> Result<Found> {
        let data = std::fs::read(p).with_context(|| p.display().to_string())?;
        Ok(Found { source: Source::File(p.to_path_buf()), data })
    };
    let beside = path.with_file_name(format!("{}.tlk", feminine(&name)));
    let fem = if beside.is_file() { Some(found(&beside)?) } else { None };
    Table::open(&name, found(path)?, fem).map_err(|e| anyhow::anyhow!("{e}"))
}

fn main() -> ExitCode {
    // (What the libraries write of the release reads it from there.)
    mg_core::release::set(env!("CARGO_PKG_VERSION"));
    let matches = <Cli as clap::CommandFactory>::command().get_matches();
    let mut cli =
        <Cli as clap::FromArgMatches>::from_arg_matches(&matches).unwrap_or_else(|e| e.exit());
    let json = cli.json;
    // (`mg lock` becomes its command: no output of its own.)
    if let Cmd::Lock(args) = &cli.cmd {
        return lock::run(args);
    }
    // (Where options were given, which `mg search`'s --not reads.)
    let order = match (&mut cli.cmd, matches.subcommand()) {
        (Cmd::Search(a), Some((_, m))) => a.negated_from(m),
        _ => Ok(()),
    };
    let result = order.and_then(|()| run(&cli)).and_then(|mut out| {
        // (A signal that stopped a plugin's program ends `mg` with a failure, whatever else
        // finished since.)
        if plugins::interrupted() {
            out.note("interrupted: a signal stopped a plugin's program");
            out.failed = true;
        }
        let failed = out.failed;
        out.print(json)?;
        Ok(failed)
    });
    match result {
        Ok(false) => ExitCode::SUCCESS,
        Ok(true) => ExitCode::FAILURE,
        // The reader went away (`mg cat x | head`): not an error.
        Err(e)
            if e.downcast_ref::<io::Error>()
                .is_some_and(|e| e.kind() == io::ErrorKind::BrokenPipe) =>
        {
            ExitCode::SUCCESS
        }
        Err(e) => {
            if json {
                println!("{}", serde_json::json!({ "error": format!("{e:#}") }));
            } else {
                eprintln!("mg: {e:#}");
            }
            ExitCode::FAILURE
        }
    }
}

/// `mg model compile` and `mg model decompile`: one file in, one out.
fn model_file(cli: &Cli, cmd: &ModelCmd) -> Result<Output> {
    let (input, output) = match cmd {
        ModelCmd::Compile { input, output } | ModelCmd::Decompile { input, output } => {
            (input, output)
        }
        ModelCmd::Info { model, module, added } => {
            return model_info(cli, model, module.as_deref(), added);
        }
    };
    let data = std::fs::read(input).with_context(|| format!("{}", input.display()))?;
    let mut out = Output::new(serde_json::json!({
        "input": path_text(input),
        "output": path_text(output),
    }));
    // What it names (a supermodel, materials, a body part's skeleton):
    // beside it first, then in the game (read once, if needed).
    let dir = input.parent().map(Path::to_path_buf).unwrap_or_default();
    let game: std::cell::OnceCell<Option<ResMan>> = Default::default();
    let find = |n: &str, t: ResType| -> Option<Vec<u8>> {
        let file = format!("{}.{}", n.to_ascii_lowercase(), t.extension()?);
        if let Ok(d) = std::fs::read(dir.join(&file)) {
            return Some(d);
        }
        let rm = game.get_or_init(|| install(cli).ok().and_then(|gi| ResMan::for_game(&gi).ok()));
        rm.as_ref()?.get_named(n, t).ok().map(|d| d.into_owned())
    };
    let models = |n: &str| find(n, ResType::MDL);
    match cmd {
        ModelCmd::Decompile { .. } => {
            let text =
                mg_mdl::decompile_with(&data, &models).map_err(|e| anyhow::anyhow!("{e}"))?;
            write_bytes_whole(output, text.as_ref())?;
            out.note(format!("wrote {}", output.display()));
        }
        ModelCmd::Info { .. } => unreachable!("answered above"),
        ModelCmd::Compile { .. } => {
            let name = input.file_stem().and_then(|s| s.to_str()).unwrap_or_default();
            let name = name.to_ascii_lowercase();
            let materials = |n: &str| find(n, ResType::MTR);
            let compiled =
                mg_mdl::compile::compile_named_with(&data, &name, &models, &|_| None, &materials)
                    .map_err(|e| anyhow::anyhow!("{}: {e}", input.display()))?;
            write_bytes_whole(output, &compiled.binary)?;
            // (With the linter's notes on the text.)
            let mut said = compiled.notes;
            said.extend(mg_module::models::linter_notes(&String::from_utf8_lossy(&data)));
            said.sort();
            said.dedup();
            let notes: Vec<serde_json::Value> = (said.iter())
                .map(|(line, note)| serde_json::json!({ "line": line, "note": note }))
                .collect();
            for (line, note) in &said {
                let at = if *line > 0 { format!("line {line}: ") } else { String::new() };
                out.note(format!("{at}{note}"));
            }
            out.json["compiler_notes"] = notes.into();
            out.note(format!("wrote {}", output.display()));
        }
    }
    Ok(out)
}

/// `mg model info`: a model's facts ([`mg_mdl::facts::Facts`]), from its
/// file, or by its name from the load order (with a module's haks and
/// those `--hak` gives).
fn model_info(
    cli: &Cli,
    model: &str,
    module: Option<&Path>,
    added: &added::Added,
) -> Result<Output> {
    use serde_json::json;
    let mut out = Output::default();
    let file = Path::new(model);
    let (data, from) = if file.is_file() {
        let data = std::fs::read(file).with_context(|| path_text(file))?;
        (data, path_text(file))
    } else {
        let name = model.strip_suffix(".mdl").unwrap_or(model);
        let key = ResKey::parse(name, ResType::MDL)
            .with_context(|| format!("{model}: no such file, nor a model's name"))?;
        let rm = resman_with(cli, module, added, &mut out)?;
        let at = rm.find(&key).with_context(|| format!("{key} is found nowhere"))?;
        let data = rm.get_in(at, &key)?.into_owned();
        (data, rm.layers()[at].label.clone())
    };
    let binary = mg_mdl::is_binary(&data);
    let (m, map) = match binary {
        true => (mg_mdl::binary::read(&data), None),
        false => match mg_mdl::ascii::read_mapped(&data) {
            Ok((m, map)) => (Ok(m), Some(map)),
            Err(e) => (Err(e), None),
        },
    };
    let m = m.map_err(|e| anyhow::anyhow!("{model}: {e}"))?;
    let f = mg_mdl::facts::Facts::of(&m);
    let format = if binary { "binary" } else { "ascii" };
    // (A text's faces that its mesh leaves out once its vertices are
    // merged, two corners on one vertex, as the game's compiler leaves
    // them out (nwn-mdl-spec MDL-MESH-020): its rows less the mesh's
    // faces. Rows past its vertices are the reader's notes.)
    let left_out: usize = (map.iter().flat_map(|map| m.nodes.iter().zip(&map.meshes)))
        .filter_map(|(node, source)| Some((node.mesh()?, source.as_ref()?)))
        .map(|(mesh, source)| source.faces.len().saturating_sub(mesh.faces.len()))
        .sum();
    for n in map.iter().flat_map(|map| &map.notes) {
        out.note(format!("line {}: {}", n.line, n.message));
    }
    let classification = format!("{:?}", f.classification).to_lowercase();
    let bounds = f.bounds.map(|(min, max)| json!({ "min": min, "max": max }));
    out.json = json!({
        "model": model,
        "from": from,
        "format": format,
        "name": f.name,
        "supermodel": f.supermodel,
        "classification": classification,
        "animation_scale": f.animation_scale,
        "nodes": f.nodes,
        "node_types": f.node_types,
        "faces": f.faces,
        "faces_rendered": f.faces_rendered,
        "faces_left_out": left_out,
        "vertices": f.vertices,
        "bounds": bounds,
        "skins": (f.skins.iter())
            .map(|(node, bones, faces)| json!({ "node": node, "bones": bones, "faces": faces }))
            .collect::<Vec<_>>(),
        "bones": f.bones,
        "textures": f.textures,
        "materials": f.materials,
        "animations": (f.animations.iter())
            .map(|(name, length, transtime, events)| json!({
                "name": name, "length": length, "transtime": transtime, "events": events,
            }))
            .collect::<Vec<_>>(),
    });
    let list = |v: &mut dyn Iterator<Item = String>| v.collect::<Vec<_>>().join(", ");
    out.line(format!("Name\t{} ({format}, from {from})", f.name));
    out.line(format!("Supermodel\t{}", f.supermodel.as_deref().unwrap_or("NULL")));
    out.line(format!("Classification\t{classification}"));
    let types = list(&mut f.node_types.iter().map(|(t, n)| format!("{n} {t}")));
    out.line(format!("Nodes\t{} ({types})", f.nodes));
    out.line(format!("Faces\t{} ({} drawn), {} vertices", f.faces, f.faces_rendered, f.vertices));
    if left_out > 0 {
        out.line(format!(
            "Left out\t{left_out} faces of the text: two corners on one vertex once merged, \
             as the game's compiler leaves them out"
        ));
    }
    let shown = |v: mg_mdl::Vec3| format!("{:.3} {:.3} {:.3}", v[0], v[1], v[2]);
    out.line(match f.bounds {
        Some((min, max)) => format!("Bounds\t{} to {}", shown(min), shown(max)),
        None => "Bounds\tnone (no mesh drawn)".to_string(),
    });
    for (node, bones, faces) in &f.skins {
        out.line(format!("Skin\t{node}: {bones} bones, {faces} faces"));
    }
    out.line(format!("Textures\t{}", list(&mut f.textures.iter().cloned())));
    out.line(format!("Materials\t{}", list(&mut f.materials.iter().cloned())));
    for (name, length, _, _) in &f.animations {
        out.line(format!("Animation\t{name}: {length} s"));
    }
    Ok(out)
}

pub(crate) fn install(cli: &Cli) -> Result<GameInstall> {
    let mut gi = match &cli.root {
        Some(r) => GameInstall::new(r, None, "en"),
        None => {
            GameInstall::detect().context("no game install found; pass --root or set NWN_ROOT")?
        }
    };
    if let Some(why) = GameInstall::why_not(&gi.root) {
        bail!("{} is not a game install: {why}", gi.root.display());
    }
    if let Some(u) = &cli.user_dir {
        gi.user_dir = Some(u.clone());
    }
    if cli.no_user_dir {
        gi.user_dir = None;
    }
    gi.userpatch = cli.userpatch;
    gi.workshop = cli.workshop;
    gi.aliases = !cli.no_aliases;
    Ok(gi)
}

/// The user directory `mg` was given (`--user-dir`) or finds, without
/// the game too; none with `--no-user-dir`.
fn user_folder(cli: &Cli) -> Option<PathBuf> {
    if cli.no_user_dir {
        return None;
    }
    cli.user_dir.clone().or_else(GameInstall::detect_user_dir)
}

/// The codepage the game client reads text in, as the user directory's
/// `settings.tml` sets it ([`client_codepage`]); the user directory as
/// `mg` finds it, without the game too.
fn user_codepage(cli: &Cli) -> Option<Codepage> {
    user_folder(cli)
        .and_then(|u| std::fs::read_to_string(u.join("settings.tml")).ok())
        .and_then(|t| client_codepage(&t))
}

/// The codepage a module's scripts are read in for the lines `mg refs`
/// and `mg rename` show of them (their bytes are never changed): a table
/// of the module's own (an `encoding.2da` in its haks), else the game
/// client's as `mg lsp` reads scripts in ([`user_codepage`]: Windows-1250
/// for a Polish game), else Windows-1252. NWScript has none of its own:
/// the game reads a script's strings in its language's.
pub(crate) fn scripts_codepage(cli: &Cli, m: &Module) -> Codepage {
    let table = module_codepage(cli, m);
    match table == Codepage::WINDOWS_1252 {
        true => user_codepage(cli).unwrap_or(table),
        false => table,
    }
}

/// The codepage the game client reads text in, as its `settings.tml`
/// (the user directory's) sets it: `game.language.codepage`, else the
/// codepage of `game.language.override`'s language. `None` where neither
/// is set (the game's language is then the install's).
fn client_codepage(settings: &str) -> Option<Codepage> {
    let table: toml::Table = settings.parse().ok()?;
    let language = table.get("game")?.get("language")?;
    let text = |key: &str| language.get(key)?.as_str().map(str::trim).filter(|s| !s.is_empty());
    if let Some(cp) = text("codepage").and_then(Codepage::for_label) {
        return Some(cp);
    }
    let code = text("override")?;
    let lang = mg_core::Language::EE.into_iter().find(|l| l.short_code() == Some(code))?;
    Some(lang.codepage())
}

/// `--types`: each a file extension (`utc` or `.utc`) of a type that
/// `fits`, else an error saying it is not `what`.
pub(crate) fn parse_types(
    given: &[String],
    fits: impl Fn(ResType) -> bool,
    what: &str,
) -> Result<Vec<ResType>> {
    (given.iter())
        .map(|t| {
            ResType::from_extension(t.trim_start_matches('.'))
                .filter(|t| fits(*t))
                .with_context(|| format!("{t}: not {what}"))
        })
        .collect()
}

fn resource_key(name: &str) -> Result<ResKey> {
    ResKey::from_filename(name)
        .with_context(|| format!("{name:?} is not a resource name like classes.2da"))
}

fn path_text(p: &Path) -> String {
    p.display().to_string()
}

/// Writes a file whole or not at all, as `mg_module::write_replacing_with`
/// does it (a file beside `path`, flushed to the disk and put in its
/// place), for a file that is streamed: `fill` writes it, and a failure
/// of its own (a file that can't be read, the command stopped) leaves
/// what was at `path` as it was too, never a part of the new.
pub(crate) fn write_whole(
    path: &Path,
    fill: impl FnOnce(&mut io::BufWriter<std::fs::File>) -> Result<()>,
) -> Result<()> {
    // (The rule is mg-module's; `fill`'s own error is carried past it.)
    let mut said = None;
    let written = mg_module::write_replacing_with(path, |file| {
        fill(file).map_err(|e| {
            said = Some(e);
            io::Error::other("not written")
        })
    });
    match (written, said) {
        (Ok(()), _) => Ok(()),
        (Err(_), Some(e)) => Err(e),
        (Err(e), None) => Err(e.into()),
    }
    .with_context(|| path_text(path))
}

/// [`write_whole`] for a file's bytes at hand.
pub(crate) fn write_bytes_whole(path: &Path, bytes: &[u8]) -> Result<()> {
    mg_module::write_replacing(path, bytes).with_context(|| path_text(path))
}

/// A project's root folder, from its folder or its `nasher.cfg`.
pub(crate) fn project_root(path: &Path) -> Result<PathBuf> {
    let root = match path.file_name() {
        Some(n) if n == "nasher.cfg" => {
            path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."))
        }
        _ => path,
    };
    if !root.is_dir() {
        bail!("{}: not a project's folder", root.display());
    }
    Ok(root.to_path_buf())
}

/// [`write_bytes_whole`] for one of the many files a command writes into
/// a folder (an archive unpacked, a picture an area): whole or not at
/// all, but not flushed to the disk file by file.
fn write_one_of_many(path: &Path, bytes: &[u8]) -> Result<()> {
    mg_module::write_replacing_one_of_many(path, bytes).with_context(|| path_text(path))
}

fn module_changed(before: &mg_module::Module, after: &mg_module::Module) -> bool {
    before.file_type != after.file_type
        || before.description != after.description
        || before.len() != after.len()
        || before.keys().any(|k| mg_edit::resource_differs(before, after, k))
}

/// Compile results: errors as lines and as JSON; warnings as notes, each
/// once (an include's is every includer's) with how many scripts it was
/// met in, and as JSON.
fn compiled(out: &mut Output, results: &[mg_module::build::ScriptResult]) -> serde_json::Value {
    let mut errors = Vec::new();
    for r in results {
        if let Err(e) = &r.result {
            out.line(e.message.clone());
            let (script, line) =
                e.location().map_or((r.script.resref.to_string(), None), |(s, l)| (s, Some(l)));
            errors
                .push(serde_json::json!({ "script": script, "line": line, "message": e.message }));
        }
    }
    let mut warnings = Vec::new();
    for (w, scripts) in mg_module::build::distinct_warnings(results) {
        out.note(match scripts {
            1 => w.message.clone(),
            n => format!("{} (in {n} scripts)", w.message),
        });
        warnings.push(serde_json::json!({
            "script": w.file, "line": w.line, "message": w.message, "scripts": scripts,
        }));
    }
    serde_json::json!({
        "scripts": results.len(), "failed": errors.len(), "errors": errors, "warnings": warnings,
    })
}

/// Each script compiled, as JSON: why, and whether its compiled script
/// and debug file are new or differ.
fn compiled_scripts(outcomes: &[mg_module::build::Outcome]) -> serde_json::Value {
    let list: Vec<_> = (outcomes.iter())
        .map(|o| {
            serde_json::json!({
                "script": o.script.resref.to_string(), "why": o.why.id(),
                "ok": o.error.is_none(), "changed": o.compiled.is_changed(),
                "debug_changed": o.debug.is_changed(),
            })
        })
        .collect();
    list.into()
}

/// What the window and `mg` remember of the scripts of `module` they
/// compiled with what `made_with` says (`mg_module::build::Remembered`),
/// kept in Moonglow's data folder: nothing, where none of it was made
/// with the same.
pub(crate) fn remembered(module: &Path, made_with: u64) -> mg_module::build::Remembered {
    let dir = mg_module::build::compiled_dir();
    mg_module::build::Remembered::kept(dir.as_deref(), Some(module), made_with)
}

/// Keeps what is remembered of the scripts of `module` after a compile,
/// for the next (here or in the window) to pass over; a warning where it
/// can't be.
fn remember(out: &mut Output, module: &Path, now: &mg_module::build::Remembered) {
    if let Some(dir) = mg_module::build::compiled_dir()
        && let Err(e) = now.write(&mg_module::build::Remembered::file(&dir, module))
    {
        out.note(format!("warning: what was compiled is not remembered: {e}"));
    }
}

fn run(cli: &Cli) -> Result<Output> {
    use serde_json::json;
    // (For every command: a save handler under `mg set` reads NWSync
    // storage as `mg plugin` does.)
    let _ = plugins::USER_DIR.set(user_folder(cli));
    let out = match &cli.cmd {
        Cmd::Lock(_) => bail!("mg lock runs its command itself"),
        Cmd::Ls { archive, sha256 } => {
            // (Mapped, not read: a hak is gigabytes, and its names are in
            // its first pages.)
            let data = mg_key::map_file(archive).with_context(|| path_text(archive))?;
            let erf = Erf::read(&data)?;
            // (Each resource's hash, asked for: its bytes read once.)
            let hashes: Vec<Option<String>> = (erf.entries.iter())
                .map(|e| match sha256 {
                    true => erf
                        .data(e)
                        .map(|d| Some(mg_core::sha1::hex(&mg_core::sha256::sha256(&d))))
                        .with_context(|| format!("{}: {}", archive.display(), e.filename())),
                    false => Ok(None),
                })
                .collect::<Result<_>>()?;
            let resources = (erf.entries.iter().zip(&hashes)).map(|(e, hash)| match hash {
                Some(hash) => json!({ "name": e.filename(), "size": e.size, "sha256": hash }),
                None => json!({ "name": e.filename(), "size": e.size }),
            });
            let mut out = Output::new(json!({
                "archive": path_text(archive),
                "type": String::from_utf8_lossy(&erf.file_type).trim(),
                "resources": resources.collect::<Vec<_>>(),
            }));
            for (e, hash) in erf.entries.iter().zip(&hashes) {
                match hash {
                    Some(hash) => out.line(format!("{:>10}  {hash}  {}", e.size, e.filename())),
                    None => out.line(format!("{:>10}  {}", e.size, e.filename())),
                }
            }
            out
        }
        Cmd::Unpack { archive, out: dir } => {
            // (Mapped: each resource is read as it is written out.)
            let data = mg_key::map_file(archive).with_context(|| path_text(archive))?;
            let erf = Erf::read(&data)?;
            std::fs::create_dir_all(dir)?;
            for e in &erf.entries {
                let path = ResKey::new(e.resref, e.restype).path_in(dir)?;
                write_one_of_many(&path, &erf.data(e)?)?;
            }
            let mut out =
                Output::new(json!({ "folder": path_text(dir), "files": erf.entries.len() }));
            out.note(format!("unpacked {} files", erf.entries.len()));
            out
        }
        Cmd::Pack { dir, archive, compile_models } => cmd_pack(cli, dir, archive, *compile_models)?,
        Cmd::Gff { input, output, module, names } => {
            let m = module.as_deref().map(crate::open_module).transpose()?;
            let codepage = m.as_ref().map_or(Codepage::WINDOWS_1252, |m| module_codepage(cli, m));
            // (A faction's name is the module's: without one, the number.)
            let factions: Vec<String> = m
                .as_ref()
                .map(|m| {
                    let f = mg_module::factions::Factions::of_module(m);
                    f.factions.into_iter().map(|f| f.name).collect()
                })
                .unwrap_or_default();
            let mut notes = Output::default();
            let found = "--names reads the game's 2DAs: no game install found";
            let game = match (*names, &m) {
                (false, _) => None,
                // (With a module, its haks' tables and its talk table.)
                (true, Some(m)) => {
                    Some(game_data_in(&install(cli).context(found)?, m, &mut notes)?)
                }
                (true, None) => Some(
                    install(cli)
                        .ok()
                        .and_then(|gi| mg_rules::GameData::open(&gi).ok())
                        .context(found)?,
                ),
            };
            let named = game.as_ref().map(|g| (g, &factions[..]));
            let mut out = gff(input, output.as_deref(), cli.json, codepage, named)?;
            out.notes.splice(0..0, notes.notes);
            out
        }
        Cmd::Set { module, resource, fields, remove, dry_run, plugins, strict, pins } => {
            let m = crate::open_module(module)?;
            let codepage = module_codepage(cli, &m);
            let mut notes = Output::default();
            let guard = save_guard(cli, &m, plugins, &pins.allow_external, &mut notes)?
                .map(|g| g.strict(*strict));
            let gi = install(cli).ok();
            let gi = gi.as_ref();
            let mut out =
                edits::set(m, resource, fields, remove, *dry_run, codepage, guard.as_ref(), gi)?;
            out.notes.splice(0..0, notes.notes);
            out
        }
        Cmd::BakeWalkmesh { module, area, object, unbake, dry_run, plugins, strict, pins } => {
            let asked = bake::Asked {
                module,
                area,
                objects: object,
                unbake: *unbake,
                dry_run: *dry_run,
                plugins,
                pins: &pins.allow_external,
                strict: *strict,
            };
            bake::run(cli, &asked)?
        }
        Cmd::Apply { module, edits, dry_run, plugins, strict, pins } => {
            let m = crate::open_module(module)?;
            let codepage = module_codepage(cli, &m);
            let mut notes = Output::default();
            let guard = save_guard(cli, &m, plugins, &pins.allow_external, &mut notes)?
                .map(|g| g.strict(*strict));
            let gi = install(cli).ok();
            let gi = gi.as_ref();
            let mut out = edits::apply(m, edits, *dry_run, codepage, guard.as_ref(), gi)?;
            out.notes.splice(0..0, notes.notes);
            out
        }
        Cmd::Which { resource, module, added } => {
            let key = resource_key(resource)?;
            let mut out = Output::default();
            let rm = resman_with(cli, module.as_deref(), added, &mut out)?;
            // Every copy, highest first: the first is the one the game reads.
            let copies = rm.copies(&key);
            let Some(&top) = copies.first() else { bail!("{key} not found") };
            let label = |i: usize| rm.layers()[i].label.as_str();
            out.json = json!({
                "resource": key.to_string(),
                "layer": label(top),
                "copies": copies.iter().map(|&i| json!({
                    "layer": label(i),
                    "priority": rm.layers()[i].priority,
                    "overridden_by": (i != top).then(|| label(top)),
                })).collect::<Vec<_>>(),
            });
            out.line(label(top));
            for &i in &copies[1..] {
                out.line(format!("{} (overridden by {})", label(i), label(top)));
            }
            out
        }
        Cmd::Cat { resources, list, to, force, dry_run, text, module, added } => {
            let mut notes = Output::default();
            let rm = resman_with(cli, module.as_deref(), added, &mut notes)?;
            if let Some(dir) = to {
                let names = added::names(resources, list.as_deref())?;
                let asked = added::Many {
                    names: &names,
                    dir,
                    text: *text,
                    force: *force,
                    dry_run: *dry_run,
                };
                let mut out = added::many(&rm, &asked)?;
                out.notes.splice(0..0, notes.notes);
                return Ok(out);
            }
            let [resource] = &resources[..] else {
                bail!("{} resources: give --to FOLDER to write them into", resources.len())
            };
            let key = resource_key(resource)?;
            let data = rm.get(&key)?;
            // (A model that is text already is printed as it is.)
            // (A body part bound to its skeleton: its bones named from it.)
            let skeleton = |n: &str| rm.get_named(n, ResType::MDL).ok().map(|d| d.into_owned());
            let data = match text.then(|| mg_mdl::decompile_with(&data, &skeleton)) {
                Some(Ok(text)) => text.into_bytes().into(),
                Some(Err(mg_mdl::DecompileError::NotBinary)) | None => data,
                Some(Err(e)) => anyhow::bail!("{key}: {e}"),
            };
            let mut out = if cli.json {
                // Text as text; other bytes as hexadecimal.
                let text = std::str::from_utf8(&data).ok().map(str::to_string);
                let hex = text
                    .is_none()
                    .then(|| data.iter().map(|b| format!("{b:02x}")).collect::<String>());
                Output::new(json!({
                    "resource": key.to_string(),
                    "layer": rm.origin(&key),
                    "size": data.len(),
                    "text": text,
                    "hex": hex,
                }))
            } else {
                io::stdout().lock().write_all(&data)?;
                Output { done: true, ..Default::default() }
            };
            out.notes = notes.notes;
            out
        }
        Cmd::Layers => {
            let rm = ResMan::for_game(&install(cli)?)?;
            let mut out = Output::new(json!({
                "layers": rm.layers().iter().map(|l| json!({
                    "label": l.label,
                    "priority": l.priority,
                    "class": format!("{:?}", l.class),
                    "resources": l.container.len(),
                })).collect::<Vec<_>>(),
            }));
            for l in rm.layers() {
                out.line(format!(
                    "{:>3}  {:>7}  {:?}  {}",
                    l.priority,
                    l.container.len(),
                    l.class,
                    l.label
                ));
            }
            out
        }
        Cmd::Verify {
            module,
            unused,
            plugins,
            skip,
            fix,
            dry_run,
            allow_project_plugins,
            timings,
            pins,
        } => {
            let fixes = Fixes { checks: fix, dry_run: *dry_run };
            let plugins = plugins::Chosen {
                dirs: plugins,
                project: *allow_project_plugins,
                pins: &pins.allow_external,
            };
            let mut times = mg_module::doctor::Timings::default();
            let started = std::time::Instant::now();
            let words: Vec<String> =
                skip.iter().flat_map(|w| mg_module::doctor::Skip::split(w)).collect();
            let skip = mg_module::doctor::Skip::parse(&words).map_err(|e| anyhow::anyhow!(e))?;
            let out = verify(&install(cli)?, module, *unused, &plugins, &skip, &fixes, &mut times);
            if *timings {
                times.add("in all", started.elapsed());
                for (part, took) in &times.parts {
                    eprintln!("{:>9.3} s  {part}", took.as_secs_f64());
                }
            }
            out?
        }
        Cmd::Plugin { cmd } => match cmd {
            PluginCmd::List { folders, project } => plugins::list(folders, project.as_deref())?,
            PluginCmd::Check { folders } => plugins::check(folders)?,
            PluginCmd::Tidy { project, plugins: dirs, dry_run } => {
                plugins::tidy(project, dirs, *dry_run)?
            }
            PluginCmd::Allow { prune: true, .. } => plugins::prune()?,
            PluginCmd::Allow { project, ids, deny, external, .. } => {
                // (Clap requires a project without --prune.)
                let project = project.as_deref().unwrap_or(Path::new("."));
                plugins::allow(project, ids, *deny, *external)?
            }
            // (A plugin that reads no game data needs no game.)
            PluginCmd::Test { plugin, module, pins } => plugins::test(
                install(cli).ok().as_ref(),
                plugin,
                module.as_deref(),
                &pins.allow_external,
            )?,
            PluginCmd::Run {
                module,
                plugin,
                command,
                event,
                changed,
                select,
                was,
                by,
                open,
                answer,
                answers,
                file,
                hak_dir,
                yes,
                setting,
                dry_run,
                pins,
            } => {
                let host = plugins::CliHost::new(answer, answers.as_deref(), file, *yes)?;
                // (A plugin that reads no game data needs no game.)
                let gi = install(cli).ok();
                let hak_dir = hak_dir.as_deref();
                let changed = match event {
                    true => Some(
                        changed
                            .iter()
                            .map(|n| {
                                ResKey::from_filename(n).ok_or_else(|| {
                                    anyhow::anyhow!("{n} is no resource's name (name.ext)")
                                })
                            })
                            .collect::<Result<Vec<_>>>()?,
                    ),
                    false => None,
                };
                let selection = plugins::selection_of(select, open.as_ref())?;
                let what = plugins::What {
                    id: command,
                    kind: plugins::Kind::Command,
                    changed,
                    selection,
                    settings: setting,
                    was: was.as_deref(),
                    by: by.as_deref(),
                    pins: &pins.allow_external,
                };
                plugins::run(gi.as_ref(), module, plugin, &what, host, hak_dir, *dry_run)?
            }
            PluginCmd::Export { module, plugin, exporter, out, job } => {
                let gi = install(cli).ok();
                plugins::export(gi.as_ref(), module, plugin, exporter, out, job)?
            }
            PluginCmd::Import { module, plugin, importer, source, job } => {
                let gi = install(cli).ok();
                let what = job.what(importer, plugins::Kind::Import(source))?;
                let hak_dir = job.hak_dir.as_deref();
                plugins::run(gi.as_ref(), module, plugin, &what, job.host()?, hak_dir, job.dry_run)?
            }
            PluginCmd::Wizard { module, plugin, wizard, job } => {
                let gi = install(cli).ok();
                let what = job.what(wizard, plugins::Kind::Wizard)?;
                let hak_dir = job.hak_dir.as_deref();
                plugins::run(gi.as_ref(), module, plugin, &what, job.host()?, hak_dir, job.dry_run)?
            }
            PluginCmd::Pack { plugin, output } => plugins::pack(plugin, output.as_deref())?,
            PluginCmd::Install { file, folder, replace } => {
                plugins::install(file, folder, *replace)?
            }
            PluginCmd::Remove { id, folder } => plugins::remove(id, folder)?,
        },
        Cmd::Nui { cmd } => nui::run(cli, cmd)?,
        Cmd::Vars { module, on, undescribed, name } => {
            vars(cli, module, on.as_deref(), *undescribed, name.as_deref())?
        }
        Cmd::BuilderCode { project, code, clear } => {
            use mg_module::project_file::{DEFAULT_PATTERN, ProjectFile};
            let root = project_root(project)?;
            let root = root.as_path();
            // (A code that holds claims in the team's table, not yours
            // before: said.)
            let taken = code.as_deref().and_then(|c| {
                let before = ProjectFile::read(root);
                let c = c.to_ascii_lowercase();
                let file = before.claims.file.clone().unwrap_or_default();
                (before.user.builder_code.as_deref() != Some(c.as_str()))
                    .then(|| before.claim_table.as_ref()?.code_taken(&c, &file))
                    .flatten()
            });
            if code.is_some() || *clear {
                ProjectFile::set_builder_code(root, code.as_deref())?;
            }
            let p = ProjectFile::read(root);
            let pattern = p.resref_pattern.clone().unwrap_or_else(|| DEFAULT_PATTERN.into());
            let naming = p.naming_for(mg_core::ResType::ARE);
            let mut out = Output::new(json!({
                "code": p.user.builder_code,
                "pattern": pattern,
                "kinds": p.resref_kinds,
                "example": (!naming.is_plain()).then(|| naming.fit("market", "")),
            }));
            let market = naming.fit("market", "");
            match &p.user.builder_code {
                Some(c) => out.line(format!(
                    "{c}: new ResRefs are made by {pattern} (a new area named Market: {market})"
                )),
                // (A team's prefix for everyone, `tdod_{name}`.)
                None if !naming.is_plain() => out.line(format!(
                    "no builder code: new ResRefs are made by {pattern} (a new area named \
                     Market: {market})"
                )),
                None => out.line("no builder code: new ResRefs are made from names alone"),
            }
            if let Some(taken) = taken {
                out.note(taken);
            }
            for line in p.errors.iter().chain(&p.warnings) {
                out.note(line.clone());
            }
            out
        }
        Cmd::Used { module, add, remove, kind } => used(module, add, remove, kind)?,
        Cmd::Claims { project, action, areas, force, to } => {
            claims::run(project, *action, areas, *force, to.as_deref())?
        }
        Cmd::Checks => {
            use mg_module::doctor::Check;
            let mut out = Output::new(json!({
                "checks": Check::ALL
                    .iter()
                    .map(|c| json!({ "id": c.id(), "group": c.group().id(), "about": c.about() }))
                    .collect::<Vec<_>>(),
            }));
            for c in Check::ALL {
                out.line(format!("{}\t{}\t{}", c.id(), c.group().id(), c.about()));
            }
            out
        }
        Cmd::Haks { module, usage } => {
            let m = crate::open_module(module)?;
            let gi = install(cli)?;
            let report = mg_module::haks::hak_report(&gi, &m.haks()?)?;
            let rows = |it: &mut dyn Iterator<Item = (&ResKey, &Vec<String>)>| {
                it.map(|(k, h)| json!({ "resource": k.to_string(), "haks": h })).collect::<Vec<_>>()
            };
            let mut out = Output::new(json!({
                "haks": report.haks.iter().map(|(n, p)| json!({ "name": n, "path": p.as_deref().map(path_text), "not_found": report.not_found.get(n) })).collect::<Vec<_>>(),
                "conflicts": rows(&mut report.conflicts()),
                "overrides": rows(&mut report.overrides.iter()),
                "resources": report.resources.len(),
            }));
            if *usage {
                let started = std::time::Instant::now();
                let walked = usage::hak_usage(&gi, &m, &report).map_err(anyhow::Error::msg)?;
                let (haks, reached) = (&walked.haks, walked.reached);
                for u in haks {
                    out.line(usage::line(u));
                }
                out.line(usage::total_line(haks));
                out.json["usage"] = usage::json(haks);
                out.json["reached"] = json!(reached);
                out.json["by_number"] = usage::by_number_json(&walked.by_number);
                out.note(usage::by_number_line(&walked.by_number));
                out.note(format!(
                    "the walk reached {reached} resources in {:.1} s; {}",
                    started.elapsed().as_secs_f64(),
                    usage::NOT_FOLLOWED
                ));
            } else {
                out.line(report.to_text().trim_end());
            }
            out
        }
        Cmd::Export { module, resources, output, files, comment, keep_factions } => {
            let m = crate::open_module(module)?;
            let mut out = Output::default();
            let roots = resources.iter().map(|r| resource_key(r)).collect::<Result<Vec<_>>>()?;
            for r in &roots {
                if !m.contains(r) {
                    bail!("{r} is not in the module");
                }
            }
            if *files {
                // (No game data needed: nothing is looked up.)
                let mut set: Vec<ResKey> = Vec::new();
                for r in &roots {
                    for k in mg_module::transfer::file_set(&m, r) {
                        if !set.contains(&k) {
                            set.push(k);
                        }
                    }
                }
                for k in set.iter().filter(|k| k.restype == mg_core::ResType::NSS) {
                    if !set.contains(&ResKey::new(k.resref, mg_core::ResType::NCS)) {
                        out.note(format!("warning: {k} isn't compiled: no .ncs written"));
                    }
                }
                let written = mg_module::transfer::export_files(&m, &set, output)?;
                for p in &written {
                    out.line(path_text(p));
                }
                out.json = json!({
                    "folder": path_text(output),
                    "files": written.iter().map(|p| path_text(p)).collect::<Vec<_>>(),
                    "resources": set.iter().map(ToString::to_string).collect::<Vec<_>>(),
                });
                out.note(format!("wrote {} files", written.len()));
                return Ok(out);
            }
            let rm = module_resman(&install(cli)?, &m, &mut out)?;
            let plan = mg_module::transfer::plan_export(&m, &roots, &rm);
            for r in &plan.missing {
                out.note(format!(
                    "warning: {} {} needs {:?} {}, found nowhere",
                    r.from, r.path, r.kind, r.target
                ));
            }
            // (Where it came from, after the description: Import says
            // when the module has moved on since.)
            let stamp = mg_module::stamp::Stamp::of(&m);
            let description = mg_module::stamp::describe(comment, &stamp);
            let erf =
                mg_module::transfer::export_erf(&m, &plan.resources, &description, !keep_factions)?;
            write_bytes_whole(output, &erf)?;
            out.json = json!({
                "erf": path_text(output),
                "resources": plan.resources.iter().map(ToString::to_string).collect::<Vec<_>>(),
                "stamp": stamp_json(&stamp),
            });
            out.note(format!(
                "exported {} resources, stamped with {}",
                plan.resources.len(),
                stamp.summary()
            ));
            out
        }
        Cmd::Compile { module, uncompiled, all, ndb } => {
            let mut m = crate::open_module(module)?;
            // (What the save writes, for the project's plugins to see.)
            let was = m.clone();
            let mut out = Output::default();
            let gi = install(cli)?;
            let rm = module_resman(&gi, &m, &mut out)?;
            use mg_module::build;
            // What was compiled last, here or in the window, is passed
            // over: both keep it in one place.
            let made_with = build::made_with(Some(module), None, Some(&gi.root), &rm);
            let known = match all {
                true => build::Remembered { made_with, ..Default::default() },
                false => remembered(module, made_with),
            };
            // (--uncompiled: those without a compiled script, noted as
            // compiled for the next compile to pass over.)
            let only = uncompiled.then(|| {
                (m.keys_of(ResType::NSS))
                    .filter(|k| !m.contains(&ResKey::new(k.resref, ResType::NCS)))
                    .filter(|k| {
                        let target = m.project.as_ref().map(|p| p.target());
                        !target.is_some_and(|t| t.skips_compiling(&k.to_string()))
                    })
                    .copied()
                    .collect()
            });
            let pass = build::compile_changed(&mut m, &rm, None, &known, only, *ndb);
            let outcomes = build::outcomes(&pass, &was, &m);
            out.json = compiled(&mut out, &pass.results);
            out.json["compiled_scripts"] = compiled_scripts(&outcomes);
            if module_changed(&was, &m) {
                save_asked(cli, &was, &mut m, &mut out)?;
            }
            remember(&mut out, module, &pass.now);
            let failed = out.json["failed"].as_u64().unwrap_or(0) as usize;
            // (What compiled is saved, and the exit says that not all did:
            // a pipeline goes no further with a module of old scripts.)
            out.failed = failed > 0;
            if *uncompiled {
                out.note(format!(
                    "compiled {} scripts, {failed} failed",
                    pass.results.len() - failed
                ));
                return Ok(out);
            }
            let unchanged = pass.scripts.saturating_sub(pass.results.len());
            out.json["unchanged"] = json!(unchanged);
            let left = match unchanged {
                0 => String::new(),
                n => format!("; {n} as they were when last compiled, left alone"),
            };
            out.note(format!(
                "compiled {} scripts, {failed} failed{left}",
                pass.results.len() - failed
            ));
            out
        }
        Cmd::Serve {
            module,
            real_user_dir,
            port,
            public,
            name,
            passwords,
            marker,
            until,
            timeout,
            restart_on_change,
            server:
                serve::ServerArgs { dir, no_nwsync, no_development, env, preload, nwnx, server_args },
        } => {
            use std::io::IsTerminal;
            let gi = install(cli)?;
            let config = serve::Config {
                module: module.clone(),
                dir: dir.clone(),
                real_user_dir: *real_user_dir,
                port: *port,
                public: *public,
                name: name.clone(),
                passwords: passwords.clone(),
                env: env.clone(),
                preload: preload.clone(),
                restart_on_change: *restart_on_change,
                stdin: true,
                args: server_args.clone(),
                project: None,
                progress: !cli.json,
                no_nwsync: *no_nwsync,
                development: serve::Development::players_unless(*no_development),
                nwnx: nwnx.choice(),
                live: false,
            };
            let started = std::time::Instant::now();
            let bold = !cli.json && io::stdout().is_terminal();
            let (mut reached, mut late) = (false, false);
            let end = serve::serve(&gi, &config, &mut |e| {
                let line = match e {
                    serve::Event::Log(line) => Some(line),
                    _ => None,
                };
                let marked = line.and_then(|l| marker.iter().find(|m| l.contains(m.as_str())));
                if let (Some(mut v), Some(t)) = (serve::json(e), serve::text(e)) {
                    if let Some(m) = marked {
                        v["event"] = json!("marker");
                        v["marker"] = json!(m);
                    }
                    let t = if marked.is_some() && bold { format!("\x1b[1m{t}\x1b[0m") } else { t };
                    serve::say(cli.json, &v, &[t]);
                }
                if line.is_some_and(|l| until.as_ref().is_some_and(|u| l.contains(u.as_str()))) {
                    reached = true;
                    return serve::Flow::Stop;
                }
                if timeout.is_some_and(|t| started.elapsed().as_secs_f64() > t) {
                    late = true;
                    return serve::Flow::Stop;
                }
                serve::Flow::Continue
            })?;
            let failed = match end {
                serve::End::Stopped => late && until.is_some() && !reached,
                serve::End::NotLoaded | serve::End::Nwnx => true,
                serve::End::Exited(code) => code != Some(0) || until.is_some(),
            };
            let said = match end {
                serve::End::Stopped if late && !reached => "stopped at the timeout".to_string(),
                other => serve::how(other),
            };
            serve::say_ended(cli.json, &said, failed);
            Output { done: true, failed, ..Default::default() }
        }
        Cmd::Test {
            module,
            filter,
            tests,
            driver,
            settle,
            timeout,
            junit,
            log,
            include,
            server:
                serve::ServerArgs { dir, no_nwsync, no_development, env, preload, nwnx, server_args },
        } => {
            if *include {
                print!("{}", mg_module::testing::INCLUDE);
                return Ok(Output { done: true, ..Default::default() });
            }
            let Some(module) = module else { bail!("which module? (mg test MODULE)") };
            let gi = install(cli)?;
            let config = test::Config {
                module: module.clone(),
                filter: filter.clone(),
                tests: tests.clone(),
                own_driver: driver == "none",
                settle: *settle,
                timeout: *timeout,
                serve: serve::Config {
                    dir: dir.clone(),
                    name: "Moonglow test run".into(),
                    env: env.clone(),
                    preload: preload.clone(),
                    args: server_args.clone(),
                    progress: !cli.json,
                    no_nwsync: *no_nwsync,
                    development: serve::Development::players_unless(*no_development),
                    nwnx: nwnx.choice(),
                    ..Default::default()
                },
            };
            let resman = |m: &Module, notes: &mut Vec<String>| {
                let mut out = Output::default();
                let rm = module_resman_as(&gi, m, &mut out, !*no_nwsync)?;
                notes.append(&mut out.notes);
                Ok(rm)
            };
            let ran = test::run(&gi, &config, resman, &mut |line| {
                if *log {
                    eprintln!("{line}");
                }
            })?;
            let mut out = Output::new(ran.json());
            for line in ran.lines() {
                out.line(line);
            }
            if let Some(file) = junit {
                write_bytes_whole(file, ran.report.junit(&ran.name, ran.seconds).as_bytes())?;
            }
            out.failed = !ran.ok();
            out.notes = ran.notes.clone();
            out.note(ran.summary());
            out
        }
        Cmd::TwodaSet { table, cells, row, matching, append, output, dry_run } => {
            let asked = twoda_set::Asked {
                table,
                row: *row,
                matching: matching.as_deref(),
                append: *append,
                cells,
                output: output.as_ref(),
                dry_run: *dry_run,
            };
            twoda_set::run(&asked, Codepage::default())?
        }
        Cmd::TwodaCheck { paths, beside, tlk } => {
            // (A table that names nothing of the game's needs no game.)
            let game = install(cli).ok().and_then(|gi| mg_rules::GameData::open(&gi).ok());
            let (beside, tlk) = (beside.as_deref(), tlk.as_deref());
            diff::check(paths, beside, tlk, game.as_ref(), Codepage::default())?
        }
        Cmd::TwodaDiff { a, b, base, output, edits, prefer, resource } => diff::twoda(
            &diff::Args {
                a,
                b,
                base: base.as_ref(),
                output: output.as_ref(),
                changes: edits.as_ref(),
                prefer: prefer.as_deref(),
                resource: resource.as_deref(),
            },
            Codepage::default(),
        )?,
        Cmd::TlkDiff { a, b, base, output, lines, prefer } => diff::tlk(
            &diff::Args {
                a,
                b,
                base: base.as_ref(),
                output: output.as_ref(),
                changes: lines.as_ref(),
                prefer: prefer.as_deref(),
                resource: None,
            },
            Codepage::default(),
        )?,
        Cmd::MergeGff { base, ours, theirs, prefer, output, path, project } => {
            merge::merge_gff(&merge::Args {
                base,
                ours,
                theirs,
                prefer: prefer.as_deref(),
                output: output.as_deref(),
                path: path.as_deref(),
                project: project.as_deref(),
            })?
        }
        Cmd::MergeClaims { base, ours, theirs, prefer, output, path } => {
            merge::merge_claims(&merge::Args {
                base,
                ours,
                theirs,
                prefer: prefer.as_deref(),
                output: output.as_deref(),
                path: path.as_deref(),
                project: None,
            })?
        }
        Cmd::TlkAlloc { table, from, map, constants, prefix, start, check, against, project } => {
            tlk_alloc::run(&tlk_alloc::Args {
                table,
                from,
                map: map.as_ref(),
                constants: constants.as_ref(),
                prefix,
                start: *start,
                check: *check,
                against: against.as_ref(),
                project: project.as_ref(),
            })?
        }
        Cmd::Watch { .. } => cmd_watch(cli)?,
        Cmd::Lsp { codepage, module } => {
            if cli.json {
                bail!("mg lsp speaks the Language Server Protocol, which is JSON already");
            }
            let codepage = match codepage {
                Some(name) => Codepage::for_label(name)
                    .with_context(|| format!("{name:?} isn't a codepage (cp1252, cp1250…)"))?,
                // A module's table, else the game's own codepage, as `mg
                // refs` reads a module's scripts.
                None if module.is_some() => {
                    let module = module.as_deref().expect("a module");
                    scripts_codepage(cli, &crate::open_module(module)?)
                }
                // (The user directory as `mg` finds it, without the game
                // too: the language server works without one.)
                None => user_codepage(cli).unwrap_or(Codepage::WINDOWS_1252),
            };
            // The game's scripts and nwscript.nss, if there is a game.
            let game = match install(cli) {
                Ok(gi) => ResMan::for_game(&gi).ok(),
                Err(e) => {
                    eprintln!("mg lsp: {e:#}; only the workspace's scripts are known");
                    None
                }
            };
            lsp::serve(game, codepage)?;
            Output { done: true, ..Default::default() }
        }
        Cmd::Refs { module, name, tag } => {
            let m = crate::open_module(module)?;
            let mut out = Output::default();
            let codepage = scripts_codepage(cli, &m);
            let (usages, mentions, run) = if *tag {
                // (A tag as the files have it: an object's in the module's
                // codepage, a script's string in the scripts'. Asked as
                // UTF-8, a tag with a letter outside ASCII was found
                // nowhere: as the window's Find References asks.)
                let tag = module_codepage(cli, &m).encode_lossy(name);
                let spelled = codepage.encode_lossy(name);
                (
                    mg_module::rename::tag_usages_of(&m, &tag),
                    mg_module::rename::mentions_of(&m, &spelled, false, codepage),
                    Vec::new(),
                )
            } else {
                let key = ResKey::from_filename(name).context("give the resource as name.ext")?;
                // A script the game's tables run (as the module sees
                // them), where the game is found.
                let run = if matches!(key.restype, ResType::NSS | ResType::NCS) {
                    match install(cli).and_then(|gi| module_resman(&gi, &m, &mut out)) {
                        Ok(rm) => mg_module::verify::table_scripts_in(&rm)
                            .into_iter()
                            .chain(mg_module::verify::described_scripts(&m, Some(&rm)))
                            .filter(|r| r.target == key.resref)
                            .collect(),
                        Err(e) => {
                            out.note(format!("warning: the game's tables not read: {e:#}"));
                            Vec::new()
                        }
                    }
                } else {
                    Vec::new()
                };
                (
                    mg_module::rename::usages(&m, key),
                    // (The name's own bytes: as text, a byte above 0x7F
                    // was two.)
                    mg_module::rename::mentions_of(&m, key.resref.as_bytes(), true, codepage),
                    run,
                )
            };
            out.json = json!({
                "uses": usages.iter().map(|u| json!({ "place": u.place, "from": u.from.to_string(), "path": u.path.to_string() })).collect::<Vec<_>>(),
                "script_strings": mentions.iter().map(|x| json!({ "script": x.script.to_string(), "line": x.line, "text": x.text })).collect::<Vec<_>>(),
                "tables": run.iter().map(|r| json!({ "table": r.from.to_string(), "at": r.path.to_string() })).collect::<Vec<_>>(),
                "marked": (!*tag).then(|| ResKey::from_filename(name))
                    .flatten()
                    .and_then(|k| m.project_file.used.marking(k.resref, k.restype)),
            });
            for u in &usages {
                out.line(format!("{}\t{} {}", u.place, u.from, u.path));
            }
            for r in &run {
                out.line(format!("run by the game\t{} {}", r.from, r.path));
            }
            for x in &mentions {
                out.line(format!("{} line {}: {}", x.script, x.line, x.text));
            }
            if let Some(glob) = out.json["marked"].as_str().map(String::from) {
                out.line(format!(
                    "counted as used\t{}'s [used]: {glob}",
                    m.project_file.path.as_deref().and_then(|p| p.file_name()).map_or_else(
                        || mg_module::project_file::FILE_NAME.into(),
                        |n| n.to_string_lossy()
                    )
                ));
            }
            out.note(format!(
                "{} uses, {} by the game's tables, {} script strings",
                usages.len(),
                run.len(),
                mentions.len()
            ));
            out
        }
        Cmd::Rename { module, from, to, strings } => {
            let from = ResKey::from_filename(from).context("give the resource as name.ext")?;
            if from.restype == ResType::JUI {
                return nui::rename(cli, module, &from.resref.to_string(), to, *strings);
            }
            let mut m = crate::open_module(module)?;
            // (What the save writes, for the project's plugins to see.)
            let was = m.clone();
            let to = mg_core::ResRef::typed(to).map_err(|e| anyhow::anyhow!("{to}: {e}"))?;
            if to.is_empty() {
                bail!("give the new name");
            }
            let report = mg_module::rename::rename(&mut m, from, to, *strings)?;
            let mut out = Output::default();
            let mut compile = json!(null);
            let mut rm = None;
            if !report.recompile.is_empty() {
                let game = rm.insert(module_resman(&install(cli)?, &m, &mut out)?);
                let results = mg_module::rename::recompile(&mut m, game, &report, None, false);
                compile = compiled(&mut out, &results);
            }
            save_asked(cli, &was, &mut m, &mut out)?;
            let codepage = scripts_codepage(cli, &m);
            let left = mg_module::rename::mentions_of(&m, from.resref.as_bytes(), true, codepage);
            for x in &left {
                out.note(format!(
                    "warning: {} line {} still spells {}: {}",
                    x.script, x.line, from.resref, x.text
                ));
            }
            // A script's name in the haks' tables, which are not the
            // module's to rewrite (where the game is found, to read them).
            let mut hak_cells = Vec::new();
            if matches!(from.restype, ResType::NSS | ResType::NCS | ResType::NDB) {
                if rm.is_none() {
                    rm = install(cli).ok().and_then(|gi| module_resman(&gi, &m, &mut out).ok());
                }
                if let Some(game) = &rm {
                    hak_cells = mg_module::rename::hak_scripts(game, from.resref);
                }
            }
            if let Some(w) = mg_module::rename::hak_scripts_warning(from.resref, &hak_cells) {
                out.note(format!("warning: {w}"));
            }
            out.json = json!({
                "from": from.to_string(),
                "to": to.to_string(),
                "references": report.references,
                "in_scripts": report.in_scripts,
                "in_tables": report.in_tables,
                "hak_cells": hak_cells.iter().map(|c| c.place()).collect::<Vec<_>>(),
                "changed": report.changed.iter().map(ToString::to_string).collect::<Vec<_>>(),
                "compiled": compile,
            });
            let in_tables = match report.in_tables {
                0 => String::new(),
                n => format!(" {n} in the module's 2DAs,"),
            };
            out.note(format!(
                "renamed {from} to {to}: {} references, {} in scripts,{in_tables} {} scripts \
                 compiled again",
                report.references,
                report.in_scripts,
                report.recompile.len()
            ));
            out
        }
        Cmd::DialogExport { module, names, to, format, all, force, languages } => {
            use mg_module::dialog_io::Format;
            let languages = (languages.iter())
                .map(|c| {
                    mg_core::Language::from_short_code(c)
                        .with_context(|| format!("{c:?} isn't a language (fr, de, it, es, pl)"))
                })
                .collect::<Result<Vec<_>>>()?;
            let csv_only = |f: Format| {
                if !languages.is_empty() && f != Format::Csv {
                    bail!("--language is for a CSV: Twine and Ink carry the English text");
                }
                Ok(())
            };
            if let Some(dir) = to {
                let f = match format.as_deref() {
                    Some("ink") => Format::Ink,
                    Some("twine") => Format::Twine,
                    Some("text") => Format::Text,
                    Some("csv") => Format::Csv,
                    _ => bail!("--to needs --format: ink, twine, text or csv"),
                };
                csv_only(f)?;
                let m = crate::open_module(module)?;
                return dialog_export_into(cli, &m, names, *all, dir, f, *force, &languages);
            }
            let [dialog, output] = names.as_slice() else {
                bail!(
                    "give one conversation and the file to write (name.dlg OUT.ink), or \
                     conversations and --to FOLDER --format FORMAT"
                );
            };
            let output = Path::new(output);
            let m = crate::open_module(module)?;
            let key = ResKey::from_filename(dialog).context("give the conversation as name.dlg")?;
            if key.restype != ResType::DLG {
                bail!("{dialog}: not a conversation (.dlg)");
            }
            let g = m.gff(&key).with_context(|| format!("{key} is not in the module"))??;
            let f = Format::of(output).context("the output must end .txt, .csv, .twee or .ink")?;
            csv_only(f)?;
            // (Its lines as the module's own table reads them, if any.)
            let title = key.resref.to_string();
            let text = f.write_in(&g, &title, module_codepage(cli, &m), &languages);
            write_bytes_whole(output, text.as_bytes())?;
            Output::new(
                json!({ "conversation": key.to_string(), "file": path_text(output), "format": f.name() }),
            )
        }
        Cmd::TlkExport { table, output, base, module } => {
            let mut t = talk_table(table, false)?;
            if let Some(m) = module {
                t.game = Some(module_codepage(cli, &crate::open_module(m)?));
            }
            let (text, format) = match extension(output).as_str() {
                "json" => (t.to_json(), "json"),
                "csv" => (t.to_csv_as(!*base).into_bytes(), "csv"),
                _ => anyhow::bail!("the output must end .json or .csv"),
            };
            write_bytes_whole(output, text.as_ref())?;
            Output::new(json!({
                "table": path_text(table),
                "file": path_text(output),
                "format": format,
                "lines": t.len(),
                "feminine": t.feminine.is_some(),
                "strrefs": if format == "csv" && !*base { "custom" } else { "line" },
            }))
        }
        Cmd::TlkImport { table, file, dry_run, language, module } => {
            let text = std::fs::read_to_string(file)?;
            let asked =
                match language {
                    Some(c) => Some(mg_core::Language::from_short_code(c).with_context(|| {
                        format!("{c:?} isn't a language (en, fr, de, it, es, pl)")
                    })?),
                    None => None,
                };
            let mut t = talk_table(table, true)?;
            if !table.is_file() {
                // (A JSON file says its table's language, as nwn_tlk's.)
                let of_file = (extension(file) == "json")
                    .then(|| serde_json::from_str::<serde_json::Value>(&text).ok())
                    .flatten()
                    .and_then(|v| v.get("language")?.as_u64())
                    .and_then(|n| u32::try_from(n).ok())
                    .map(mg_core::Language);
                t.tlk.language = asked.or(of_file).unwrap_or(mg_core::Language::ENGLISH);
            } else if let Some(l) = asked.filter(|l| *l != t.tlk.language) {
                let name = |l: mg_core::Language| l.name().map_or(l.0.to_string(), str::to_string);
                bail!(
                    "{} is in {} already: --language is for a table the import makes ({})",
                    table.display(),
                    name(t.tlk.language),
                    name(l)
                );
            }
            if let Some(m) = module {
                t.game = Some(module_codepage(cli, &crate::open_module(m)?));
            }
            let (changed, added) = match extension(file).as_str() {
                "json" => t.import_json(&text),
                "csv" => t.import_csv(&text),
                _ => anyhow::bail!("the file must end .json or .csv"),
            }
            .map_err(|e| anyhow::anyhow!("{}: {e}", file.display()))?;
            // (A table no line of which changed is not written again.)
            let saved = !dry_run && (changed > 0 || added > 0 || !table.is_file());
            if saved {
                t.save().map_err(|e| anyhow::anyhow!("{e}"))?;
            }
            let mut out = Output::new(json!({
                "table": path_text(table),
                "changed": changed,
                "added": added,
                "lines": t.len(),
                "saved": saved,
            }));
            out.line(format!(
                "{changed} lines changed, {added} added{}",
                if saved { "" } else { " (nothing written)" }
            ));
            out
        }
        Cmd::DialogImport { module, file, name, force } => {
            use mg_module::dialog_io::Format;
            let mut m = crate::open_module(module)?;
            let stem = file.file_stem().map(|s| s.to_string_lossy().to_ascii_lowercase());
            let name = name.clone().or(stem).context("name the conversation with --name")?;
            let key = ResKey::parse(&name, mg_core::ResType::DLG)
                .with_context(|| format!("{name:?} isn't a resource name"))?;
            let raw = std::fs::read_to_string(file)?;
            let game = module_codepage(cli, &m);
            let source = (game.spelled_in(&raw, Codepage::WINDOWS_1252)).into_owned();
            let mut out = Output::default();
            let mut changed = None;
            // A story is a conversation of its own; a text export goes
            // back into the conversation it came from.
            let format = Format::of(file);
            // (What a story does not say of the conversation it replaces,
            // its end scripts among them, stays as that one has it.)
            let replaced = m.gff(&key).and_then(Result::ok);
            let g = if let Some(read) = format.and_then(|f| f.read_over(&source, replaced.as_ref()))
            {
                let g = read.map_err(|e| anyhow::anyhow!("{e}"))?;
                // (A story is a whole conversation: the one of its name,
                // which may only share the file's name, is not written
                // over without a word, as `mg dialog-export --to` writes
                // over no file.)
                if !*force && m.contains(&key) {
                    bail!(
                        "{key} is in the module: nothing written (--force replaces it, or \
                         --name NAME makes the story another conversation)"
                    );
                }
                g
            } else if let Some(format) =
                format.filter(|f| f.reads() == mg_module::dialog_io::Reads::Text)
            {
                let mut g =
                    m.gff(&key).with_context(|| format!("{key} is not in the module"))??;
                let n = format
                    .update_in(&mut g, &raw, game)
                    .expect("it reads text")
                    .map_err(|e| anyhow::anyhow!("{e}"))?;
                out.note(format!("{n} lines changed"));
                changed = Some(n);
                g
            } else {
                bail!("{}: not a .twee, .ink or .csv file", file.display())
            };
            let was = m.clone();
            m.set_gff(key, &g)?;
            save_asked(cli, &was, &mut m, &mut out)?;
            let lines = mg_module::dialog::nodes(&g, mg_module::dialog::Kind::Entry).len()
                + mg_module::dialog::nodes(&g, mg_module::dialog::Kind::Reply).len();
            out.json =
                json!({ "conversation": key.to_string(), "lines": lines, "changed": changed });
            out.note(format!("{key}: {lines} lines"));
            out
        }
        Cmd::Replace { module, find, with, match_case, whole_word, regex, only, dry_run } => {
            use mg_module::text::{Finder, Options, TextKind};
            let mut kinds: Vec<TextKind> = Vec::new();
            for o in only {
                let o = o.trim().to_lowercase();
                if o == "all" {
                    kinds.extend(TextKind::ALL);
                    continue;
                }
                // (By its name, or the start of one name only: `desc`.)
                let exact = (TextKind::ALL.into_iter()).find(|k| k.name() == o);
                let mut starting = TextKind::ALL.into_iter().filter(|k| k.name().starts_with(&o));
                let prefix = match (starting.next(), starting.next()) {
                    (Some(k), None) if !o.is_empty() && !"all".starts_with(&o) => Some(k),
                    _ => None,
                };
                let k = exact.or(prefix).with_context(|| {
                    format!(
                        "{o}: not names, descriptions, conversations, journal, other, tags, \
                         resrefs, variables, fields or all"
                    )
                })?;
                kinds.push(k);
            }
            if kinds.is_empty() {
                kinds = TextKind::PLAYERS.to_vec();
            }
            let mut m = crate::open_module(module)?;
            // (What the save writes, for the project's plugins to see.)
            let was = m.clone();
            let game = Some(module_codepage(cli, &m));
            let o =
                Options { match_case: *match_case, whole_word: *whole_word, regex: *regex, game };
            Finder::new(find, o).map_err(|e| anyhow::anyhow!("{find}: {e}"))?;
            let hits = mg_module::text::find(&m, find, o, &kinds);
            let mut out = Output::default();
            for h in &hits {
                out.line(format!("{}\t{}", h.place, h.text));
            }
            let times: usize = hits.iter().map(|h| h.count).sum();
            let mut replaced = 0;
            // (A tag given another object's: said, as `mg set` says it; of
            // a dry run, as the replace would leave the module.)
            let tags: Vec<(ResKey, mg_edit::GffPath)> = (hits.iter())
                .filter(|h| h.kind == TextKind::Tag)
                .map(|h| (h.key, h.path.clone()))
                .collect();
            if *dry_run || hits.is_empty() {
                out.note(format!("{} strings, {times} times", hits.len()));
                if !hits.is_empty() {
                    let mut after = m.clone();
                    let (_, errors) = mg_module::text::replace(&mut after, &hits, find, with, o);
                    for e in &errors {
                        out.note(format!("warning: {e}"));
                    }
                    for w in edits::objects_made_twice(&after, &tags) {
                        out.note(w);
                    }
                }
            } else {
                let (n, errors) = mg_module::text::replace(&mut m, &hits, find, with, o);
                for e in &errors {
                    out.note(format!("warning: {e}"));
                }
                for w in edits::objects_made_twice(&m, &tags) {
                    out.note(w);
                }
                if n > 0 && module_changed(&was, &m) {
                    keep_palettes(install(cli).ok().as_ref(), &mut m, &was, &mut out);
                    save_asked(cli, &was, &mut m, &mut out)?;
                }
                replaced = n;
                out.note(format!("replaced {n} times in {} strings", hits.len() - errors.len()));
            }
            out.json = json!({
                "strings": hits.iter().map(|h| json!({ "place": h.place, "resource": h.key.to_string(), "kind": h.kind.label(), "text": h.text, "times": h.count })).collect::<Vec<_>>(),
                "times": times,
                "replaced": replaced,
                "dry_run": *dry_run,
            });
            out
        }
        Cmd::Areas { .. } => cmd_areas(cli)?,
        Cmd::UpdateInstances { module, blueprints, area } => {
            let mut m = crate::open_module(module)?;
            // (What the save writes, for the project's plugins to see.)
            let was = m.clone();
            let gi = install(cli)?;
            let wanted: Vec<ResKey> = if blueprints.is_empty() {
                m.keys()
                    .copied()
                    .filter(|k| mg_rules::ObjectKind::from_restype(k.restype).is_some())
                    .collect()
            } else {
                blueprints
                    .iter()
                    .map(|b| ResKey::from_filename(b).context("give each blueprint as name.ext"))
                    .collect::<Result<_>>()?
            };
            for k in &wanted {
                if !m.contains(k) {
                    bail!("{k} is not in the module");
                }
            }
            // (Asked for each placed object and each item held: a set, not
            // the list gone through for each.)
            let is_wanted: std::collections::HashSet<ResKey> = wanted.iter().copied().collect();
            let mut out = Output::default();
            let game = game_data_in(&gi, &m, &mut out)?;
            let only = area
                .as_deref()
                .map(mg_core::ResRef::from_str)
                .transpose()
                .map_err(|e| anyhow::anyhow!("{e}"))?;
            let mut total = 0;
            let mut by_area = serde_json::Map::new();
            m.info()?;
            for a in mg_module::areas::every(&m) {
                if only.is_some_and(|o| o != a) {
                    continue;
                }
                let key = ResKey::new(a, mg_core::ResType::GIT);
                let Some(Ok(git)) = m.gff(&key) else { continue };
                let updated =
                    mg_module::instances::with_placing(&game, Some(&m), |placing, read| {
                        let blueprint = |t: mg_core::ResType, r: mg_core::ResRef| {
                            let k = ResKey::new(r, t);
                            if is_wanted.contains(&k) { read(k) } else { None }
                        };
                        // The items the area's objects hold (in chests, creatures'
                        // packs and hands, stores, bags) first, then the objects.
                        let held_item = |r: mg_core::ResRef| blueprint(mg_core::ResType::UTI, r);
                        let (root, held) = mg_module::instances::update_held(
                            placing,
                            &git.root,
                            &held_item,
                            &|_| true,
                        )
                        .unwrap_or_else(|| (git.root.clone(), 0));
                        mg_module::instances::update(placing, &root, &blueprint, &|_, _| true)
                            .map_or((root, held), |(new, n)| (new, n + held))
                    });
                if let (new, n @ 1..) = updated {
                    let mut g = git;
                    g.root = new;
                    m.set_gff(key, &g)?;
                    out.line(format!("{a}: {n}"));
                    by_area.insert(a.to_string(), n.into());
                    total += n;
                }
            }
            if total > 0 {
                save_asked(cli, &was, &mut m, &mut out)?;
            }
            out.json = json!({ "updated": total, "areas": by_area, "blueprints": wanted.len() });
            out.note(format!("updated {total} objects from {} blueprints", wanted.len()));
            out
        }
        Cmd::Build { project, target, output, keep_going, ndb, no_compile } => {
            // A target that packs a talk table: its JSON made into the
            // table, as nasher packs it.
            let package = mg_module::nasher::Package::read(project)?;
            if let Some(t) = target.as_deref().and_then(|name| package.target(name))
                && t.is_talk_table()
            {
                let (path, bytes) = mg_module::nasher::pack_talk_table(project, t)?;
                let path = output.clone().unwrap_or(path);
                if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
                    std::fs::create_dir_all(dir)?;
                }
                write_bytes_whole(&path, &bytes)?;
                let lines = mg_tlk::Tlk::read(&bytes).map_or(0, |t| t.entries.len());
                let mut out = Output::new(
                    json!({ "compiled": null, "packed": path_text(&path), "lines": lines }),
                );
                out.note(format!("packed {} ({lines} lines)", path.display()));
                return Ok(out);
            }
            let mut m = Module::open_project(project, target.as_deref())?;
            let mut out = Output::default();
            if let Some(p) = &m.project {
                for w in &p.warnings {
                    out.note(format!("warning: {w}"));
                }
            }
            if *no_compile {
                // After ALFA's fork (alfa050moonshaes): the sources packed
                // as they are, no game install looked up.
                let bare = m
                    .keys_of(ResType::NSS)
                    .filter(|k| !m.contains(&ResKey::new(k.resref, ResType::NCS)))
                    .count();
                if bare > 0 {
                    out.note(format!(
                        "warning: {bare} scripts go in without a compiled script (--no-compile)"
                    ));
                }
                // (Nor models compiled: those kept as text go in so.)
                let (path, bytes) = m.target_archive()?.context("not a nasher project")?;
                let path = output.clone().unwrap_or(path);
                write_bytes_whole(&path, &bytes)?;
                let kept = m.keys_of(ResType::NCS).count();
                out.json = json!({
                    "compiled": null,
                    "packed": path_text(&path),
                    "compiled_scripts_kept": kept,
                    "scripts_without_compiled": bare,
                });
                out.note(format!(
                    "packed {} (scripts not compiled; {kept} compiled scripts kept)",
                    path.display()
                ));
                return Ok(out);
            }
            let gi = install(cli)?;
            let rm = module_resman(&gi, &m, &mut out)?;
            // The scripts not as they were when last compiled, here or by
            // `mg compile` or the window. (A project's tree keeps no
            // compiled scripts: those it has are compiled again, unless
            // it keeps them among its sources.)
            let made_with = mg_module::build::made_with(Some(project), None, Some(&gi.root), &rm);
            let known = remembered(project, made_with);
            let before = m.clone();
            let pass = mg_module::build::compile_changed(&mut m, &rm, None, &known, None, *ndb);
            let results = &pass.results;
            let outcomes = mg_module::build::outcomes(&pass, &before, &m);
            let mut compile = compiled(&mut out, results);
            compile["compiled_scripts"] = compiled_scripts(&outcomes);
            compile["unchanged"] = json!(pass.scripts.saturating_sub(results.len()));
            remember(&mut out, project, &pass.now);
            let failed = compile["failed"].as_u64().unwrap_or(0) as usize;
            if failed > 0 && !keep_going {
                // The compiler's messages, the notes (a hak not found is
                // often why), then the failure.
                if !cli.json {
                    let all = results.len();
                    out.note(format!("mg: {failed} of {all} scripts failed to compile"));
                }
                out.json = json!({ "compiled": compile, "packed": null });
                out.failed = true;
                return Ok(out);
            }
            // (The models kept as text compiled on the way in, where the
            // project file's `[pack] compile_models` asks: each against its
            // supermodel from the module, its haks or the game.)
            let lookup =
                |name: &str, t: ResType| rm.get_named(name, t).ok().map(|d| d.into_owned());
            let (path, bytes, models) =
                m.target_archive_with(&lookup)?.context("not a nasher project")?;
            let path = output.clone().unwrap_or(path);
            // (Whole or not at all: a build interrupted leaves the last
            // good module, not half of this one.)
            write_bytes_whole(&path, &bytes)?;
            let left = match compile["unchanged"].as_u64().unwrap_or(0) {
                0 => String::new(),
                n => format!(" ({n} as they were when last compiled)"),
            };
            let made = models.iter().filter(|c| c.result.is_ok()).count();
            for c in &models {
                if let Err(why) = &c.result {
                    out.note(format!("warning: {} goes in as text: {why}", c.model));
                }
            }
            if !models.is_empty() {
                out.note(format!("compiled {made} of {} models kept as text", models.len()));
            }
            out.json = json!({
                "compiled": compile,
                "packed": path_text(&path),
                "models_compiled": made,
                "models_left_as_text": models
                    .iter()
                    .filter_map(|c| Some(json!({ "model": c.model.to_string(), "why": c.result.as_ref().err()? })))
                    .collect::<Vec<_>>(),
            });
            out.note(format!(
                "compiled {} of {} scripts{left}; packed {}",
                results.len() - failed,
                results.len(),
                path.display()
            ));
            out
        }
        Cmd::UpdateProject { module, project, base, target } => {
            let packed = module.file_name().unwrap_or_default().to_string_lossy().into_owned();
            let (project, target) = match project {
                Some(dir) => (dir.clone(), target.clone()),
                None => hak_source(&packed, target.as_deref())?,
            };
            let project = &project;
            let (mut p, current) =
                mg_module::nasher::Project::open_packing(project, target.as_deref(), &packed)?;
            let read = |path: &Path| -> Result<mg_module::nasher::Resources> {
                let m = Module::open(path)?;
                Ok(m.keys().filter_map(|k| Some((*k, m.shared(k)?.clone()))).collect())
            };
            let saved = read(module)?;
            let base = base.as_deref().map(read).transpose()?;
            let (report, taken) = p.unpack(&current, &saved, base.as_ref())?;
            let mut out = Output::new(json!({
                "project": path_text(project),
                "target": p.target,
                "taken": taken,
                "written": report.written.iter().map(|f| path_text(f)).collect::<Vec<_>>(),
                "removed": report.removed.iter().map(|f| path_text(f)).collect::<Vec<_>>(),
            }));
            for w in &p.warnings {
                out.note(format!("warning: {w}"));
            }
            let shown = |f: &Path| f.strip_prefix(project).unwrap_or(f).display().to_string();
            for f in &report.written {
                out.note(format!("wrote {}", shown(f)));
            }
            for f in &report.removed {
                out.note(format!("removed {}", shown(f)));
            }
            out.note(format!(
                "unpacked {}: {} changed in the module, {} files written, {} removed",
                module.display(),
                taken,
                report.written.len(),
                report.removed.len()
            ));
            out
        }
        Cmd::Init { module, project } => {
            let mut m = crate::open_module(module)?;
            m.save_as(&ModuleLocation::Project {
                root: project.clone(),
                target: "default".into(),
            })?;
            let p = m.project.as_ref().context("no project")?;
            let mut out = Output::new(json!({
                "project": path_text(project),
                "resources": m.len(),
                "target": p.target,
                "file": p.target().file,
            }));
            for w in &p.warnings {
                out.note(format!("warning: {w}"));
            }
            out.note(format!(
                "{} resources in {} (target {}, packs {})",
                m.len(),
                project.display(),
                p.target,
                p.target().file
            ));
            out
        }
        Cmd::Import { module, paths, overwrite, dry_run } => {
            cmd_import(cli, module, paths, *overwrite, *dry_run)?
        }
        Cmd::Attach { module, files, replace } => {
            use mg_module::attach::{There, copy, hak_list, placements};
            let gi = install(cli)?;
            let folder = |sub| gi.user_folder(sub).context("no user folder; pass --user-dir");
            let placed =
                placements(&folder("hak")?, &folder("tlk")?, files).map_err(anyhow::Error::msg)?;
            let differ: Vec<String> = placed
                .iter()
                .filter(|p| p.there == There::Different)
                .map(|p| p.to.display().to_string())
                .collect();
            if !differ.is_empty() && !*replace {
                bail!(
                    "other files of these names are there (--replace replaces them): {}",
                    differ.join(", ")
                );
            }
            // (The module first: one that can't be opened, or has no
            // module.ifo that reads, leaves the user folder as it is.)
            let mut m = crate::open_module(module)?;
            let was = m.clone();
            let mut info = m.info()?;
            let haks: Vec<String> =
                placed.iter().filter(|p| !p.is_tlk).map(|p| p.name.clone()).collect();
            if !haks.is_empty() {
                info.root.set("Mod_HakList", hak_list(&info.root, &haks));
            }
            let tlk = placed.iter().find(|p| p.is_tlk).map(|t| t.name.clone());
            if let Some(t) = &tlk {
                let name = mg_resman::file_name_bytes(t);
                info.root.set("Mod_CustomTlk", mg_gff::Value::String(name));
            }
            m.set_info(&info)?;
            // (The project's plugins asked, then the files copied, last,
            // just before the save: a refusal copies nothing.)
            let mut out = Output::default();
            let guard = save_guard(cli, &m, &[], &[], &mut out)?;
            if let Some(g) = &guard {
                g.before(&was, &m, &mut out)?;
            }
            let copied = copy(&placed, *replace).map_err(anyhow::Error::msg)?;
            m.save()?;
            if let Some(g) = &guard {
                g.after(&was, &m, &mut out);
            }
            out.json = json!({ "copied": copied, "haks": m.haks()?, "custom_tlk": tlk });
            out.note(format!(
                "copied {copied} file(s); the module has {} hak(s) attached",
                m.haks()?.len()
            ));
            out
        }
        Cmd::Minimap { .. } => cmd_minimap(cli)?,
        Cmd::Find { palette_group, .. } if !palette_group.is_empty() => cmd_find_palette(cli)?,
        Cmd::Find { .. } => cmd_find(cli)?,
        Cmd::Nwsync { .. } => cmd_nwsync(cli)?,
        Cmd::NwsyncStatus { source, online } => nwsync_read::status(cli, source, *online)?,
        Cmd::NwsyncPull { source, jobs, sample } => nwsync_read::pull(cli, source, *jobs, *sample)?,
        Cmd::NwsyncHaks { source, out, all, copy, jobs } => {
            let a = nwsync_read::HakArgs { out: out.clone(), all: *all, copy: *copy, jobs: *jobs };
            nwsync_read::haks(cli, source, &a)?
        }
        Cmd::NwsyncCachePrune { args } => nwsync_read::cache_prune(cli, args)?,
        Cmd::NwsyncPrune { repository, min_age, dry_run, upload } => {
            let p = mg_module::nwsync::prune(repository, *min_age, *dry_run)
                .map_err(anyhow::Error::msg)?;
            let mut out = Output::default();
            let uploaded = match upload {
                Some(_) if *dry_run => {
                    out.note("nothing uploaded: a dry run");
                    Vec::new()
                }
                Some(c) => nwsync_upload(
                    repository,
                    c,
                    &mg_module::nwsync::AFTER_PRUNING,
                    None,
                    cli.json,
                    &mut out,
                )?,
                None => Vec::new(),
            };
            if !uploaded.is_empty() {
                out.note(format!("uploaded: {} sent", uploaded.join(", ")));
            }
            let shown = |v: &[PathBuf]| v.iter().map(|p| path_text(p)).collect::<Vec<_>>();
            out.json = json!({
                "repository": path_text(repository),
                "manifests": p.manifests,
                "removed": shown(&p.removed),
                "removed_bytes": p.removed_bytes,
                "kept_young": p.kept_young,
                "metadata_removed": shown(&p.dangling),
                "folders_removed": p.folders,
                "missing": p.missing.iter().map(|(sha, m)| json!({"sha1": sha, "manifest": m})).collect::<Vec<_>>(),
                "problems": p.problems,
                "dry_run": *dry_run,
                "uploaded": uploaded,
            });
            for f in p.removed.iter().chain(&p.dangling) {
                out.line(path_text(f));
            }
            for (sha, m) in &p.missing {
                out.note(format!("missing: the data file {sha}, which manifest {m} names"));
            }
            for problem in &p.problems {
                out.note(problem.clone());
            }
            out.note(format!(
                "{} manifests; {} {} unused data files ({:.1} MB), {} kept as younger than {} \
                 days{}",
                p.manifests,
                if *dry_run { "would remove" } else { "removed" },
                p.removed.len(),
                p.removed_bytes as f64 / 1048576.0,
                p.kept_young,
                min_age / 86_400,
                if *dry_run { "; nothing removed" } else { "" }
            ));
            out
        }
        Cmd::TilesetPalette { set, output } => {
            let data = std::fs::read(set).with_context(|| path_text(set))?;
            let tileset = mg_set::Tileset::parse(&data, Codepage::default())?;
            let (gff, warnings) = mg_module::tileset::palette(&tileset);
            let stem =
                set.file_stem().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
            let path =
                output.clone().unwrap_or_else(|| set.with_file_name(format!("{stem}palstd.itp")));
            write_bytes_whole(&path, &gff.to_bytes()?)?;
            // (Leaves, in the folders a terrain too.)
            let count = |id: usize| match gff.root.get("MAIN") {
                Some(mg_gff::Value::List(c)) => c.get(id).map_or(0, mg_module::tileset::leaves),
                _ => 0,
            };
            let mut out = Output::new(json!({
                "palette": path_text(&path),
                "features": count(0),
                "groups": count(1),
                "terrain": count(2),
            }));
            for w in warnings {
                out.note(format!("warning: {w}"));
            }
            out.note(format!(
                "wrote {}: {} features, {} groups, {} terrain",
                path.display(),
                count(0),
                count(1),
                count(2)
            ));
            out
        }
        Cmd::Roundtrip { module, keep } => roundtrip(module, keep.as_deref())?,
        Cmd::Model { cmd } => model_file(cli, cmd)?,
        Cmd::Texture { cmd } => match cmd {
            texture::TextureCmd::Convert(a) => texture::convert(cli, a)?,
            texture::TextureCmd::Info(a) => texture::info(cli, a)?,
            texture::TextureCmd::PltSplit(a) => texture::plt_split(cli, a)?,
            texture::TextureCmd::PltJoin(a) => texture::plt_join(a)?,
        },
        Cmd::ModelFiles { what, out, module, added, all, force, dry_run } => {
            let gi = install(cli)?;
            let asked = ModelFiles { all: *all, force: *force, dry_run: *dry_run };
            model_files(&gi, what, out, module.as_deref(), added, &asked)?
        }
        Cmd::Search(args) => search::run(cli, args)?,
        Cmd::Info { module } => {
            let m = crate::open_module(module)?;
            let i = mg_module::query::info_in(&m, module_codepage(cli, &m))?;
            let mut out = Output::new(json!({
                "name": i.name,
                "tag": i.tag,
                "description": i.description,
                "entry_area": i.entry_area.map(|a| a.to_string()),
                "areas": i.areas.iter().map(ToString::to_string).collect::<Vec<_>>(),
                "unlisted_areas": i.unlisted_areas.iter().map(ToString::to_string).collect::<Vec<_>>(),
                "haks": i.haks,
                "custom_tlk": i.custom_tlk,
                "min_game_version": i.min_game_version,
                "resources": i.resources.iter().map(|(t, n)| (t.clone(), json!(n))).collect::<serde_json::Map<_, _>>(),
            }));
            out.line(format!("Name\t{}", i.name));
            out.line(format!("Tag\t{}", i.tag));
            out.line(format!(
                "Entry area\t{}",
                i.entry_area.map(|a| a.to_string()).unwrap_or_default()
            ));
            out.line(format!(
                "Areas\t{}",
                i.areas.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ")
            ));
            for a in &i.unlisted_areas {
                out.note(format!("warning: {}", mg_module::areas::unlisted_warning(*a)));
            }
            out.line(format!("Haks\t{}", i.haks.join(", ")));
            out.line(format!("Talk table\t{}", i.custom_tlk.clone().unwrap_or_default()));
            out.line(format!("Game version\t{}", i.min_game_version));
            let counts: Vec<String> = i.resources.iter().map(|(t, n)| format!("{n} {t}")).collect();
            out.line(format!("Resources\t{}", counts.join(", ")));
            out
        }
        Cmd::Tlk { strrefs } => {
            let gi = install(cli)?;
            let data = std::fs::read(gi.talk_table())?;
            let tlk = mg_tlk::Tlk::read(&data)?;
            let texts: Vec<(u32, String)> =
                strrefs.iter().map(|&s| (s, tlk.text(StrRef(s)).unwrap_or_default())).collect();
            let mut out = Output::new(json!({
                "strings": texts.iter().map(|(s, t)| json!({ "strref": s, "text": t })).collect::<Vec<_>>(),
            }));
            for (s, t) in &texts {
                out.line(format!("{s}\t{t}"));
            }
            out
        }
    };
    Ok(out)
}

fn cmd_pack(cli: &Cli, dir: &Path, archive: &Path, compile_models: bool) -> Result<Output> {
    use serde_json::json;
    let ext = archive.extension().and_then(|e| e.to_str()).unwrap_or("erf").to_ascii_uppercase();
    let mut file_type = [b' '; 4];
    file_type[..ext.len().min(4)].copy_from_slice(&ext.as_bytes()[..ext.len().min(4)]);
    let header = mg_erf::Header { file_type, ..Default::default() };
    let mut paths: Vec<PathBuf> = std::fs::read_dir(dir)?.flatten().map(|e| e.path()).collect();
    paths.sort();
    // (Not the archive itself, packed into its own folder before: it would
    // go into the new one, which would grow at every run.)
    let own = std::fs::canonicalize(archive).ok();
    let before = paths.len();
    paths.retain(|p| own.is_none() || std::fs::canonicalize(p).ok() != own);
    let left_out = (paths.len() < before).then(|| path_text(archive));
    // (Nor the file it is written as before it takes the archive's place,
    // which a crash may have left there: `write_whole` writes over it.)
    let mut writing = archive.file_name().unwrap_or_default().to_os_string();
    writing.push(".moonglow-tmp");
    let writing = std::fs::canonicalize(archive.with_file_name(writing)).ok();
    paths.retain(|p| writing.is_none() || std::fs::canonicalize(p).ok() != writing);
    // The models kept as text, compiled (asked for): their bytes
    // in place of the files'.
    let mut compiled: std::collections::HashMap<ResKey, Vec<u8>> = Default::default();
    let (mut made, mut left, mut said) = (Vec::new(), Vec::new(), Vec::new());
    if compile_models {
        let mut models = Vec::new();
        for p in paths.iter().filter(|p| p.is_file()) {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or_default();
            // (Materials too: a mesh with no render hint takes its
            // material's.)
            if let Ok(key) = resource_key(name)
                && matches!(key.restype, mg_core::ResType::MDL | mg_core::ResType::MTR)
            {
                models.push((key, std::fs::read(p)?));
            }
        }
        let files: Vec<(ResKey, &[u8])> = models.iter().map(|(k, d)| (*k, d.as_slice())).collect();
        let game = install(cli).ok().and_then(|gi| ResMan::for_game(&gi).ok());
        let lookup = |name: &str, t: mg_core::ResType| {
            let rm = game.as_ref()?;
            rm.get_named(name, t).ok().map(|d| d.into_owned())
        };
        for c in mg_module::models::compile_models(&files, &lookup) {
            match c.result {
                Ok((binary, notes)) => {
                    for (line, note) in notes {
                        let at = if line > 0 { format!(" line {line}") } else { String::new() };
                        said.push(format!("{}{at}: {note}", c.model));
                    }
                    made.push(c.model.to_string());
                    compiled.insert(c.model, binary);
                }
                Err(why) => left.push((c.model.to_string(), why)),
            }
        }
        if game.is_none() && !left.is_empty() {
            said.push(
                "no game install found: supermodels were looked for in the directory only".into(),
            );
        }
    }
    // Each file by its size, read when its turn comes to be written (without
    // `--compile-models`, archive payloads are streamed rather than held in memory;
    // `--compile-models` reads `.mdl` and `.mtr` inputs first to compile them),
    // into a file beside the archive that takes its place when it is whole
    // (a failure half way leaves the archive that was).
    let mut entries = Vec::new();
    let mut sources: Vec<Result<Vec<u8>, &Path>> = Vec::new();
    for p in paths.iter().filter(|p| p.is_file()) {
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or_default();
        let key = resource_key(name)?;
        let source = match compiled.remove(&key) {
            Some(binary) => Ok(binary),
            None => Err(p.as_path()),
        };
        let size = match &source {
            Ok(binary) => binary.len() as u64,
            Err(p) => std::fs::metadata(p).with_context(|| path_text(p))?.len(),
        };
        entries.push((key.resref, key.restype, size));
        sources.push(source);
    }
    write_whole(archive, |file| {
        mg_erf::write_streamed(file, &header, &entries, |i| match &sources[i] {
            Ok(binary) => Ok(std::borrow::Cow::Borrowed(&binary[..])),
            Err(p) => std::fs::read(p).map(std::borrow::Cow::Owned),
        })?;
        Ok(())
    })?;
    let past = mg_erf::past_read_limit(&header, &entries);
    let mut out = Output::new(json!({
        "archive": path_text(archive),
        "files": entries.len(),
        "past_read_limit": past.iter().map(|(r, t)| format!("{r}.{t}")).collect::<Vec<_>>(),
        "models_compiled": made,
        "models_left_as_text": left
            .iter()
            .map(|(m, why)| json!({ "model": m, "why": why }))
            .collect::<Vec<_>>(),
        "model_notes": said,
    }));
    out.note(format!("packed {} files", entries.len()));
    if let Some(archive) = left_out {
        out.note(format!("{archive} is in the folder packed: left out of itself"));
    }
    if compile_models {
        out.note(format!("compiled {} models kept as text", made.len()));
    }
    for (model, why) in &left {
        out.note(format!("warning: {model} goes in as text: {why}"));
    }
    for note in &said {
        out.note(note.clone());
    }
    if let Some(first) = past.first() {
        out.note(format!(
            "warning: {} file(s) from {}.{} on start past 2 GiB into the archive, \
             which the game can't read; split it into two",
            past.len(),
            first.0,
            first.1
        ));
    }
    Ok(out)
}

fn cmd_watch(cli: &Cli) -> Result<Output> {
    use serde_json::json;
    let Cmd::Watch {
        project,
        target,
        dev_dir,
        test,
        test_filter,
        r#mod,
        ndb,
        serve,
        port,
        passwords,
        server:
            serve::ServerArgs { dir, no_nwsync, no_development, env, preload, nwnx, server_args },
    } = &cli.cmd
    else {
        unreachable!()
    };
    let gi = install(cli)?;
    let name = serve::module_name(project);
    // (Held while it runs: another server of the project takes
    // another.)
    let scratch =
        (*serve && dir.is_none()).then(|| serve::run_dir("serve", project)).transpose()?;
    let server_dir = serve.then(|| {
        let dir = dir.clone().or_else(|| scratch.as_ref().map(|s| s.dir.clone()));
        let dir = dir.expect("one or the other");
        std::path::absolute(&dir).unwrap_or(dir)
    });
    // (Before anything is made in it: not the player's own folder.)
    if let Some(dir) = &server_dir {
        serve::refuse_dir(&gi, dir, None)?;
    }
    let dev_dir = match (dev_dir, &server_dir) {
        (Some(dir), _) => dir.clone(),
        (None, Some(server)) => server.join("development"),
        (None, None) => bail!("where to? --dev-dir FOLDER, or --serve"),
    };
    // (The server's own development folder written into: a link `mg
    // serve` left there to the player's goes first, never written
    // through, and the server is given no other.)
    let absolute = std::path::absolute(&dev_dir).unwrap_or_else(|_| dev_dir.clone());
    let watched = server_dir.as_ref().is_some_and(|s| absolute == s.join("development"));
    if let (true, Some(server)) = (watched, &server_dir) {
        serve::unlink_development(server)?;
    }
    std::fs::create_dir_all(&dev_dir).with_context(|| path_text(&dev_dir))?;
    let served = server_dir.as_ref().map(|d| d.join("modules").join(format!("{name}.mod")));
    let build_to = served.clone().or(r#mod.clone());
    let say = |v: serde_json::Value, lines: Vec<String>| serve::say(cli.json, &v, &lines);
    let resman = |m: &Module| -> Result<ResMan> {
        let mut notes = Output::default();
        let mut rm = module_resman_as(&gi, m, &mut notes, !*no_nwsync)?;
        for note in notes.notes {
            say(json!({ "event": "note", "note": note }), vec![format!("mg: {note}")]);
        }
        // With --test: the tests' include (`mg_test`), as `mg test`
        // gives its copy, for them to compile where the module has
        // none of its own (beneath everything: not put into it).
        if *test {
            let mut include = mg_resman::MemContainer::new();
            let name = mg_module::testing::INCLUDE_NAME;
            let key = ResKey::parse(name, ResType::NSS).expect("a resource name");
            include.insert(key, mg_module::testing::INCLUDE.as_bytes().to_vec());
            rm.add(0, "mg test", mg_resman::LayerClass::Directory, include);
        }
        Ok(rm)
    };
    // (The module built for the server, also where it was asked for:
    // whole, or the one that was there left as it was. Without --serve
    // the module is built there itself.)
    let also = || -> Result<()> {
        if let (Some(to), Some(served)) = (r#mod, &served) {
            let mut from = std::fs::File::open(served).with_context(|| path_text(served))?;
            write_whole(to, |file| {
                io::copy(&mut from, file)?;
                Ok(())
            })?;
        }
        Ok(())
    };
    // With --test: the module's tests, as `mg test` runs them (in a
    // server of their own, on a copy), on the module as the watch
    // has it, after a change taken up (not one that didn't compile).
    let tested = |w: &watch::Watcher, step: &watch::Step| {
        if !*test {
            return;
        }
        if !step.errors.is_empty() {
            let note = "tests not run: the module doesn't compile";
            say(json!({ "event": "note", "note": note }), vec![format!("mg: {note}")]);
            return;
        }
        let config = test::Config {
            module: project.clone(),
            filter: test_filter.clone(),
            tests: Vec::new(),
            own_driver: false,
            settle: 0.0,
            timeout: 120.0,
            // (The tests' server as `mg test`'s: the project's NWNX, the
            // --env files and the preload too.)
            serve: serve::Config {
                name: "Moonglow test run".into(),
                env: env.clone(),
                preload: preload.clone(),
                no_nwsync: *no_nwsync,
                development: serve::Development::players_unless(*no_development),
                nwnx: nwnx.choice(),
                ..Default::default()
            },
        };
        let resman = |m: &Module, notes: &mut Vec<String>| {
            let mut out = Output::default();
            let rm = module_resman_as(&gi, m, &mut out, !*no_nwsync)?;
            notes.append(&mut out.notes);
            Ok(rm)
        };
        match test::run_on(&gi, &config, w.module().clone(), resman, &mut |_| {}) {
            Ok(ran) => {
                let mut v = ran.json();
                v["event"] = json!("tested");
                v["notes"] = json!(ran.notes);
                let notes = ran.notes.iter().map(|n| format!("mg: {n}"));
                let lines = notes.chain(ran.lines()).chain([format!(
                    "mg: tests {}: {}",
                    if ran.ok() { "passed" } else { "failed" },
                    ran.summary()
                )]);
                say(v, lines.collect());
            }
            Err(e) => {
                let note = format!("tests not run: {e:#}");
                say(json!({ "event": "note", "note": note }), vec![format!("mg: {note}")]);
            }
        }
    };
    let module = watch::open(project, target.as_deref())?;
    let mut rm = resman(&module)?;
    let (mut w, first) =
        watch::Watcher::start(module, project, target.as_deref(), &dev_dir, build_to, *ndb, &rm)?;
    also()?;
    say(
        json!({
            "event": "watching", "project": path_text(project),
            "dev_dir": path_text(&dev_dir), "compiled": first.compiled,
            "errors": first.errors,
        }),
        [first.text(&dev_dir), vec![format!("mg: watching {}", project.display())]].concat(),
    );
    tested(&w, &first);
    // (A Ctrl+C during a test run stops its server and ends the watch,
    // as it does anywhere else.)
    let ended_by_ctrl_c = || {
        serve::say_ended(cli.json, &serve::how(serve::End::Stopped), false);
        Ok(Output { done: true, ..Default::default() })
    };
    if serve::interrupted() {
        return ended_by_ctrl_c();
    }
    let Some(server_dir) = server_dir else {
        loop {
            std::thread::sleep(std::time::Duration::from_millis(100));
            if let Some(step) = w.look(&rm)? {
                if !step.rebuild.is_empty() {
                    rm = resman(w.module())?;
                }
                say(step.json(), step.text(&dev_dir));
                tested(&w, &step);
                if serve::interrupted() {
                    return ended_by_ctrl_c();
                }
            }
        }
    };
    let config = serve::Config {
        module: served.clone().expect("with --serve"),
        dir: Some(server_dir),
        port: *port,
        name: "Moonglow test server".into(),
        passwords: passwords.clone(),
        env: env.clone(),
        preload: preload.clone(),
        stdin: true,
        args: server_args.clone(),
        // (The project's own talk table, made for the server.)
        project: Some(project.clone()),
        progress: !cli.json,
        no_nwsync: *no_nwsync,
        nwnx: nwnx.choice(),
        live: true,
        development: match watched {
            true => serve::Development::Watched,
            false => serve::Development::players_unless(*no_development),
        },
        ..Default::default()
    };
    let mut wrong: Option<anyhow::Error> = None;
    let end = serve::serve(&gi, &config, &mut |e| {
        if let (Some(v), Some(t)) = (serve::json(e), serve::text(e)) {
            say(v, vec![t]);
        }
        if *e != serve::Event::Idle {
            return serve::Flow::Continue;
        }
        let step = match w.look(&rm) {
            Ok(Some(step)) => step,
            Ok(None) => return serve::Flow::Continue,
            Err(e) => {
                wrong = Some(e);
                return serve::Flow::Stop;
            }
        };
        say(step.json(), step.text(&dev_dir));
        tested(&w, &step);
        if let Err(e) = also() {
            wrong = Some(e);
            return serve::Flow::Stop;
        }
        if step.rebuild.is_empty() {
            return serve::Flow::Continue;
        }
        match resman(w.module()) {
            Ok(new) => rm = new,
            Err(e) => {
                wrong = Some(e);
                return serve::Flow::Stop;
            }
        }
        serve::Flow::Restart
    })?;
    if let Some(e) = wrong {
        return Err(e);
    }
    let failed = !matches!(end, serve::End::Stopped);
    serve::say_ended(cli.json, &serve::how(end), failed);
    Ok(Output { done: true, failed, ..Default::default() })
}

fn cmd_areas(cli: &Cli) -> Result<Output> {
    use mg_module::areas::{self, Change, Filter};
    use serde_json::json;
    let Cmd::Areas {
        module,
        areas,
        text,
        tileset,
        interior,
        exterior,
        underground,
        above_ground,
        natural,
        artificial,
        wheres,
        where_var,
        music,
        sets,
        vars,
        remove_var,
        static_placeables,
        dynamic_placeables,
        grass,
        remove_grass,
        tileset_grass,
        lighting_scheme,
        lighting,
        tile_lights,
        seed,
        all,
        dry_run,
        names,
    } = &cli.cmd
    else {
        unreachable!()
    };
    let resref = |s: &String| mg_core::ResRef::from_str(s).map_err(|e| anyhow::anyhow!("{s}: {e}"));
    // `--interior` or `--exterior`: so, not so, or either.
    let kind = |yes: bool, no: bool| if yes { Some(true) } else { no.then_some(false) };
    let mut has: Vec<areas::Has> = Vec::new();
    for w in wheres {
        has.push(areas::Has::parse_field(w).map_err(anyhow::Error::msg)?);
    }
    for v in where_var {
        has.push(areas::Has::parse_var(v).map_err(anyhow::Error::msg)?);
    }
    let mut filter = Filter {
        only: areas.iter().map(resref).collect::<Result<_>>()?,
        text: text.clone(),
        tileset: tileset.as_ref().map(resref).transpose()?,
        interior: kind(*interior, *exterior),
        underground: kind(*underground, *above_ground),
        natural: kind(*natural, *artificial),
        has,
    };
    let mut changes: Vec<Change> = Vec::new();
    for s in sets {
        changes.push(Change::parse_set(s).map_err(anyhow::Error::msg)?);
    }
    for v in vars {
        changes.push(Change::parse_var(v).map_err(anyhow::Error::msg)?);
    }
    changes.extend(remove_var.iter().cloned().map(Change::RemoveVar));
    if *static_placeables {
        changes.push(Change::StaticPlaceables);
    }
    if *dynamic_placeables {
        changes.push(Change::DynamicPlaceables);
    }
    let mut m = crate::open_module(module)?;
    // (What the save writes, for the project's plugins to see.)
    let was = m.clone();
    let mut out = Output::default();
    // The game's data where there is a game: the areas' names as
    // the module tree shows them, and the rows named.
    let game = game_data_if_any(cli, &m, &mut out);
    // (Lights Moonglow made that flicker stay dynamic, as the game's
    // placeables.2da tells them: the game plays no static one's flicker.)
    if *static_placeables && let Some(t) = game.as_ref().and_then(|g| g.table("placeables").ok()) {
        m.project_file.make_static.flickering_rows = mg_module::lights::flickering_rows(&t);
    }
    // A surface material by surfacemat.2da's label (the module's
    // haks' over the game's).
    let material = |name: &str| -> Option<u32> {
        let t = game.as_ref()?.table("surfacemat").ok()?;
        (0..t.len())
            .find(|&r| t.get(r, "Label").is_some_and(|l| l.eq_ignore_ascii_case(name)))
            .map(|r| r as u32)
    };
    for g in grass {
        let o = mg_module::grass::GrassOverride::parse(g, material).map_err(anyhow::Error::msg)?;
        changes.push(Change::Grass(o));
    }
    for name in remove_grass {
        let m = name.trim().parse().ok().or_else(|| material(name.trim()));
        let m = m.ok_or_else(|| anyhow::anyhow!("{name}: not a surface material"))?;
        changes.push(Change::RemoveGrass(m));
    }
    if let Some(on) = tileset_grass {
        let on = areas::yes_no(on)
            .ok_or_else(|| anyhow::anyhow!("--tileset-grass {on:?}: yes or no"))?;
        changes.push(Change::TilesetGrass(on));
    }
    // A lighting scheme, from the game's environment.2da (the
    // module's haks' over it): before the fields `--set` sets.
    if let Some(text) = lighting_scheme {
        install(cli).context("--lighting-scheme reads the game's environment.2da")?;
        let game = game.as_ref().context("--lighting-scheme: the game's data can't be read")?;
        let row = mg_module::new::Scheme::find(game, text)
            .map_err(|e| anyhow::anyhow!("--lighting-scheme {e}"))?;
        let scheme = mg_module::new::Scheme::read(game, row)?;
        changes.insert(0, Change::LightingScheme(scheme));
    }
    // Lighting kept in Moonglow's data folder (or a file of it):
    // after the scheme, before `--set`.
    if let Some(name) = lighting {
        let dir = mg_module::lighting::dir();
        let saved = mg_module::lighting::read(dir.as_deref(), name)
            .map_err(|e| anyhow::anyhow!("--lighting {e}"))?;
        let at = usize::from(matches!(changes.first(), Some(Change::LightingScheme(_))));
        let name = name.trim().to_string();
        changes.insert(at, Change::Lighting(Box::new(saved), name, *tile_lights));
    }
    if seed.is_some() && lighting_scheme.is_none() && lighting.is_none() {
        anyhow::bail!("--seed picks the tiles' lights of --lighting-scheme or --lighting");
    }
    // A variable's type, where none is given: its description's
    // (`variables.toml`), where the project describes it.
    let mut described_notes = Vec::new();
    for c in &mut changes {
        let Change::Var { name, kind, .. } = c else { continue };
        let Some(d) = m.project_file.variables.describe(name) else { continue };
        let file = m.project_file.variables.file();
        if d.runtime {
            described_notes.push(format!(
                "{name}: {file}:{} says the scripts set it while the server runs \
                 (runtime), never in a file: set here, it is there from the start",
                d.line
            ));
        }
        if !d.belongs_on(mg_module::var_desc::Owner::Area) {
            described_notes.push(format!(
                "{name}: {file}:{} says it goes on {}, not on an area",
                d.line,
                d.on.iter().map(|o| o.name()).collect::<Vec<_>>().join(", ")
            ));
        }
        let Some(t) = d.var_type.filter(|t| t.field_type().is_some()) else { continue };
        match *kind {
            None => *kind = Some(t.code()),
            Some(k) if k != t.code() => described_notes.push(format!(
                "{name}: set as {} as given, and {file}:{} says it is {}",
                mg_module::vars::VarType::of(k.into()).map_or("?", |t| t.name()),
                d.line,
                t.name()
            )),
            Some(_) => {}
        }
    }
    let cp = codepage_with(cli, &m, game.as_ref());
    let language = game.as_ref().map_or(mg_core::Language::ENGLISH, |g| g.language);
    let shown = |n: &mg_core::LocString| mg_rules::shown(game.as_ref(), n, language, cp);
    let listed = areas::list_named_in(&m, &shown, cp);
    for a in listed.iter().filter(|a| !a.listed) {
        out.note(format!("warning: {}", areas::unlisted_warning(a.resref)));
    }
    for a in &filter.only {
        if !listed.iter().any(|l| l.resref == *a) {
            bail!("{a} is not an area of the module");
        }
    }
    // What they must hold: a row given by its label or name (a
    // field's, `--music`'s) is its number, from the game's table
    // (the module's haks' over it), read only when one is so given.
    let by_name = |field: &str, v: &str| {
        areas::row_table(field).is_some() && mg_2da::parse_int(v.trim()).is_none()
    };
    let named = filter.has.iter().any(|h| match h {
        areas::Has::Field { label, value: Some(v) } => by_name(label, v),
        _ => false,
    });
    let music_row = music.as_deref().filter(|m| mg_2da::parse_int(m.trim()).is_none());
    if named || music_row.is_some() {
        install(cli).context("a row named, not numbered, reads the game's 2DAs")?;
        let game = game.as_ref().context("the game's data can't be read for a row's name")?;
        for h in &mut filter.has {
            let areas::Has::Field { label, value: Some(v) } = h else { continue };
            let Some(table) = areas::row_table(label).filter(|_| by_name(label, v)) else {
                continue;
            };
            let row = game.row_of(&table, v).map_err(|e| anyhow::anyhow!("{label}={v}: {e}"))?;
            *v = row.to_string();
        }
        if let Some(text) = music_row {
            let table = areas::row_table("MusicDay").expect("music is a row");
            let row = game.row_of(&table, text).map_err(|e| anyhow::anyhow!("--music {e}"))?;
            filter.has.push(areas::Has::Music(row));
        }
    }
    if let Some(n) = music.as_deref().and_then(|m| mg_2da::parse_int(m.trim())) {
        filter.has.push(areas::Has::Music(n.into()));
    }
    let compiled = filter.compiled();
    let mut held = areas::HoldsCache::default();
    let chosen: Vec<&areas::AreaInfo> = listed
        .iter()
        .filter(|a| compiled.matches(a))
        .filter(|a| {
            filter.has.is_empty() || held.of(&m, a.resref, cp).is_some_and(|h| filter.holds(h))
        })
        .collect();
    if !changes.is_empty() && filter.is_empty() && !*all {
        bail!("name areas or give a filter, or pass --all to change every area");
    }
    let resrefs: Vec<mg_core::ResRef> = chosen.iter().map(|a| a.resref).collect();
    let codepage = cp;
    // What Make Placeables Static leaves dynamic, and why (read
    // before the change, by the project's rules).
    let mut left_dynamic = Vec::new();
    if *static_placeables {
        let rules = m.project_file.make_static.clone().with_scripts(&m);
        for &area in &resrefs {
            let key = ResKey::new(area, ResType::GIT);
            let Some(Ok(git)) = m.gff(&key) else { continue };
            let list = git.root.list("Placeable List").unwrap_or(&[]);
            for (i, why) in areas::static_plan_in(&git.root, &rules, codepage).kept {
                let tag = list[i].string("Tag").unwrap_or_default();
                let tag = codepage.decode(tag).into_owned();
                left_dynamic.push((area, i, tag, why.describe()));
            }
        }
    }
    // (The tiles' lights picked at random, as Aurora picks them,
    // with a number that picks them again: a dry run's are a
    // run's with it.)
    let scheme =
        changes.iter().any(|c| matches!(c, Change::LightingScheme(_) | Change::Lighting(..)));
    let seed = seed.unwrap_or_else(|| {
        use std::hash::{BuildHasher, Hasher};
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        h.write_u32(std::process::id());
        h.finish() >> 16
    });
    // A field that holds a row, given by the row's label or name
    // (`MusicDay=mus_cave`): its number, from the game's table (the
    // module's haks' over it), read only when one is so given.
    let named_row = |c: &Change| match c {
        Change::Set { field, value } => {
            areas::row_table(field).is_some() && mg_2da::parse_int(value.trim()).is_none()
        }
        _ => false,
    };
    if changes.iter().any(named_row) {
        install(cli).context("a row named, not numbered, reads the game's 2DAs")?;
        game.as_ref().context("the game's data can't be read for a row's name")?;
    }
    for c in changes.iter_mut().filter(|c| named_row(c)) {
        let Change::Set { field, value } = c else { continue };
        let (Some(table), Some(game)) = (areas::row_table(field), &game) else { continue };
        let row = game.row_of(&table, value);
        *value = row.map_err(|e| anyhow::anyhow!("{field}={value}: {e}"))?.to_string();
    }
    // (With --names: the name of the row a field's number stands for.)
    let name_of = |field: &str, v: &Option<String>| -> Option<String> {
        let (table, game) = (areas::row_table(field)?, game.as_ref()?);
        let row = mg_2da::parse_int(v.as_deref()?).filter(|_| *names)?;
        game.row_name(&table, i64::from(row))
    };
    let named = |field: &str, v: &Option<String>| match name_of(field, v) {
        Some(name) => v.as_ref().map(|v| format!("{v} ({name})")),
        None => v.clone(),
    };
    let done =
        areas::apply(&mut m, &resrefs, &changes, codepage, seed).map_err(anyhow::Error::msg)?;
    // (An area given a tag another object has: said, as `mg set`.)
    let retagged: Vec<mg_core::ResRef> =
        done.iter().filter(|c| c.what == "Tag").map(|c| c.area).collect();
    for w in edits::areas_made_twice(&m, &retagged) {
        out.note(w);
    }
    if scheme && !done.is_empty() {
        out.note(format!(
            "the tiles' lights were picked with --seed {seed} (the same with it again)"
        ));
    }
    project_file_notes(&m, &mut out);
    for n in described_notes {
        out.note(n);
    }
    let kinds = |flags: u32| {
        let word = |bit: u32, yes: &'static str, no: &'static str| {
            if flags & bit != 0 { yes } else { no }
        };
        [
            word(areas::INTERIOR, "interior", "exterior"),
            word(areas::UNDERGROUND, "underground", "above ground"),
            word(areas::NATURAL, "natural", "artificial"),
        ]
        .join(", ")
    };
    if changes.is_empty() {
        for a in &chosen {
            out.line(format!("{}\t{}\t{}\t{}", a.resref, a.name, a.tileset, kinds(a.flags)));
        }
        out.note(format!("{} of {} areas", chosen.len(), listed.len()));
    } else {
        let text = |v: &Option<String>| v.clone().unwrap_or_else(|| "(none)".into());
        for c in &done {
            out.line(format!(
                "{}\t{}\t{} -> {}",
                c.area,
                c.what,
                text(&named(&c.what, &c.from)),
                text(&named(&c.what, &c.to))
            ));
        }
        for (area, i, tag, why) in &left_dynamic {
            out.note(format!("{area}: placeable {i} {tag} left dynamic: {why}"));
        }
        let changed: std::collections::BTreeSet<_> = done.iter().map(|c| c.area).collect();
        if *dry_run {
            out.note(format!("would change {} of {} areas chosen", changed.len(), chosen.len()));
        } else {
            if !done.is_empty() {
                save_asked(cli, &was, &mut m, &mut out)?;
            }
            out.note(format!("changed {} of {} areas chosen", changed.len(), chosen.len()));
        }
    }
    out.json = json!({
        "areas": chosen.iter().map(|a| json!({
            "resref": a.resref.to_string(),
            "name": a.name,
            "tag": a.tag,
            "tileset": a.tileset.to_string(),
            "listed": a.listed,
            "interior": a.flags & areas::INTERIOR != 0,
            "underground": a.flags & areas::UNDERGROUND != 0,
            "natural": a.flags & areas::NATURAL != 0,
        })).collect::<Vec<_>>(),
        "changes": done.iter().map(|c| json!({
            "area": c.area.to_string(),
            "field": c.what,
            "from": c.from,
            "to": c.to,
            "from_name": name_of(&c.what, &c.from),
            "to_name": name_of(&c.what, &c.to),
        })).collect::<Vec<_>>(),
        "left_dynamic": left_dynamic.iter().map(|(area, i, tag, why)| json!({
            "area": area.to_string(),
            "index": i,
            "tag": tag,
            "why": why,
        })).collect::<Vec<_>>(),
        "dry_run": *dry_run,
        "seed": scheme.then_some(seed),
    });
    Ok(out)
}

fn cmd_import(
    cli: &Cli,
    module: &Path,
    paths: &[PathBuf],
    overwrite: bool,
    dry_run: bool,
) -> Result<Output> {
    use serde_json::json;
    let mut m = crate::open_module(module)?;
    // (What the save writes, for the project's plugins to see.)
    let was = m.clone();
    // One archive: its resources; else files and folders.
    let archive = match paths {
        [one] if one.is_file() && is_archive(one) => Some(std::fs::read(one)?),
        _ => None,
    };
    let incoming = match &archive {
        Some(data) => mg_module::transfer::Incoming::archive(data)?,
        None => {
            if let Some(gone) = paths.iter().find(|p| !p.exists()) {
                bail!("{}: no such file or folder", gone.display());
            }
            mg_module::transfer::Incoming::files(paths)
        }
    };
    let gi = install(cli)?;
    let mut out = Output::default();
    let rm = module_resman(&gi, &m, &mut out)?;
    let plan = mg_module::transfer::plan_import_of(&m, &incoming, &rm);
    for r in &plan.refused {
        out.note(format!("warning: not imported: {}: {}", r.what, r.why));
    }
    for r in &plan.missing {
        out.note(format!("warning: {} needs {:?} {}, found nowhere", r.from, r.kind, r.target));
    }
    for w in &plan.warnings {
        out.note(format!("warning: {w}"));
    }
    // Where the archive came from, and whether the module has moved
    // on since (said before anything is imported).
    let stamp = archive.as_deref().and_then(mg_module::transfer::archive_stamp);
    let base_warning = stamp.as_ref().and_then(|s| mg_module::stamp::compare(s, &m));
    match &stamp {
        Some(s) => out.note(format!("made from {}", s.summary())),
        None if archive.is_some() => {
            out.note("the archive doesn't say what it was made from (no stamp)")
        }
        None => {}
    }
    if let Some(w) = &base_warning {
        out.note(format!("warning: {w}"));
    }
    let s = mg_module::transfer::import_incoming(&mut m, &incoming, |_| overwrite)?;
    // Scripts that came without their compiled scripts, and those
    // that include them: compiled (with a debug file where the
    // module keeps one of any of them).
    let debug = (s.to_compile.iter()).any(|k| m.contains(&ResKey::new(k.resref, ResType::NDB)));
    let compiled = mg_module::build::compile_named_with(&mut m, &rm, &s.to_compile, None, debug);
    let failed: Vec<String> =
        (compiled.iter()).filter(|r| r.result.is_err()).map(|r| r.script.to_string()).collect();
    for r in compiled.iter().filter(|r| r.result.is_err()) {
        if let Err(e) = &r.result {
            out.note(format!("warning: {} doesn't compile: {e}", r.script));
        }
    }
    if module_changed(&was, &m) {
        keep_palettes(Some(&gi), &mut m, &was, &mut out);
        if !dry_run {
            save_asked(cli, &was, &mut m, &mut out)?;
        }
    }
    let names = |v: &[ResKey]| v.iter().map(ToString::to_string).collect::<Vec<_>>();
    out.json = json!({
        "added": names(&s.added),
        "replaced": names(&s.replaced),
        "skipped": names(&s.skipped),
        "new_areas": s.new_areas.iter().map(ToString::to_string).collect::<Vec<_>>(),
        "refused": plan.refused.iter().map(|r| json!({"file": r.what, "why": r.why}))
            .collect::<Vec<_>>(),
        "compiled": names(&s.to_compile).into_iter().filter(|n| !failed.contains(n))
            .collect::<Vec<_>>(),
        "not_compiled": failed,
        "warnings": plan.warnings,
        "stamp": stamp.as_ref().map(stamp_json),
        "base_warning": base_warning,
        "dry_run": dry_run,
    });
    if !s.skipped.is_empty() {
        out.note(format!(
            "kept the module's own (--overwrite replaces them): {}",
            names(&s.skipped).join(", ")
        ));
    }
    out.note(format!(
        "{} {} new, replaced {}, skipped {} existing{}; new areas: {:?}",
        if dry_run { "would import" } else { "imported" },
        s.added.len(),
        s.replaced.len(),
        s.skipped.len(),
        match plan.refused.len() {
            0 => String::new(),
            n => format!(", refused {n}"),
        },
        s.new_areas.iter().map(|a| a.to_string()).collect::<Vec<_>>()
    ));
    Ok(out)
}

fn cmd_minimap(cli: &Cli) -> Result<Output> {
    use mg_core::ResRef;
    use serde_json::json;
    let Cmd::Minimap { module, names, to, all, force, map_notes, size } = &cli.cmd else {
        unreachable!()
    };
    let m = crate::open_module(module)?;
    let gi = install(cli)?;
    let mut out = Output::default();
    let rm = module_resman(&gi, &m, &mut out)?;
    let codepage = mg_rules::text_codepage(&rm, game_language(&gi));
    let draw = |area: ResRef| -> Result<(mg_module::minimap::Drawn, Vec<u8>)> {
        let key = ResKey::new(area, ResType::ARE);
        let data = rm.get(&key).with_context(|| format!("{area}.are"))?;
        let are = mg_gff::Gff::read(&data)?;
        let git = match map_notes {
            true => {
                let key = ResKey::new(area, ResType::GIT);
                let data = rm.get(&key).with_context(|| format!("{area}.git"))?;
                Some(mg_gff::Gff::read(&data)?)
            }
            false => None,
        };
        let drawn = mg_module::minimap::draw(
            &rm,
            &are.root,
            git.as_ref().map(|g| &g.root),
            *size,
            codepage,
        )
        .map_err(anyhow::Error::msg)?;
        let png = mg_module::minimap::png(&drawn.image).map_err(anyhow::Error::msg)?;
        Ok((drawn, png))
    };
    let described = |area: ResRef, file: &Path, d: &mg_module::minimap::Drawn| {
        let mut j = json!({
            "area": area.to_string(),
            "file": path_text(file),
            "width": d.image.width,
            "height": d.image.height,
        });
        if *map_notes {
            j["map_notes"] = (d.notes.iter())
                .map(|(n, [x, y])| {
                    json!({ "tag": n.tag, "text": n.text, "x": x, "y": y,
                            "position": n.position })
                })
                .collect();
        }
        j
    };
    if let Some(dir) = to {
        let mut areas: Vec<ResRef> = Vec::new();
        let mut failed: Vec<(String, String)> = Vec::new();
        if *all {
            let mut keys: Vec<ResKey> = m.keys_of(ResType::ARE).copied().collect();
            keys.sort();
            areas.extend(keys.iter().map(|k| k.resref));
        }
        for name in names {
            let name = name.strip_suffix(".are").unwrap_or(name);
            match ResRef::from_str(&name.to_ascii_lowercase()) {
                Ok(a) if !areas.contains(&a) => areas.push(a),
                Ok(_) => {}
                Err(_) => failed.push((name.to_string(), "not an area name".into())),
            }
        }
        if areas.is_empty() && failed.is_empty() {
            bail!("name the areas, or pass --all for every one");
        }
        let existing: Vec<String> =
            (areas.iter()).map(|a| format!("{a}.png")).filter(|f| dir.join(f).exists()).collect();
        if !existing.is_empty() && !force {
            bail!(
                "{} has {} of these files already ({}): --force writes over them",
                dir.display(),
                existing.len(),
                existing.join(", ")
            );
        }
        std::fs::create_dir_all(dir).with_context(|| dir.display().to_string())?;
        let mut written = Vec::new();
        for area in areas {
            let path = dir.join(format!("{area}.png"));
            let wrote = draw(area).and_then(|(d, png)| {
                write_one_of_many(&path, &png)?;
                Ok(d)
            });
            match wrote {
                Ok(d) => {
                    out.line(format!("{area}\t{}", path_text(&path)));
                    written.push(described(area, &path, &d));
                }
                Err(e) => failed.push((area.to_string(), format!("{e:#}"))),
            }
        }
        for (what, why) in &failed {
            out.note(format!("error: {what}: {why}"));
        }
        out.note(format!("{} minimaps written to {}", written.len(), dir.display()));
        out.failed = !failed.is_empty();
        let failed: Vec<_> = failed.iter().map(|(a, e)| json!({ "area": a, "error": e })).collect();
        out.json = json!({ "written": written, "failed": failed });
        return Ok(out);
    }
    let [area, png] = names.as_slice() else {
        bail!("give one area and the PNG to write (AREA OUT.png), or areas and --to FOLDER");
    };
    let area = area.strip_suffix(".are").unwrap_or(area);
    let area = ResRef::from_str(&area.to_ascii_lowercase()).ok().context("not an area name")?;
    let png = Path::new(png);
    let (d, data) = draw(area)?;
    write_bytes_whole(png, &data)?;
    out.json = described(area, png, &d);
    out.note(format!("{}×{} pixels", d.image.width, d.image.height));
    if *map_notes {
        out.note(format!("{} map notes marked", d.notes.len()));
    }
    Ok(out)
}

fn cmd_find_palette(cli: &Cli) -> Result<Output> {
    let Cmd::Find { module, types, name, resref, palette_group: specs, .. } = &cli.cmd else {
        unreachable!()
    };
    let m = crate::open_module(module)?;
    let types = parse_types(
        types,
        |t| mg_rules::ObjectKind::from_restype(t).is_some(),
        "a blueprint type (utc, utp, …)",
    )?;
    let mut notes = Output::default();
    let game = game_data_if_any(cli, &m, &mut notes)
        .context("a palette group's blueprints are read from the palettes, with the game's data")?;
    let mut out =
        palette_group_found(&m, &game, specs, &types, name.as_deref(), resref.as_deref())?;
    out.notes.splice(0..0, notes.notes);
    project_file_notes(&m, &mut out);
    Ok(out)
}

fn cmd_find(cli: &Cli) -> Result<Output> {
    use serde_json::json;
    let Cmd::Find { module, types, tag, name, resref, area, placed, blueprints, fields, .. } =
        &cli.cmd
    else {
        unreachable!()
    };
    let m = crate::open_module(module)?;
    let types = parse_types(
        types,
        |t| mg_rules::ObjectKind::from_restype(t).is_some(),
        "a blueprint type (utc, utp, …)",
    )?;
    // (Names are matched and shown in the module's own letters, as
    // the module tree shows them: the talk table's where a name has
    // none of its own, another language's where it has no English.)
    let mut notes = Output::default();
    let game = game_data_if_any(cli, &m, &mut notes);
    let cp = codepage_with(cli, &m, game.as_ref());
    let mut q = mg_module::query::Query {
        types,
        tag: tag.clone(),
        name: name.clone(),
        resref: resref.clone(),
        area: area
            .as_deref()
            .map(mg_core::ResRef::from_str)
            .transpose()
            .map_err(|e| anyhow::anyhow!("{e}"))?,
        placed: if *placed {
            Some(true)
        } else if *blueprints {
            Some(false)
        } else {
            None
        },
        fields: fields
            .iter()
            .map(|f| match f.split_once('=') {
                Some((l, v)) => (l.trim().to_string(), Some(v.to_string())),
                None => (f.trim().to_string(), None),
            })
            .collect(),
        typed_fields: Vec::new(),
    };
    // A field that holds a row, given by the row's label or name
    // (`Appearance_Type=Human`): for each type the field names a
    // row of, that row's number (`Appearance` is a placeables.2da
    // row for a placeable, doortypes.2da's for a door).
    let types = match q.types.is_empty() {
        true => mg_rules::ObjectKind::ALL.map(|k| k.restype()).to_vec(),
        false => q.types.clone(),
    };
    let table_of = |t: ResType, label: &str| {
        mg_rules::rows::row_table(t.extension().unwrap_or_default(), &[], label)
    };
    let named = |(label, value): &(String, Option<String>)| {
        value.as_deref().is_some_and(|v| {
            !v.contains('*')
                && mg_2da::parse_int(v.trim()).is_none()
                && types.iter().any(|t| table_of(*t, label).is_some())
        })
    };
    if q.fields.iter().any(named) {
        let game = (game.as_ref()).context("a row named, not numbered, reads the game's 2DAs")?;
        let (rows, plain): (Vec<_>, Vec<_>) = q.fields.drain(..).partition(named);
        q.fields = plain;
        for (label, value) in rows {
            let value = value.unwrap_or_default();
            let mut values = Vec::new();
            let mut why = Vec::new();
            for &t in &types {
                let Some(table) = table_of(t, &label) else { continue };
                match game.row_of(&table, &value) {
                    Ok(row) => values.push((t, row.to_string())),
                    Err(e) => why.push(e),
                }
            }
            if values.is_empty() {
                bail!("{label}={value}: {}", why.join("; "));
            }
            q.typed_fields.push((label, values));
        }
    }
    let language = game.as_ref().map_or(mg_core::Language::ENGLISH, |g| g.language);
    let shown = |ls: &mg_core::LocString| mg_rules::shown(game.as_ref(), ls, language, cp);
    let found = mg_module::query::find_named_in(&m, &q, &shown, cp);
    let mut out = Output::new(json!({
        "found": found.iter().map(|f| json!({
            "kind": if f.placed.is_some() { "placed" } else { "blueprint" },
            "type": f.restype.extension(),
            "resref": f.resref.map(|r| r.to_lowercase().to_string()),
            "tag": f.tag,
            "name": f.name,
            "area": f.placed.map(|(a, _)| a.to_string()),
            "index": f.placed.map(|(_, i)| i),
            "position": f.position,
        })).collect::<Vec<_>>(),
    }));
    for f in &found {
        let what = format!(
            "{}\t{}\t{}\t{}",
            f.restype.extension().unwrap_or("?"),
            f.resref.map(|r| r.to_lowercase().to_string()).unwrap_or_default(),
            f.tag,
            f.name
        );
        match (f.placed, f.position) {
            (Some((a, i)), Some([x, y, z])) => {
                out.line(format!("{a}[{i}]\t{what}\t{x:.2}, {y:.2}, {z:.2}"))
            }
            (Some((a, i)), None) => out.line(format!("{a}[{i}]\t{what}")),
            _ => out.line(format!("blueprint\t{what}")),
        }
    }
    out.notes.extend(notes.notes);
    out.note(format!("{} found", found.len()));
    Ok(out)
}

fn cmd_nwsync(cli: &Cli) -> Result<Output> {
    use serde_json::json;
    let Cmd::Nwsync {
        module,
        repository,
        with_module,
        uuid,
        name,
        description,
        group_id,
        no_latest,
        limit_file_size,
        force,
        dry_run,
        level,
        write_origins,
        upload,
    } = &cli.cmd
    else {
        unreachable!()
    };
    let m = crate::open_module(module)?;
    // (The command found before anything is written.)
    let project = m
        .location
        .as_ref()
        .and_then(mg_module::project_file::ProjectFile::root_of)
        .map(Path::to_path_buf);
    let upload = match upload {
        None => None,
        Some(Some(c)) => Some(c.clone()),
        Some(None) => match m.project_file.nwsync_upload.as_ref().map(|c| c.run.clone()) {
            Some(Some(c)) => Some(c),
            Some(None) => bail!(
                "the project's [nwsync] upload names no command for this system: give \
                 one, --upload \"COMMAND\""
            ),
            None => bail!(
                "no upload command: the module's project names none ([nwsync] upload in \
                 moonglow.toml): give one, --upload \"rsync -a {{part}} \
                 you@host:/srv/nwsync/\""
            ),
        },
    };
    let gi = install(cli)?;
    let mut out = Output::default();
    let rm = module_resman(&gi, &m, &mut out)?;
    // (Its name and description in the module's letters.)
    let codepage = mg_rules::text_codepage(&rm, game_language(&gi));
    let info = mg_module::query::info_in(&m, codepage)?;
    let own_uuid = m
        .info()?
        .root
        .string("Mod_UUID")
        .map(|u| String::from_utf8_lossy(u).into_owned())
        .filter(|u| !u.is_empty());
    let uuid =
        with_module.then(|| uuid.clone().or(own_uuid).unwrap_or_else(mg_module::nwsync::new_uuid));
    let (contents, missing) =
        mg_module::nwsync::module_contents(&m, &gi, &rm, *with_module, uuid.as_deref())
            .map_err(anyhow::Error::msg)?;
    if !missing.is_empty() {
        bail!("haks not found: {}", missing.join(", "));
    }
    let o = mg_module::nwsync::Options {
        with_module: *with_module,
        name: name.clone().unwrap_or(if *with_module { info.name } else { String::new() }),
        description: description.clone().unwrap_or(if *with_module {
            info.description
        } else {
            String::new()
        }),
        uuid,
        group_id: *group_id,
        latest: !no_latest,
        limit: (*limit_file_size > 0).then(|| limit_file_size * 1024 * 1024),
        force: *force,
        dry_run: *dry_run,
        level: *level,
        origins: *write_origins,
    };
    let w = mg_module::nwsync::write(repository, &contents, &o, &mut |_, _| {})
        .map_err(anyhow::Error::msg)?;
    let parts = &mg_module::nwsync::AFTER_PUBLISHING[..if *no_latest { 2 } else { 3 }];
    let uploaded = match &upload {
        Some(_) if *dry_run => {
            out.note("nothing uploaded: a dry run");
            Vec::new()
        }
        Some(c) => nwsync_upload(repository, c, parts, project.as_deref(), cli.json, &mut out)?,
        None => Vec::new(),
    };
    out.json = json!({
        "repository": path_text(repository),
        "sha1": w.sha1,
        "files": w.files,
        "bytes": w.bytes,
        "on_disk_bytes": w.on_disk,
        "new_files": w.new_files,
        "origins": w.origins.map(|_| format!("manifests/{}.origin", w.sha1)),
        "origin_containers": w.origins,
        "dry_run": *dry_run,
        "uploaded": uploaded,
    });
    out.line(w.sha1.clone());
    out.note(format!(
        "manifest {}: {} files, {:.1} MB ({:.1} MB compressed, {} data files new){}",
        w.sha1,
        w.files,
        w.bytes as f64 / 1048576.0,
        w.on_disk as f64 / 1048576.0,
        w.new_files,
        if *dry_run { "; nothing written" } else { "" }
    ));
    if let Some(n) = w.origins {
        out.note(format!(
            "origins: {n} {} named in manifests/{}.origin{}",
            if n == 1 { "container" } else { "containers" },
            w.sha1,
            if *dry_run { " (not written: a dry run)" } else { "" }
        ));
    }
    if uploaded.is_empty() {
        out.note(format!(
            "serve {} on a web server, and start nwserver with -nwsyncurl <its address>",
            repository.display()
        ));
    } else {
        out.note(format!("uploaded: {} sent", uploaded.join(", ")));
    }
    Ok(out)
}

/// The codepage of a module's text ([`mg_rules::text_codepage`]):
/// Windows-1252, or the table of an `encoding.2da` in its haks (which
/// takes the game install to find them: without one, Windows-1252).
///
/// Found once a run for a list of haks: it takes the game's resource
/// manager and every hak's index for one table, and a command asks more
/// than once. (A command that has the game's data or a resource manager
/// for the module reads it from that: [`codepage_with`].)
fn module_codepage(cli: &Cli, m: &Module) -> Codepage {
    let haks = m.haks().unwrap_or_default();
    let mut found = CODEPAGES.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, codepage)) = found.iter().find(|(of, _)| *of == haks) {
        return *codepage;
    }
    let codepage = read_codepage(cli, &haks);
    found.push((haks, codepage));
    codepage
}

/// The codepages [`module_codepage`] found in this run, by the haks they
/// were read from (the install is one a run).
static CODEPAGES: std::sync::Mutex<Vec<(Vec<String>, Codepage)>> =
    std::sync::Mutex::new(Vec::new());

/// How often this run built a resource manager to find a codepage.
#[cfg(test)]
static CODEPAGES_READ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn read_codepage(cli: &Cli, haks: &[String]) -> Codepage {
    #[cfg(test)]
    CODEPAGES_READ.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let own = Codepage::WINDOWS_1252;
    let Ok(gi) = install(cli) else { return own };
    let Ok(mut rm) = ResMan::for_game(&gi) else { return own };
    let _ = rm.add_haks(&gi, haks);
    mg_rules::text_codepage(&rm, game_language(&gi))
}

/// [`module_codepage`] for a command that may have the game's data for
/// the module already (the same table, read from what is open: the game
/// and the haks are not opened again for it).
pub(crate) fn codepage_with(cli: &Cli, m: &Module, game: Option<&mg_rules::GameData>) -> Codepage {
    match game {
        Some(game) => game.text_codepage(),
        None => module_codepage(cli, m),
    }
}

/// The install's language (English where its code is none the game has).
fn game_language(gi: &GameInstall) -> mg_core::Language {
    mg_core::Language::from_short_code(&gi.language).unwrap_or(mg_core::Language::ENGLISH)
}

/// The plugins that look at what `mg set` or `mg apply` saves (those
/// `--plugins` names, and the project's as allowed), with the game's data
/// where there is a game. None: no plugin has a handler for a save.
fn save_guard(
    cli: &Cli,
    m: &Module,
    dirs: &[PathBuf],
    pins: &[String],
    out: &mut Output,
) -> Result<Option<plugins::SaveGuard>> {
    // (Only a module of a project has plugins of its own. A pin without a plugin named
    // is an error, said by the guard.)
    let project = m.location.as_ref().and_then(mg_module::project_file::ProjectFile::root_of);
    if dirs.is_empty() && project.is_none() && pins.is_empty() {
        return Ok(None);
    }
    let gi = install(cli).ok();
    plugins::save_guard(gi.as_ref(), m, dirs, pins, out)
}

/// Saves a module a command changed, as `mg set` saves: the project's own
/// plugins (as the builder allowed them) are asked first (`resource-saving`:
/// a refusal stops it, nothing written) and told after (`resource-saved`),
/// of what differs from `was`. Every command that changes a module's
/// resources saves through this, [`save_workspace_asked`] or a guard of
/// its own ([`save_guard`]: `mg set`, `mg apply`, `mg attach`, `mg
/// bake-walkmesh`, `mg plugin run`, `mg verify --fix`): one that saved
/// with `m.save()` wrote what the project's plugin refuses of another
/// (the manual lists them, in Plugins).
fn save_asked(cli: &Cli, was: &Module, m: &mut Module, out: &mut Output) -> Result<()> {
    let guard = save_guard(cli, m, &[], &[], out)?;
    if let Some(g) = &guard {
        g.before(was, m, out)?;
    }
    m.save()?;
    if let Some(g) = &guard {
        g.after(was, m, out);
    }
    Ok(())
}

/// [`save_asked`] for a command that edits through a workspace: what
/// differs is told from the module as it was opened.
pub(crate) fn save_workspace_asked(
    cli: &Cli,
    ws: &mut mg_edit::Workspace,
    out: &mut Output,
) -> Result<()> {
    ws.flush()?;
    let Some(guard) = save_guard(cli, &ws.module, &[], &[], out)? else {
        ws.save()?;
        return Ok(());
    };
    let was = ws.saved().clone();
    guard.before(&was, &ws.module, out)?;
    ws.save()?;
    guard.after(&was, &ws.module, out);
    Ok(())
}

/// Whether `mg import` takes `path` as an archive whose resources it
/// imports (`.erf`, or a hak or module as an ERF) rather than as a file.
fn is_archive(path: &Path) -> bool {
    let ext = path.extension().and_then(|e| e.to_str()).and_then(ResType::from_extension);
    matches!(ext, Some(ResType::ERF | ResType::HAK | ResType::MOD | ResType::NWM))
}

/// An export's stamp ([`mg_module::stamp`]) as JSON.
fn stamp_json(s: &mg_module::stamp::Stamp) -> serde_json::Value {
    serde_json::json!({
        "moonglow": s.version,
        "commit": s.commit.as_ref().map(|c| c.hash.clone()),
        "dirty": s.commit.as_ref().map(|c| c.dirty),
        "named": s.commit.as_ref().map(|c| c.named),
        "module": s.module,
        "tag": s.tag,
    })
}

/// `mg find --palette-group GROUPING/GROUP`: the group's blueprints in
/// the standard palettes (the game's and the haks') and the module's
/// custom ones the grouping is offered in, as the palette pane's Group by
/// shows them, each with its palette, Tag, name and category. Given
/// several, as the pane's Filter: in one of the groups named of each
/// grouping named (OR within a grouping, AND across them).
fn palette_group_found(
    m: &Module,
    game: &mg_rules::GameData,
    specs: &[String],
    types: &[ResType],
    name: Option<&str>,
    resref: Option<&str>,
) -> Result<Output> {
    use mg_module::palette::{BlueprintKind, Palette, PaletteName, PaletteNode};
    use mg_module::palette_groups::{Chosen, Grouping, OTHER, filter};
    let groupings = &m.project_file.palette;
    let all = || -> String {
        let all: Vec<String> =
            groupings.every().map(|g| format!("{} ({})", g.id, g.title)).collect();
        format!("the groupings are {}", all.join(", "))
    };
    // Each spec checked: its grouping and its group (or Other), named by
    // the grouping's id and the group's own name from here on.
    let mut chosen: Vec<(&Grouping, Option<usize>)> = Vec::new();
    for spec in specs {
        // (`kind/Tables`, or `Source:Game`: the grouping before the first
        // slash or colon, so a group's name may hold either.)
        let (which, group) =
            spec.find(['/', ':']).map(|at| (&spec[..at], &spec[at + 1..])).with_context(|| {
                format!(
                    "--palette-group {spec}: a grouping and one of its groups, kind/Tables or \
                     Source:Game"
                )
            })?;
        let Some(g) = groupings.find(which) else {
            bail!("--palette-group {spec}: there is no grouping {which:?}: {}", all());
        };
        let at = match group.trim() {
            o if o.eq_ignore_ascii_case(OTHER) => None,
            named => Some(g.group(named).with_context(|| {
                let names: Vec<&str> = g.groups.iter().map(|x| x.name.as_str()).collect();
                format!(
                    "--palette-group {spec}: {} has no group {named:?}: its groups are {}, and \
                     {OTHER}",
                    g.title,
                    names.join(", ")
                )
            })?),
        };
        if !chosen.iter().any(|(h, a)| h.id == g.id && *a == at) {
            chosen.push((g, at));
        }
    }
    // The groupings named, in the order first named.
    let mut named: Vec<&Grouping> = Vec::new();
    for (g, _) in &chosen {
        if !named.iter().any(|h| h.id == g.id) {
            named.push(g);
        }
    }
    let group_name = |g: &Grouping, at: Option<usize>| -> String {
        at.map_or(OTHER.to_string(), |i| g.groups[i].name.clone())
    };
    let as_chosen: Vec<Chosen> = chosen
        .iter()
        .map(|(g, at)| Chosen { grouping: g.id.clone(), group: group_name(g, *at) })
        .collect();
    let text = |n: &PaletteName| n.text(game);
    let tag = |key: &ResKey| -> String {
        let data =
            m.get(key).map(<[u8]>::to_vec).or_else(|| game.resman.get(key).ok().map(Into::into));
        data.and_then(|d| Gff::read(&d).ok())
            .and_then(|g| {
                g.root.string("Tag").map(|t| mg_module::palette::text_of(t, game.codepage()))
            })
            .unwrap_or_default()
    };
    // A palette's blueprints in its order (as `palette_groups::entries`
    // lists them), each with its name and category.
    fn walk(
        nodes: &[PaletteNode],
        path: &str,
        name: &dyn Fn(&PaletteName) -> String,
        out: &mut Vec<(mg_core::ResRef, String, String, Option<mg_module::palette::Source>)>,
    ) {
        for n in nodes {
            let here = match path {
                "" => name(&n.name),
                _ => format!("{path} / {}", name(&n.name)),
            };
            out.extend(
                n.blueprints.iter().map(|b| (b.resref, name(&b.name), here.clone(), b.source)),
            );
            walk(&n.children, &here, name, out);
        }
    }
    let mut json = Vec::new();
    let mut out = Output::default();
    for kind in BlueprintKind::ALL {
        let ext = kind.restype().extension().unwrap_or_default();
        if !named.iter().all(|g| g.offered(kind))
            || (!types.is_empty() && !types.contains(&kind.restype()))
        {
            continue;
        }
        // (Each grouping named needs one of its groups named offered here.)
        let offered = |g: &Grouping| {
            chosen.iter().any(|(h, at)| {
                h.id == g.id && at.is_none_or(|i| g.group_offered(&g.groups[i], kind))
            })
        };
        if !named.iter().all(|g| offered(g)) {
            continue;
        }
        let standard =
            (game.resman.get_named(&format!("{}palstd", kind.name()), ResType::ITP).ok())
                .and_then(|d| Gff::read(&d).ok());
        // (The custom palette as the pane's Custom shows it: the module's
        // file, or, where it has none, the one Build's Palettes would make
        // of its and its haks' blueprints.)
        let custom = match mg_module::palette::update_custom_palette(m, m, game, kind) {
            Ok(Some(made)) => Some(made),
            _ => m.gff(&kind.custom_key()).and_then(Result::ok),
        };
        for (source, palette) in [("standard", standard), ("custom", custom)] {
            let Some(palette) = palette else { continue };
            let mut entries = Vec::new();
            let mut palette = Palette::read(&palette);
            palette.find_sources(kind, Some(m), &game.resman);
            walk(&palette.nodes, "", &text, &mut entries);
            let keyed: Vec<mg_module::palette_groups::Keyed> =
                entries.iter().map(|(r, n, _, s)| (*r, n.as_str(), *s)).collect();
            let sorts: Vec<_> = named.iter().map(|g| g.sort(kind, &keyed)).collect();
            let pairs: Vec<_> = named.iter().copied().zip(&sorts).collect();
            let passed = filter(&pairs, entries.len(), &as_chosen);
            for ((b_resref, b_name, category, from), _) in
                entries.iter().zip(&passed.pass).filter(|(_, p)| **p)
            {
                let folded = mg_core::text::fold(b_name);
                let named = name.is_none_or(|n| {
                    n.split_whitespace().all(|w| folded.contains(&mg_core::text::fold(w)))
                });
                let refd = resref.is_none_or(|r| mg_module::query::glob(r, &b_resref.to_string()));
                if !named || !refd {
                    continue;
                }
                let key = ResKey::new(*b_resref, kind.restype());
                let t = tag(&key);
                let r = b_resref.to_lowercase().to_string();
                out.line(format!("{source}\t{ext}\t{r}\t{t}\t{b_name}\t{category}"));
                json.push(serde_json::json!({
                    "kind": "blueprint",
                    "type": ext,
                    "resref": r,
                    "tag": t,
                    "name": b_name,
                    "palette": source,
                    "category": category,
                    "source": from.map(mg_module::palette::Source::name),
                }));
            }
        }
    }
    // "Kind › Tables or Seats and Size › Large".
    let said: Vec<String> = named
        .iter()
        .map(|g| {
            let groups: Vec<String> = (chosen.iter().filter(|(h, _)| h.id == g.id))
                .map(|(g, at)| group_name(g, *at))
                .collect();
            format!("{} › {}", g.title, groups.join(" or "))
        })
        .collect();
    out.note(format!("{} found in {}", json.len(), said.join(" and ")));
    let (g, at) = chosen[0];
    out.json = serde_json::json!({
        "grouping": g.id,
        "title": g.title,
        "group": group_name(g, at),
        "groups": chosen
            .iter()
            .map(|(g, at)| serde_json::json!({
                "grouping": g.id,
                "title": g.title,
                "group": group_name(g, *at),
            }))
            .collect::<Vec<_>>(),
        "found": json,
    });
    Ok(out)
}

/// The game's data for a module ([`Module::game_data`]: the game, the
/// module's haks and the module, its custom talk table), what it lacks
/// said as warnings. Stops where the game, the module's hak list or one of
/// its haks can't be read.
pub(crate) fn game_data_in(
    gi: &GameInstall,
    m: &Module,
    out: &mut Output,
) -> Result<mg_rules::GameData> {
    said(m.game_data(gi)?, out)
}

/// [`game_data_in`] for a command that does without: none without a game
/// install, and what else stops it said as a warning.
pub(crate) fn game_data_if_any(
    cli: &Cli,
    m: &Module,
    out: &mut Output,
) -> Option<mg_rules::GameData> {
    let gi = install(cli).ok()?;
    game_data_in(&gi, m, out)
        .map_err(|e| out.note(format!("warning: the game's data can't be read: {e:#}")))
        .ok()
}

/// Brings the module's custom palettes up to date with the blueprints a
/// command changed (`before`: the module as the command opened it), as a
/// save in the window does (`update_custom_palettes`): `mg set`, `mg
/// apply`, `mg import`, `mg replace` and the plugins' commands from `mg
/// plugin run` keep them as `mg rename` does (`mg update-instances`
/// changes the objects placed from blueprints, not the blueprints). The
/// game is read only when a blueprint changed; without
/// it (no install), the palettes are left as they are, and that is said.
pub(crate) fn keep_palettes(
    gi: Option<&GameInstall>,
    m: &mut Module,
    before: &Module,
    out: &mut Output,
) {
    use mg_module::palette::BlueprintKind;
    // (A module without custom palettes gets none made.)
    let kept = BlueprintKind::ALL.iter().any(|k| m.contains(&k.custom_key()));
    if !kept || !mg_module::palette::blueprints_changed(m, before) {
        return;
    }
    // (What the game's data lacks is said by the command's own reading.)
    let Some(game) = gi.and_then(|gi| game_data_in(gi, m, &mut Output::default()).ok()) else {
        out.note(
            "warning: the custom palettes are not brought up to date without the game's data \
             (the next save in Moonglow or a Build does it)",
        );
        return;
    };
    match mg_module::palette::update_kept_custom_palettes(m, before, &game) {
        Ok(0) => {}
        Ok(n) => out.note(format!(
            "{n} custom palette{} brought up to date",
            if n == 1 { "" } else { "s" }
        )),
        Err(e) => out.note(format!("warning: the custom palettes: {e}")),
    }
}

/// The game's data put together for a module, with what it lacks said as
/// every command says it; a hak that can't be opened stops the command.
pub(crate) fn said(
    found: mg_module::game_data::ForModule,
    out: &mut Output,
) -> Result<mg_rules::GameData> {
    if let Some(e) = found.wrong_haks {
        return Err(e.into());
    }
    for w in found.warnings() {
        out.note(format!("warning: {w}"));
    }
    Ok(found.game)
}

/// The resman for a module: the game, the module's haks and the module.
/// [`module_resman`], without the module's NWSync content where `nwsync`
/// is false (`--no-nwsync`: as its server does, the haks from disk).
fn module_resman_as(
    gi: &GameInstall,
    m: &Module,
    out: &mut Output,
    nwsync: bool,
) -> Result<ResMan> {
    if nwsync || m.project_file.nwsync_source.is_none() {
        return module_resman(gi, m, out);
    }
    let mut without = m.clone();
    without.project_file.nwsync_source = None;
    module_resman(gi, &without, out)
}

fn module_resman(gi: &GameInstall, m: &Module, out: &mut Output) -> Result<ResMan> {
    let mut rm = ResMan::for_game(gi)?;
    // (A module whose hak list can't be read, or a hak that can't be
    // opened, stops the command.)
    m.haks()?;
    let (missing, wrong) = m.stack_onto(&mut rm, gi);
    if let Some(e) = wrong {
        return Err(e.into());
    }
    for missing in missing {
        out.note(format!("warning: {}", gi.hak_not_found(&missing)));
    }
    Ok(rm)
}

/// The resman `mg which` and `mg cat` read from: the game's, with a
/// module's haks and the module where one is given, and the archives and
/// folders given with `--hak` over them.
fn resman_with(
    cli: &Cli,
    module: Option<&Path>,
    added: &added::Added,
    out: &mut Output,
) -> Result<ResMan> {
    let gi = install(cli)?;
    let mut rm = match module {
        Some(path) => module_resman(&gi, &crate::open_module(path)?, out)?,
        None => ResMan::for_game(&gi)?,
    };
    added.stack_onto(&mut rm)?;
    Ok(rm)
}

/// A value of `mg verify --skip`: things Verify can leave out, separated
/// by commas (not within a glob's `{a,b}`).
fn verify_skip(words: &str) -> std::result::Result<String, String> {
    mg_module::doctor::Skip::parse(&mg_module::doctor::Skip::split(words))?;
    Ok(words.to_string())
}

/// `mg verify --fix`: the checks whose findings' fixes to make, and
/// whether only to say so.
struct Fixes<'a> {
    checks: &'a [String],
    dry_run: bool,
}

/// Makes the fixes of the findings of the checks asked for (each on the
/// module as it was found, a command each, held to what Verify read:
/// [`mg_edit::fix::Guard`]) and saves. The findings fixed, by place in
/// `found`, and the report's lines and JSON.
fn make_fixes(
    gi: &GameInstall,
    m: &Module,
    found: &[mg_edit::fix::Found],
    asked: &Fixes<'_>,
    declared: &[String],
    out: &mut Output,
) -> Result<(Vec<usize>, serde_json::Value, Vec<String>)> {
    use mg_edit::fix::Guard;
    // A check no one has (mistyped, or a plugin's not given): an error, so
    // that a pipeline does not read it as "nothing to fix". One there is
    // whose findings have no fix: said, and nothing to do.
    let known = |c: &str| {
        mg_module::doctor::Check::ALL.iter().any(|k| k.id() == c) || declared.iter().any(|d| d == c)
    };
    if let Some(check) = asked.checks.iter().find(|c| !known(c)) {
        let theirs = if declared.is_empty() {
            " (a plugin's check is its id, a slash and the check's, of a plugin --plugins names \
             or the project's)"
                .to_string()
        } else {
            format!(" (the plugins' are {})", declared.join(", "))
        };
        bail!("--fix {check}: there is no such check{theirs}");
    }
    let chosen: Vec<(usize, &mg_edit::fix::Fix)> = found
        .iter()
        .enumerate()
        .filter(|(_, f)| asked.checks.iter().any(|c| *c == f.finding.check))
        .filter_map(|(i, f)| Some((i, f.fix.as_ref()?)))
        .collect();
    for check in asked.checks {
        if !chosen.iter().any(|(i, _)| found[*i].finding.check == *check) {
            out.note(format!("--fix {check}: no finding of that check has a fix"));
        }
    }
    // (A fix that asks runs a plugin's command, which asks the user: not
    // here.)
    let (chosen, asking): (Vec<_>, Vec<_>) =
        chosen.into_iter().partition(|(_, f)| f.asks.is_none());
    for (i, fix) in &asking {
        let f = &found[*i].finding;
        let asks = fix.asks.as_ref().map(|a| a.command.as_str()).unwrap_or_default();
        out.note(format!(
            "warning: not fixed: {} › {}: {:?} asks (the plugin's command {asks}): make it in \
             the window, or run the command with mg plugin run",
            f.check, f.resource, fix.label
        ));
    }
    let mut guard = Guard::new(m, chosen.iter().map(|(_, f)| *f));
    let mut ws = mg_edit::Workspace::new(m.clone());
    let (mut fixed, mut made, mut refused) = (Vec::new(), Vec::new(), Vec::new());
    let mut lines = Vec::new();
    for (i, fix) in chosen {
        let f = &found[i].finding;
        let about = serde_json::json!({
            "check": f.check, "resource": f.resource.to_string(), "at": f.at,
            "label": fix.label,
        });
        let why = match guard.check(&mut ws, fix) {
            Ok(now) => ws.apply(now.command()).map_err(|e| e.to_string()),
            Err(why) => Err(why),
        };
        match why {
            Ok(()) => {
                guard.made(&mut ws, fix);
                let verb = if asked.dry_run { "would fix" } else { "fixed" };
                lines.push(format!("{verb}\t{} › {}: {}", f.check, f.resource, fix.label));
                fixed.push(i);
                made.push(about);
            }
            Err(why) => {
                out.note(format!("warning: not fixed: {} › {}: {why}", f.check, f.resource));
                let mut about = about;
                about["why"] = serde_json::json!(why);
                refused.push(about);
            }
        }
    }
    if !fixed.is_empty() && !asked.dry_run {
        // (The project's own plugins asked first, as `mg set` asks them.)
        ws.flush()?;
        let guard = plugins::save_guard(Some(gi), m, &[], &[], out)?;
        if let Some(g) = &guard {
            g.before(m, &ws.module, out)?;
        }
        ws.save()?;
        if let Some(g) = &guard {
            g.after(m, &ws.module, out);
        }
    }
    let made = serde_json::json!({ "made": made, "refused": refused, "dry_run": asked.dry_run });
    Ok((fixed, made, lines))
}

/// A fix as `mg verify --json` says it: what its button says, and its
/// edits as `mg apply` takes them.
fn fix_json(fix: &mg_edit::fix::Fix, codepage: Codepage) -> serde_json::Value {
    match mg_edit::wire::command_to_json(&fix.command(), codepage) {
        Ok(command) => serde_json::json!({ "label": fix.label, "command": command }),
        Err(e) => serde_json::json!({ "label": fix.label, "error": e.to_string() }),
    }
}

fn verify(
    gi: &GameInstall,
    path: &Path,
    show_unused: bool,
    plugins: &plugins::Chosen<'_>,
    skip: &mg_module::doctor::Skip,
    asked: &Fixes<'_>,
    times: &mut mg_module::doctor::Timings,
) -> Result<Output> {
    use mg_module::doctor::Group;
    let mut m = times.time("open the module", || crate::open_module(path))?;
    let mut out = Output::default();
    project_file_notes(&m, &mut out);
    let rm = times.time("the game and the haks", || module_resman(gi, &m, &mut out))?;
    // What is left out: --skip's and the project's (`[verify] skip`), each
    // resource word found among the module's and its custom content's
    // resources; one that leaves nothing out is said.
    let mut skip = skip.clone();
    skip.extend(&m.project_file.verify_skip, mg_module::doctor::Given::Project);
    times.time("what is left out", || skip.resolve(&rm));
    // (A word of the project's that couldn't be read is said among these,
    // as a warning, and not twice.)
    out.notes.retain(|n| !m.project_file.verify_refused.contains(n));
    (m.project_file.verify_refused_warnings().into_iter())
        .chain(skip.unmatched_warnings())
        .for_each(|w| out.note(format!("warning: {w}")));
    let skip = &skip;
    // A project's compiled scripts are build output (its tree holds only
    // sources): those its build compiles are compiled here, in memory, as
    // the window compiles them as it opens it, so a script reference is
    // satisfied by a source that compiles; one that doesn't stays "not
    // compiled". Nothing is written.
    let failed = times.time("the project's scripts compiled", || {
        mg_module::build::compiled_for_checks(&mut m, &rm)
    });
    if failed > 0 {
        out.note(format!(
            "{failed} of the project's scripts didn't compile (`mg compile` says why): what \
             names them is said not compiled"
        ));
    }
    // (Every GFF of the module read once for the unused and the missing.)
    let references = show_unused.then(|| {
        times.time("the module's references", || mg_module::verify::module_references(&m))
    });
    // (The scripts the game's tables run, as the module sees them, count
    // as used, and what the module reaches in its haks and the game names.)
    let unused = match &references {
        Some(references) => mg_module::verify::unused_in(&m, references, &rm),
        None => Vec::new(),
    };
    let read_tlk = |data: Vec<u8>| mg_tlk::Tlk::read(&data).ok();
    let (base_table, custom_table) = times.time("the talk tables", || {
        let base = std::fs::read(gi.talk_table()).ok().and_then(read_tlk);
        let language = mg_core::Language::from_short_code(&gi.language);
        let custom = match mg_module::talk::of_module(&m, &rm, &gi.tlk_dirs(), language) {
            mg_module::talk::Custom::Found { found, .. } => found.tlk().ok(),
            _ => None,
        };
        (base, custom)
    });
    let custom = custom_table.as_ref().map(|t| t.entries.len());
    let base = base_table.as_ref().map_or(0, |t| t.entries.len());
    let tlk = mg_module::doctor::TalkTables { base, custom };
    // (The shader programs that compiled, and what was found of the haks'
    // models, kept for the next run, where the window keeps its own.)
    let cache = mg_module::doctor::Cache::user();
    // (The palettes' names as the palettes show them, in the game's
    // letters.)
    let game_codepage = mg_rules::text_codepage(&rm, game_language(gi));
    let palette_name = |n: &mg_module::palette::PaletteName| match n {
        mg_module::palette::PaletteName::StrRef(r) => {
            let r = mg_core::StrRef(*r);
            let table = if r.is_custom() { custom_table.as_ref() } else { base_table.as_ref() };
            table.and_then(|t| t.text_in(r, game_codepage)).unwrap_or_default()
        }
        mg_module::palette::PaletteName::Text(t) => mg_module::palette::text_of(t, game_codepage),
    };
    // What is missing, and the custom content's problems: put together
    // where the window's Verify Module puts them together.
    let checked = mg_module::verify::Verify {
        module: &m,
        compiled: None,
        resman: &rm,
        tlk,
        custom_tlk: custom_table.as_ref(),
        codepage: game_codepage,
        palette_name: &palette_name,
        skip,
        cache: cache.as_ref(),
        references,
    };
    let (mut missing, mut findings) =
        mg_module::verify::run(checked, times, &mut |_| true).context("Verify was stopped")?;
    // The plugins' checks, beside the doctor's (none run when they are
    // left out).
    let mut declared = Vec::new();
    let theirs = if skip.group(Group::Plugins) {
        Vec::new()
    } else {
        times
            .time("plugins", || plugins::findings(gi, &m, plugins, skip, &mut out, &mut declared))?
    };
    findings.extend(theirs.iter().map(|f| f.finding.clone()));
    skip.leave_out(&mut missing, &mut findings);
    // Each finding with its fix, if it has one.
    let found = mg_edit::fix::attach_on(&m, Some(&rm), findings, &theirs);
    let codepage = game_codepage;
    let (fixed, made, fix_lines) = if asked.checks.is_empty() {
        (Vec::new(), serde_json::Value::Null, Vec::new())
    } else {
        make_fixes(gi, &m, &found, asked, &declared, &mut out)?
    };
    let findings: Vec<&mg_module::doctor::Finding> = found.iter().map(|f| &f.finding).collect();
    let errors = missing.iter().filter(|x| x.is_error()).count()
        + findings.iter().filter(|f| f.severity == mg_module::doctor::Severity::Error).count();
    let warnings = findings.len() + missing.len() - errors;
    // (An error fixed is not one left: the exit says what is.)
    let errors_left = errors
        - fixed
            .iter()
            .filter(|i| {
                !asked.dry_run && found[**i].finding.severity == mg_module::doctor::Severity::Error
            })
            .count();
    let severity = |s: mg_module::doctor::Severity| match s {
        mg_module::doctor::Severity::Error => "error",
        mg_module::doctor::Severity::Warning => "warning",
    };
    out.json = serde_json::json!({
        "module": path.display().to_string(),
        "errors": errors,
        "warnings": warnings,
        "missing": missing.iter().map(|x| serde_json::json!({
            "severity": if x.is_error() { "error" } else { "warning" },
            "category": format!("{:?}", x.category),
            "from": x.reference.from.to_string(),
            "path": x.reference.path.to_string(),
            "kind": x.reference.kind.name(),
            "target": x.reference.target.to_string(),
            "uncompiled": x.uncompiled,
            "only_userpatch": x.only_local == Some(mg_module::verify::Local::Userpatch),
            "only_in": x.only_local.map(mg_module::verify::Local::id),
            // (A sound there only as a .bmu, which the game doesn't look for.)
            "found_as": x.found_as.and_then(ResType::extension),
        })).collect::<Vec<_>>(),
        "findings": found.iter().map(|x| { let f = &x.finding; serde_json::json!({
            "severity": severity(f.severity),
            "check": f.check,
            "source": f.source,
            "resource": f.resource.to_string(),
            "at": f.at,
            "message": f.message,
            "fix": x.fix.as_ref().map(|fix| fix_json(fix, codepage)),
        })}).collect::<Vec<_>>(),
        // (A script once: `files` says which of its two the module has.)
        "unused": unused.iter().map(|u| serde_json::json!({
            "resource": u.key.to_string(),
            "files": u.script.map(|s| s.id()),
            "names": u.files().iter().map(ToString::to_string).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        // (What is left out isn't checked, nothing is counted of it: where
        // each word was given, and the resources a resource word matched.)
        "skipped": skip.words().iter().map(|w| {
            let mut said = serde_json::Map::new();
            said.insert("from".into(), skip.given(w).iter().map(|g| g.id()).collect());
            if let Some(m) = skip.matched(w) {
                said.insert("matched".into(), m.iter().map(|k| k.to_string()).collect());
            }
            if let Some(h) = skip.matched_haks(w) {
                said.insert("matched".into(), h.iter().cloned().collect());
            }
            (w.clone(), serde_json::Value::Object(said))
        }).collect::<serde_json::Map<_, _>>(),
    });
    if !made.is_null()
        && let serde_json::Value::Object(o) = &mut out.json
    {
        o.insert("fixes".into(), made);
    }
    for x in &missing {
        let what = x.what();
        let sev = if x.is_error() { "error" } else { "warning" };
        out.line(format!(
            "{sev}\t{:?}\t{}{}\t{} {} {what}",
            x.category,
            x.reference.from,
            x.reference.path,
            x.reference.kind.name(),
            x.reference.target
        ));
    }
    out.line(format!("{} missing references", missing.len()));
    for x in &found {
        let f = &x.finding;
        let at = if f.at.is_empty() { String::new() } else { format!(" {}", f.at) };
        let fix = match &x.fix {
            Some(fix) => format!(" [fix: {}; --fix {}]", fix.label, f.check),
            None => String::new(),
        };
        out.line(format!(
            "{}\t{} › {}{at}: {}{fix}",
            severity(f.severity),
            f.source,
            f.resource,
            f.message
        ));
    }
    out.line(format!("{} content problems", findings.len()));
    fix_lines.into_iter().for_each(|l| out.line(l));
    for w in skip.words() {
        out.line(format!("left out\t{w}{}: not checked", skip.about(w)));
    }
    if show_unused {
        for u in &unused {
            match u.script {
                Some(s) => out.line(format!("unused\t{}\t{}", u.key, s.words())),
                None => out.line(format!("unused\t{}", u.key)),
            }
        }
        out.line(format!("{} unused resources", unused.len()));
    }
    if errors_left > 0 {
        out.failed = true;
        out.note(format!("mg: {} has errors", path.display()));
    }
    Ok(out)
}

/// `mg model-files`'s switches.
struct ModelFiles {
    all: bool,
    force: bool,
    dry_run: bool,
}

/// `mg model-files`: the files the game draws a model or a blueprint with,
/// from the game, a module's haks and the archives and folders `--hak`
/// gives (over the rest).
fn model_files(
    gi: &GameInstall,
    what: &str,
    dir: &Path,
    module: Option<&Path>,
    added: &added::Added,
    asked: &ModelFiles,
) -> Result<Output> {
    let ModelFiles { all, force, dry_run } = *asked;
    let mut out = Output::default();
    let m = match module {
        Some(path) => crate::open_module(path)?,
        None => Module::new(),
    };
    // (The haks given are over the module's by their priority; the
    // game's tables are read from them all, once asked for.)
    let mut game = mg_rules::GameData::open(gi).context("the game data")?;
    added.stack_onto(&mut game.resman)?;
    let game = said(m.game_data_over(game, gi)?, &mut out)?;
    // (A blueprint's file and its fields, with its look's row.)
    let mut blueprint = None;
    // An area: what the game draws it with, after its own .are and .git.
    let mut own = Vec::new();
    let mut gather = mg_preview::files::Gatherer::new(&game.resman);
    let preview = match ResKey::from_filename(what) {
        Some(key) if key.restype == ResType::ARE => {
            let read = |t: ResType| {
                let key = ResKey::new(key.resref, t);
                let data = game.resman.get(&key).ok()?;
                Some((key, Gff::read(&data).ok()?.root))
            };
            let (key, are) =
                read(ResType::ARE).with_context(|| format!("{key} is found nowhere"))?;
            let git = read(ResType::GIT);
            gather.area(&game, &are, None, git.as_ref().map(|(_, s)| s));
            own.push(key);
            own.extend(git.map(|(k, _)| k));
            None
        }
        Some(key) if key.restype == ResType::MDL => {
            Some(mg_preview::Preview::model(&key.resref.to_string()))
        }
        Some(key) => {
            let data = game.resman.get(&key).with_context(|| format!("{key} is found nowhere"))?;
            let object = Gff::read(&data)?.root;
            let item = |r: mg_core::ResRef| {
                let data = game.resman.get(&ResKey::new(r, ResType::UTI)).ok()?;
                Gff::read(&data).ok()
            };
            // (A store's and a sound's markers are Aurora's alone: the
            // game draws neither.)
            use mg_rules::ObjectKind as K;
            let kind = K::from_restype(key.restype).filter(|k| !matches!(k, K::Store | K::Sound));
            let shown = mg_preview::Shown::default();
            let Some(preview) =
                kind.and_then(|k| mg_preview::of_object(&game, k, &object, &item, shown))
            else {
                bail!("{key}: give a model's name or a .utp, .utd, .uti, .utc or .utw")
            };
            let preview = preview.map_err(|e| anyhow::anyhow!("{key}: {e}"))?;
            blueprint = Some((key, object));
            Some(preview)
        }
        None => Some(mg_preview::Preview::model(what)),
    };
    if let Some(preview) = &preview {
        gather.preview(preview);
    }
    let missing = gather.missing().to_vec();
    let files = gather.into_files();
    if files.is_empty() {
        bail!("{what}: no model found");
    }
    let stock = files.iter().filter(|f| f.stock).count();
    let every = all || stock == files.len();
    // Each file to write: its name, where it is from, whether it is the
    // game's own, and its bytes (`None`: the resource of that name).
    let mut chosen: Vec<(String, String, bool, Option<Vec<u8>>)> = Vec::new();
    for key in &own {
        let origin = game.resman.origin(key).unwrap_or_default().to_string();
        chosen.push((key.to_string(), origin, false, None));
    }
    if let Some((key, object)) = &blueprint {
        let origin = game.resman.origin(key).unwrap_or_default().to_string();
        chosen.push((key.to_string(), origin, false, None));
        let kind = mg_rules::ObjectKind::from_restype(key.restype);
        if let Some(row) = kind.and_then(|k| mg_preview::files::look_row(&game, k, object)) {
            let origin = format!("{}.2da of {}", row.table, row.origin);
            chosen.push((row.file_name(), origin, false, Some(row.text.into_bytes())));
        }
    }
    chosen.extend(
        (files.iter().filter(|f| every || !f.stock))
            .map(|f| (f.key.to_string(), f.origin.clone(), f.stock, None)),
    );
    let existing: Vec<&str> =
        chosen.iter().map(|f| f.0.as_str()).filter(|name| dir.join(name).exists()).collect();
    if !existing.is_empty() && !force && !dry_run {
        bail!(
            "{} has {} of these files already ({}): --force writes over them",
            dir.display(),
            existing.len(),
            existing.join(", ")
        );
    }
    if !dry_run {
        std::fs::create_dir_all(dir)?;
    }
    for (name, origin, _, text) in &chosen {
        if !dry_run {
            match text {
                Some(text) => write_one_of_many(&dir.join(name), text)?,
                None => {
                    let key = ResKey::from_filename(name).context("a resource's name")?;
                    write_one_of_many(&key.path_in(dir)?, &game.resman.get(&key)?)?;
                }
            }
        }
        out.line(format!("{name}\t{origin}"));
    }
    let left_out = files.iter().filter(|f| !every && f.stock).count();
    out.json = serde_json::json!({
        "folder": path_text(dir),
        "written": !dry_run,
        "files": chosen
            .iter()
            .map(|(name, origin, stock, _)| serde_json::json!({
                "file": name, "from": origin, "stock": stock,
            }))
            .collect::<Vec<_>>(),
        "left_out": left_out,
        "missing": missing,
    });
    let done = if dry_run { "would be written" } else { "written" };
    out.note(match left_out {
        0 => format!("{} files {done}", chosen.len()),
        n => format!(
            "{} files {done}; {n} of the game's own left out (--all for them)",
            chosen.len()
        ),
    });
    if !missing.is_empty() {
        out.note(format!("found nowhere (the game draws it without them): {}", missing.join(", ")));
    }
    Ok(out)
}

/// `mg dialog-export --to`: each conversation named (every one, with
/// `all`) written into `dir` as `NAME.ext` in `format`, as the window's
/// Export as Ink… and the rest write them. Files of those names in the
/// folder are written over only with `force`; one that can't be written
/// (not in the module, not readable) is named with why, the rest are
/// written, and the command fails.
#[allow(clippy::too_many_arguments)]
fn dialog_export_into(
    cli: &Cli,
    m: &Module,
    names: &[String],
    all: bool,
    dir: &Path,
    format: mg_module::dialog_io::Format,
    force: bool,
    languages: &[mg_core::Language],
) -> Result<Output> {
    let mut keys: Vec<ResKey> = Vec::new();
    let mut failed: Vec<(String, String)> = Vec::new();
    if all {
        keys.extend(m.keys_of(ResType::DLG).copied());
        keys.sort();
    }
    for name in names {
        match ResKey::from_filename(name).filter(|k| k.restype == ResType::DLG) {
            Some(k) if !keys.contains(&k) => keys.push(k),
            Some(_) => {}
            None => failed.push((name.clone(), "give a conversation as name.dlg".into())),
        }
    }
    if keys.is_empty() && failed.is_empty() {
        bail!("name the conversations (name.dlg), or pass --all for every one");
    }
    let file = |k: &ResKey| format!("{}.{}", k.resref, format.extensions()[0]);
    let existing: Vec<String> =
        keys.iter().map(file).filter(|name| dir.join(name).exists()).collect();
    if !existing.is_empty() && !force {
        bail!(
            "{} has {} of these files already ({}): --force writes over them",
            dir.display(),
            existing.len(),
            existing.join(", ")
        );
    }
    std::fs::create_dir_all(dir).with_context(|| dir.display().to_string())?;
    let codepage = module_codepage(cli, m);
    let mut out = Output::default();
    let mut written = Vec::new();
    for key in &keys {
        let g = match m.gff(key) {
            None => Err(format!("{key} is not in the module")),
            Some(Err(e)) => Err(e.to_string()),
            Some(Ok(g)) => Ok(g),
        };
        let path = dir.join(file(key));
        let wrote = g.and_then(|g| {
            let text = format.write_in(&g, &key.resref.to_string(), codepage, languages);
            mg_module::write_replacing_one_of_many(&path, text.as_bytes())
                .map_err(|e| format!("{}: {e}", path.display()))
        });
        match wrote {
            Ok(()) => {
                out.line(format!("{key}\t{}", path_text(&path)));
                written.push(serde_json::json!({ "conversation": key.to_string(), "file": path_text(&path) }));
            }
            Err(e) => failed.push((key.to_string(), e)),
        }
    }
    for (what, why) in &failed {
        out.note(format!("error: {what}: {why}"));
    }
    out.note(format!(
        "{} conversations written as {} to {}",
        written.len(),
        format.name(),
        dir.display()
    ));
    out.failed = !failed.is_empty();
    out.json = serde_json::json!({
        "folder": path_text(dir),
        "format": format.name(),
        "written": written,
        "failed": failed
            .iter()
            .map(|(what, why)| serde_json::json!({ "conversation": what, "error": why }))
            .collect::<Vec<_>>(),
    });
    Ok(out)
}

/// `mg roundtrip`: a module saved and read back, and each GFF and 2DA of
/// it written anew, compared with what it was.
fn roundtrip(path: &Path, keep: Option<&Path>) -> Result<Output> {
    let original = crate::open_module(path)?;
    let copy = match keep {
        Some(k) => k.to_path_buf(),
        // (In the run's own folder: a name anyone could guess in the
        // system's temporary folder could be made, or linked, first.)
        None => mg_module::build::own_scratch_dir()?.join("roundtrip.mod"),
    };
    if keep.is_some() && copy.exists() {
        bail!("{} is there already", copy.display());
    }
    let report = mg_module::roundtrip::check(&original, &copy, keep.is_some(), &|_, _| true)
        .map_err(|e| anyhow::anyhow!(e))?;
    let mg_module::roundtrip::Report { gffs, tables, differences, unread, .. } = &report;
    let mut out = Output::new(serde_json::json!({
        "module": path_text(path),
        "resources": original.len(),
        "gffs": gffs,
        "tables": tables,
        "differences": differences
            .iter()
            .map(|(k, what)| serde_json::json!({ "resource": k, "what": what }))
            .collect::<Vec<_>>(),
        "unread": unread
            .iter()
            .map(|(k, why)| serde_json::json!({ "resource": k, "why": why }))
            .collect::<Vec<_>>(),
        "copy": keep.map(path_text),
    }));
    for (k, what) in differences {
        out.line(format!("{k}\t{what}"));
    }
    for (k, why) in unread {
        out.note(format!("warning: {k} cannot be read ({why}): kept as it is, never written anew"));
    }
    out.note(report.summary());
    out.failed = !differences.is_empty();
    Ok(out)
}

/// Annotates GFF JSON numbers for `mg gff --names`: `"row"` inside a field
/// object (`mg_rules::rows::meaning`) or `"__row"` on items of a table-indexed
/// list (such as skills or store pages), naming table rows, module `factions`,
/// animations, and talk-table strings; `path` tracks enclosing field/list labels.
fn name_rows(
    s: &mut serde_json::Map<String, serde_json::Value>,
    game: &mg_rules::GameData,
    factions: &[String],
    file_type: &str,
    path: &mut Vec<String>,
) {
    use mg_rules::rows::{list_item_name, meaning};
    use serde_json::Value as J;
    // (The struct's numbers, before any is named: an item property's
    // subtype is of the table its type names.)
    let numbers: std::collections::HashMap<String, i64> =
        s.iter().filter_map(|(l, f)| Some((l.clone(), f.get("value")?.as_i64()?))).collect();
    let sibling = |l: &str| numbers.get(l).copied();
    for (label, field) in s.iter_mut().filter(|(l, _)| !l.starts_with("__")) {
        let J::Object(field) = field else { continue };
        let outer = path.clone();
        let labels: Vec<&str> = outer.iter().map(String::as_str).collect();
        let kind = field.get("type").and_then(J::as_str).unwrap_or_default().to_string();
        match kind.as_str() {
            "struct" | "list" => {
                path.push(label.clone());
                let items: Vec<&mut J> = match field.get_mut("value") {
                    Some(J::Array(items)) => items.iter_mut().collect(),
                    Some(v @ J::Object(_)) => vec![v],
                    _ => Vec::new(),
                };
                for (i, item) in items.into_iter().enumerate() {
                    let J::Object(item) = item else { continue };
                    let id = item.get("__struct_id").and_then(J::as_u64).unwrap_or(0) as u32;
                    let name = (kind == "list")
                        .then(|| list_item_name(Some(game), file_type, &labels, label, (i, id)))
                        .flatten();
                    if let Some(name) = name {
                        item.insert("__row".into(), J::String(name));
                    }
                    name_rows(item, game, factions, file_type, path);
                }
                path.pop();
            }
            _ => {
                let Some(m) = meaning(Some(game), file_type, &labels, label, &sibling) else {
                    continue;
                };
                let value = field.get("value").and_then(J::as_i64);
                if let Some(name) = value.and_then(|v| game.meaning_name(&m, factions, v)) {
                    field.insert("row".into(), J::String(name));
                }
            }
        }
    }
}

fn gff(
    input: &Path,
    output: Option<&Path>,
    json: bool,
    cp: Codepage,
    names: Option<(&mg_rules::GameData, &[String])>,
) -> Result<Output> {
    let data = std::fs::read(input).with_context(|| input.display().to_string())?;
    if input.extension().is_some_and(|e| e.eq_ignore_ascii_case("json")) {
        let value: serde_json::Value = serde_json::from_slice(&data)?;
        let gff = mg_gff::from_json(&value, cp)?;
        let out = output.context("writing GFF needs --output")?;
        write_bytes_whole(out, &gff.to_bytes()?)?;
        return Ok(Output::new(serde_json::json!({ "written": path_text(out) })));
    }
    let is_gff = input
        .extension()
        .and_then(|e| e.to_str())
        .and_then(ResType::from_extension)
        .is_none_or(ResType::is_gff);
    if !is_gff {
        bail!("{} is not a GFF file type", input.display());
    }
    let gff = Gff::read(&data)?;
    let mut value = mg_gff::to_json(&gff, cp)?;
    if let (Some((game, factions)), serde_json::Value::Object(root)) = (names, &mut value) {
        let file_type = String::from_utf8_lossy(&gff.file_type).into_owned();
        name_rows(root, game, factions, &file_type, &mut Vec::new());
    }
    // (Written as neverwinter.nim's nwn_gff writes it, its notation of
    // floats and its string escapes: serde's spelled 2.5e-7 and 1.5e16
    // otherwise, the same values. --json gives the value itself.)
    let text = || mg_gff::to_json_text(&value, mg_gff::TextStyle::default());
    match output {
        Some(o) => {
            write_bytes_whole(o, text().as_bytes())?;
            Ok(Output::new(serde_json::json!({ "written": path_text(o) })))
        }
        // The GFF as JSON is the output, with --json or without.
        None if json => Ok(Output { json: value, document: true, ..Default::default() }),
        None => {
            let mut out = Output::default();
            out.line(text().trim_end_matches('\n'));
            Ok(out)
        }
    }
}

/// The source of the hak `packed` (its file name) that `[haks]` links it to,
/// in the moonglow.toml of the current folder or the nearest folder above
/// it; with `target` where given, else the link's.
fn hak_source(packed: &str, target: Option<&str>) -> Result<(PathBuf, Option<String>)> {
    use mg_module::project_file::{FILE_NAME, ProjectFile};
    let here = std::env::current_dir()?;
    let Some(root) = here.ancestors().find(|d| d.join(FILE_NAME).is_file()) else {
        bail!(
            "no {FILE_NAME} in {} or above it to find {packed}'s source in: give the project's \
             folder",
            here.display()
        );
    };
    let file = ProjectFile::read(root);
    let (dir, linked) = file.hak_source(packed).ok_or_else(|| {
        anyhow::anyhow!(
            "{} links no source to {packed} ([haks]): give the project's folder",
            root.join(FILE_NAME).display()
        )
    })?;
    Ok((dir, target.map(str::to_string).or(linked)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file is written whole or not at all: one that fails half way
    /// leaves what was there, and nothing beside it.
    #[test]
    fn a_file_is_written_whole_or_not_at_all() {
        let dir = mg_testkit::scratch_dir("mg-write-whole");
        let path = dir.join("out/built.mod");
        write_bytes_whole(&path, b"the last good build").unwrap();
        let failed = write_whole(&path, |file| {
            file.write_all(b"half of the ne")?;
            bail!("the disk is full")
        });
        let why = format!("{:#}", failed.unwrap_err());
        assert!(why.contains("built.mod") && why.contains("the disk is full"), "{why}");
        assert_eq!(std::fs::read(&path).unwrap(), b"the last good build");
        let beside = |dir: &Path| std::fs::read_dir(dir).unwrap().count();
        assert_eq!(beside(&dir.join("out")), 1, "no temporary file left");
        write_whole(&path, |file| Ok(file.write_all(b"the new build")?)).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"the new build");
        assert_eq!(beside(&dir.join("out")), 1);
    }

    /// A module's codepage is found once a run for its haks, however
    /// often a command asks, and is what reading it afresh gives; a
    /// command with the game's data open reads it from that.
    #[test]
    fn a_module_s_codepage_is_found_once_a_run() {
        use std::sync::atomic::Ordering::SeqCst;
        let root = mg_testkit::corpus!();
        let root = root.to_str().unwrap();
        let cli = <Cli as clap::Parser>::parse_from([
            "mg",
            "--root",
            root,
            "--no-user-dir",
            "ls",
            "x.hak",
        ]);
        let mut m = Module::new();
        let mut info = Gff::new(*b"IFO ");
        let haks = ["mg_codepage_test_hak".to_string()];
        info.root.set("Mod_HakList", mg_module::attach::hak_list(&info.root, &haks));
        m.set_info(&info).unwrap();
        assert_eq!(m.haks().unwrap(), haks);
        let before = CODEPAGES_READ.load(SeqCst);
        let first = module_codepage(&cli, &m);
        assert_eq!(CODEPAGES_READ.load(SeqCst), before + 1);
        for _ in 0..3 {
            assert_eq!(module_codepage(&cli, &m), first);
        }
        assert_eq!(CODEPAGES_READ.load(SeqCst), before + 1, "read once");
        assert_eq!(first, read_codepage(&cli, &haks));
        // With the game's data open, nothing more is built for it.
        let gi = install(&cli).unwrap();
        let game = game_data_in(&gi, &m, &mut Output::default()).unwrap();
        let read = CODEPAGES_READ.load(SeqCst);
        assert_eq!(codepage_with(&cli, &m, Some(&game)), first);
        assert_eq!(CODEPAGES_READ.load(SeqCst), read);
        assert_eq!(codepage_with(&cli, &m, None), first);
        assert_eq!(CODEPAGES_READ.load(SeqCst), read);
    }
}

/// `mg serve`, `mg test` and `mg watch` declare the server's options once
/// (`serve::ServerArgs`): each option's help is the same in all three
/// (review 5.16 CL9).
#[cfg(test)]
#[test]
fn the_server_options_are_declared_once() {
    let cli = <Cli as clap::CommandFactory>::command();
    let help = |cmd: &str, arg: &str| {
        let sub = cli.find_subcommand(cmd).expect(cmd);
        let found = sub.get_arguments().find(|a| a.get_id() == arg);
        found.and_then(|a| a.get_help()).map(|h| h.to_string()).expect(arg)
    };
    for arg in ["dir", "no_nwsync", "no_development", "env", "preload", "nwnx", "server_args"] {
        let serve = help("serve", arg);
        assert_eq!(help("test", arg), serve, "{arg}");
        assert_eq!(help("watch", arg), serve, "{arg}");
    }
    assert!(help("test", "env").contains("may be given more than once"));
}
