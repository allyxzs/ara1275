use ara1275::{grafico, json, nucleo, web};
fn print_result(r: &nucleo::Result_, lang: &str) {
    let title = match lang { "pt" => "Gestor de Treinamento Interno", "es" => "Gestor de Capacitación Interna", _ => "Internal Training Manager" };
    println!("ARA 1275 — {} (reference date 2026-12-17)", title);
    println!("tracks={} completion={:.1}% planned_hours={} at_risk={}", r.m1 as i64, r.m2, r.m3 as i64, r.m4 as i64);
    for it in &r.items { println!("- [{}] {} — {} (score {:.1})", it.status, it.name, it.detail, it.score); }
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut lang = "en".to_string(); let mut pos: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--lang" && i + 1 < args.len() { lang = args[i + 1].clone(); i += 2; }
        else { pos.push(args[i].clone()); i += 1; }
    }
    let cmd = pos.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1275 1.0.0"),
        "demo" => print_result(&nucleo::analyze(&nucleo::demo_tracks()).unwrap(), &lang),
        "plan" => {
            let path = pos.get(1).expect("usage: ara1275 plan <file.json>");
            let text = std::fs::read_to_string(path).expect("read input file");
            match json::parse_tracks(&text).and_then(|t| nucleo::analyze(&t)) {
                Ok(r) => print_result(&r, &lang),
                Err(e) => { eprintln!("error: {}", e); std::process::exit(1); }
            }
        }
        "grafico" => {
            let r = nucleo::analyze(&nucleo::demo_tracks()).unwrap();
            let svg = grafico::svg(&r.items);
            match pos.get(1) { Some(p) => std::fs::write(p, svg).expect("write chart"), None => print!("{}", svg) }
        }
        "serve" => web::serve().expect("serve"),
        _ => { eprintln!("usage: ara1275 [demo|plan <file>|grafico [path]|serve|--version] [--lang en|pt|es]"); std::process::exit(2); }
    }
}
