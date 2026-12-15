# `TIME_EPOCH` fallible resolution

`RequestVariables::try_resolve` resolves `TIME_EPOCH` to decimal Unix seconds and returns clock failures as `VariableResolutionError`; unsupported or absent variables remain `Ok(None)`. `RequestVariables::resolve` retains its legacy `Option` signature and cannot report clock errors (a clock failure is indistinguishable from absence through that API). Prefer the fallible method when resolving variables directly. Rule evaluation uses the fallible path and transports failures as `TransactionError::VariableResolution` rather than silently treating them as a non-match.

`RequestVariables::time_epoch_at` accepts an explicit `SystemTime`, making conversion boundaries deterministic to test. Times before the Unix epoch return `ClockBeforeUnixEpoch`. The ordinary request resolver samples the host system clock. No other time selectors are enabled by this change.

# Falta de fallo en la resolución de `TIME_EPOCH`

`RequestVariables::try_resolve` resuelve `TIME_EPOCH` como segundos Unix decimales y devuelve los errores del reloj mediante `VariableResolutionError`; las variables no compatibles o ausentes siguen produciendo `Ok(None)`. `RequestVariables::resolve` conserva su firma heredada `Option` y no puede informar errores del reloj (esa API no permite distinguir un error del reloj de una ausencia). Se recomienda el método falible para la resolución directa. La evaluación de reglas usa la ruta falible y transmite los errores como `TransactionError::VariableResolution`, en vez de tratarlos silenciosamente como una falta de coincidencia.

`RequestVariables::time_epoch_at` recibe un `SystemTime` explícito, lo que permite probar determinísticamente los límites de conversión. Las horas anteriores a la época Unix devuelven `ClockBeforeUnixEpoch`. El resolvedor normal de solicitudes toma una muestra del reloj del sistema anfitrión. Este cambio no habilita ningún otro selector de tiempo.
