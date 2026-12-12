//! Shared implementation for the per-event hook binaries.
//!
//! Each binary in `src/bin/` calls [`run`] with its event name, so every
//! Claude Code hook event is handled by its own compiled executable. The
//! binaries share this code: read the hook JSON from stdin and append a
//! human-readable record of the invocation to a log file (default
//! `/tmp/claude-debugging-hooks.log`, override with `DEBUGGING_HOOK_LOG`).
//!
//! Hooks never write to stdout and always exit with code 0, so they do not
//! block, modify, or otherwise influence any Claude Code event.

use std::env;
use std::fs::OpenOptions;
use std::io::{self, Read, Write};
use std::process;
use std::time::{SystemTime, UNIX_EPOCH};

const DEFAULT_LOG_PATH: &str = "/tmp/claude-debugging-hooks.log";
/// Cap for the raw event payload copied into the log. Events such as
/// `PostToolUse` can carry very large tool responses; the full byte count is
/// still recorded in the `action=stdin` line.
const MAX_PAYLOAD_BYTES: usize = 256 * 1024;

/// Entry point shared by all per-event hook binaries.
///
/// `binary_event` is the event the binary was built for; it is compared with
/// `hook_event_name` from stdin and a mismatch is recorded in the log.
pub fn run(binary_event: &str) -> ! {
    let log_path = env::var("DEBUGGING_HOOK_LOG").unwrap_or_else(|_| DEFAULT_LOG_PATH.to_string());
    let argv: Vec<String> = env::args().skip(1).collect();
    let pid = process::id();

    let mut input = String::new();
    let read_result = io::stdin().read_to_string(&mut input);
    let received_event = extract_event_name(&input);

    let mut record = String::new();
    log_line(
        &mut record,
        binary_event,
        pid,
        &format!(
            "action=start binary_event={binary_event} received_event={} argv={argv:?} log={log_path}",
            received_event.as_deref().unwrap_or("<missing>")
        ),
    );
    if received_event.as_deref() != Some(binary_event) {
        log_line(
            &mut record,
            binary_event,
            pid,
            &format!(
                "action=event_mismatch expected={binary_event} received={}",
                received_event.as_deref().unwrap_or("<missing>")
            ),
        );
    }

    match &read_result {
        Ok(bytes) => log_line(&mut record, binary_event, pid, &format!("action=stdin bytes={bytes}")),
        Err(err) => log_line(
            &mut record,
            binary_event,
            pid,
            &format!("action=stdin_error error={err}"),
        ),
    }

    log_line(&mut record, binary_event, pid, "action=payload");
    if input.len() > MAX_PAYLOAD_BYTES {
        let mut end = MAX_PAYLOAD_BYTES;
        while !input.is_char_boundary(end) {
            end -= 1;
        }
        record.push_str(&input[..end]);
        if !record.ends_with('\n') {
            record.push('\n');
        }
        log_line(
            &mut record,
            binary_event,
            pid,
            &format!(
                "action=payload_truncated original_bytes={} kept_bytes={end}",
                input.len()
            ),
        );
    } else {
        record.push_str(&input);
        if !input.ends_with('\n') {
            record.push('\n');
        }
    }
    log_line(&mut record, binary_event, pid, "action=payload_end");
    log_line(
        &mut record,
        binary_event,
        pid,
        &format!("action=log_append path={log_path} mode=append"),
    );
    log_line(&mut record, binary_event, pid, "action=exit code=0");

    // One append per invocation keeps each record together. If the write
    // fails, report to stderr and keep exit code 0 so the hook never blocks.
    let write_result = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)
        .and_then(|mut file| {
            file.write_all(record.as_bytes())?;
            file.flush()
        });
    if let Err(err) = write_result {
        eprintln!("hook-logger: cannot write {log_path}: {err}");
    }

    // Hooks must not print to stdout: for several events stdout is injected
    // into the model context, and silence keeps this hook side-effect free.
    process::exit(0);
}

fn log_line(record: &mut String, event: &str, pid: u32, message: &str) {
    record.push_str(&format!(
        "[{}] pid={} event={} {}\n",
        iso8601_now(),
        pid,
        event,
        message
    ));
}

/// Extract the value of `"hook_event_name"` without a JSON dependency.
fn extract_event_name(input: &str) -> Option<String> {
    let key = "\"hook_event_name\"";
    let start = input.find(key)? + key.len();
    let rest = &input[start..];
    let colon = rest.find(':')?;
    let rest = rest[colon + 1..].trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn iso8601_now() -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let secs = now.as_secs() as i64;
    let millis = now.subsec_millis();
    let days = secs.div_euclid(86_400);
    let seconds_of_day = secs.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    let hour = seconds_of_day / 3_600;
    let minute = (seconds_of_day % 3_600) / 60;
    let second = seconds_of_day % 60;
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{millis:03}Z")
}

/// Howard Hinnant's `civil_from_days`: days since 1970-01-01 -> (year, month, day).
fn civil_from_days(days_since_epoch: i64) -> (i64, u32, u32) {
    let z = days_since_epoch + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if month <= 2 { year + 1 } else { year }, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_event_name() {
        assert_eq!(
            extract_event_name(r#"{"hook_event_name":"PreToolUse","tool_name":"Bash"}"#),
            Some("PreToolUse".to_string())
        );
        assert_eq!(extract_event_name("{}"), None);
    }

    #[test]
    fn formats_known_dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(20_649), (2026, 7, 15));
    }
}
