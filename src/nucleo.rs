//! Rice and grains guide: water ratios, cooking and resting times.
use crate::json::{escape, fmt_num, get_number, get_string};

pub struct Grain {
    pub ratio: f64, // water cups per dry cup (absorption)
    pub cook_min: f64,
    pub rest_min: f64,
    pub yield_factor: f64, // cooked cups per dry cup
}

pub fn grain(name: &str) -> Option<Grain> {
    Some(match name {
        "jasmine" => Grain { ratio: 1.25, cook_min: 18.0, rest_min: 10.0, yield_factor: 3.0 },
        "basmati" => Grain { ratio: 1.5, cook_min: 15.0, rest_min: 10.0, yield_factor: 3.2 },
        "brown" => Grain { ratio: 2.0, cook_min: 45.0, rest_min: 10.0, yield_factor: 2.8 },
        "arborio" => Grain { ratio: 3.5, cook_min: 20.0, rest_min: 5.0, yield_factor: 3.0 },
        "quinoa" => Grain { ratio: 1.75, cook_min: 15.0, rest_min: 5.0, yield_factor: 3.0 },
        "wild" => Grain { ratio: 3.0, cook_min: 50.0, rest_min: 10.0, yield_factor: 3.5 },
        _ => return None,
    })
}

#[derive(Debug, Clone)]
pub struct RiceInput {
    pub grain: String,
    pub dry_cups: f64,
    pub method: String,
}

#[derive(Debug, Clone)]
pub struct RiceResult {
    pub grain: String,
    pub method: String,
    pub dry_cups: f64,
    pub ratio: f64,
    pub water_ml: f64,
    pub cook_min: f64,
    pub rest_min: f64,
    pub cooked_cups: f64,
    pub servings: f64,
    pub warnings: Vec<String>,
}

pub fn demo_input() -> RiceInput {
    RiceInput { grain: "jasmine".into(), dry_cups: 2.0, method: "absorption".into() }
}

pub fn parse_input(src: &str) -> Result<RiceInput, String> {
    Ok(RiceInput {
        grain: get_string(src, "grain").ok_or("missing grain")?,
        dry_cups: get_number(src, "dry_cups").ok_or("missing dry_cups")?,
        method: get_string(src, "method").ok_or("missing method")?,
    })
}

fn round1(v: f64) -> f64 { (v * 10.0).round() / 10.0 }
fn round2(v: f64) -> f64 { (v * 100.0).round() / 100.0 }

pub fn plan_rice(input: &RiceInput) -> Result<RiceResult, String> {
    let spec = grain(&input.grain).ok_or_else(|| format!("unknown grain: {}", input.grain))?;
    if input.dry_cups <= 0.0 || input.dry_cups > 50.0 {
        return Err("dry_cups must be in (0, 50]".into());
    }
    let mut warnings: Vec<String> = Vec::new();
    let (ratio, cook, rest) = match input.method.as_str() {
        "absorption" => (spec.ratio, spec.cook_min, spec.rest_min),
        "rice_cooker" => (spec.ratio * 0.95, spec.cook_min, spec.rest_min),
        "pasta_method" => {
            warnings.push("drain".into());
            (spec.ratio.max(4.0), (spec.cook_min - 2.0).max(5.0), 0.0)
        }
        other => return Err(format!("unknown method: {}", other)),
    };
    match input.grain.as_str() {
        "brown" => warnings.push("soak_brown".into()),
        "quinoa" => warnings.push("rinse_quinoa".into()),
        "arborio" => warnings.push("stir_arborio".into()),
        _ => {}
    }
    let cooked = round2(input.dry_cups * spec.yield_factor);
    Ok(RiceResult {
        grain: input.grain.clone(),
        method: input.method.clone(),
        dry_cups: input.dry_cups,
        ratio: round2(ratio),
        water_ml: round1(input.dry_cups * ratio * 240.0),
        cook_min: cook,
        rest_min: rest,
        cooked_cups: cooked,
        servings: round1(cooked / 0.75),
        warnings,
    })
}

pub fn result_json(r: &RiceResult) -> String {
    let warnings: Vec<String> = r.warnings.iter().map(|w| format!("\"{}\"", escape(w))).collect();
    format!(
        "{{\"grain\":\"{}\",\"method\":\"{}\",\"dry_cups\":{},\"ratio\":{},\"water_ml\":{},\"cook_min\":{},\"rest_min\":{},\"cooked_cups\":{},\"servings\":{},\"warnings\":[{}]}}",
        escape(&r.grain), escape(&r.method), fmt_num(r.dry_cups), fmt_num(r.ratio),
        fmt_num(r.water_ml), fmt_num(r.cook_min), fmt_num(r.rest_min),
        fmt_num(r.cooked_cups), fmt_num(r.servings), warnings.join(","))
}

pub fn result_json_pretty(r: &RiceResult) -> String {
    let warnings: Vec<String> = r.warnings.iter().map(|w| format!("\"{}\"", escape(w))).collect();
    format!(
        "{{\n  \"grain\": \"{}\",\n  \"method\": \"{}\",\n  \"dry_cups\": {},\n  \"ratio\": {},\n  \"water_ml\": {},\n  \"cook_min\": {},\n  \"rest_min\": {},\n  \"cooked_cups\": {},\n  \"servings\": {},\n  \"warnings\": [{}]\n}}",
        escape(&r.grain), escape(&r.method), fmt_num(r.dry_cups), fmt_num(r.ratio),
        fmt_num(r.water_ml), fmt_num(r.cook_min), fmt_num(r.rest_min),
        fmt_num(r.cooked_cups), fmt_num(r.servings),
        if warnings.is_empty() { String::new() } else { format!("\n    {}\n  ", warnings.join(",\n    ")) })
}
