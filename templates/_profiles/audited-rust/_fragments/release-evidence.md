
  # The release evidence Muniment's release-evidence.md asks of an audited project, built on
  # pull requests too, so it is proven before a tag needs it. Nothing publishes unless the
  # tests and hedgewitch tend pass here.
  evidence:
    name: Evidence
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          persist-credentials: false
      - name: Install the Rust release rust-toolchain.toml pins
        run: rustup toolchain install
      - name: Install cargo-nextest and cargo-cyclonedx
        uses: taiki-e/install-action@fe39cc19c8f6b1bc171c48a13a5da942d7cdecbd # v2.91.13
        with:
          tool: cargo-nextest,cargo-cyclonedx
      # .config/nextest.toml's ci profile writes the JUnit XML.
      - name: Run the tests
        run: |
          cargo nextest run --workspace --locked --profile ci --no-tests=pass
          mkdir -p evidence
          cp target/nextest/ci/junit.xml evidence/junit.xml
      - name: List the tests, for anchored specs
        run: cargo test --workspace --locked -- --list > "$RUNNER_TEMP/tests.txt"
      - name: Check decision records and specs with hedgewitch tend
        uses: vixygrey/hedgewitch@3fca289103616043abb3a4e5683daa3d19090a1b # v0.6.1
        with:
          tests: ${{{{ runner.temp }}/tests.txt
      # The Action above put hedgewitch on PATH, and passed, so these record what it found.
      - name: Record tend's output and the traceability matrix
        run: |
          hedgewitch tend --tests "$RUNNER_TEMP/tests.txt" > evidence/tend.txt 2>&1
          hedgewitch tend --tests "$RUNNER_TEMP/tests.txt" --matrix > evidence/matrix.md
      - name: Write the SBOM
        run: |
          cargo cyclonedx --format json
          mv {{name}}.cdx.json evidence/
      - uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with:
          name: evidence
          path: evidence/
          if-no-files-found: error
