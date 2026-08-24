use super::data::*;
use crate::input::{Event, Key};

/// Result of the character creation flow.
pub enum ChargenResult {
    /// Character creation complete.
    Done(Character),
    /// User cancelled and wants to go back to menu.
    Cancel,
}

/// Which step of character creation we're on.
#[derive(Clone, Copy, PartialEq)]
pub enum Step {
    Name,
    Age,
    Class,
    Subclass,
    Talent,
    Confirm,
}

impl Step {
    pub fn index(&self) -> usize {
        match self {
            Step::Name => 0,
            Step::Age => 1,
            Step::Class => 2,
            Step::Subclass => 3,
            Step::Talent => 4,
            Step::Confirm => 5,
        }
    }
}

pub struct ChargenState {
    pub step: Step,
    pub name: String,
    pub age: u8,
    pub class_cursor: usize,
    pub sub_cursor: usize,
    pub stats: Stats,
    pub class: Class,
    pub subclass: Option<Subclass>,
    pub talent_cursor: usize,
    pub talent: Option<Talent>,
}

impl ChargenState {
    pub fn new() -> Self {
        Self {
            step: Step::Name,
            name: String::new(),
            age: 18,
            class_cursor: 0,
            sub_cursor: 0,
            stats: Stats::base(),
            class: Class::Warrior,
            subclass: None,
            talent_cursor: 0, // 0 = first talent; ALL.len() = "None"
            talent: None,
        }
    }

    pub fn handle_event(&mut self, event: &Event) -> Option<ChargenResult> {
        let Event::Key(ke) = event else { return None };

        match self.step {
            Step::Name => self.handle_name(ke),
            Step::Age => self.handle_age(ke),
            Step::Class => self.handle_class(ke),
            Step::Subclass => self.handle_subclass(ke),
            Step::Talent => self.handle_talent(ke),
            Step::Confirm => self.handle_confirm(ke),
        }
    }

    fn handle_name(&mut self, ke: &crate::input::KeyEvent) -> Option<ChargenResult> {
        match &ke.key {
            Key::Char(ch) => {
                if self.name.len() < 20 && (ch.is_alphanumeric() || *ch == ' ' || *ch == '-' || *ch == '\'') {
                    self.name.push(*ch);
                    // Capitalize first letter
                    if self.name.len() == 1 {
                        let first = self.name.remove(0).to_ascii_uppercase();
                        self.name.insert(0, first);
                    }
                }
                None
            }
            Key::Backspace => {
                self.name.pop();
                None
            }
            Key::Enter => {
                if self.name.trim().len() >= 2 {
                    self.name = self.name.trim().to_string();
                    self.step = Step::Age;
                }
                None
            }
            Key::Escape => Some(ChargenResult::Cancel),
            _ => None,
        }
    }

    fn handle_age(&mut self, ke: &crate::input::KeyEvent) -> Option<ChargenResult> {
        match &ke.key {
            Key::Char('a') | Key::Left => {
                if self.age > 16 {
                    self.age -= 1;
                }
                None
            }
            Key::Char('d') | Key::Right => {
                if self.age < 24 {
                    self.age += 1;
                }
                None
            }
            Key::Enter => {
                self.step = Step::Class;
                None
            }
            Key::Escape => {
                self.step = Step::Name;
                None
            }
            _ => None,
        }
    }

    fn handle_class(&mut self, ke: &crate::input::KeyEvent) -> Option<ChargenResult> {
        let count = Class::ALL.len();
        match &ke.key {
            Key::Char('w') | Key::Up => {
                if self.class_cursor > 0 {
                    self.class_cursor -= 1;
                } else {
                    self.class_cursor = count - 1;
                }
                None
            }
            Key::Char('s') | Key::Down => {
                self.class_cursor = (self.class_cursor + 1) % count;
                None
            }
            Key::Enter => {
                self.class = Class::ALL[self.class_cursor];
                self.sub_cursor = 0;
                self.step = Step::Subclass;
                None
            }
            Key::Escape => {
                self.step = Step::Age;
                None
            }
            _ => None,
        }
    }

    fn handle_subclass(&mut self, ke: &crate::input::KeyEvent) -> Option<ChargenResult> {
        let subs = self.class.subclasses();
        let count = subs.len();
        match &ke.key {
            Key::Char('w') | Key::Up => {
                if self.sub_cursor > 0 {
                    self.sub_cursor -= 1;
                } else {
                    self.sub_cursor = count - 1;
                }
                None
            }
            Key::Char('s') | Key::Down => {
                self.sub_cursor = (self.sub_cursor + 1) % count;
                None
            }
            Key::Enter => {
                let sub = subs[self.sub_cursor];
                self.subclass = Some(sub);
                // Apply recommended stats (offsets can be negative)
                self.stats = Stats::base();
                let offsets = sub.recommended_stats();
                for i in 0..6 {
                    let val = (4i8 + offsets[i]).max(1) as u8;
                    self.stats.set(i, val);
                }
                self.step = Step::Talent;
                self.talent_cursor = 0;
                None
            }
            Key::Escape => {
                self.step = Step::Class;
                None
            }
            _ => None,
        }
    }

    fn handle_talent(&mut self, ke: &crate::input::KeyEvent) -> Option<ChargenResult> {
        // 6 talents + 1 "None" option
        let count = Talent::ALL.len() + 1;
        match &ke.key {
            Key::Char('w') | Key::Up => {
                if self.talent_cursor > 0 {
                    self.talent_cursor -= 1;
                } else {
                    self.talent_cursor = count - 1;
                }
                None
            }
            Key::Char('s') | Key::Down => {
                self.talent_cursor = (self.talent_cursor + 1) % count;
                None
            }
            Key::Enter => {
                self.talent = if self.talent_cursor < Talent::ALL.len() {
                    Some(Talent::ALL[self.talent_cursor])
                } else {
                    None
                };
                self.step = Step::Confirm;
                None
            }
            Key::Escape => {
                self.step = Step::Subclass;
                None
            }
            _ => None,
        }
    }

    fn handle_confirm(&mut self, ke: &crate::input::KeyEvent) -> Option<ChargenResult> {
        match &ke.key {
            Key::Enter | Key::Char('y') => {
                Some(ChargenResult::Done(Character {
                    name: self.name.clone(),
                    age: self.age,
                    class: self.class,
                    subclass: self.subclass,
                    stats: self.stats.clone(),
                    talent: self.talent,
                }))
            }
            Key::Escape | Key::Char('n') => {
                self.step = Step::Talent;
                None
            }
            _ => None,
        }
    }
}
