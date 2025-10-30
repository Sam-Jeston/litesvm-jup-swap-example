use std::path::PathBuf;

use litesvm::LiteSVM;
use solana_pubkey::{pubkey, Pubkey};

pub fn load_vault_program(svm: &mut LiteSVM) -> Pubkey {
    // Attempt to read program path as
    let program_path = std::env::var("VAULT_SO")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/deploy/vault.so")
        });

    let program_bytes = std::fs::read(&program_path).unwrap_or_else(|err| {
        panic!(
            "Failed to read vault.so at '{}': {}. Set VAULT_SO or build the program (anchor build / cargo build-bpf).",
            program_path.display(),
            err
        )
    });

    let program_id = pubkey!("2SBPDVA1GY2oW3BHkoht4V6ryBM7hAcejoeWdTm1RUea");
    svm.add_program(program_id, &program_bytes).unwrap();
    program_id
}

pub fn load_dlmm_program(svm: &mut LiteSVM) -> Pubkey {
    let program_bytes = include_bytes!("../../fixtures/dlmm.so");
    let program_id = pubkey!("LBUZKhRxPF3XUpBCjp4YzTKgLccjZhTSDM9YuVaPwxo");
    svm.add_program(program_id, program_bytes).unwrap();
    program_id
}

pub fn load_jupiter_program(svm: &mut LiteSVM) -> Pubkey {
    let program_bytes = include_bytes!("../../fixtures/jupiter.so");
    let program_id = pubkey!("JUP6LkbZbjS1jKKwapdHNy74zcZ3tLUZoi5QNyVTaV4");
    svm.add_program(program_id, program_bytes).unwrap();
    program_id
}
