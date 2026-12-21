## Checks

```sh
hedgewitch tend
```

Run it before every pull request; the CI workflow in `.github/workflows/ci.yml` runs it on every pull request and every push to `main`.
It checks the decision records and requirement areas against Muniment's formats ([ci](https://github.com/vixygrey/muniment/blob/main/docs/decisions/ci.md)); install the Hedgewitch release that workflow names from Hedgewitch's [Releases](https://github.com/vixygrey/hedgewitch/releases) page.
Add the commands for formatting, lint, and tests here, and to the workflow, as soon as the project has any.
