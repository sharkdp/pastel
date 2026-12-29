use assert_cmd::Command;

fn pastel() -> Command {
    let mut cmd = assert_cmd::cargo_bin_cmd!("pastel");
    cmd.env_remove("PASTEL_COLOR_MODE");
    cmd
}

#[test]
fn color_reads_colors_from_args() {
    pastel()
        .arg("color")
        .arg("red")
        .assert()
        .success()
        .stdout("hsl(0,100.0%,50.0%)\n");

    pastel()
        .arg("color")
        .arg("red")
        .arg("blue")
        .assert()
        .success()
        .stdout("hsl(0,100.0%,50.0%)\nhsl(240,100.0%,50.0%)\n");

    pastel().arg("color").arg("no color").assert().failure();
}

#[test]
fn color_reads_colors_from_stdin() {
    pastel()
        .arg("color")
        .write_stdin("red\nblue\n")
        .assert()
        .success()
        .stdout("hsl(0,100.0%,50.0%)\nhsl(240,100.0%,50.0%)\n");

    pastel()
        .arg("color")
        .write_stdin("no color")
        .assert()
        .failure();
}

#[test]
fn format_basic() {
    pastel()
        .arg("format")
        .arg("hex")
        .arg("red")
        .assert()
        .success()
        .stdout("#ff0000\n");

    pastel()
        .arg("format")
        .arg("rgb")
        .arg("red")
        .arg("blue")
        .assert()
        .success()
        .stdout("rgb(255, 0, 0)\nrgb(0, 0, 255)\n");
}

#[test]
fn pipe_into_format_command() {
    let first = pastel()
        .arg("color")
        .arg("red")
        .arg("teal")
        .arg("hotpink")
        .assert()
        .success();

    pastel()
        .arg("format")
        .arg("name")
        .write_stdin(String::from_utf8(first.get_output().stdout.clone()).unwrap())
        .assert()
        .success()
        .stdout("red\nteal\nhotpink\n");
}

#[test]
fn sort_by_basic() {
    pastel()
        .arg("sort-by")
        .arg("luminance")
        .arg("gray")
        .arg("white")
        .arg("black")
        .assert()
        .success()
        .stdout("hsl(0,0.0%,0.0%)\nhsl(0,0.0%,50.2%)\nhsl(0,0.0%,100.0%)\n");
}

#[test]
fn set_basic() {
    pastel()
        .arg("set")
        .arg("hsl-hue")
        .arg("120")
        .arg("red")
        .assert()
        .success()
        .stdout("hsl(120,100.0%,50.0%)\n");

    pastel()
        .arg("set")
        .arg("hsl-saturation")
        .arg("0.1")
        .arg("red")
        .assert()
        .success()
        .stdout("hsl(0,10.0%,50.0%)\n");

    pastel()
        .arg("set")
        .arg("hsl-lightness")
        .arg("0.5")
        .arg("white")
        .assert()
        .success()
        .stdout("hsl(0,0.0%,50.0%)\n");
}

#[test]
fn color_compact_reads_args_and_stdin_without_color() {
    pastel()
        .args([
            "--color-mode",
            "off",
            "color",
            "--compact",
            "red",
            "#12345680",
        ])
        .assert()
        .success()
        .stdout("#ff0000\n#12345680\n");

    pastel()
        .args(["color", "--compact"])
        .write_stdin("red\nblue\n")
        .assert()
        .success()
        .stdout("#ff0000\n#0000ff\n");
}

#[test]
fn color_compact_respects_the_color_mode() {
    let output = pastel()
        .args([
            "--color-mode",
            "24bit",
            "color",
            "--compact",
            "black",
            "white",
        ])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let output = String::from_utf8(output).unwrap();
    assert_eq!(
        output,
        "\x1b[38;2;255;255;255;48;2;0;0;0m#000000\x1b[0m\n\x1b[38;2;0;0;0;48;2;255;255;255m#ffffff\x1b[0m\n"
    );
}
