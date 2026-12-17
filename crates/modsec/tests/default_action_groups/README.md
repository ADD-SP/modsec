# Default-action shared test target

The original integration targets are now modules in `default_action_groups`:

| Previous target | Module | Tests |
| --- | --- | ---: |
| `default_action_crs` | `default_action_crs` | 24 (2 ignored) |
| `default_action_setvar` | `default_action_setvar` | 9 |
| `default_transform_phase_selection` | `default_transform_phase_selection` | 1 |
| `implicit_phase_default_transform` | `implicit_phase_default_transform` | 4 |
| `late_default` | `late_default` | 5 |

Total: 43 passing, 2 ignored. Select a module's cases with e.g.
`cargo test --locked -p modsec --test default_action_groups default_action_setvar::`; ignored CRS-checkout cases remain ignored unless explicitly requested.
