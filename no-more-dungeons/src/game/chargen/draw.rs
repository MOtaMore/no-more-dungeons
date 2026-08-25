use super::data::*;
use super::state::{ChargenState, Step};
use crate::engine::{Color, Glyph, Terminal, STYLE_BOLD, STYLE_NONE};
use crate::game::i18n::{t, tf};

// ── Color palette ──
const BG: Color = Color::Black;
const BORDER: Color = Color::DarkCyan;
const TITLE_FG: Color = Color::White;
const NORMAL_FG: Color = Color::Gray;
const SELECTED_FG: Color = Color::White;
const SELECTED_BG: Color = Color::DarkBlue;
const DIM_FG: Color = Color::DarkGray;
const ACCENT: Color = Color::DarkCyan;
const VALUE_FG: Color = Color::Yellow;
const STAT_FG: Color = Color::DarkYellow;

/// Main entry: draws the current chargen step.
pub fn draw_chargen(terminal: &mut Terminal, state: &ChargenState) {
    terminal.clear();
    let w = terminal.width();
    let h = terminal.height();

    terminal.draw_double_box(0, 0, w, h, BORDER, BG);

    // Title
    let title = t("Character Creation");
    terminal.print_centered(1, &title, TITLE_FG, BG);
    terminal.draw_hsep(1, 2, w - 2, BORDER, BG);

    // Step indicators
    draw_steps(terminal, state.step, 4);

    // Content area starts at y=7
    match state.step {
        Step::Name => draw_name(terminal, state),
        Step::Age => draw_age(terminal, state),
        Step::Class => draw_class(terminal, state),
        Step::Subclass => draw_subclass(terminal, state),
        Step::Talent => draw_talent(terminal, state),
        Step::Confirm => draw_confirm(terminal, state),
    }

    // Footer
    let hint = match state.step {
        Step::Name => t("[Type] Enter name  [Enter] Confirm  [Esc] Cancel"),
        Step::Age => t("[A/D] Change age  [Enter] Confirm  [Esc] Back"),
        Step::Class => t("[W/S] Navigate  [Enter] Select  [Esc] Back"),
        Step::Subclass => t("[W/S] Navigate  [Enter] Select  [Esc] Back"),
        Step::Talent => t("[W/S] Navigate  [Enter] Select  [Esc] Back"),
        Step::Confirm => t("[Enter/Y] Create  [Esc/N] Back"),
    };
    let hint_x = w.saturating_sub(hint.len() as u32) / 2;
    terminal.print(hint_x, h - 2, &hint, DIM_FG, BG);
}

fn draw_steps(terminal: &mut Terminal, current: Step, y: u32) {
    let w = terminal.width();
    let steps = [
        t("Name"),
        t("Age"),
        t("Class"),
        t("Spec"),
        t("Talent"),
        t("Done"),
    ];
    let current_idx = current.index();

    let total_w: u32 = steps.iter().map(|s| s.len() as u32 + 3).sum::<u32>();
    let mut x = w.saturating_sub(total_w) / 2;

    for (i, label) in steps.iter().enumerate() {
        let (fg, style) = if i == current_idx {
            (Color::White, STYLE_BOLD)
        } else if i < current_idx {
            (Color::Green, STYLE_NONE)
        } else {
            (DIM_FG, STYLE_NONE)
        };

        let marker = if i < current_idx {
            '✓'
        } else if i == current_idx {
            '>'
        } else {
            '·'
        };

        terminal.set(x, y, Glyph::styled(marker, fg, BG, style));
        x += 1;
        for ch in label.chars() {
            terminal.set(x, y, Glyph::styled(ch, fg, BG, style));
            x += 1;
        }

        if i < steps.len() - 1 {
            terminal.put_char(x, y, ' ', DIM_FG, BG);
            x += 1;
            terminal.put_char(x, y, '-', DIM_FG, BG);
            x += 1;
        }
        x += 1;
    }
}

// ═══════════════════════════════════════════════════════════
//  Step: Name
// ═══════════════════════════════════════════════════════════

fn draw_name(terminal: &mut Terminal, state: &ChargenState) {
    let w = terminal.width();
    let cy = 10;

    let prompt = t("What is your name, adventurer?");
    terminal.print_centered(cy, &prompt, ACCENT, BG);

    let box_w = 30u32;
    let box_x = (w - box_w) / 2;
    terminal.draw_box(box_x, cy + 2, box_w, 3, BORDER, BG);

    // Name text + cursor
    let display = format!("{}|", state.name);
    let nx = box_x + 2;
    terminal.print(nx, cy + 3, &display, VALUE_FG, BG);

    if state.name.len() < 2 {
        let hint = t("(minimum 2 characters)");
        terminal.print_centered(cy + 6, &hint, DIM_FG, BG);
    }
}

// ═══════════════════════════════════════════════════════════
//  Step: Age
// ═══════════════════════════════════════════════════════════

fn draw_age(terminal: &mut Terminal, state: &ChargenState) {
    let w = terminal.width();
    let cy = 10;

    let prompt = t("How old are you?");
    terminal.print_centered(cy, &prompt, ACCENT, BG);

    let box_w = 20u32;
    let box_x = (w - box_w) / 2;
    terminal.draw_box(box_x, cy + 2, box_w, 3, BORDER, BG);

    let left = if state.age > 16 { "< " } else { "  " };
    let right = if state.age < 24 { " >" } else { "  " };
    let display = format!("{}{}{}", left, state.age, right);
    let tx = box_x + (box_w - display.len() as u32) / 2;
    terminal.print(tx, cy + 3, left, DIM_FG, BG);
    terminal.print(tx + 2, cy + 3, &format!("{}", state.age), VALUE_FG, BG);
    terminal.print(tx + 2 + 2, cy + 3, right, DIM_FG, BG);
}

// ═══════════════════════════════════════════════════════════
//  Step: Class
// ═══════════════════════════════════════════════════════════

fn draw_class(terminal: &mut Terminal, state: &ChargenState) {
    let w = terminal.width();
    let cy = 8;

    let prompt = t("Choose your class");
    terminal.print_centered(cy, &prompt, ACCENT, BG);

    let box_w = 40u32.min(w - 4);
    let box_h = Class::ALL.len() as u32 + 4;
    let box_x = (w - box_w) / 2;
    terminal.draw_box(box_x, cy + 2, box_w, box_h, BORDER, BG);

    for (i, class) in Class::ALL.iter().enumerate() {
        let y = cy + 4 + i as u32;
        let selected = state.class_cursor == i;
        let name = t(class.name());

        if selected {
            terminal.fill(box_x + 1, y, box_w - 2, 1, ' ', SELECTED_FG, SELECTED_BG);
            terminal.set(box_x + 2, y, Glyph::styled('>', SELECTED_FG, SELECTED_BG, STYLE_BOLD));
            terminal.print(box_x + 4, y, &name, SELECTED_FG, SELECTED_BG);
        } else {
            terminal.print(box_x + 4, y, &name, NORMAL_FG, BG);
        }
    }

    // Description under the box
    let desc_y = cy + 3 + box_h + 1;
    let sel_class = Class::ALL[state.class_cursor];
    let desc = match sel_class {
        Class::Warrior => t("Masters of melee combat. Strong and resilient."),
        Class::Archer => t("Expert marksmen. Agile and perceptive."),
        Class::Mage => t("Wielders of arcane power. Intelligent and wise."),
    };
    terminal.print_centered(desc_y, &desc, DIM_FG, BG);
}

// ═══════════════════════════════════════════════════════════
//  Step: Subclass
// ═══════════════════════════════════════════════════════════

fn draw_subclass(terminal: &mut Terminal, state: &ChargenState) {
    let w = terminal.width();
    let cy = 8;

    let header = tf(
        "{class} - Choose specialization",
        &[("class", &t(state.class.name()))],
    );
    terminal.print_centered(cy, &header, ACCENT, BG);

    let subs = state.class.subclasses();
    let box_w = 40u32.min(w - 4);
    let box_h = subs.len() as u32 + 4;
    let box_x = (w - box_w) / 2;
    terminal.draw_box(box_x, cy + 2, box_w, box_h, BORDER, BG);

    for (i, sub) in subs.iter().enumerate() {
        let y = cy + 4 + i as u32;
        let selected = state.sub_cursor == i;
        let name = t(sub.name());

        if selected {
            terminal.fill(box_x + 1, y, box_w - 2, 1, ' ', SELECTED_FG, SELECTED_BG);
            terminal.set(box_x + 2, y, Glyph::styled('>', SELECTED_FG, SELECTED_BG, STYLE_BOLD));
            terminal.print(box_x + 4, y, &name, SELECTED_FG, SELECTED_BG);
        } else {
            terminal.print(box_x + 4, y, &name, NORMAL_FG, BG);
        }
    }

    // Description + recommended stats
    let desc_y = cy + 3 + box_h + 1;
    let sub = subs[state.sub_cursor];
    let desc = t(sub.description());
    terminal.print_centered(desc_y, &desc, DIM_FG, BG);

    // Show recommended stats
    let offsets = sub.recommended_stats();
    let stats_y = desc_y + 2;
    let resulting_stats = t("Resulting stats:");
    terminal.print_centered(stats_y, &resulting_stats, DIM_FG, BG);

    let mut stat_line = String::new();
    for i in 0..6 {
        if i > 0 {
            stat_line.push_str("  ");
        }
        let val = (4i8 + offsets[i]).max(1);
        stat_line.push_str(&format!("{}: {}", t(STAT_SHORT[i]), val));
    }
    terminal.print_centered(stats_y + 1, &stat_line, STAT_FG, BG);
}

// ═══════════════════════════════════════════════════════════
//  Step: Talent
// ═══════════════════════════════════════════════════════════

fn draw_talent(terminal: &mut Terminal, state: &ChargenState) {
    let w = terminal.width();
    let cy = 7;

    let prompt = t("Choose a Talent (or none)");
    terminal.print_centered(cy, &prompt, ACCENT, BG);

    let box_w = 50u32.min(w - 4);
    let entries = Talent::ALL.len() + 1; // +1 for "None"
    let box_h = entries as u32 + 4;
    let box_x = (w - box_w) / 2;
    terminal.draw_box(box_x, cy + 2, box_w, box_h, BORDER, BG);

    for (i, talent) in Talent::ALL.iter().enumerate() {
        let y = cy + 4 + i as u32;
        let selected = state.talent_cursor == i;
        let name = t(talent.name());

        if selected {
            terminal.fill(box_x + 1, y, box_w - 2, 1, ' ', SELECTED_FG, SELECTED_BG);
            terminal.set(box_x + 2, y, Glyph::styled('>', SELECTED_FG, SELECTED_BG, STYLE_BOLD));
            terminal.print(box_x + 4, y, &name, SELECTED_FG, SELECTED_BG);
        } else {
            terminal.print(box_x + 4, y, &name, NORMAL_FG, BG);
        }
    }

    // "None" option
    {
        let y = cy + 4 + Talent::ALL.len() as u32;
        let selected = state.talent_cursor == Talent::ALL.len();
        let none_label = t("None");
        if selected {
            terminal.fill(box_x + 1, y, box_w - 2, 1, ' ', SELECTED_FG, SELECTED_BG);
            terminal.set(box_x + 2, y, Glyph::styled('>', SELECTED_FG, SELECTED_BG, STYLE_BOLD));
            terminal.print(box_x + 4, y, &none_label, SELECTED_FG, SELECTED_BG);
        } else {
            terminal.print(box_x + 4, y, &none_label, DIM_FG, BG);
        }
    }

    // Description
    let desc_y = cy + 3 + box_h + 1;
    if state.talent_cursor < Talent::ALL.len() {
        let talent = Talent::ALL[state.talent_cursor];
        let desc = t(talent.description());
        terminal.print_centered(desc_y, &desc, DIM_FG, BG);
    } else {
        let none_desc = t("Proceed without any talent.");
        terminal.print_centered(desc_y, &none_desc, DIM_FG, BG);
    }
}

// ═══════════════════════════════════════════════════════════
//  Step: Confirm
// ═══════════════════════════════════════════════════════════

fn draw_confirm(terminal: &mut Terminal, state: &ChargenState) {
    let w = terminal.width();
    let cy = 7;

    let title = t("Confirm your character");
    terminal.print_centered(cy, &title, ACCENT, BG);

    let box_w = 50u32.min(w - 4);
    let box_x = (w - box_w) / 2;
    terminal.draw_box(box_x, cy + 2, box_w, 22, BORDER, BG);

    let x = box_x + 3;
    let mut y = cy + 4;

    // Name & Age
    let name_label = t("Name:");
    terminal.print(x, y, &name_label, NORMAL_FG, BG);
    terminal.print(x + 8, y, &state.name, VALUE_FG, BG);
    y += 1;
    let age_label = t("Age:");
    terminal.print(x, y, &age_label, NORMAL_FG, BG);
    terminal.print(x + 8, y, &format!("{}", state.age), VALUE_FG, BG);
    y += 2;

    // Class
    let class_label = t("Class:");
    terminal.print(x, y, &class_label, NORMAL_FG, BG);
    let class_name = t(state.class.name());
    terminal.print(x + 8, y, &class_name, VALUE_FG, BG);
    y += 1;
    if let Some(sub) = state.subclass {
        let spec_label = t("Spec:");
        terminal.print(x, y, &spec_label, NORMAL_FG, BG);
        let sub_name = t(sub.name());
        terminal.print(x + 8, y, &sub_name, VALUE_FG, BG);
    }
    y += 2;

    // Stats
    let stats_label = t("Stats");
    terminal.print(x, y, &stats_label, ACCENT, BG);
    y += 1;
    terminal.draw_hsep(x, y, 30, BORDER, BG);
    y += 1;
    for i in 0..6 {
        let short = t(STAT_SHORT[i]);
        let full = t(STAT_NAMES[i]);
        terminal.print(x + 1, y, &short, STAT_FG, BG);
        terminal.print(x + 6, y, &full, NORMAL_FG, BG);
        let val_str = format!("{:2}", state.stats.get(i));
        terminal.print(x + 22, y, &val_str, VALUE_FG, BG);
        y += 1;
    }
    y += 1;

    // Talent
    let talent_label = t("Talent:");
    terminal.print(x, y, &talent_label, NORMAL_FG, BG);
    if let Some(talent) = state.talent {
        let talent_name = t(talent.name());
        terminal.print(x + 9, y, &talent_name, VALUE_FG, BG);
    } else {
        let none_label = t("None");
        terminal.print(x + 9, y, &none_label, DIM_FG, BG);
    }

    // Prompt
    let prompt_y = cy + 25;
    let confirm_hint = t("[Enter/Y] Confirm   [Esc/N] Go back");
    terminal.print_centered(prompt_y, &confirm_hint, DIM_FG, BG);
}
