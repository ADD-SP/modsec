# Ordinary log records

`Transaction::ordinary_log_records` exposes the ordered ordinary-channel
occurrences as byte-preserving records with transaction, phase, rule, and
source association. It is intended for host integrations and compatibility
adapters that need semantic records rather than engine-specific rendered
logger text. Optional message and data bytes remain optional; records are not
reconstructed from rule declarations. The existing
`ordinary_server_log_text` projection remains available and retains its
documented bounded-format errors.

## Registros de log ordinario

`Transaction::ordinary_log_records` expone las ocurrencias ordenadas del canal
ordinario como registros que preservan bytes y su asociación con transacción,
fase, regla y origen. Está destinado a integraciones y adaptadores que
necesitan registros semánticos en lugar de texto de logger específico del
motor. Los bytes opcionales de mensaje y datos siguen siendo opcionales; no se
reconstruyen a partir de declaraciones de reglas. La proyección existente
`ordinary_server_log_text` permanece disponible y conserva sus errores de
formato limitado documentados.
