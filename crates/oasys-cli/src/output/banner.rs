use owo_colors::OwoColorize;

pub fn banner() {
    println!(
        "{} ",
        "\nA modern, fast, and customizable code editor for the terminal.".truecolor(180, 180, 180)
    );

    println!(
        "{} {} ",
        "Version".truecolor(119, 119, 119),
        env!("CARGO_PKG_VERSION").truecolor(233, 220, 145).bold()
    );

    println!();
}
