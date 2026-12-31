# The unit tests of ph, and those of the engine for diagrams. units.json says of each whether it passed.
mkdir -p out deps/ghostty-vt; cp -R library/lib deps/ghostty-vt/; echo 1.1.0 > deps/ghostty-vt/VERSION
cargo test --locked > out/ph.log 2>&1; ph=$?
cargo test --release --locked --manifest-path micro-mermaid/Cargo.toml --target-dir target/mermaid > out/mermaid.log 2>&1; mermaid=$?
echo "{\"ph\": $ph, \"mermaid\": $mermaid}" | tee out/units.json; grep -hE '^test result|^test .*FAILED|^error' out/*.log | head -60; exit 0
