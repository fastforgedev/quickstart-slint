#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

slint::slint! {
    export component AppWindow inherits Window {
        title: "Quickstart Slint";
        preferred-width: 480px;
        preferred-height: 320px;

        Text {
            text: "Hello, Fastforge + Slint!";
            font-size: 24px;
            horizontal-alignment: center;
            vertical-alignment: center;
        }
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let ui = AppWindow::new()?;
    ui.run()
}
