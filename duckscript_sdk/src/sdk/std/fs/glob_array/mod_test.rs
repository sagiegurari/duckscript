use super::*;
use crate::test;
use crate::test::CommandValidation;
use crate::utils::state::get_handles_sub_state;

#[test]
fn common_functions() {
    test::test_common_command_functions(create(""));
}

#[test]
fn run_no_pattern_provided() {
    test::run_script_and_error(vec![create("")], "out = glob_array", "out");
}

#[test]
fn run_results_found() {
    let mut result = fsio::directory::create("./target/_duckscript/glob/1/dir1/dir12");
    assert!(result.is_ok());
    result = fsio::directory::create("./target/_duckscript/glob/1/dir2");
    assert!(result.is_ok());
    result = fsio::directory::create("./target/_duckscript/glob/1/dir3/file.txt");
    assert!(result.is_ok());

    let mut context = test::run_script_and_validate(
        vec![create("")],
        r#"out = glob_array ./target/_duckscript/glob/1/**/*"#,
        CommandValidation::Contains("out".to_string(), "handle:".to_string()),
    );

    let state = get_handles_sub_state(&mut context.state);
    let list_value = state.remove(context.variables.get("out").unwrap()).unwrap();
    match list_value {
        StateValue::List(list) => {
            assert_eq!(list.len(), 5);

            let mut paths = vec![];

            for entry in list {
                match entry {
                    StateValue::String(value) => paths.push(value.replace("\\", "/")),
                    _ => panic!("Invalid handle value."),
                };
            }

            paths.sort();

            assert_eq!(
                paths,
                vec![
                    "target/_duckscript/glob/1/dir1",
                    "target/_duckscript/glob/1/dir1/dir12",
                    "target/_duckscript/glob/1/dir2",
                    "target/_duckscript/glob/1/dir3",
                    "target/_duckscript/glob/1/dir3/file.txt"
                ]
            );
        }
        _ => panic!("Invalid handle type."),
    }
}

#[test]
fn run_results_partial_found() {
    let mut result = fsio::directory::create("./target/_duckscript/glob/2/dir1/dir12");
    assert!(result.is_ok());
    result = fsio::directory::create("./target/_duckscript/glob/2/dir2");
    assert!(result.is_ok());
    result = fsio::directory::create("./target/_duckscript/glob/2/dir3/file.txt");
    assert!(result.is_ok());

    let mut context = test::run_script_and_validate(
        vec![create("")],
        r#"out = glob_array ./target/_duckscript/glob/2/**/*.txt"#,
        CommandValidation::Contains("out".to_string(), "handle:".to_string()),
    );

    let state = get_handles_sub_state(&mut context.state);
    let list_value = state.remove(context.variables.get("out").unwrap()).unwrap();
    match list_value {
        StateValue::List(list) => {
            assert_eq!(list.len(), 1);

            let mut paths = vec![];

            for entry in list {
                match entry {
                    StateValue::String(value) => paths.push(value.replace("\\", "/")),
                    _ => panic!("Invalid handle value."),
                };
            }

            paths.sort();

            assert_eq!(paths, vec!["target/_duckscript/glob/2/dir3/file.txt"]);
        }
        _ => panic!("Invalid handle type."),
    }
}

#[test]
#[cfg(unix)]
fn run_cyclic_symlink() {
    let base = "./target/_duckscript/glob/cyclic";
    assert!(fsio::directory::create(&format!("{}/dir", base)).is_ok());
    let link = format!("{}/dir/loop", base);
    drop(std::fs::remove_file(&link));
    std::os::unix::fs::symlink("..", &link).unwrap();

    let mut context = test::run_script_and_validate(
        vec![create("")],
        &format!("out = glob_array {}/**/*", base),
        CommandValidation::Contains("out".to_string(), "handle:".to_string()),
    );
    let state = get_handles_sub_state(&mut context.state);
    match state.remove(context.variables.get("out").unwrap()).unwrap() {
        StateValue::List(list) => assert_eq!(list.len(), 2),
        _ => panic!("Invalid handle type."),
    }
}

#[test]
fn run_single_star_not_recursive() {
    fsio::directory::create("./target/_duckscript/glob/star/dir/sub").unwrap();
    fsio::file::write_text_file("./target/_duckscript/glob/star/dir/file.txt", "x").unwrap();

    let mut context = test::run_script_and_validate(
        vec![create("")],
        r#"out = glob_array ./target/_duckscript/glob/star/*"#,
        CommandValidation::Contains("out".to_string(), "handle:".to_string()),
    );
    let state = get_handles_sub_state(&mut context.state);
    let list_value = state.remove(context.variables.get("out").unwrap()).unwrap();
    match list_value {
        StateValue::List(list) => assert_eq!(list.len(), 1),
        _ => panic!("Invalid handle type."),
    }
}

fn glob_sorted(pattern: &str) -> Vec<String> {
    let mut paths: Vec<String> = glob_paths(pattern)
        .unwrap()
        .iter()
        .map(|path| path.to_string_lossy().replace('\\', "/"))
        .collect();
    paths.sort();
    paths
}

fn create_glob_tree(base: &str) {
    fsio::directory::create(&format!("{}/dir1/sub", base)).unwrap();
    fsio::directory::create(&format!("{}/dir2", base)).unwrap();
    fsio::file::write_text_file(&format!("{}/top.txt", base), "x").unwrap();
    fsio::file::write_text_file(&format!("{}/top.log", base), "x").unwrap();
    fsio::file::write_text_file(&format!("{}/dir1/mid.txt", base), "x").unwrap();
    fsio::file::write_text_file(&format!("{}/dir1/sub/deep.txt", base), "x").unwrap();
    fsio::file::write_text_file(&format!("{}/dir2/other.log", base), "x").unwrap();
}

#[test]
fn glob_star_matches_single_level_only() {
    let base = "./target/_duckscript/glob/tree_star";
    create_glob_tree(base);
    assert_eq!(
        glob_sorted(&format!("{}/*", base)),
        vec![
            "target/_duckscript/glob/tree_star/dir1",
            "target/_duckscript/glob/tree_star/dir2",
            "target/_duckscript/glob/tree_star/top.log",
            "target/_duckscript/glob/tree_star/top.txt",
        ]
    );
}

#[test]
fn glob_star_extension_single_level() {
    let base = "./target/_duckscript/glob/tree_ext";
    create_glob_tree(base);
    assert_eq!(
        glob_sorted(&format!("{}/*.txt", base)),
        vec!["target/_duckscript/glob/tree_ext/top.txt"]
    );
    assert_eq!(
        glob_sorted(&format!("{}/*/*.txt", base)),
        vec!["target/_duckscript/glob/tree_ext/dir1/mid.txt"]
    );
}

#[test]
fn glob_double_star_is_recursive() {
    let base = "./target/_duckscript/glob/tree_recursive";
    create_glob_tree(base);
    assert_eq!(
        glob_sorted(&format!("{}/**/*.txt", base)),
        vec![
            "target/_duckscript/glob/tree_recursive/dir1/mid.txt",
            "target/_duckscript/glob/tree_recursive/dir1/sub/deep.txt",
            "target/_duckscript/glob/tree_recursive/top.txt",
        ]
    );
    // every entry at every depth
    assert_eq!(glob_sorted(&format!("{}/**/*", base)).len(), 8);
}

#[test]
fn glob_question_mark_and_class_single_level() {
    let base = "./target/_duckscript/glob/tree_qmark";
    create_glob_tree(base);
    assert_eq!(
        glob_sorted(&format!("{}/dir?/*.txt", base)),
        vec!["target/_duckscript/glob/tree_qmark/dir1/mid.txt"]
    );
    assert_eq!(
        glob_sorted(&format!("{}/dir[12]/*", base)),
        vec![
            "target/_duckscript/glob/tree_qmark/dir1/mid.txt",
            "target/_duckscript/glob/tree_qmark/dir1/sub",
            "target/_duckscript/glob/tree_qmark/dir2/other.log",
        ]
    );
}

#[test]
fn glob_exact_path_and_no_match() {
    let base = "./target/_duckscript/glob/tree_exact";
    create_glob_tree(base);
    assert_eq!(
        glob_sorted(&format!("{}/dir1/sub/deep.txt", base)),
        vec!["target/_duckscript/glob/tree_exact/dir1/sub/deep.txt"]
    );
    assert!(glob_sorted(&format!("{}/*.nope", base)).is_empty());
    assert!(glob_sorted("./target/_duckscript/glob/does_not_exist/*").is_empty());
}
