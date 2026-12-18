use ara1887::nucleo::{analyze_input, build_deck, demo_deck, i18n_keys, PHRASES};
use ara1887::web::pagina_html;

#[test]
fn demo_deck_has_30_cards_and_mastery() {
    let d = demo_deck();
    assert_eq!(d.cards.len(), 30);
    assert_eq!(d.known_count, 6);
    assert_eq!(d.mastery, 20);
    assert!(d.next.is_some());
    // unknown cards come first in study order
    assert!(!d.cards[0].1);
    assert!(d.cards.last().unwrap().1);
}

#[test]
fn category_filter_and_all_phrases_trilingual() {
    let d = build_deck("emergency", &[]).unwrap();
    assert_eq!(d.cards.len(), 5);
    for p in PHRASES {
        assert!(!p.en.is_empty() && !p.pt.is_empty() && !p.es.is_empty() && !p.pron.is_empty());
    }
    assert!(build_deck("moon", &[]).is_err());
}

#[test]
fn analyze_input_parses_json() {
    let json = analyze_input(r#"{"category":"food","known":["water","the-bill"]}"#).unwrap();
    assert!(json.contains("\"total\":5"));
    assert!(json.contains("\"knownCount\":2"));
    assert!(json.contains("\"mastery\":40"));
}

#[test]
fn i18n_same_keys_and_page_wiring() {
    assert_eq!(i18n_keys("en"), i18n_keys("pt"));
    assert_eq!(i18n_keys("en"), i18n_keys("es"));
    assert!(!i18n_keys("en").is_empty());
    let html = pagina_html();
    for want in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                 "localStorage.getItem(\"ara1887-lang\") || \"en\"", "<html lang=\"en\">"] {
        assert!(html.contains(want), "page missing {want}");
    }
    assert!(!html.contains("https://"), "external resource in page");
}

#[test]
fn readmes_link_each_other() {
    let files = ["README.md", "README.pt-BR.md", "README.es.md"];
    for f in files {
        let text = std::fs::read_to_string(f).unwrap_or_else(|_| panic!("{f} missing"));
        let head = &text[..text.len().min(1200)];
        for other in files {
            if other != f {
                assert!(head.contains(other), "{f} must link {other} at top");
            }
        }
        assert!(text.contains("assets/demo.gif"));
        assert!(text.contains("127.0.0.1:18870"));
    }
}
