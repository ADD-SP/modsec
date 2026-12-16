# Synthetic stage/assertion KAT

The projection associates each observation only through a declared source position and identity. It carries stage measurements separately from producer verdicts. Native `run_batch.py` statically emits `http_assertion`, `expected_assertions`, and `assertions`; Rust `run_rust_batch.py` emits `expected` and `assertions`. The adapter retains these payloads rather than deriving them from stage values.

Run from the repository root:

```sh
python3 -m unittest discover -s verification/reference-regression -p 'test_stage_projection.py'
python3 -m unittest discover -s verification/reference-regression -p 'test_inventory_report.py'
```

Both cases use synthetic fruit labels only. The Rust/native producer roundtrip checks unequal measured values against expected status, and a mutation test changes assertion payloads after projection to ensure measurements stay unchanged. It does not run either producer, a reference engine, or any fixture corpus.

## KAT sintético de etapa y aserción

La proyección asocia cada observación únicamente mediante una posición e identidad declaradas. Mantiene las mediciones de etapa separadas de los veredictos del productor. La inspección estática de `run_batch.py` muestra `http_assertion`, `expected_assertions` y `assertions`; `run_rust_batch.py` emite `expected` y `assertions`. El adaptador conserva estos datos sin derivarlos de las mediciones.

Los comandos anteriores ejecutan pruebas únicamente con etiquetas sintéticas de frutas. Comprueban valores medidos distintos del estado esperado y que modificar las aserciones no altera las mediciones. No ejecutan productores, motores de referencia ni corpus.
