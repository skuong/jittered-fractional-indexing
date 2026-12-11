//! The default random bit source must differ between processes and threads,
//! and be unbiased.

use jittered_fractional_indexing::{Options, default_random_bit, generate_key_between};
use std::collections::HashSet;
use std::process::Command;

/// Set when this test binary is re-run as a child by
/// `default_random_bit_differs_between_processes`.
const PRINT_KEY_FOR_PARENT_PROCESS: &str = "JFI_PRINT_KEY_FOR_PARENT_PROCESS";
const KEY_MARKER: &str = "GENERATED_KEY=";

fn key_from_default_random_bits() -> String {
    generate_key_between(Some("a0"), Some("a1"), Options::default()).unwrap()
}

/// Helper run in a child process; does nothing in a normal test run.
#[test]
fn print_key_for_parent_process() {
    if std::env::var_os(PRINT_KEY_FOR_PARENT_PROCESS).is_some() {
        println!("{KEY_MARKER}{}", key_from_default_random_bits());
    }
}

fn key_generated_in_a_new_process() -> String {
    let this_test_binary = std::env::current_exe().unwrap();
    let child_output = Command::new(this_test_binary)
        .args([
            "--exact",
            "print_key_for_parent_process",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(PRINT_KEY_FOR_PARENT_PROCESS, "1")
        .output()
        .unwrap();
    let child_stdout = String::from_utf8(child_output.stdout).unwrap();

    // libtest may print the key on the same line as its "test … " progress.
    child_stdout
        .lines()
        .find_map(|line| line.split_once(KEY_MARKER))
        .map(|(_, key)| key.trim().to_owned())
        .expect("child process printed no key")
}

/// Regression: the default generator had a fixed seed, so every process
/// produced the same keys.
#[test]
fn default_random_bit_differs_between_processes() {
    let keys_from_four_processes: HashSet<String> =
        (0..4).map(|_| key_generated_in_a_new_process()).collect();
    assert_eq!(
        keys_from_four_processes.len(),
        4,
        "{keys_from_four_processes:?}"
    );
}

#[test]
fn default_random_bit_differs_between_threads() {
    let threads: Vec<_> = (0..8)
        .map(|_| std::thread::spawn(key_from_default_random_bits))
        .collect();
    let keys_from_eight_threads: HashSet<String> = threads
        .into_iter()
        .map(|thread| thread.join().unwrap())
        .collect();
    assert_eq!(
        keys_from_eight_threads.len(),
        8,
        "{keys_from_eight_threads:?}"
    );
}

#[test]
fn default_random_bit_is_roughly_half_true() {
    let true_count = (0..100_000).filter(|_| default_random_bit()).count();
    assert!(
        (48_000..52_000).contains(&true_count),
        "{true_count} of 100000 were true"
    );
}
