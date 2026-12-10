Failed setup, kept for the record. The first attempt to generate the mutant patches ran
as inline zsh; a shell function used a local variable named `path`, which zsh ties to PATH,
so cp, diff and python3.12 were "command not found" inside the function. The patches came
out empty and the four record files here were written against empty patches. Nothing was
run with them and no conclusion was drawn. Absolute case paths in the records were replaced
with case-relative ones before filing. The working generator is scripts/make_mutants.sh.
