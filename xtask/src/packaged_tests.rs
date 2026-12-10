//! Run a crate's tests from its packaged archive, outside the workspace.
//!
//! A test or documentation example that reads a file outside its crate
//! directory compiles in the workspace and fails from the `.crate` archive,
//! because the archive holds only the crate directory. Workspace tests cannot
//! see that, so this check packages the crate, unpacks the archive into a
//! scratch directory and runs `cargo test` there.

/// Counts the tests that `cargo test` reported as passed.
///
/// Sums the `N passed` figure of every `test result: ok.` line, one line per
/// test target and one for the documentation examples. A target that failed
/// contributes nothing.
fn passed_test_count(_cargo_test_stdout: &str) -> usize {
    0
}

#[cfg(test)]
mod tests {
    use super::passed_test_count;

    #[test]
    fn passed_tests_are_summed_over_every_target_and_the_documentation_examples() {
        let stdout = "\
running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

running 12 tests
test duplicate_json_keys_are_rejected_before_map_conversion ... ok

test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

running 4 tests

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

running 1 test
test src/lib.rs - (line 8) ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.36s
";

        assert_eq!(passed_test_count(stdout), 17);
    }

    #[test]
    fn a_failed_target_contributes_no_passed_tests() {
        let stdout = "\
running 4 tests

test result: FAILED. 3 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
";

        assert_eq!(passed_test_count(stdout), 0);
    }

    #[test]
    fn output_without_a_result_line_counts_no_tests() {
        assert_eq!(passed_test_count("error: could not compile\n"), 0);
    }

    #[test]
    fn a_test_name_that_quotes_a_result_line_is_not_counted() {
        let stdout = "\
running 1 test
test prints test result: ok. 9 passed ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
";

        assert_eq!(passed_test_count(stdout), 1);
    }
}
