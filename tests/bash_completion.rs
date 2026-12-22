use std::process::Command;

fn completions(prefix: &str) -> String {
    let output = Command::new("bash")
        .arg("-c")
        .arg(
            r#"
            source <("$1" complete)
            COMP_CWORD=1
            COMP_WORDS=("$1" "$2")
            _tunnelblickctl "$1"
            printf '%s\n' "${COMPREPLY[@]}"
            "#,
        )
        .args(["bash", env!("CARGO_BIN_EXE_tunnelblickctl"), prefix])
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output.stderr);
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn completes_commands_from_the_bundled_script() {
    let output = completions("");
    let commands: Vec<_> = output.lines().collect();
    for name in ["connect", "status", "version", "help", "ls"] {
        assert!(commands.contains(&name), "missing {name} in {commands:?}");
    }
    for name in ["complete", "Options:", "-h,"] {
        assert!(
            !commands.contains(&name),
            "unexpected {name} in {commands:?}"
        );
    }
}

#[test]
fn filters_commands_by_prefix() {
    assert_eq!(completions("st").trim(), "status");
}
