"""Data-only aggregation for explicitly supplied normalized synthetic positions.

This module never invokes a producer and deliberately marks its output synthetic.
"""
from dataclasses import dataclass
import copy

from stage_projection import project_pair
from inventory_report import assemble_summary


def _snapshot(value):
    """Accept JSON-like values only, copying containers at capture time."""
    if value is None or type(value) in (str, int, float, bool):
        return value
    if isinstance(value, dict) and all(type(k) is str for k in value):
        return ("__synthetic_object__", tuple((k, _snapshot(v)) for k, v in value.items()))
    if isinstance(value, (tuple, list)):
        return ("__synthetic_array__", tuple(_snapshot(v) for v in value))
    raise ValueError("synthetic_value_not_json_like")


def _thaw(value):
    if isinstance(value, tuple) and len(value) == 2 and value[0] == "__synthetic_object__":
        return {k: _thaw(v) for k, v in value[1]}
    if isinstance(value, tuple) and len(value) == 2 and value[0] == "__synthetic_array__":
        return [_thaw(v) for v in value[1]]
    return copy.deepcopy(value)


@dataclass(frozen=True)
class SyntheticPosition:
    path: str
    digest: str
    ordinal: int
    stage: str
    transaction: str
    source_index: int
    fields: tuple[tuple[str, object], ...]
    reliable: bool = True
    stages: tuple[tuple[str, str, tuple[tuple[str, object], ...]], ...] = ()

    def __post_init__(self):
        object.__setattr__(self, "fields", tuple((k, _snapshot(v)) for k, v in self.fields))
        object.__setattr__(self, "stages", tuple(
            (stage, transaction, tuple((k, _snapshot(v)) for k, v in values))
            for stage, transaction, values in self.stages))


def compare_position(admission, declaration, native, rust, fields):
    """Compare supplied observations only when caller declaration binds each side."""
    if not admission.paired:
        raise ValueError("receipt_not_admitted")
    identity = admission.receipt.identity
    common = {"suite": "synthetic-fruit", "revision": "hand-authored", "root": "synthetic",
              "relative_path": identity.path, "source_sha256": identity.digest,
              "ordinal": identity.ordinal, "base": "synthetic"}
    if not isinstance(declaration, dict) or any(declaration.get(k) != v for k, v in common.items()):
        raise ValueError("synthetic_declaration_identity_mismatch")
    def record(item, side):
        if (item.path, item.digest, item.ordinal) != (identity.path, identity.digest, identity.ordinal):
            raise ValueError("synthetic_identity_mismatch")
        if type(item.source_index) is not int or item.source_index < 0:
            raise ValueError("invalid_source_index")
        stage_rows = [(item.stage, item.transaction, item.fields), *item.stages]
        keys = [(stage, transaction) for stage, transaction, _ in stage_rows]
        if len(set(keys)) != len(keys):
            raise ValueError("synthetic_duplicate_stage")
        payload = [{"stage": s, "transaction": t, **dict((k, _thaw(v)) for k, v in values)}
                   for s, t, values in stage_rows]
        # source_index identifies the supplied occurrence; it is not an array
        # offset. Bind the declared stage/transaction pair exactly as the
        # reviewed projector does, requiring one unique occurrence.
        selected_rows = [row for row in stage_rows
                         if row[0] == item.stage and row[1] == item.transaction]
        if not selected_rows:
            raise ValueError("synthetic_source_index_missing")
        if len(selected_rows) != 1:
            raise ValueError("synthetic_duplicate_stage")
        selected = selected_rows[0]
        section = "observation" if side == "native" else "actual"
        row = {**common, "stage": selected[0], "transaction": selected[1],
               "reliability": "reliable" if item.reliable else "unreliable",
               section: {"stages": payload}, "assertion": None, "assertions": []}
        return row
    nrow, rrow = record(native, "native"), record(rust, "rust")
    if (native.stage, native.transaction) != (rust.stage, rust.transaction):
        raise ValueError("synthetic_stage_binding_mismatch")
    bindings = declaration.get("bindings")
    if not isinstance(bindings, dict):
        raise ValueError("synthetic_bindings_missing")
    for side, item in (("native", native), ("rust", rust)):
        binding = bindings.get(side)
        if not isinstance(binding, dict) or binding != {
                "ordinal": item.ordinal, "stage": item.stage, "transaction": item.transaction,
                "source_index": item.source_index}:
            raise ValueError("synthetic_binding_mismatch")
    declared_stage = bindings["native"]["stage"]
    declared_transaction = bindings["native"]["transaction"]
    # The wrapper has already checked the caller's explicit occurrence index
    # against each record. Let the shared projector resolve the unique declared
    # stage/transaction identity rather than imposing positional list semantics.
    projection_bindings = {side: {**binding, "source_index": None}
                           for side, binding in bindings.items()}
    projection_declaration = {**common, "stage": declared_stage, "transaction": declared_transaction,
                              "bindings": projection_bindings}
    result = project_pair(nrow, rrow, projection_declaration, fields)
    result.update({"mode": "synthetic_data_only", "official_compatibility_claim": False,
                   "receipt_is_execution_evidence": False})
    return result


def summarize(positions):
    """Use the real report summary assembler for synthetic projected rows."""
    return assemble_summary({}, positions, {}, {}, [], [], [])
