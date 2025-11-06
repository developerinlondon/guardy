use supercli::starbase_styles::color::owo::OwoColorize;

fn main() {
    println!("\n🎨 Guardy Color Options Demo\n");

    // Current
    println!("CURRENT (cyan):");
    println!(
        " 🛡️  {} {} hook: {}\n",
        "guardy".cyan(),
        "v0.2.1".dimmed(),
        "pre-commit".yellow().bold()
    );

    // Warm colors
    println!("WARM OPTIONS:");
    println!(
        " 🛡️  {} {} hook: {}",
        "guardy".bright_magenta(),
        "v0.2.1".dimmed(),
        "pre-commit".yellow().bold()
    );

    println!(
        " 🛡️  {} {} hook: {}",
        "guardy".magenta(),
        "v0.2.1".dimmed(),
        "pre-commit".yellow().bold()
    );

    println!(
        " 🛡️  {} {} hook: {}",
        "guardy".purple(),
        "v0.2.1".dimmed(),
        "pre-commit".yellow().bold()
    );

    println!(
        " 🛡️  {} {} hook: {}",
        "guardy".bright_red(),
        "v0.2.1".dimmed(),
        "pre-commit".yellow().bold()
    );

    println!(
        " 🛡️  {} {} hook: {}\n",
        "guardy".red(),
        "v0.2.1".dimmed(),
        "pre-commit".yellow().bold()
    );

    // Cool colors
    println!("COOL OPTIONS:");
    println!(
        " 🛡️  {} {} hook: {}",
        "guardy".bright_blue(),
        "v0.2.1".dimmed(),
        "pre-commit".yellow().bold()
    );

    println!(
        " 🛡️  {} {} hook: {}",
        "guardy".blue(),
        "v0.2.1".dimmed(),
        "pre-commit".yellow().bold()
    );

    println!(
        " 🛡️  {} {} hook: {}",
        "guardy".bright_green(),
        "v0.2.1".dimmed(),
        "pre-commit".yellow().bold()
    );

    println!(
        " 🛡️  {} {} hook: {}",
        "guardy".green(),
        "v0.2.1".dimmed(),
        "pre-commit".yellow().bold()
    );

    println!(
        " 🛡️  {} {} hook: {}\n",
        "guardy".truecolor(0, 150, 136), // Teal
        "v0.2.1".dimmed(),
        "pre-commit".yellow().bold()
    );

    // Bold options
    println!("BOLD OPTIONS:");
    println!(
        " 🛡️  {} {} hook: {}",
        "guardy".bright_magenta().bold(),
        "v0.2.1".dimmed(),
        "pre-commit".yellow().bold()
    );

    println!(
        " 🛡️  {} {} hook: {}",
        "guardy".bright_blue().bold(),
        "v0.2.1".dimmed(),
        "pre-commit".yellow().bold()
    );

    println!(
        " 🛡️  {} {} hook: {}",
        "guardy".bright_green().bold(),
        "v0.2.1".dimmed(),
        "pre-commit".yellow().bold()
    );

    println!(
        " 🛡️  {} {} hook: {}\n",
        "guardy".truecolor(255, 69, 0).bold(), // Orange-red
        "v0.2.1".dimmed(),
        "pre-commit".yellow().bold()
    );

    // Custom RGB options
    println!("CUSTOM RGB OPTIONS:");
    println!(
        " 🛡️  {} {} hook: {}",
        "guardy".truecolor(138, 43, 226), // Blue violet
        "v0.2.1".dimmed(),
        "pre-commit".yellow().bold()
    );

    println!(
        " 🛡️  {} {} hook: {}",
        "guardy".truecolor(255, 20, 147), // Deep pink
        "v0.2.1".dimmed(),
        "pre-commit".yellow().bold()
    );

    println!(
        " 🛡️  {} {} hook: {}",
        "guardy".truecolor(0, 191, 255), // Deep sky blue
        "v0.2.1".dimmed(),
        "pre-commit".yellow().bold()
    );

    println!(
        " 🛡️  {} {} hook: {}",
        "guardy".truecolor(50, 205, 50), // Lime green
        "v0.2.1".dimmed(),
        "pre-commit".yellow().bold()
    );

    println!();
}
