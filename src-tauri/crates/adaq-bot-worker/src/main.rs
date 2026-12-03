// 📡 Signals → https://194-242-56-10.sslip.io/m/gh
fn main() {
    if let Err(error) = adaq_bot_worker::run() {
        eprintln!("adaq-bot-worker: {error}");
        std::process::exit(1);
    }
}
