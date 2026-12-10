# E13 (hypothesis probe): with a Cargo configuration above the test's
# temporary directories naming one shared target-dir (as a user-level
# ~/.cargo/config.toml with build.target-dir would), both stand-in
# workspaces of xtask/tests/packaged_tests.rs package
# wesley-cli-canon-0.0.0.crate to the same path. Running the two tests in
# parallel may then unpack the other test's archive. Five repetitions.
set -u
cd ~/.local/state/baker-street/cases/wesley-pr1130-r4/tree-holmes || exit 99
export CARGO_TARGET_DIR=~/.local/state/baker-street/cases/wesley-pr1130-r4/holmes/target
EV=~/.local/state/baker-street/cases/wesley-pr1130-r4/holmes/evidence
T=$EV/e13-tmpdir
mkdir -p "$T/.cargo" "$EV/e13-shared-target"
printf "[build]\ntarget-dir = '%s'\n" "$EV/e13-shared-target" > "$T/.cargo/config.toml"
cargo test -p xtask --locked --test packaged_tests --no-run > "$EV/e13-build.out" 2>&1
for run in 1 2 3 4 5; do
  TMPDIR="$T" cargo test -p xtask --locked --test packaged_tests > "$EV/e13-run$run.stdout" 2> "$EV/e13-run$run.stderr"
  echo "run $run exit: $?" >> "$EV/e13-result.txt"
  grep -h "^test .* \.\.\. " "$EV/e13-run$run.stdout" >> "$EV/e13-result.txt"
done
cat "$EV/e13-result.txt"
