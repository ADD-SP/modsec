# Argument-name multiMatch rounds

`ARGS_NAMES`, `ARGS_GET_NAMES` and `ARGS_POST_NAMES` evaluate the original
physical name and each changed adjacent transformation result under `multiMatch`.
A transformation that leaves the current bytes unchanged does not create another
operator/action/log round. Returning to earlier bytes after a changed result is a
new round. Equal names in separate physical arguments remain separate subjects.

For example, `t:none,t:lowercase,t:uppercase,t:lowercase` produces three rounds
for `aster`: `aster`, `ASTER`, `aster`, not four. Successful-round TX actions and
host log delivery retain their own progress, rather than counting the unchanged
lowercase result twice. Normal non-multiMatch evaluation is unchanged.

The dedicated regression compares callbacks and retained records through all five
phases and ruleset reuse against pristine v3.0.17 snapshots. See
`verification/argument-name-rounds/REPORT.md` for commands and limitations. This
change does not claim argument-value/JSON delivery, standalone counts, ordinary
selected query/body ordering, or full chain/union/target-update compatibility.
