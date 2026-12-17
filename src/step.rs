use std::fmt;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail};

/// One command sadr runs in the new project, kept as data so `--dry-run` can print exactly what
/// a real run would do.
pub struct Step {
    pub args: Vec<String>,
    /// Fed to the command's standard input, for `gh api --input -` with a JSON body.
    pub stdin: Option<String>,
    /// A failure whose standard error contains the first text is expected, and passes with the
    /// second printed as a warning.
    tolerate: Option<(&'static str, &'static str)>,
}

impl Step {
    pub fn new<I: IntoIterator<Item = S>, S: Into<String>>(args: I) -> Self {
        Step {
            args: args.into_iter().map(Into::into).collect(),
            stdin: None,
            tolerate: None,
        }
    }

    pub fn with_stdin(mut self, input: String) -> Self {
        self.stdin = Some(input);
        self
    }

    /// Lets the step fail when its standard error contains `needle`, printing `warning` instead.
    pub fn tolerating(mut self, needle: &'static str, warning: &'static str) -> Self {
        self.tolerate = Some((needle, warning));
        self
    }

    /// The failure this step lets pass, if any.
    #[cfg(test)]
    pub fn tolerance(&self) -> Option<&'static str> {
        self.tolerate.map(|(needle, _)| needle)
    }

    fn run(&self, dir: &Path) -> Result<()> {
        let mut command = Command::new(&self.args[0]);
        command.args(&self.args[1..]).current_dir(dir);
        if self.stdin.is_some() {
            command.stdin(Stdio::piped());
        }
        // Standard error is read to recognise the tolerated failure, then shown as it was.
        if self.tolerate.is_some() {
            command.stderr(Stdio::piped());
        }
        let mut child = command
            .spawn()
            .with_context(|| format!("couldn't start `{self}`"))?;
        if let (Some(input), Some(mut pipe)) = (&self.stdin, child.stdin.take()) {
            pipe.write_all(input.as_bytes())?;
        }
        let output = child.wait_with_output()?;
        let stderr = String::from_utf8_lossy(&output.stderr);
        eprint!("{stderr}");
        if output.status.success() {
            return Ok(());
        }
        match self.tolerate {
            Some((needle, warning)) if stderr.contains(needle) => {
                eprintln!("{warning}");
                Ok(())
            }
            _ => bail!("`{self}` failed ({})", output.status),
        }
    }
}

/// The command as it would be typed, quoting any argument with a space in it.
impl fmt::Display for Step {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let words: Vec<String> = self
            .args
            .iter()
            .map(|a| {
                if a.contains(' ') {
                    format!("'{a}'")
                } else {
                    a.clone()
                }
            })
            .collect();
        write!(f, "{}", words.join(" "))?;
        if self.stdin.is_some() {
            write!(f, " <<< (JSON)")?;
        }
        Ok(())
    }
}

/// Runs each step in `dir`, stopping at the first that fails.
pub fn run_all(dir: &Path, steps: &[Step]) -> Result<()> {
    for step in steps {
        step.run(dir)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn failing_with(stderr: &str) -> Step {
        Step::new(["bash", "-c", &format!("echo '{stderr}' >&2; exit 1")])
    }

    #[test]
    fn tolerates_only_the_failure_it_names() {
        let dir = std::env::temp_dir();
        let refusal =
            "Upgrade to GitHub Pro or make this repository public to enable this feature.";
        let named = "make this repository public";
        assert!(
            failing_with(refusal)
                .tolerating(named, "w")
                .run(&dir)
                .is_ok()
        );
        assert!(
            failing_with("Bad credentials")
                .tolerating(named, "w")
                .run(&dir)
                .is_err()
        );
        assert!(failing_with(refusal).run(&dir).is_err());
        assert!(Step::new(["true"]).tolerating(named, "w").run(&dir).is_ok());
    }
}
