//! Guarantees that the Android UI spec (spec/tools.json, generated from spec/spec.py)
//! covers EVERY subcommand and EVERY argument of the original pdf-knife clap CLI,
//! with a compatible kind, and nothing that does not exist.

use clap::{ArgAction, CommandFactory};
use pdf_knife::Cli;
use serde_json::Value;
use std::collections::BTreeSet;

fn spec() -> Value {
    serde_json::from_str(include_str!("../../spec/tools.json")).expect("valid spec json")
}

#[test]
fn every_cli_subcommand_and_argument_is_in_the_android_spec() {
    let spec = spec();
    let tools = spec["tools"].as_array().unwrap();
    let cmd = Cli::command();
    let mut problems = Vec::new();

    let cli_cmds: BTreeSet<String> = cmd.get_subcommands().map(|s| s.get_name().to_string()).collect();
    let spec_cmds: BTreeSet<String> =
        tools.iter().map(|t| t["cmd"].as_str().unwrap().to_string()).collect();
    for c in cli_cmds.difference(&spec_cmds) {
        problems.push(format!("subcommand `{c}` missing from Android spec"));
    }
    for c in spec_cmds.difference(&cli_cmds) {
        problems.push(format!("spec has unknown subcommand `{c}`"));
    }

    for sub in cmd.get_subcommands() {
        let name = sub.get_name();
        let Some(tool) = tools.iter().find(|t| t["cmd"] == name) else { continue };
        let sargs = tool["args"].as_array().unwrap();
        let mut seen = BTreeSet::new();
        for arg in sub.get_arguments() {
            let id = arg.get_id().as_str();
            if id == "help" || id == "version" || arg.is_global_set() {
                continue;
            }
            seen.insert(id.to_string());
            let Some(sa) = sargs.iter().find(|a| a["id"] == id) else {
                problems.push(format!("{name}: argument `{id}` missing from Android spec"));
                continue;
            };
            let kind = sa["kind"].as_str().unwrap();
            if arg.is_positional() {
                if !sa["positional"].as_bool().unwrap() {
                    problems.push(format!("{name}: `{id}` is positional in the CLI"));
                }
            } else {
                let long = format!("--{}", arg.get_long().unwrap());
                if sa["flag"].as_str() != Some(long.as_str()) {
                    problems.push(format!("{name}: `{id}` flag mismatch (cli {long}, spec {:?})", sa["flag"]));
                }
            }
            let ok = match arg.get_action() {
                ArgAction::SetTrue => kind == "switch",
                ArgAction::Append => {
                    let fixed = arg.get_num_args().map(|r| r.min_values() == r.max_values()).unwrap_or(false)
                        && arg.get_num_args().unwrap().min_values() > 1;
                    if fixed {
                        kind == "fixed"
                            && sa["n"].as_u64() == Some(arg.get_num_args().unwrap().min_values() as u64)
                    } else {
                        matches!(kind, "list" | "in_files")
                    }
                }
                ArgAction::Set => !matches!(kind, "switch" | "list" | "fixed" | "in_files"),
                _ => false,
            };
            if !ok {
                problems.push(format!("{name}: `{id}` kind `{kind}` incompatible with clap action {:?}", arg.get_action()));
            }
            let req = arg.is_required_set();
            if req && arg.is_positional() == false && !matches!(kind, "in_file" | "out_file" | "text" | "int") {
                problems.push(format!("{name}: required `{id}` has kind {kind}"));
            }
        }
        for sa in sargs {
            let id = sa["id"].as_str().unwrap();
            if !seen.contains(id) {
                problems.push(format!("{name}: spec argument `{id}` does not exist in the CLI"));
            }
        }
    }

    // global options
    let globals: Vec<String> = cmd
        .get_arguments()
        .filter(|a| a.is_global_set())
        .map(|a| a.get_id().to_string())
        .collect();
    for g in &globals {
        if !spec["global"].as_array().unwrap().iter().any(|a| a["id"] == g.as_str()) {
            problems.push(format!("global option `{g}` missing from Android spec"));
        }
    }

    assert!(problems.is_empty(), "Android spec does not match the CLI:\n{}", problems.join("\n"));
}

/// The app encodes list values as repeated `--flag=value` and single values as `--flag=value`.
/// Make sure the original parser accepts that, including values starting with '-'.
#[test]
fn app_argument_encoding_is_accepted_by_original_parser() {
    use clap::Parser;
    use pdf_knife::Commands;
    let cli = Cli::try_parse_from([
        "pdf-knife", "patch-op", "--input=/a.pdf", "--output=/b.pdf", "--page=1", "--index=3",
        "--operands=-10", "--operands=Hello World", "--operands=/F1", "--password=x",
    ])
    .unwrap();
    assert_eq!(cli.password.as_deref(), Some("x"));
    match cli.command {
        Commands::PatchOp { operands, index, .. } => {
            assert_eq!(index, 3);
            assert_eq!(operands, vec!["-10", "Hello World", "/F1"]);
        }
        _ => panic!(),
    }
    let cli = Cli::try_parse_from([
        "pdf-knife", "remove-watermark", "--input=/a.pdf", "--output=/b.pdf", "--keyword=水印",
        "--keyword=DRAFT", "--res-del=-1-3", "--res-skip=-1", "--opacity-threshold=0.5", "--annot",
    ])
    .unwrap();
    match cli.command {
        Commands::RemoveWatermark { keyword, res_del, res_skip, opacity_threshold, annot, .. } => {
            assert_eq!(keyword, vec!["水印", "DRAFT"]);
            assert_eq!(res_del.as_deref(), Some("-1-3"));
            assert_eq!(res_skip.as_deref(), Some("-1"));
            assert!((opacity_threshold - 0.5).abs() < 1e-6);
            assert!(annot);
        }
        _ => panic!(),
    }
    let cli = Cli::try_parse_from([
        "pdf-knife", "merge", "/a.pdf", "/b.pdf", "--pages=1-2", "--pages=3", "--output=/o.pdf",
    ])
    .unwrap();
    match cli.command {
        Commands::Merge { inputs, pages, .. } => {
            assert_eq!(inputs.len(), 2);
            assert_eq!(pages, vec!["1-2", "3"]);
        }
        _ => panic!(),
    }
    let cli = Cli::try_parse_from([
        "pdf-knife", "page-info", "/a.pdf", "--set-box=CropBox", "--rect", "-10", "0", "595.5", "842",
        "--output=/o.pdf",
    ])
    .unwrap();
    match cli.command {
        Commands::PageInfo { rect, .. } => assert_eq!(rect, vec![-10.0, 0.0, 595.5, 842.0]),
        _ => panic!(),
    }
    let cli = Cli::try_parse_from([
        "pdf-knife", "page-op", "/a.pdf", "/b.pdf", "--delete=3", "--delete=5", "--rotate=1:90",
    ])
    .unwrap();
    match cli.command {
        Commands::PageOp { delete, rotate, .. } => {
            assert_eq!(delete, vec![3, 5]);
            assert_eq!(rotate, vec!["1:90"]);
        }
        _ => panic!(),
    }
    let cli = Cli::try_parse_from([
        "pdf-knife", "delete-ops", "/a.pdf", "/b.pdf", "--range", "10", "20", "--skip=12",
    ])
    .unwrap();
    match cli.command {
        Commands::DeleteOps { range, skip, .. } => {
            assert_eq!(range, vec![10, 20]);
            assert_eq!(skip, vec![12]);
        }
        _ => panic!(),
    }
    let cli = Cli::try_parse_from(["pdf-knife", "replace", "/a", "/b", "--old=x", "--new="]).unwrap();
    match cli.command {
        Commands::Replace { new, .. } => assert_eq!(new, ""),
        _ => panic!(),
    }
}
