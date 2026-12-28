//! Signing in to Singularity itself. There is no server yet, so accounts only exist on this computer.

use eframe::egui::{Key, ScrollArea, Ui};

use crate::data::{Account, Data, check_email, check_name, check_password};
use crate::theme::{self, WHITE, icon};
use crate::widgets::{self, Field};

#[derive(Default)]
enum Step {
    #[default]
    SignIn,
    Create,
    /// Waiting for the six digits.
    Code(Account),
}

#[derive(Default)]
pub struct SignIn {
    step: Step,
    email: String,
    username: String,
    password: String,
    two_step: bool,
    code: String,
    /// Mistakes are only pointed out after the first try.
    tried: bool,
    problem: Option<&'static str>,
}

impl SignIn {
    /// Returns the account once someone is in.
    pub fn show(&mut self, ui: &mut Ui, data: &mut Data) -> Option<Account> {
        let enter = ui.input(|i| i.key_pressed(Key::Enter));
        ScrollArea::vertical()
            .id_salt("sign in")
            .auto_shrink(false)
            .show(ui, |ui| {
                ui.set_max_width(ui.available_width() - 16.0);
                ui.add_space((ui.available_height() * 0.10).min(60.0));
                match self.step {
                    Step::SignIn => self.sign_in(ui, data, enter),
                    Step::Create => self.create(ui, data, enter),
                    Step::Code(_) => self.code(ui, enter),
                }
            })
            .inner
    }

    fn go(&mut self, step: Step) {
        self.step = step;
        self.password.clear();
        self.code.clear();
        self.tried = false;
        self.problem = None;
    }

    fn sign_in(&mut self, ui: &mut Ui, data: &Data, enter: bool) -> Option<Account> {
        title(ui, "Sign in");
        test_note(ui);
        let empty = |value: &str, words| (self.tried && value.is_empty()).then_some(words);
        let options = Field {
            error: empty(&self.email, "Enter your email or username").or(self.problem),
            ..Default::default()
        };
        let mut typed = widgets::field(ui, "Email or username", &mut self.email, options).changed();
        let options = Field {
            password: true,
            error: (self.tried && self.password.is_empty()).then_some("Enter your password"),
            ..Default::default()
        };
        typed |= widgets::field(ui, "Password", &mut self.password, options).changed();
        if typed {
            self.problem = None;
        }
        ui.add_space(8.0);
        if widgets::solid(ui, "Sign in").clicked() || enter {
            self.tried = true;
            let who = self.email.trim();
            if !who.is_empty() && !self.password.is_empty() {
                let found = data.known.iter().find(|a| {
                    a.email.eq_ignore_ascii_case(who) || a.username.eq_ignore_ascii_case(who)
                });
                match found.cloned() {
                    None => self.problem = Some("No account with that name on this PC yet"),
                    Some(account) if account.two_step => self.go(Step::Code(account)),
                    Some(account) => {
                        self.go(Step::SignIn);
                        return Some(account);
                    }
                }
            }
        }
        ui.add_space(10.0);
        if widgets::link(ui, Some(icon::ADD), "Create an account").clicked() {
            self.go(Step::Create);
        }
        if widgets::link(ui, Some(icon::USER), "Use the test account").clicked() {
            self.go(Step::SignIn);
            return Some(Account::test());
        }
        None
    }

    fn create(&mut self, ui: &mut Ui, data: &mut Data, enter: bool) -> Option<Account> {
        title(ui, "Create an account");
        test_note(ui);
        let (email, username) = (
            self.email.trim().to_owned(),
            self.username.trim().to_owned(),
        );
        let taken = data
            .known
            .iter()
            .any(|a| a.email.eq_ignore_ascii_case(&email));
        let used = data
            .known
            .iter()
            .any(|a| a.username.eq_ignore_ascii_case(&username));
        let email_check = check_email(&email).and(if taken {
            Err("That email already has an account on this PC")
        } else {
            Ok(())
        });
        let name_check = check_name(&username).and(if used {
            Err("That username is taken")
        } else {
            Ok(())
        });
        let password_check = check_password(&self.password);
        let error = |check: Result<(), &'static str>| check.err().filter(|_| self.tried);
        let options = [
            Field {
                hint: "name@example.com",
                error: error(email_check),
                ..Default::default()
            },
            Field {
                limit: 16,
                error: error(name_check),
                ..Default::default()
            },
            Field {
                hint: "At least 10 characters",
                password: true,
                error: error(password_check),
                ..Default::default()
            },
        ];
        widgets::field(ui, "Email", &mut self.email, options[0]);
        widgets::field(ui, "Username", &mut self.username, options[1]);
        widgets::field(ui, "Password", &mut self.password, options[2]);
        widgets::toggle_row(ui, "Two-step sign-in (optional)", &mut self.two_step);
        ui.add_space(14.0);
        if widgets::solid(ui, "Create account").clicked() || enter {
            self.tried = true;
            if email_check.and(name_check).and(password_check).is_ok() {
                let account = Account {
                    email,
                    username,
                    two_step: self.two_step,
                };
                data.known.push(account.clone());
                *self = Self::default();
                return Some(account);
            }
        }
        ui.add_space(10.0);
        if widgets::link(ui, None, "I already have an account").clicked() {
            self.go(Step::SignIn);
        }
        None
    }

    fn code(&mut self, ui: &mut Ui, enter: bool) -> Option<Account> {
        title(ui, "Enter your code");
        widgets::dim(
            ui,
            "This is where the code from your authenticator app goes. In this test version any six digits work.",
        );
        ui.add_space(8.0);
        let good = self.code.len() == 6 && self.code.chars().all(|c| c.is_ascii_digit());
        let options = Field {
            hint: "123456",
            limit: 6,
            error: (self.tried && !good).then_some("Enter the six digits"),
            ..Default::default()
        };
        widgets::field(ui, "Code", &mut self.code, options);
        ui.add_space(8.0);
        if widgets::solid(ui, "Continue").clicked() || enter {
            self.tried = true;
            if good && let Step::Code(account) = std::mem::take(&mut self.step) {
                self.go(Step::SignIn);
                return Some(account);
            }
        }
        ui.add_space(10.0);
        if widgets::link(ui, None, "Back").clicked() {
            self.go(Step::SignIn);
        }
        None
    }
}

fn title(ui: &mut Ui, words: &str) {
    widgets::text(ui, words, theme::title(26.0), WHITE);
    ui.add_space(6.0);
}

fn test_note(ui: &mut Ui) {
    widgets::dim(
        ui,
        "Test version: accounts only exist on this PC. Passwords aren't saved or checked, so make one up and don't use a real one.",
    );
    ui.add_space(8.0);
}
