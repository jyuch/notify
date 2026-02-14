use clap::Parser;
use tauri_winrt_notification::Toast;

#[derive(Parser)]
#[command(version, about = "Show Windows toast notification")]
struct Args {
    #[arg(short, long, default_value = "notify")]
    title: String,

    #[arg(short, long)]
    message: String,
}

fn main() {
    let args = Args::parse();

    Toast::new(Toast::POWERSHELL_APP_ID)
        .title(&args.title)
        .text1(&args.message)
        .show()
        .expect("Failed to show toast notification");
}
