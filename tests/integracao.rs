use ara1275::{grafico, json, nucleo, web};
#[test] fn demo_summary() {
    let r = nucleo::analyze(&nucleo::demo_tracks()).unwrap();
    assert_eq!(r.m1, 5.0); assert_eq!(r.m4, 2.0);
    assert!((r.m2 - 76.8).abs() < 0.05, "{}", r.m2);
    assert_eq!(r.items[0].status, "alert");
}
#[test] fn parse_and_reject_invalid() {
    let t = json::parse_tracks(nucleo::demo_json()).unwrap();
    assert_eq!(t.len(), 5);
    assert!(json::parse_tracks("{}").is_err());
    let mut bad = nucleo::demo_tracks(); bad[0].completed = 99.0;
    assert!(nucleo::analyze(&bad).is_err());
}
#[test] fn health_and_api() {
    assert_eq!(web::health(), "{\"ok\":true,\"agente\":\"ara1275\",\"porta\":12750}");
    let (code, _, body) = web::handle("GET", "/api/demo", "");
    assert_eq!(code, 200); assert!(body.contains("\"m1\":5"));
    let (code, _, _) = web::handle("POST", "/api/plan", nucleo::demo_json());
    assert_eq!(code, 200);
    let (code, _, _) = web::handle("POST", "/api/plan", "{}");
    assert_eq!(code, 400);
}
#[test] fn chart_deterministic() {
    let r = nucleo::analyze(&nucleo::demo_tracks()).unwrap();
    assert_eq!(grafico::svg(&r.items), grafico::svg(&r.items));
    assert!(grafico::svg(&r.items).contains("ARA 1275"));
}
#[test] fn trilingual_page() {
    let html = web::PAGE;
    let start = html.find("id=\"i18n-data\"").unwrap();
    let seg = &html[start..];
    let jstart = seg.find('>').unwrap() + 1;
    let jend = seg.find("</script>").unwrap();
    let data = &seg[jstart..jend];
    for lg in ["\"en\"", "\"pt\"", "\"es\""] { assert!(data.contains(lg), "{}", lg); }
    // same key count per language: count occurrences of a few shared keys
    for key in ["\"title\"", "\"subtitle\"", "\"m1\"", "\"footer\"", "\"analyze\""] {
        assert_eq!(data.matches(key).count(), 3, "key {}", key);
    }
    for lg in ["en", "pt", "es"] { assert!(html.contains(&format!("data-lang=\"{}\"", lg))); }
    assert!(html.contains("localStorage.getItem(\"ara1275-lang\") || \"en\""));
    assert!(html.contains("localStorage.setItem(\"ara1275-lang\""));
    assert!(html.contains("<html lang=\"en\">"));
    assert!(!html.contains("https://"), "no external resources");
}
#[test] fn readmes_link_each_other() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(f).unwrap();
        let head = &text[..text.len().min(1200)];
        for other in ["README.md", "README.pt-BR.md", "README.es.md"] {
            if other != f { assert!(head.contains(other), "{} links {}", f, other); }
        }
        assert!(text.contains("assets/demo.gif"));
        assert!(text.contains("127.0.0.1:12750"));
    }
}
