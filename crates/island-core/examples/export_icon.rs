use island_core::icon;
use island_core::state::FaceState;

fn main() -> std::io::Result<()> {
    let path = std::env::args().nth(1).unwrap_or_else(|| "icon-1024.rgba".into());
    std::fs::write(path, icon::render(FaceState::Idle, 0, 1024))
}
