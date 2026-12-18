use ara1899::json::parse_input;
use ara1899::nucleo::{all_entries, demo_summary, search, summary_json};
use ara1899::web::PAGE;

#[test]
fn catalog_has_99_entries_1800_to_1898() {
    let all = all_entries();
    assert_eq!(all.len(), 99);
    assert_eq!(all.first().unwrap().n, 1800);
    assert_eq!(all.last().unwrap().n, 1898);
    for (i, e) in all.iter().enumerate() { assert_eq!(e.n, 1800 + i as u32); }
}
#[test]
fn language_counters() {
    let s = demo_summary();
    assert_eq!((s.go, s.typescript, s.python, s.rust), (25, 25, 25, 24));
    assert_eq!(s.go + s.typescript + s.python + s.rust, 99);
}
#[test]
fn search_by_text_and_language() {
    assert!(search("coffee", "").count >= 1);
    assert_eq!(search("", "Rust").count, 24);
    assert_eq!(search("1895", "").count, 1);
    assert_eq!(search("zzz-no-match", "").count, 0);
}
#[test]
fn parse_search_input_and_links() {
    let s = parse_input("{\"query\":\"glossary\",\"lang\":\"Python\"}").unwrap();
    assert!(s.count >= 1);
    assert!(summary_json(&demo_summary()).contains("https://github.com/allyxzs/ara1800"));
}
#[test]
fn page_is_trilingual() {
    for needle in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                   "ara1899-lang", "Central Transport Hub",
                   "Central de Transporte", "/api/catalog"] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
}
#[test]
fn readmes_exist_and_link() {
    let root = env!("CARGO_MANIFEST_DIR");
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(format!("{root}/{f}")).unwrap();
        assert!(text.contains("README.pt-BR.md") && text.contains("README.es.md"), "{f}");
    }
}
