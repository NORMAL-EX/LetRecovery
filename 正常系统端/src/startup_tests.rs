use crate::startup::{
    classify_startup_route, parse_restore_windows_update_cli, should_request_gui_elevation,
    StartupRoute,
};

fn args(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

#[test]
fn restore_windows_update_cli_is_fixed_and_parameterless() {
    assert!(
        !parse_restore_windows_update_cli(&args(&["LetRecovery.exe"]))
            .expect("ordinary startup should parse")
    );
    assert!(parse_restore_windows_update_cli(&args(&[
        "LetRecovery.exe",
        "--restore-windows-update",
    ]))
    .expect("fixed maintenance command should parse"));
    assert!(parse_restore_windows_update_cli(&args(&[
        "LetRecovery.exe",
        "/restore-windows-update",
    ]))
    .expect("Windows-style spelling should be case-insensitive"));
}

#[test]
fn restore_windows_update_cli_rejects_duplicates_and_combinations() {
    assert!(parse_restore_windows_update_cli(&args(&[
        "LetRecovery.exe",
        "--restore-windows-update",
        "--restore-windows-update",
    ]))
    .is_err());
    assert!(parse_restore_windows_update_cli(&args(&[
        "LetRecovery.exe",
        "--restore-windows-update",
        "--install",
    ]))
    .is_err());
}

#[test]
fn startup_router_never_treats_cli_or_internal_handoffs_as_gui() {
    for values in [
        &["LetRecovery.exe", "help"][..],
        &["LetRecovery.exe", "install", "run"][..],
        &["LetRecovery.exe", "config", "generate"][..],
        &["LetRecovery.exe", "update", "restore"][..],
        &["LetRecovery.exe", "tool", "network-info", "inspect"][..],
        &["LetRecovery.exe", "--restore-windows-update"][..],
        &[
            "LetRecovery.exe",
            "--internal-restore-personal-files",
            "0123456789abcdef0123456789abcdef",
        ][..],
        &[
            "LetRecovery.exe",
            "--internal-restore-personal-files-at-shell",
            "0123456789abcdef0123456789abcdef",
        ][..],
        &[
            "LetRecovery.exe",
            "--internal-restore-personal-files-before-shell",
            "0123456789abcdef0123456789abcdef",
        ][..],
        &[
            "LetRecovery.exe",
            "--internal-personal-restore-progress-shell",
            "0123456789abcdef0123456789abcdef",
        ][..],
        &[
            "LetRecovery.exe",
            "--internal-activate-personal-restore-shell-gate",
            "0123456789abcdef0123456789abcdef",
        ][..],
        &[
            "LetRecovery.exe",
            "--internal-begin-personal-restore-second-logon",
            "0123456789abcdef0123456789abcdef",
        ][..],
        &[
            "LetRecovery.exe",
            "--internal-rearm-personal-restore-before-shell",
            "0123456789abcdef0123456789abcdef",
        ][..],
        &[
            "LetRecovery.exe",
            "--internal-restore-personal-files-after-shell",
            "0123456789abcdef0123456789abcdef",
            "true",
        ][..],
        &[
            "LetRecovery.exe",
            "--internal-register-personal-files-at-shell",
            "0123456789abcdef0123456789abcdef",
            r"C:\LetRecovery-first-logon.cmd",
        ][..],
        &[
            "LetRecovery.exe",
            "--internal-prepare-local-rid",
            "500",
            "004c005200410064006d0069006e00310031",
        ][..],
        &[
            "LetRecovery.exe",
            "--internal-store-builtin-administrator-secret",
        ][..],
        &[
            "LetRecovery.exe",
            "--internal-begin-builtin-administrator-transition-with-personal-restore",
            "004c005200410064006d0069006e00310031",
            "004c0072004f004f00420045002d003000310032003300340035003600370038003900610062",
            "0123456789abcdef0123456789abcdef",
        ][..],
        &[
            "LetRecovery.exe",
            "--internal-delete-temporary-oobe-account",
            "004c0072004f004f00420045002d003000310032003300340035003600370038003900610062",
        ][..],
        &[
            "LetRecovery.exe",
            "--internal-cleanup-disabled-defaultuser0",
        ][..],
        &["LetRecovery.exe", "/PEBACKUP"][..],
    ] {
        let route = classify_startup_route(&args(values));
        assert_ne!(route, StartupRoute::Gui);
        assert!(!should_request_gui_elevation(route, false, false));
    }
}

#[test]
fn personal_restore_helper_route_requires_exact_private_arity() {
    assert_eq!(
        classify_startup_route(&args(&[
            "LetRecovery.exe",
            "--internal-restore-personal-files",
            "0123456789abcdef0123456789abcdef",
        ])),
        StartupRoute::InternalNativeHelper
    );
    assert_eq!(
        classify_startup_route(&args(&[
            "LetRecovery.exe",
            "--internal-restore-personal-files",
        ])),
        StartupRoute::UnsupportedArguments
    );
    assert_eq!(
        classify_startup_route(&args(&[
            "LetRecovery.exe",
            "--internal-restore-personal-files-at-shell",
            "0123456789abcdef0123456789abcdef",
        ])),
        StartupRoute::InternalNativeHelper
    );
    for switch in [
        "--internal-restore-personal-files-before-shell",
        "--internal-activate-personal-restore-shell-gate",
        "--internal-begin-personal-restore-second-logon",
        "--internal-rearm-personal-restore-before-shell",
    ] {
        assert_eq!(
            classify_startup_route(&args(&[
                "LetRecovery.exe",
                switch,
                "0123456789abcdef0123456789abcdef",
            ])),
            StartupRoute::InternalNativeHelper
        );
        assert_eq!(
            classify_startup_route(&args(&["LetRecovery.exe", switch])),
            StartupRoute::UnsupportedArguments
        );
    }
    assert_eq!(
        classify_startup_route(&args(&[
            "LetRecovery.exe",
            "--internal-register-personal-files-at-shell",
            "0123456789abcdef0123456789abcdef",
            r"C:\LetRecovery-first-logon.cmd",
        ])),
        StartupRoute::InternalNativeHelper
    );
    assert_eq!(
        classify_startup_route(&args(&[
            "LetRecovery.exe",
            "--internal-restore-personal-files-after-shell",
            "0123456789abcdef0123456789abcdef",
            "false",
        ])),
        StartupRoute::InternalNativeHelper
    );
    assert_eq!(
        classify_startup_route(&args(&[
            "LetRecovery.exe",
            "--internal-restore-personal-files-after-shell",
            "0123456789abcdef0123456789abcdef",
        ])),
        StartupRoute::UnsupportedArguments
    );
    assert_eq!(
        classify_startup_route(&args(&[
            "LetRecovery.exe",
            "--internal-register-personal-files-at-shell",
            "0123456789abcdef0123456789abcdef",
        ])),
        StartupRoute::UnsupportedArguments
    );
}

#[test]
fn built_in_account_prepare_route_requires_exact_private_arity() {
    assert_eq!(
        classify_startup_route(&args(&[
            "LetRecovery.exe",
            "--internal-prepare-local-rid",
            "500",
            "004c005200410064006d0069006e00310031",
        ])),
        StartupRoute::InternalNativeHelper
    );
    assert_eq!(
        classify_startup_route(&args(&[
            "LetRecovery.exe",
            "--internal-prepare-local-rid",
            "500",
        ])),
        StartupRoute::UnsupportedArguments
    );
}

#[test]
fn built_in_secret_store_route_requires_exact_private_arity() {
    assert_eq!(
        classify_startup_route(&args(&[
            "LetRecovery.exe",
            "--internal-store-builtin-administrator-secret",
        ])),
        StartupRoute::InternalNativeHelper
    );
    assert_eq!(
        classify_startup_route(&args(&[
            "LetRecovery.exe",
            "--internal-store-builtin-administrator-secret",
            "unexpected",
        ])),
        StartupRoute::UnsupportedArguments
    );
}

#[test]
fn built_in_account_transition_routes_require_exact_private_arity() {
    for switch in [
        "--internal-begin-builtin-administrator-transition",
        "--internal-finish-builtin-administrator-transition",
        "--internal-retire-builtin-administrator-transition",
    ] {
        assert_eq!(
            classify_startup_route(&args(&[
                "LetRecovery.exe",
                switch,
                "004c005200410064006d0069006e00310031",
                "004c0072004f004f00420045002d003000310032003300340035003600370038003900610062",
            ])),
            StartupRoute::InternalNativeHelper
        );
        assert_eq!(
            classify_startup_route(&args(&[
                "LetRecovery.exe",
                switch,
                "004c005200410064006d0069006e00310031",
            ])),
            StartupRoute::UnsupportedArguments
        );
    }
    assert_eq!(
        classify_startup_route(&args(&[
            "LetRecovery.exe",
            "--internal-begin-builtin-administrator-transition-with-personal-restore",
            "004c005200410064006d0069006e00310031",
            "004c0072004f004f00420045002d003000310032003300340035003600370038003900610062",
            "0123456789abcdef0123456789abcdef",
        ])),
        StartupRoute::InternalNativeHelper
    );
    assert_eq!(
        classify_startup_route(&args(&[
            "LetRecovery.exe",
            "--internal-begin-builtin-administrator-transition-with-personal-restore",
            "004c005200410064006d0069006e00310031",
            "004c0072004f004f00420045002d003000310032003300340035003600370038003900610062",
        ])),
        StartupRoute::UnsupportedArguments
    );
}

#[test]
fn temporary_oobe_cleanup_route_requires_exact_private_arity() {
    assert_eq!(
        classify_startup_route(&args(&[
            "LetRecovery.exe",
            "--internal-cleanup-disabled-defaultuser0",
        ])),
        StartupRoute::InternalNativeHelper
    );
    assert_eq!(
        classify_startup_route(&args(&[
            "LetRecovery.exe",
            "--internal-cleanup-disabled-defaultuser0",
            "unexpected",
        ])),
        StartupRoute::UnsupportedArguments
    );
    assert_eq!(
        classify_startup_route(&args(&[
            "LetRecovery.exe",
            "--internal-delete-temporary-oobe-account",
            "004c0072004f004f00420045002d003000310032003300340035003600370038003900610062",
        ])),
        StartupRoute::InternalNativeHelper
    );
    assert_eq!(
        classify_startup_route(&args(&[
            "LetRecovery.exe",
            "--internal-delete-temporary-oobe-account",
        ])),
        StartupRoute::UnsupportedArguments
    );
}

#[test]
fn retired_pe_switches_are_case_insensitive_rejections_and_require_exact_arity() {
    assert_eq!(
        classify_startup_route(&args(&["LetRecovery.exe", "/pebackup"])),
        StartupRoute::RejectedLegacyCli
    );
    assert_eq!(
        classify_startup_route(&args(&["LetRecovery.exe", "/peinstall", "extra"])),
        StartupRoute::UnsupportedArguments
    );
}

#[test]
fn only_plain_production_gui_launch_requests_elevation() {
    let gui = classify_startup_route(&args(&["LetRecovery.exe"]));
    assert_eq!(gui, StartupRoute::Gui);
    assert!(should_request_gui_elevation(gui, false, false));
    assert!(!should_request_gui_elevation(gui, true, false));
    assert!(!should_request_gui_elevation(gui, false, true));
    let unknown = classify_startup_route(&args(&["LetRecovery.exe", "--unknown"]));
    assert_eq!(unknown, StartupRoute::UnsupportedArguments);
    assert!(!should_request_gui_elevation(unknown, false, false));
}

#[cfg(feature = "non-elevated-tests")]
#[test]
fn personal_restore_progress_preview_is_a_non_elevated_native_route() {
    let route = classify_startup_route(&args(&[
        "LetRecovery.exe",
        "--ui-personal-restore-progress-preview",
    ]));
    assert_eq!(route, StartupRoute::InternalNativeHelper);
    assert!(!should_request_gui_elevation(route, false, true));
    assert_eq!(
        classify_startup_route(&args(&[
            "LetRecovery.exe",
            "--ui-personal-restore-progress-preview",
            "extra",
        ])),
        StartupRoute::UnsupportedArguments
    );
}

#[cfg(feature = "non-elevated-tests")]
#[test]
fn progress_preview_is_an_explicit_non_elevated_gui_route() {
    let route = classify_startup_route(&args(&["LetRecovery.exe", "--ui-progress-preview"]));
    assert_eq!(route, StartupRoute::Gui);
    assert!(!should_request_gui_elevation(route, false, true));
}

#[cfg(feature = "non-elevated-tests")]
#[test]
fn pe_maintenance_preview_is_an_explicit_non_elevated_gui_route() {
    let route = classify_startup_route(&args(&["LetRecovery.exe", "--ui-pe-maintenance-preview"]));
    assert_eq!(route, StartupRoute::Gui);
    assert!(!should_request_gui_elevation(route, false, true));
}

#[cfg(feature = "non-elevated-tests")]
#[test]
fn about_preview_is_an_explicit_non_elevated_gui_route() {
    let route = classify_startup_route(&args(&["LetRecovery.exe", "--ui-about-preview"]));
    assert_eq!(route, StartupRoute::Gui);
    assert!(!should_request_gui_elevation(route, false, true));
}
