fn main() {
    let mut cmd = std::process::Command::new("qemu-system-x86_64");
    cmd.arg("-drive")
        .arg(format!("format=raw,file={}", env!("BIOS_PATH")));
    cmd.spawn().unwrap().wait().unwrap();
}