use super::*;

fn expected_command_bytes(
    command: &str,
    shell_type: ShellType,
    is_bracketed_paste_enabled: bool,
) -> Vec<u8> {
    let mut bytes = shell_type.kill_buffer_bytes().to_vec();
    if is_bracketed_paste_enabled && !command.is_empty() {
        bytes.extend(escape_sequences::BRACKETED_PASTE_START);
        bytes.extend(command.as_bytes());
        bytes.extend(escape_sequences::BRACKETED_PASTE_END);
    } else {
        bytes.extend(command.as_bytes());
    }
    bytes.extend(shell_type.execute_command_bytes());
    bytes
}

#[test]
fn normalizes_crlf_for_posix_shells_on_windows() {
    let command = "printf one\r\nprintf two\nprintf three";
    let normalized_command = "printf one\nprintf two\nprintf three";

    for shell_type in [ShellType::Bash, ShellType::Fish, ShellType::Zsh] {
        for is_bracketed_paste_enabled in [false, true] {
            assert_eq!(
                bytes_to_execute_command(command, shell_type, is_bracketed_paste_enabled, true),
                expected_command_bytes(normalized_command, shell_type, is_bracketed_paste_enabled),
                "shell: {shell_type:?}, bracketed paste: {is_bracketed_paste_enabled}",
            );
        }
    }
}

#[test]
fn preserves_lf_for_posix_shells_off_windows() {
    let command = "printf one\nprintf two";

    for shell_type in [ShellType::Bash, ShellType::Fish, ShellType::Zsh] {
        for is_bracketed_paste_enabled in [false, true] {
            assert_eq!(
                bytes_to_execute_command(command, shell_type, is_bracketed_paste_enabled, false),
                expected_command_bytes(command, shell_type, is_bracketed_paste_enabled),
                "shell: {shell_type:?}, bracketed paste: {is_bracketed_paste_enabled}",
            );
        }
    }
}

#[test]
fn normalizes_line_endings_to_cr_for_powershell() {
    let command = "Write-Output one\r\nWrite-Output two\nWrite-Output three";
    let normalized_command = "Write-Output one\rWrite-Output two\rWrite-Output three";

    for is_windows in [false, true] {
        for is_bracketed_paste_enabled in [false, true] {
            assert_eq!(
                bytes_to_execute_command(
                    command,
                    ShellType::PowerShell,
                    is_bracketed_paste_enabled,
                    is_windows,
                ),
                expected_command_bytes(
                    normalized_command,
                    ShellType::PowerShell,
                    is_bracketed_paste_enabled,
                ),
                "Windows: {is_windows}, bracketed paste: {is_bracketed_paste_enabled}",
            );
        }
    }
}
