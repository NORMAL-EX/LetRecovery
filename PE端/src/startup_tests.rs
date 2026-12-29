use crate::startup::{is_removed_pe_cli_invocation, matched_vmd_controller_runtime_state};

#[test]
fn handoff_unlock_uses_shared_fveapi_without_command_dependency() {
    let source = include_str!("startup.rs");
    let implementation = source
        .split_once("fn unlock_handoff_volumes_best_effort(")
        .unwrap()
        .1
        .split_once("fn maintenance_volume_may_need_unlock(")
        .unwrap()
        .0;
    assert!(implementation.contains("lr_core::fveapi::FveApi::instance()"));
    assert!(implementation.contains("api.open_volume(&drive)"));
    assert!(implementation.contains("handle.unlock_with_recovery_key(key)"));
    for forbidden in [
        "CommandRequest",
        "SystemCommandExecutor",
        "manage-bde",
        "start_decryption",
        "decrypt_unlocked_volume",
    ] {
        assert!(!implementation.contains(forbidden), "{forbidden}");
    }
}

#[test]
fn failed_drvload_is_nonfatal_only_for_an_exact_operational_controller() {
    use lr_core::driver::PresentDeviceState;
    use lr_core::storage_driver_match::BuiltInStorageDriverPackage;

    let operational = PresentDeviceState {
        hardware_ids: vec!["PCI\\VEN_8086&DEV_467F&SUBSYS_00000000".to_owned()],
        status_query_cr: 0,
        devnode_status: 0x0000_0008,
        problem_number: None,
    };
    assert!(
        matched_vmd_controller_runtime_state(
            BuiltInStorageDriverPackage::IntelVmdCurrent,
            std::slice::from_ref(&operational),
        )
        .0
    );

    let failed_start = PresentDeviceState {
        devnode_status: 0x0000_0400,
        problem_number: Some(10),
        ..operational.clone()
    };
    assert!(
        !matched_vmd_controller_runtime_state(
            BuiltInStorageDriverPackage::IntelVmdCurrent,
            &[failed_start],
        )
        .0
    );

    let unrelated_status_failure = PresentDeviceState {
        hardware_ids: vec!["PCI\\VEN_1234&DEV_5678".to_owned()],
        status_query_cr: 0x0000_000D,
        devnode_status: 0,
        problem_number: None,
    };
    assert!(
        matched_vmd_controller_runtime_state(
            BuiltInStorageDriverPackage::IntelVmdCurrent,
            &[operational.clone(), unrelated_status_failure],
        )
        .0
    );

    let matched_status_failure = PresentDeviceState {
        status_query_cr: 0x0000_000D,
        devnode_status: 0,
        problem_number: None,
        ..operational.clone()
    };
    assert!(
        !matched_vmd_controller_runtime_state(
            BuiltInStorageDriverPackage::IntelVmdCurrent,
            &[matched_status_failure],
        )
        .0
    );
    assert!(
        !matched_vmd_controller_runtime_state(
            BuiltInStorageDriverPackage::IntelVmd11th,
            &[operational],
        )
        .0
    );
}

#[test]
fn removed_pe_cli_is_case_insensitive_and_requires_exact_arity() {
    let program = lr_core::branding::PE_EXE_NAME.to_owned();
    for argument in ["/PEINSTALL", "--Pe-Install", "/pebackup", "--PE-BACKUP"] {
        assert!(is_removed_pe_cli_invocation(&[
            program.clone(),
            argument.to_owned()
        ]));
    }
    assert!(!is_removed_pe_cli_invocation(std::slice::from_ref(
        &program
    )));
    assert!(!is_removed_pe_cli_invocation(&[
        program,
        "/PEINSTALL".to_owned(),
        "unexpected".to_owned(),
    ]));
}
