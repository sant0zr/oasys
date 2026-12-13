use owo_colors::OwoColorize;

pub fn success(message: &str) {
    println!(
        "  {} {}",
        "✓".truecolor(233, 220, 145).bold(),
        message.truecolor(230, 230, 230)
    );
}

pub fn info(message: &str) {
    println!(
        "{} {}",
        "›".truecolor(233, 220, 145),
        message.truecolor(180, 180, 180)
    );
}

pub fn error(message: &str) {
    eprintln!(
        "{} {}",
        "✗".truecolor(220, 100, 100).bold(),
        message.truecolor(230, 230, 230)
    );
}
