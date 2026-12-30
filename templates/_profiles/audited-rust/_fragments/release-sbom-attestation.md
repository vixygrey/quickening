      # Each archive's SBOM, for the attestation store (Muniment's release-evidence.md).
      - uses: actions/attest@59d89421af93a897026c735860bf21b6eb4f7b26 # v4.1.0
        with:
          subject-path: dist/*.tar.gz
          sbom-path: dist/{{name}}.cdx.json
