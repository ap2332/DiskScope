fn main() {
    let mut args = std::env::args_os().skip(1);
    if args.next().as_deref() != Some(std::ffi::OsStr::new("--scan")) {
        eprintln!("rustsizesniffer-cli --scan PATH [THREADS]");
        std::process::exit(2);
    }
    std::process::exit(rustsizesniffer::scan::command(args));
}
