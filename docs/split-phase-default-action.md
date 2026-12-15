# Split phase operand in `SecDefaultAction`

The engine accepts the ordinary native v3.0.17 form `SecDefaultAction phase:1 "pass,log,t:lowercase"` as well as the whole-list form `SecDefaultAction "phase:1,pass,log,t:lowercase"`. The phase selector supplies the default's phase; actions and transformations in the quoted list are lowered normally. Invalid unquoted neighbors, invalid phases, and invalid action names remain load errors.

The executable regression compares inherited lowercase behavior with a local `t:none` reset, using only synthetic fruit labels. It does not claim coverage of other directive forms or all default-action semantics.
