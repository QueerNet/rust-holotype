use std::process::Command;

fn main() {
    let output = Command::new("sh")
        .args(["-c", "echo Hello world!"])
        .output()
        .expect("process should execute successfully");

    let result = String::from_utf8(output.stdout).unwrap();
    let _err = String::from_utf8(output.stderr).unwrap();

    println!("{result}");
}
