use ara1911::grafico::grafico_svg;
use ara1911::nucleo::{demo_input, parse_input, plan_rice, RiceInput};
use ara1911::web::PAGE;
use std::io::{BufRead, BufReader, Read, Write};

fn input(grain: &str, cups: f64, method: &str) -> RiceInput {
    RiceInput { grain: grain.into(), dry_cups: cups, method: method.into() }
}

#[test]
fn demo_jasmine() {
    let r = plan_rice(&demo_input()).unwrap();
    assert_eq!(r.water_ml, 600.0);
    assert_eq!(r.ratio, 1.25);
    assert_eq!(r.cook_min, 18.0);
    assert_eq!(r.rest_min, 10.0);
    assert_eq!(r.cooked_cups, 6.0);
    assert_eq!(r.servings, 8.0);
    assert!(r.warnings.is_empty());
}

#[test]
fn methods_and_warnings() {
    let cooker = plan_rice(&input("basmati", 1.0, "rice_cooker")).unwrap();
    assert_eq!(cooker.water_ml, 342.0); // 1.5*0.95*240
    let pasta = plan_rice(&input("jasmine", 1.0, "pasta_method")).unwrap();
    assert_eq!(pasta.water_ml, 960.0);
    assert_eq!(pasta.rest_min, 0.0);
    assert!(pasta.warnings.iter().any(|w| w == "drain"));
    let brown = plan_rice(&input("brown", 2.0, "absorption")).unwrap();
    assert_eq!(brown.water_ml, 960.0);
    assert!(brown.warnings.iter().any(|w| w == "soak_brown"));
    let quinoa = plan_rice(&input("quinoa", 1.0, "absorption")).unwrap();
    assert!(quinoa.warnings.iter().any(|w| w == "rinse_quinoa"));
}

#[test]
fn validation_and_parse() {
    assert!(plan_rice(&input("couscous", 1.0, "absorption")).is_err());
    assert!(plan_rice(&input("jasmine", 0.0, "absorption")).is_err());
    assert!(plan_rice(&input("jasmine", 1.0, "microwave")).is_err());
    let parsed = parse_input("{\"grain\": \"wild\", \"dry_cups\": 1.5, \"method\": \"absorption\"}").unwrap();
    assert_eq!(plan_rice(&parsed).unwrap().water_ml, 1080.0);
}

#[test]
fn grafico_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("<svg"));
}

fn i18n_keys(segment: &str) -> Vec<String> {
    let mut keys = Vec::new();
    let bytes: Vec<char> = segment.chars().collect();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == '"' {
            let mut j = i + 1;
            let mut s = String::new();
            while j < bytes.len() && bytes[j] != '"' {
                if bytes[j] == '\\' { j += 1; }
                if j < bytes.len() { s.push(bytes[j]); j += 1; }
            }
            let mut k = j + 1;
            while k < bytes.len() && bytes[k] == ' ' { k += 1; }
            if k < bytes.len() && bytes[k] == ':' { keys.push(s); }
            i = j + 1;
        } else {
            i += 1;
        }
    }
    keys
}

#[test]
fn page_i18n_parity() {
    let raw = PAGE.split("var I18N=").nth(1).unwrap().split(";\nvar FIELDS").next().unwrap();
    let en = raw.split("\"en\": {").nth(1).unwrap().split("}, \"pt\"").next().unwrap();
    let pt = raw.split("\"pt\": {").nth(1).unwrap().split("}, \"es\"").next().unwrap();
    let es = raw.split("\"es\": {").nth(1).unwrap().split("}}").next().unwrap();
    let (mut a, mut b, mut c) = (i18n_keys(en), i18n_keys(pt), i18n_keys(es));
    a.sort(); b.sort(); c.sort();
    assert_eq!(a, b);
    assert_eq!(a, c);
    assert!(PAGE.contains("localStorage"));
    for lab in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\""] {
        assert!(PAGE.contains(lab), "{}", lab);
    }
}

#[test]
fn readmes_link_each_other() {
    let root = env!("CARGO_MANIFEST_DIR");
    for name in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(format!("{}/{}", root, name)).unwrap();
        for other in ["README.md", "README.pt-BR.md", "README.es.md"] {
            assert!(text.contains(other), "{} -> {}", name, other);
        }
    }
}

#[test]
fn server_health_and_demo() {
    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_ara1911"))
        .arg("serve")
        .env("ARA_PORT", "0")
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let stdout = child.stdout.take().unwrap();
    let mut line = String::new();
    BufReader::new(stdout).read_line(&mut line).unwrap();
    let port: u16 = line.trim().rsplit(':').next().unwrap().parse().unwrap();
    let get = |path: &str| -> String {
        let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        write!(s, "GET {} HTTP/1.1\r\nHost: localhost\r\n\r\n", path).unwrap();
        let mut out = String::new();
        s.read_to_string(&mut out).unwrap();
        out
    };
    let health = get("/api/health");
    assert!(health.contains("\"ok\":true"), "{}", health);
    assert!(health.contains("\"agente\":\"ara1911\""), "{}", health);
    let demo = get("/api/demo");
    assert!(demo.contains("\"jasmine\""), "{}", demo);
    let _ = child.kill();
}
