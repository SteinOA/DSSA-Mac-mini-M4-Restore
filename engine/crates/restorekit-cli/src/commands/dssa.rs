//! The guided Windows restore. Fixed Norwegian text; no ECID is ever shown.

use std::io::{BufRead, Write};
use std::path::Path;

use restorekit::pilot::{GateDecision, Stop};
use restorekit::restore::{self, Obliteration, PilotHooks};
use restorekit::{Error, Event, Result};

/// Only an exact answer counts. Closed or failed input is no answer.
fn answer_is(input: &mut dyn BufRead, expected: &str) -> bool {
    let mut line = String::new();
    matches!(input.read_line(&mut line), Ok(n) if n > 0) && line.trim() == expected
}

fn ask(question: &str, expected: &str) -> bool {
    println!("\n{question}");
    print!("Skriv {expected} for å gå videre, alt annet stopper: ");
    let _ = std::io::stdout().flush();
    answer_is(&mut std::io::stdin().lock(), expected)
}

const CABLE_QUESTION: &str = "Programmet ser én Mac mini M4 i DFU-modus, men kan ikke se hvilken Mac det er.\n\
    Kontroller at kabelen går til Mac-en som skal gjenopprettes.";

const ERASE_QUESTION: &str = "Mac-en er i Recovery, og ingenting er slettet ennå.\n\
    Går du videre, slettes ALT på denne Mac-en. Programmet kan ikke se om disken er tom,\n\
    og det kan ikke bevise hvilken Mac kabelen går til. Du må selv være sikker.";

/// Show each step once, and whole percent changes within it.
fn show_progress(event: Event, last: &mut Option<(String, u32)>) {
    match event {
        Event::Verifying => println!("Kontrollerer macOS-filen. Det kan ta noen minutter."),
        Event::RestoreStep { name, progress, .. } => {
            let percent = (progress * 100.0) as u32;
            let current = Some((name.clone(), percent));
            if current != *last {
                println!("{name}: {percent} %");
                *last = current;
            }
        }
        _ => {}
    }
}

pub fn restore(ipsw: &Path, cache_dir: Option<&Path>, verbose: bool, stop_at_recovery: bool) -> Result<()> {
    let mut last = None;
    let mut confirm_cable = || ask(CABLE_QUESTION, "JA");
    let hooks = PilotHooks {
        confirm_cable: &mut confirm_cable,
        at_recovery: Box::new(move || {
            if stop_at_recovery {
                GateDecision::StopAtRecovery
            } else if ask(ERASE_QUESTION, "SLETT") {
                GateDecision::Proceed
            } else {
                GateDecision::NotConfirmed
            }
        }),
    };
    let result = restore::pilot_restore(ipsw, cache_dir, verbose, hooks, &mut |event| {
        show_progress(event, &mut last)
    });
    match result {
        Ok(wipe) => {
            println!("\nRestoren er ferdig. Følg bruksanvisningen videre.");
            if matches!(wipe, Obliteration::Failed { .. }) {
                println!("Merk: Mac-en meldte at slettingen av krypteringsnøkkelen feilet.");
            }
            Ok(())
        }
        Err(Error::PilotStopped(Stop::StoppedAtRecovery)) => {
            println!("\n{}", Stop::StoppedAtRecovery);
            Ok(())
        }
        Err(error @ Error::RestoreFailed { .. }) => {
            println!("\nRestoren feilet, og programmet prøver ikke på nytt. Se bruksanvisningen.");
            Err(error)
        }
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_exact_word_counts() {
        assert!(answer_is(&mut "SLETT\r\n".as_bytes(), "SLETT"));
        for input in ["", "\n", "slett\n", "SLETT NÅ\n", "JA\n", "y\n"] {
            assert!(!answer_is(&mut input.as_bytes(), "SLETT"));
        }
    }

    #[test]
    fn the_questions_say_what_the_program_cannot_know() {
        assert!(CABLE_QUESTION.contains("kan ikke se hvilken Mac"));
        assert!(ERASE_QUESTION.contains("kan ikke se om disken er tom"));
    }
}
