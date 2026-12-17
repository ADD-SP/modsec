# Standalone URI transformation rounds

Ordinary positive single `REQUEST_URI` rules with `multiMatch` retain actions,
captures and messages for each changed successful transformation round.
Adjacent identical whole URI results contribute once; returning to a prior
spelling after a different result contributes again. Equal capture text alone
does not merge changed URI rounds. Without `multiMatch`, only the final
transformed result is evaluated as before.

[Evidence and limits](verification/gaps/SCALAR-STANDALONE-MULTIMATCH-001.md).
Chain starter/interior behavior, negation and other selector families are not
extended by this correction. Independent integrated confirmation remains pending.
