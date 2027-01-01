//! Files saved under the format's earlier extension keep working as documents of their own.

use serde_json::json;

use crate::Session;

#[test]
fn a_file_with_the_earlier_extension_opens_lists_and_saves_in_place() {
    let dir = std::env::temp_dir().join(format!("veyra-legacy-extension-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let old = dir.join(format!("Poster.{}", veyra_format::LEGACY_EXTENSION.to_uppercase()));
    let path = old.to_string_lossy().into_owned();

    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    s.execute("shape.rectangle", &json!({"x": 0, "y": 0, "width": 40, "height": 30, "name": "Kept"})).unwrap();
    s.execute("file.saveAs", &json!({"path": path})).unwrap();
    assert!(veyra_format::is_native_archive_file(&mut std::fs::File::open(&old).unwrap()).unwrap(), "saved as a document, not an export");
    assert!(crate::cmd::projects::is_project_file(&old));

    use veyra_format::thumbnail::FileKind;
    assert_eq!(FileKind::of(&old), FileKind::VEYRA, "Home draws it as a document");

    let mut s = Session::new();
    s.execute("file.open", &json!({"path": path})).unwrap();
    assert!(s.doc().unwrap().nodes().any(|n| n.name == "Kept"));
    s.execute("shape.rectangle", &json!({"x": 90, "y": 0, "width": 40, "height": 30, "name": "Added"})).unwrap();
    s.execute("file.save", &json!({})).unwrap();

    let (doc, notes) = crate::cmd::file::load(&path).unwrap();
    assert!(doc.nodes().any(|n| n.name == "Added"), "saved over itself: {notes:?}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_file_that_cant_be_read_is_refused_in_this_apps_name() {
    for (name, bytes) in [("a.veyra", &b"PK\x03\x04 damaged"[..]), ("a.veyra", &b"{\"format\":\"figcraft\",\"version\":4000000000}"[..])] {
        let why = crate::cmd::file::load_bytes(bytes, name).map(|_| ()).unwrap_err().to_string();
        assert!(why.contains("VEYRA") && !why.contains("FigCraft"), "{why}");
    }
}
