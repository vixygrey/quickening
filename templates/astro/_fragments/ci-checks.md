      - run: pnpm check
      - run: pnpm lint
      - run: pnpm test
      - run: pnpm build
      - name: List the tests, for anchored specs
        run: pnpm exec vitest list > "$RUNNER_TEMP/tests.txt"
