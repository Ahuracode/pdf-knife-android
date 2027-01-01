//! Verifies the argument vectors produced by the Android UI (ArgBuilder) for EVERY option of
//! EVERY tool form, as dumped by the JVM unit test `ArgBuilderAllOptionsTest`
//! (app/build/ui-argv/samples.json). Each argv is parsed with the original clap definition and
//! every clap argument of the subcommand must have received exactly the value typed into the form.
//!
//! Runs only when `UI_ARGV_SAMPLES` points at that file (CI runs it after the Gradle unit tests).

use clap::CommandFactory;
use pdf_knife::Cli;
use serde_json::Value;

#[test]
fn ui_argv_samples_parse_with_the_original_clap_definition() {
    let Ok(path) = std::env::var("UI_ARGV_SAMPLES") else {
        eprintln!("UI_ARGV_SAMPLES not set — skipped (run `./gradlew testDebugUnitTest` first)");
        return;
    };
    let json: Value = serde_json::from_str(&std::fs::read_to_string(&path).expect("samples file")).unwrap();
    let samples = json["samples"].as_array().unwrap();
    assert_eq!(samples.len(), 28, "one sample per subcommand");
    let mut problems = vec![];
    let mut checked = 0;
    for s in samples {
        let cmd = s["cmd"].as_str().unwrap();
        let argv: Vec<String> = s["argv"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
        let full: Vec<String> = std::iter::once("pdf-knife".to_string()).chain(argv.iter().cloned()).collect();
        let m = match Cli::command().try_get_matches_from(&full) {
            Ok(m) => m,
            Err(e) => {
                problems.push(format!("{cmd}: clap rejected {argv:?}: {e}"));
                continue;
            }
        };
        let (name, sub) = m.subcommand().unwrap();
        assert_eq!(name, cmd);
        let expect = s["expect"].as_object().unwrap();
        // every clap argument of the subcommand was filled by the form
        let cmd_def = Cli::command();
        let sc = cmd_def.find_subcommand(cmd).unwrap();
        for a in sc.get_arguments() {
            let id = a.get_id().as_str();
            if id == "help" || id == "version" {
                continue;
            }
            if !expect.contains_key(id) {
                problems.push(format!("{cmd}: clap argument `{id}` was not filled by the UI form"));
            }
        }
        for (id, want) in expect {
            let want: Vec<String> = want.as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
            let got: Vec<String> = if want == ["true"] {
                match sub.try_get_one::<bool>(id) {
                    Ok(Some(b)) => vec![b.to_string()],
                    _ => sub.get_raw(id).map(|v| v.map(|x| x.to_string_lossy().to_string()).collect()).unwrap_or_default(),
                }
            } else {
                sub.get_raw(id)
                    .or_else(|| m.get_raw(id))
                    .map(|v| v.map(|x| x.to_string_lossy().to_string()).collect())
                    .unwrap_or_default()
            };
            checked += 1;
            if got != want {
                problems.push(format!("{cmd}: `{id}` expected {want:?}, clap got {got:?} (argv {argv:?})"));
            }
        }
    }
    println!("{checked} UI option values verified against clap");
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    assert_eq!(checked, 182 + 2 * 28); // + the globals --password and --lang (0.3.2) on each of the 28 forms
}
