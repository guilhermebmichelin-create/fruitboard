use super::*;
use std::fs;
use std::path::Path;
use std::sync::OnceLock;

fn fake_binary() -> &'static PathBuf {
    static BINARY: OnceLock<PathBuf> = OnceLock::new();
    BINARY.get_or_init(|| {
        let directory = std::env::temp_dir().join(format!(
            "fruitboard-supervisor-test-{}-{} space Ω",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&directory).unwrap();
        let executable = directory.join(format!("child{}", std::env::consts::EXE_SUFFIX));
        let result = Command::new("rustc")
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/support/supervisor_child.rs"))
            .args(["--edition=2024", "-C", "debuginfo=0", "-o"])
            .arg(&executable)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        executable
    })
}

fn supervisor(mode: &str) -> ParserSupervisor {
    let mut supervisor = ParserSupervisor::new(
        fake_binary().clone(),
        SupervisorLimits {
            request_timeout: Duration::from_secs(2),
            max_requests_per_process: 10,
        },
    )
    .unwrap();
    supervisor.arguments.push(mode.into());
    supervisor
}

fn health(supervisor: &mut ParserSupervisor) -> Result<ProtocolReply, SupervisorError> {
    supervisor.request(ParserRequest::HealthCheck, &CancellationToken::default())
}

fn result(reply: ProtocolReply) -> Value {
    match reply {
        ProtocolReply::Result(value) => value,
        ProtocolReply::Rejected { .. } => panic!("expected result"),
    }
}

#[test]
fn healthy_process_is_reused_recycled_and_explicitly_reaped() {
    let mut supervisor = supervisor("healthy");
    supervisor.limits.max_requests_per_process = 2;
    let first = result(health(&mut supervisor).unwrap());
    let second = result(health(&mut supervisor).unwrap());
    assert_eq!(first["pid"], second["pid"]);
    let next = result(health(&mut supervisor).unwrap());
    assert_ne!(first["pid"], next["pid"]);
    supervisor.shutdown().unwrap();
    assert!(supervisor.running.is_none());
    supervisor.shutdown().unwrap();
    assert_eq!(result(health(&mut supervisor).unwrap())["status"], "ok");
}

#[test]
fn protocol_faults_retire_process_and_later_work_recovers_without_replay() {
    for (mode, expected) in [
        ("crash", SupervisorError::ProcessStopped),
        ("truncated", SupervisorError::ProcessStopped),
        ("oversized", SupervisorError::ResponseLimit),
        ("duplicate-envelope", SupervisorError::InvalidProtocol),
        ("malformed", SupervisorError::InvalidProtocol),
        ("wrong-id", SupervisorError::InvalidProtocol),
        ("wrong-version", SupervisorError::InvalidProtocol),
        ("wrong-schema", SupervisorError::InvalidProtocol),
        ("ambiguous", SupervisorError::InvalidProtocol),
        ("missing-result", SupervisorError::InvalidProtocol),
        ("null-result", SupervisorError::InvalidProtocol),
        ("private-error", SupervisorError::InvalidProtocol),
    ] {
        let mut supervisor = supervisor(mode);
        assert!(
            matches!(health(&mut supervisor), Err(error) if error == expected),
            "{mode}"
        );
        assert!(supervisor.running.is_none(), "{mode}");
        assert_eq!(supervisor.sequence, 1, "failed requests are never replayed");
        supervisor.arguments = vec!["healthy".into()];
        assert_eq!(result(health(&mut supervisor).unwrap())["status"], "ok");
        assert_eq!(supervisor.sequence, 2);
    }
}

#[test]
fn valid_file_rejection_keeps_healthy_process_and_stderr_cannot_block_replies() {
    let mut supervisor = supervisor("rejection");
    assert!(
        matches!(health(&mut supervisor), Ok(ProtocolReply::Rejected { code }) if code == "INPUT_CHANGED")
    );
    let process = supervisor.running.as_ref().unwrap().child.id();
    assert!(matches!(
        health(&mut supervisor),
        Ok(ProtocolReply::Rejected { .. })
    ));
    assert_eq!(supervisor.running.as_ref().unwrap().child.id(), process);
    supervisor.shutdown().unwrap();
    supervisor.arguments = vec!["stderr-flood".into()];
    assert_eq!(result(health(&mut supervisor).unwrap())["status"], "ok");
}

#[test]
fn timeout_retires_even_a_process_that_never_reads_its_input() {
    let mut supervisor = supervisor("blocked-input");
    supervisor.limits.request_timeout = Duration::from_millis(150);
    let root = fake_binary().parent().unwrap().to_path_buf();
    let request = ParserRequest::Parse(ParseRequest {
        path: root.join("synthetic.flp"),
        expected: ExpectedFingerprint {
            size: 1,
            modified_at_ms: 1,
        },
        allowed_roots: vec![root.join("a".repeat(50_000))],
    });
    let started = Instant::now();
    assert!(matches!(
        supervisor.request(request, &CancellationToken::default()),
        Err(SupervisorError::TimedOut)
    ));
    assert!(started.elapsed() < Duration::from_secs(5));
    assert!(supervisor.running.is_none());
}

#[test]
fn cancellation_retires_an_inflight_process_and_precancel_does_not_spawn() {
    let mut supervisor = supervisor("stall");
    let marker = fake_binary()
        .parent()
        .unwrap()
        .join("cancellation-request-observed");
    supervisor.arguments.push(marker.clone().into_os_string());
    let cancellation = CancellationToken::default();
    let observed_token = cancellation.clone();
    let signal = thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(5);
        while !marker.exists() {
            assert!(
                Instant::now() < deadline,
                "child did not observe the request"
            );
            thread::sleep(Duration::from_millis(5));
        }
        observed_token.cancel();
        fs::remove_file(marker).unwrap();
    });
    assert!(matches!(
        supervisor.request(ParserRequest::HealthCheck, &cancellation),
        Err(SupervisorError::Cancelled)
    ));
    signal.join().unwrap();
    assert!(supervisor.running.is_none());
    assert!(matches!(
        supervisor.request(ParserRequest::HealthCheck, &cancellation),
        Err(SupervisorError::Cancelled)
    ));
    assert!(supervisor.running.is_none());
}

#[test]
fn drop_terminates_and_reaps_the_owned_child() {
    let mut supervisor = supervisor("healthy");
    health(&mut supervisor).unwrap();
    let pid = supervisor.running.as_ref().unwrap().child.id();
    #[cfg(not(windows))]
    drop(supervisor);
    #[cfg(target_os = "linux")]
    assert!(!Path::new(&format!("/proc/{pid}")).exists());
    #[cfg(windows)]
    {
        // Locale-independent liveness check. The previous `tasklist.exe`
        // probe decoded localized console text as UTF-8, which fails on
        // hosts whose OEM output is not UTF-8 (e.g. pt-BR Windows emits
        // "INFORMAÇÕES: nenhuma tarefa em execução ..."). Observing the
        // exact process object below never decodes localized text.
        use windows_sys::Win32::Foundation::{
            CloseHandle, ERROR_INVALID_PARAMETER, FALSE, GetLastError, STILL_ACTIVE, WAIT_OBJECT_0,
        };
        use windows_sys::Win32::System::Threading::{
            GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
            PROCESS_SYNCHRONIZE, WaitForSingleObject,
        };
        // SAFETY: raw process-handle FFI with explicit null/return checks.
        // The observation handle is opened before `drop`, so it refers to
        // the exact pre-drop process object and later PID reuse cannot
        // confuse the assertions.
        unsafe {
            let observed = OpenProcess(
                PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE,
                FALSE,
                pid,
            );
            assert!(
                !observed.is_null(),
                "expected the owned child to be observable before drop"
            );
            drop(supervisor);
            assert_eq!(
                WaitForSingleObject(observed, 5_000),
                WAIT_OBJECT_0,
                "dropping the supervisor must terminate the owned child"
            );
            let mut code = STILL_ACTIVE as u32;
            assert_ne!(GetExitCodeProcess(observed, &mut code), FALSE);
            assert_ne!(
                code, STILL_ACTIVE as u32,
                "terminated child must report a real exit code"
            );
            assert_ne!(CloseHandle(observed), FALSE);
            // Reap: with every handle closed, the process object must go away.
            // Windows can keep the terminated object briefly while the last
            // references drain, so poll boundedly instead of asserting once.
            let gone_by = Instant::now() + Duration::from_secs(5);
            loop {
                let reopened = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, FALSE, pid);
                if reopened.is_null() {
                    assert_eq!(GetLastError(), ERROR_INVALID_PARAMETER);
                    break;
                }
                CloseHandle(reopened);
                assert!(
                    Instant::now() < gone_by,
                    "reaped child must stop being re-openable by PID"
                );
                thread::sleep(Duration::from_millis(20));
            }
        }
    }
}

#[test]
fn request_limits_invalid_paths_and_spawn_failures_are_fixed_errors() {
    assert!(matches!(
        ParserSupervisor::new(
            PathBuf::from("relative-parser"),
            SupervisorLimits::default()
        ),
        Err(SupervisorError::InvalidConfiguration)
    ));
    let mut supervisor = supervisor("healthy");
    let root = fake_binary().parent().unwrap().to_path_buf();
    let request = ParserRequest::Parse(ParseRequest {
        path: PathBuf::from("relative.flp"),
        expected: ExpectedFingerprint {
            size: 1,
            modified_at_ms: 1,
        },
        allowed_roots: vec![root.clone()],
    });
    assert!(matches!(
        supervisor.request(request, &CancellationToken::default()),
        Err(SupervisorError::InvalidRequest)
    ));
    let request = ParserRequest::Parse(ParseRequest {
        path: root.join("synthetic.flp"),
        expected: ExpectedFingerprint {
            size: 1,
            modified_at_ms: 1,
        },
        allowed_roots: vec![root.join("x".repeat(MAX_REQUEST_BYTES))],
    });
    assert!(matches!(
        supervisor.request(request, &CancellationToken::default()),
        Err(SupervisorError::RequestLimit)
    ));
    assert!(supervisor.running.is_none());
    let request = ParserRequest::Parse(ParseRequest {
        path: root.join("synthetic.flp"),
        expected: ExpectedFingerprint {
            size: 1,
            modified_at_ms: 1,
        },
        allowed_roots: vec![root.clone(); MAX_ALLOWED_ROOTS + 1],
    });
    assert!(matches!(
        supervisor.request(request, &CancellationToken::default()),
        Err(SupervisorError::RequestLimit)
    ));
    assert!(supervisor.running.is_none());
    let mut missing = ParserSupervisor::new(
        root.join("missing-private-executable"),
        SupervisorLimits::default(),
    )
    .unwrap();
    assert!(matches!(
        health(&mut missing),
        Err(SupervisorError::StartFailed)
    ));
}

#[test]
fn response_limit_rejects_an_unterminated_over_limit_line() {
    let mut bytes = vec![b'x'; MAX_RESPONSE_BYTES + 1];
    assert!(matches!(
        read_response(&mut std::io::Cursor::new(bytes.clone())),
        Err(SupervisorError::ResponseLimit)
    ));
    bytes.truncate(MAX_RESPONSE_BYTES);
    bytes.push(b'\n');
    assert_eq!(
        read_response(&mut std::io::Cursor::new(bytes))
            .unwrap()
            .len(),
        MAX_RESPONSE_BYTES
    );
}

#[test]
fn stalled_over_limit_reply_fails_fast_without_waiting_for_timeout() {
    let mut supervisor = supervisor("oversized-stalled");
    supervisor.limits.request_timeout = Duration::from_secs(2);
    let started = Instant::now();
    assert!(matches!(
        health(&mut supervisor),
        Err(SupervisorError::ResponseLimit)
    ));
    assert!(started.elapsed() < Duration::from_secs(1));
    assert!(supervisor.running.is_none());
}

#[test]
fn duplicate_json_keys_in_replies_are_rejected_as_invalid_protocol() {
    let id = "00000000-0000-0000-0000-000000000001";
    for reply in [
        format!(
            r#"{{"protocolVersion":1,"schemaVersion":2,"id":"{id}","result":{{}},"result":{{}}}}"#
        ),
        format!(
            r#"{{"protocolVersion":1,"schemaVersion":2,"id":"{id}","result":{{"status":"ok","status":"failed"}}}}"#
        ),
        format!(
            r#"{{"protocolVersion":1,"schemaVersion":2,"id":"{id}","error":{{"code":"INPUT_CHANGED","code":"PRIVATE"}}}}"#
        ),
    ] {
        assert!(
            matches!(
                decode_reply(reply.as_bytes(), id),
                Err(SupervisorError::InvalidProtocol)
            ),
            "accepted {reply}"
        );
    }
}

#[test]
fn natural_exit_between_requests_is_reaped_and_replaced() {
    let mut supervisor = supervisor("exit-after-reply");
    let first = result(health(&mut supervisor).unwrap());
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        if supervisor
            .running
            .as_mut()
            .expect("running")
            .child
            .try_wait()
            .unwrap()
            .is_some()
        {
            break;
        }
        assert!(Instant::now() < deadline, "child did not exit");
        thread::sleep(Duration::from_millis(5));
    }
    supervisor.arguments = vec!["healthy".into()];
    let next = result(health(&mut supervisor).unwrap());
    assert_ne!(first["pid"], next["pid"]);
    supervisor.shutdown().unwrap();
}

#[test]
fn unknown_top_level_envelope_fields_are_rejected_while_result_fields_stay_untrusted() {
    let id = "00000000-0000-0000-0000-000000000001";
    for reply in [
        format!(
            r#"{{"protocolVersion":1,"schemaVersion":2,"id":"{id}","result":{{}},"private":"C:\\secret"}}"#
        ),
        format!(
            r#"{{"protocolVersion":1,"schemaVersion":2,"id":"{id}","error":{{"code":"INPUT_CHANGED"}},"extra":true}}"#
        ),
    ] {
        assert!(
            matches!(
                decode_reply(reply.as_bytes(), id),
                Err(SupervisorError::InvalidProtocol)
            ),
            "accepted {reply}"
        );
    }
    let with_result_field = format!(
        r#"{{"protocolVersion":1,"schemaVersion":2,"id":"{id}","result":{{"status":"ok","futureField":true}}}}"#
    );
    assert!(matches!(
        decode_reply(with_result_field.as_bytes(), id),
        Ok(ProtocolReply::Result(value)) if value["futureField"] == true
    ));
    let rejected = format!(
        r#"{{"protocolVersion":1,"schemaVersion":2,"id":"{id}","error":{{"code":"INPUT_CHANGED"}}}}"#
    );
    assert!(matches!(
        decode_reply(rejected.as_bytes(), id),
        Ok(ProtocolReply::Rejected { code }) if code == "INPUT_CHANGED"
    ));
}

#[test]
fn unsolicited_next_reply_cannot_satisfy_a_later_request() {
    let mut supervisor = supervisor("extra-reply");
    let first = result(health(&mut supervisor).unwrap());
    assert_eq!(first["status"], "ok");
    assert!(matches!(
        health(&mut supervisor),
        Err(SupervisorError::InvalidProtocol)
    ));
    assert!(supervisor.running.is_none());
}

#[cfg(windows)]
#[test]
fn windows_aliased_paths_and_roots_are_rejected_before_starting_a_process() {
    let root = fake_binary().parent().unwrap().to_path_buf();
    let valid = root.join("synthetic.flp");
    let mut supervisor = supervisor("healthy");
    for (path, roots) in [
        (root.join("synthetic.flp."), vec![root.clone()]),
        (root.join("synthetic.flp "), vec![root.clone()]),
        (root.join("synthetic.flp:stream"), vec![root.clone()]),
        (
            PathBuf::from(format!(r"\\.\{}", valid.display())),
            vec![root.clone()],
        ),
        (valid.clone(), vec![root.join("root.")]),
        (
            valid.clone(),
            vec![PathBuf::from(format!(r"\\.\{}", root.display()))],
        ),
    ] {
        let request = ParserRequest::Parse(ParseRequest {
            path,
            expected: ExpectedFingerprint {
                size: 1,
                modified_at_ms: 1,
            },
            allowed_roots: roots,
        });
        assert!(matches!(
            supervisor.request(request, &CancellationToken::default()),
            Err(SupervisorError::InvalidRequest)
        ));
        assert!(supervisor.running.is_none());
    }
    for executable in [
        root.join("child.exe."),
        root.join("child.exe "),
        root.join("child.exe:stream"),
        PathBuf::from(format!(r"\\.\{}", valid.display())),
    ] {
        assert!(matches!(
            ParserSupervisor::new(executable, SupervisorLimits::default()),
            Err(SupervisorError::InvalidConfiguration)
        ));
    }
}
