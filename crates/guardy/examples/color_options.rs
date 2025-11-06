use supercli::starbase_styles::color::owo::OwoColorize;

fn main() {
    println!("\n🎨 Guardy Color Options - Pick Your Favorite!\n");

    // Current
    println!("════════════════════════════════════════════");
    println!("CURRENT (cyan - same as lefthook):");
    println!("════════════════════════════════════════════");
    println!(
        " 🛡️  {} {}  hook: {}\n",
        "guardy".cyan(),
        "v0.2.1".dimmed(),
        "pre-commit".yellow().bold()
    );

    // Warm colors
    println!("════════════════════════════════════════════");
    println!("WARM/BOLD OPTIONS:");
    println!("════════════════════════════════════════════");

    println!("1. bright_magenta (vivid pink/magenta):");
    println!(
        " 🛡️  {} {}  hook: {}\n",
        "guardy".bright_magenta(),
        "v0.2.1".dimmed(),
        "pre-commit".yellow().bold()
    );

    println!("2. magenta (softer purple/pink):");
    println!(
        " 🛡️  {} {}  hook: {}\n",
        "guardy".magenta(),
        "v0.2.1".dimmed(),
        "pre-commit".yellow().bold()
    );

    println!("3. purple (deep purple):");
    println!(
        " 🛡️  {} {}  hook: {}\n",
        "guardy".purple(),
        "v0.2.1".dimmed(),
        "pre-commit".yellow().bold()
    );

    println!("4. bright_red (security alert vibe):");
    println!(
        " 🛡️  {} {}  hook: {}\n",
        "guardy".bright_red(),
        "v0.2.1".dimmed(),
        "pre-commit".yellow().bold()
    );

    println!("5. red (strong protection feel):");
    println!(
        " 🛡️  {} {}  hook: {}\n",
        "guardy".red(),
        "v0.2.1".dimmed(),
        "pre-commit".yellow().bold()
    );

    // Cool colors
    println!("════════════════════════════════════════════");
    println!("COOL/PROFESSIONAL OPTIONS:");
    println!("════════════════════════════════════════════");

    println!("6. bright_blue (tech-focused):");
    println!(
        " 🛡️  {} {}  hook: {}\n",
        "guardy".bright_blue(),
        "v0.2.1".dimmed(),
        "pre-commit".yellow().bold()
    );

    println!("7. blue (calm and trustworthy):");
    println!(
        " 🛡️  {} {}  hook: {}\n",
        "guardy".blue(),
        "v0.2.1".dimmed(),
        "pre-commit".yellow().bold()
    );

    println!("8. bright_green (success/safety):");
    println!(
        " 🛡️  {} {}  hook: {}\n",
        "guardy".bright_green(),
        "v0.2.1".dimmed(),
        "pre-commit".yellow().bold()
    );

    println!("9. green (secure feeling):");
    println!(
        " 🛡️  {} {}  hook: {}\n",
        "guardy".green(),
        "v0.2.1".dimmed(),
        "pre-commit".yellow().bold()
    );

    // Custom RGB
    println!("════════════════════════════════════════════");
    println!("CUSTOM/UNIQUE OPTIONS:");
    println!("════════════════════════════════════════════");

    println!("10. blue violet (sophisticated):");
    println!(
        " 🛡️  {} {}  hook: {}\n",
        "guardy".truecolor(138, 43, 226),
        "v0.2.1".dimmed(),
        "pre-commit".yellow().bold()
    );

    println!("11. deep pink (striking):");
    println!(
        " 🛡️  {} {}  hook: {}\n",
        "guardy".truecolor(255, 20, 147),
        "v0.2.1".dimmed(),
        "pre-commit".yellow().bold()
    );

    println!("12. orange-red (energetic):");
    println!(
        " 🛡️  {} {}  hook: {}\n",
        "guardy".truecolor(255, 69, 0),
        "v0.2.1".dimmed(),
        "pre-commit".yellow().bold()
    );

    println!("13. deep sky blue (modern):");
    println!(
        " 🛡️  {} {}  hook: {}\n",
        "guardy".truecolor(0, 191, 255),
        "v0.2.1".dimmed(),
        "pre-commit".yellow().bold()
    );

    println!("════════════════════════════════════════════");
    println!("\nWhich one do you prefer? 🎨\n");
}
