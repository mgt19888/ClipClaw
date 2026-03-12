mod app;
mod export;
mod model;
mod platform;
mod policy;
mod storage;

fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if let Err(err) = app::run(args) {
        eprintln!("Error: {}", err);
        std::process::exit(err.code);
    }
}
