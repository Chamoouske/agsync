//! Questions asked on the terminal: yes/no for [`Confirm`], and free text for `init`.

use std::io::{BufRead, IsTerminal, Write};

use agsync_core::prompt::{Confirm, yes_or};

/// Asks on the terminal.
pub struct Terminal;

impl Confirm for Terminal {
    fn can_answer(&self) -> bool {
        std::io::stdin().is_terminal()
    }

    fn ask(&self, question: &str) -> anyhow::Result<bool> {
        yes_no(
            question,
            false,
            &mut std::io::stdin().lock(),
            &mut std::io::stdout(),
        )
    }
}

/// [`Terminal`] where an empty answer is yes.
pub struct TerminalYesByDefault;

impl Confirm for TerminalYesByDefault {
    fn can_answer(&self) -> bool {
        Terminal.can_answer()
    }

    fn ask(&self, question: &str) -> anyhow::Result<bool> {
        yes_no(
            question,
            true,
            &mut std::io::stdin().lock(),
            &mut std::io::stdout(),
        )
    }
}

/// [`agsync_core::prompt::Yes`] with `yes`, else [`Terminal`].
pub fn from_flag(yes: bool) -> &'static dyn Confirm {
    yes_or(yes, &Terminal)
}

/// Writes `question [s/N] ` (`[S/n] ` when `default` is yes) and reads one line; s/sim/y/yes
/// count as yes, an empty line as `default`, anything else as no.
fn yes_no(
    question: &str,
    default: bool,
    input: &mut impl BufRead,
    out: &mut impl Write,
) -> anyhow::Result<bool> {
    let choices = if default { "[S/n]" } else { "[s/N]" };
    write!(out, "{question} {choices} ")?;
    out.flush()?;
    let mut answer = String::new();
    input.read_line(&mut answer)?;
    let answer = answer.trim().to_lowercase();
    if answer.is_empty() {
        return Ok(default);
    }
    Ok(matches!(answer.as_str(), "s" | "sim" | "y" | "yes"))
}

/// Prints `question: ` and reads lines until one is not blank; errors when stdin ends.
pub fn ask(question: &str) -> anyhow::Result<String> {
    loop {
        print!("{question}: ");
        std::io::stdout().flush()?;
        let mut answer = String::new();
        let read = std::io::stdin().lock().read_line(&mut answer)?;
        if read == 0 {
            println!();
            anyhow::bail!("entrada encerrada sem resposta para \"{question}\"");
        }
        let answer = answer.trim();
        if !answer.is_empty() {
            return Ok(answer.to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yes_flag_answers_without_a_terminal() {
        assert!(from_flag(true).can_answer());
    }

    #[test]
    fn terminal_question_reads_one_line() {
        for (line, expected) in [
            ("s\n", true),
            ("SIM\n", true),
            ("y\n", true),
            ("yes\n", true),
            ("n\n", false),
            ("\n", false),
            ("", false),
        ] {
            let mut out = Vec::new();
            let answer = yes_no(
                "Aplicar estas mudancas?",
                false,
                &mut line.as_bytes(),
                &mut out,
            )
            .unwrap();
            assert_eq!(answer, expected, "{line:?}");
            assert_eq!(
                String::from_utf8(out).unwrap(),
                "Aplicar estas mudancas? [s/N] "
            );
        }
    }

    #[test]
    fn an_empty_answer_is_yes_when_yes_is_the_default() {
        for (line, expected) in [
            (
                "
", true,
            ),
            ("", true),
            (
                "s
", true,
            ),
            (
                "n
", false,
            ),
            (
                "nao
", false,
            ),
        ] {
            let mut out = Vec::new();
            let answer = yes_no("Reaplicar agora?", true, &mut line.as_bytes(), &mut out).unwrap();
            assert_eq!(answer, expected, "{line:?}");
            assert_eq!(String::from_utf8(out).unwrap(), "Reaplicar agora? [S/n] ");
        }
    }
}
