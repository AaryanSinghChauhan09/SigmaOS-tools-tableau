//! SigmaOS-tools-tableau — workbook spec DSL CLI.
//!
//! Spec file lines:
//!   datasource <name> <conn-type>
//!   field <datasource> <field>
//!   worksheet <name> <datasource>
//!   rows <worksheet> <field-expr>
//!   cols <worksheet> <field-expr>
//! Prints a workbook summary (datasources, fields, configured sheets).

use std::collections::HashMap;
use std::io::Write;
use std::process::ExitCode;
use tools_tableau::{DataSource, Worksheet};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 2 || args[0] != "workbook" {
        eprintln!("usage: tableau workbook <spec-file>");
        return ExitCode::from(2);
    }
    let text = match std::fs::read_to_string(&args[1]) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("error reading {}: {e}", args[1]);
            return ExitCode::FAILURE;
        }
    };
    let mut datasources: HashMap<String, DataSource> = HashMap::new();
    let mut order: Vec<String> = Vec::new();
    let mut sheets: HashMap<String, Worksheet> = HashMap::new();
    let mut sheet_order: Vec<String> = Vec::new();
    for (lineno, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut it = line.split_whitespace();
        let err = |m: &str| {
            eprintln!("{}:{}: {m}", args[1], lineno + 1);
            ExitCode::FAILURE
        };
        let directive = it.next().unwrap();
        match directive {
            "datasource" => {
                let (Some(n), Some(c)) = (it.next(), it.next()) else {
                    return err("datasource needs <name> <conn-type>");
                };
                datasources.insert(n.to_string(), DataSource::new(n, c));
                order.push(n.to_string());
            }
            "field" => {
                let (Some(ds), Some(f)) = (it.next(), it.next()) else {
                    return err("field needs <datasource> <field>");
                };
                match datasources.get_mut(ds) {
                    Some(d) => d.add_field(f),
                    None => return err(&format!("unknown datasource: {ds}")),
                }
            }
            "worksheet" => {
                let (Some(n), Some(ds)) = (it.next(), it.next()) else {
                    return err("worksheet needs <name> <datasource>");
                };
                if !datasources.contains_key(ds) {
                    return err(&format!("unknown datasource: {ds}"));
                }
                sheets.insert(n.to_string(), Worksheet::new(n, ds));
                sheet_order.push(n.to_string());
            }
            d @ ("rows" | "cols") => {
                let (Some(w), Some(f)) = (it.next(), it.next()) else {
                    return err("rows/cols need <worksheet> <field-expr>");
                };
                match sheets.get_mut(w) {
                    Some(s) => {
                        if d == "cols" {
                            s.set_cols(f);
                        } else {
                            s.set_rows(f);
                        }
                    }
                    None => return err(&format!("unknown worksheet: {w}")),
                }
            }
            other => return err(&format!("unknown directive: {other}")),
        }
    }
    let out = std::io::stdout();
    let mut w = out.lock();
    for n in &order {
        let d = &datasources[n];
        writeln!(
            w,
            "datasource {} ({}) fields={}",
            d.name,
            d.connection_type,
            d.field_count()
        )
        .ok();
    }
    for n in &sheet_order {
        let s = &sheets[n];
        writeln!(
            w,
            "worksheet {} on {} rows={:?} cols={:?} configured={}",
            s.name,
            s.datasource,
            s.rows_field,
            s.cols_field,
            s.is_configured()
        )
        .ok();
    }
    ExitCode::SUCCESS
}
