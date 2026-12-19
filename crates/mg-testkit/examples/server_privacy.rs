//! Keeps a test server up for 25 seconds and prints its network log, to
//! check that test servers never register on the public server list.
//!
//!     cargo run -p mg-testkit --example server_privacy
fn main() {
    let root = mg_testkit::nwn_root().expect("no game install");
    let dir = mg_testkit::scratch_dir("server_privacy");
    std::fs::create_dir_all(dir.join("modules")).unwrap();
    std::fs::copy(root.join("data/mod/Neverwinter Chess.mod"), dir.join("modules/chess.mod"))
        .unwrap();
    let run = mg_testkit::engine::run_server(
        &root,
        &dir,
        "chess",
        "NEVER_LOGGED",
        std::time::Duration::from_secs(25),
    )
    .unwrap();
    assert!(!run.finished);
    let server = mg_serve::server_binary(&root).unwrap();
    let logs = mg_serve::logs_dir(&server, &dir);
    let engine_log = std::fs::read(logs.join("nwengineLog.txt")).expect("engine log");
    let engine_log = String::from_utf8_lossy(&engine_log);
    assert!(engine_log.contains("UDP initialised on port"), "no server network log");
    assert!(run.log.contains("Loading Module: chess"), "no server startup log");
    // Only the Windows server writes its options to the server log.
    if cfg!(windows) {
        assert!(run.log.contains("Post Game To Internet: NO"), "private listing not confirmed");
        assert!(run.log.contains("Player Password: YES"), "password not confirmed");
    }
    for l in engine_log
        .lines()
        .filter(|l| l.contains("Network") || l.contains("Masterserver") || l.contains("listing"))
    {
        println!("{l}");
    }
    let listed = engine_log.contains("visible on public listing");
    println!("publicly listed: {listed}");
    assert!(!listed, "the test server registered on the public list");
}
