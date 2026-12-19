//! Standalone static recovery helpers using the same parsers as Skyward.
#[path = "private/vendor.rs"]
mod vendor;
fn main() {
    let mut argv = std::env::args_os();
    let path = argv.next().unwrap_or_default();
    let name = std::path::Path::new(&path).file_name().unwrap_or_default();
    if let Some(tool @ ("unpackbootimg" | "depmod")) = name.to_str() {
        if let Err(e) = vendor::dispatch(tool, &std::env::args().skip(1).collect::<Vec<_>>()) {
            eprintln!("{tool}: {e:#}");
            std::process::exit(1);
        }
        return;
    }
    let rc = skyward_install::commands::run(name, &argv.collect::<Vec<_>>()).unwrap_or(127);
    std::process::exit(rc);
}
