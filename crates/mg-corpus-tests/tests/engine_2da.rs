//! One private server run checks the editor's 2DA output and the game's
//! rules for empty cells, column names, whitespace and final rows.

use std::time::Duration;

use mg_2da::{Layout, TwoDa};
use mg_core::{Codepage, ResType};
use mg_module::table_edit::Editing;
use mg_resman::ResKey;
use mg_testkit::engine::{run_server, server_binary};
use mg_testkit::{corpus, oracle_tool, scratch_dir};

#[test]
fn engine_reads_a_table_the_editor_wrote() {
    let root = corpus!();
    if server_binary(&root).is_none() {
        eprintln!("skipped: no nwserver for this platform");
        return;
    }
    let _ = oracle_tool!("nwn_script_comp");
    let dir = scratch_dir("engine_2da");
    let cp = Codepage::default();
    let start =
        b"2DA V2.0\r\n\r\n   Label   Cost\r\n0  Bread   1\r\n1  Cheese  2\r\n2  Wine    3\r\n";
    let mut edit = Editing::new(TwoDa::parse(start, cp).unwrap());
    edit.set(0, 1, Some("15".into())).unwrap();
    edit.clear_row(1);
    let row = edit.add_rows(1);
    edit.set(row, 0, Some("Two Words".into())).unwrap();
    edit.add_column("Note").unwrap();
    edit.set(2, 2, Some("red".into())).unwrap();
    edit.paste(row, 1, "7\tlast").unwrap();
    let t = edit.table();
    let key = |name| ResKey::parse(name, ResType::TWODA).unwrap();
    let mut tables = vec![
        (key("mg_edited"), t.to_bytes(cp).unwrap()),
        (key("mg_compact"), t.to_bytes_as(cp, Layout::Compact).unwrap()),
    ];

    // Both an empty final row and a row label alone count. Blank lines
    // after them do not.
    for (name, tail) in [("mg_stars", "1 **** ****"), ("mg_label", "1")] {
        let data = format!("2DA V2.0\r\n\r\n Label Cost\r\n0 Bread 1\r\n{tail}\r\n\r\n\r\n");
        let table = TwoDa::parse(data.as_bytes(), cp).unwrap();
        assert_eq!(table.len(), 2);
        assert_eq!(TwoDa::parse(&table.to_bytes(cp).unwrap(), cp).unwrap().len(), 2);
        tables.push((key(name), data.into_bytes()));
    }
    // Quoting DEFAULT: is not enough to make it a column. "" and ****
    // have their own columns even though they mean empty in a data row.
    let mut names =
        TwoDa::new(["DEFAULT:", "A B", "", "****", "Z"].map(String::from).to_vec()).unwrap();
    names.add_row();
    for (i, v) in ["a", "b", "c", "d", "e"].iter().enumerate() {
        names.set(0, i, Some(v.to_string())).unwrap();
    }
    tables.push((key("mg_names"), names.to_bytes(cp).unwrap()));
    let spaces = b"2DA V2.0\r\r Label\r0 A\xa0\r1 B\x0b\r2 C\x0c\r\xa0\r";
    let ws = TwoDa::parse(spaces, cp).unwrap();
    assert_eq!(ws.len(), 4);
    for (i, text) in ["A\u{a0}", "B\x0b", "C\x0c"].into_iter().enumerate() {
        assert_eq!(ws.cell(i, 0), Some(text));
    }
    tables.push((key("mg_spaces"), spaces.to_vec()));

    // In random_hostile.2da, nwn_twoda skips the quoted empty cell.
    // The game reads it in place.
    let mut script = String::from(
        r#"
void main()
{
    WriteTimestampedLogEntry("MG_RESULT ADJECTIVE=[" + Get2DAString("random_hostile", "ADJECTIVE", 10) + "]");
    WriteTimestampedLogEntry("MG_RESULT GREETING=[" + Get2DAString("random_hostile", "GREETING", 10) + "]");
    WriteTimestampedLogEntry("MG_ROWS " + IntToString(Get2DARowCount("mg_stars")) + " " + IntToString(Get2DARowCount("mg_label")) + " " + IntToString(Get2DARowCount("mg_spaces")));
    int i;
    for (i = 0; i < 3; i++)
        WriteTimestampedLogEntry("MG_LEN " + IntToString(GetStringLength(Get2DAString("mg_spaces", "Label", i))));
"#,
    );
    let mut expected = Vec::new();
    for (name, table) in [("mg_edited", t), ("mg_compact", t), ("mg_names", &names)] {
        for r in 0..=table.len() {
            for c in table.columns() {
                let tag = format!("{name}.{r}.{c}");
                script += &format!(
                    "    WriteTimestampedLogEntry(\"MG_CELL {tag}=[\" + Get2DAString(\"{name}\", \"{c}\", {r}) + \"]\");\n"
                );
                expected.push(format!("{tag}=[{}]", table.get(r, c).unwrap_or_default()));
            }
        }
    }
    script += "    WriteTimestampedLogEntry(\"MG_DONE\");\n}\n";
    crate::common::probe_module(&root, &dir, "mg_edited_p", &script, &["id_resources"], &tables);
    let run = run_server(&root, &dir, "mg_edited_p", "MG_DONE", Duration::from_secs(120)).unwrap();
    assert!(run.finished, "{:?}", run.why);
    assert_eq!(run.values("MG_RESULT"), ["ADJECTIVE=[trivial]", "GREETING=[]"]);
    assert_eq!(run.values("MG_ROWS"), ["2 2 4"]);
    assert_eq!(run.values("MG_LEN"), ["2", "2", "2"]);
    let cells = run.values("MG_CELL");
    assert_eq!(cells, expected);
    assert!(cells.iter().any(|v| v == "mg_edited.3.Label=[Two Words]"));
    assert!(cells.iter().any(|v| v == "mg_edited.1.Label=[]"));
}
