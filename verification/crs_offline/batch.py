#!/usr/bin/env python3
"""Inventory-led accounting for existing local stage records; never runs producers."""
from __future__ import annotations
import argparse, hashlib, json
from pathlib import Path
from typing import Any
from prepared_ingress import ingress

TERMINAL = {"observed", "not_called", "failed", "timed_out"}

def batch(inventory: Any, records: Any, *, root: str, digest_source: str,
          source_path: str, config_path: str, output_dir: str,
          producer_ids: tuple[str, ...] | None = None) -> dict[str, Any]:
    config_digest = hashlib.sha256(Path(config_path).read_bytes()).hexdigest()
    if not isinstance(inventory, dict) or not isinstance(inventory.get("files"), list):
        raise ValueError("malformed inventory: files array required")
    inventory_bytes = Path(source_path).read_bytes()
    source_digest = hashlib.sha256(inventory_bytes).hexdigest()
    try:
        consumed_inventory = json.loads(inventory_bytes)
    except (UnicodeDecodeError, json.JSONDecodeError) as error:
        raise ValueError("inventory source is not valid JSON") from error
    if consumed_inventory != inventory:
        raise ValueError("inventory source digest does not identify the supplied inventory")
    if not isinstance(records, list):
        raise ValueError("producer records must be a JSON array")
    if producer_ids is not None and (len(producer_ids) < 2 or len(set(producer_ids)) != len(producer_ids)
                                    or any(not isinstance(p, str) or not p for p in producer_ids)):
        raise ValueError("producer_ids must contain at least two distinct non-empty names")
    bound = ingress(inventory, records, root=root, digest_source=digest_source)
    by_key: dict[tuple, list] = {}
    for row in bound["records"]:
        ident = row["identity"]
        if ident:
            key = (ident["path"], ident["ordinal"], ident["sha256"])
            by_key.setdefault(key, []).append(row)
    tests=[]
    for file in inventory["files"]:
        if not isinstance(file, dict): continue
        path,digest=file.get("path"),file.get("sha256")
        entries=file.get("tests",[])
        for test in entries if isinstance(entries,list) else []:
            if not isinstance(test,dict): continue
            ordinal=test.get("ordinal"); candidates=by_key.get((path,ordinal,digest),[])
            stage_out=[]
            stages=test.get("stages",[])
            for stage in stages if isinstance(stages,list) else []:
                si=stage.get("ordinal") if isinstance(stage,dict) else None
                exact=[r for r in candidates if r["identity"].get("stage_ordinal")==si]
                if producer_ids is not None:
                    sides=[]
                    for producer in producer_ids:
                        side=[r for r in exact if isinstance(r.get("original"), dict)
                              and r["original"].get("producer_id")==producer]
                        status=("missing" if not side else "duplicate" if len(side)>1 else
                                side[0]["producer_status"] if isinstance(side[0].get("producer_status"), str)
                                and side[0]["producer_status"] in TERMINAL else "invalid_terminal_status")
                        sides.append({"producer_id":producer,"records":side,"status":status})
                    unexpected=[r for r in exact if isinstance(r.get("original"), dict)
                                 and r["original"].get("producer_id") not in producer_ids]
                    if unexpected:
                        sides.extend({"producer_id":r["original"].get("producer_id"),
                                      "records":[r],"status":"unexpected"} for r in unexpected)
                    bad={"missing","duplicate","failed","timed_out","invalid_terminal_status","unexpected"}
                    stage_out.append({"stage_ordinal":si,"records":exact,
                        "status":"failed" if any(x["status"] in bad for x in sides) else "accounted",
                        "producers":sides})
                    continue
                producer_status = exact[0]["producer_status"] if len(exact) == 1 else None
                state=("missing" if not exact else "duplicate" if len(exact)>1 else
                       producer_status if isinstance(producer_status, str) and producer_status in TERMINAL
                       else "invalid_terminal_status")
                stage_out.append({"stage_ordinal":si,"records":exact,"status":state})
            failures=[s for s in stage_out if s["status"] in {"failed","timed_out","missing","duplicate","invalid_terminal_status"}]
            tests.append({"identity":{"path":path,"ordinal":ordinal,"sha256":digest},"test_id":test.get("test_id"),
                "status":"failed" if failures else "accounted",
                "failure_reasons":[{"stage_ordinal":s["stage_ordinal"],"reason":s["status"]} for s in failures],"stages":stage_out})
    return {"mode":"inventory_led_verification_only","producer_dimension":producer_ids,
      "predicate_evaluation":"not_performed",
      "provenance":{"inventory_source":source_path,"inventory_source_sha256":source_digest,
       "config_source":config_path,"config_source_sha256":config_digest,"root_binding":root,
       "digest_binding":digest_source,"output_directory":output_dir},"ingress":bound,"tests":tests}

def load(path):
    with Path(path).open(encoding="utf-8") as f: return json.load(f)
def main():
    p=argparse.ArgumentParser(description=__doc__)
    for name in ("inventory","records","source","config","root","digest-source","output-dir"):
        p.add_argument("--"+name,required=True)
    p.add_argument("--producer-id", action="append", dest="producer_ids",
                   help="opt in to per-producer accounting; repeat once per expected producer")
    p.add_argument("--output",required=True); a=p.parse_args()
    try:
        result=batch(load(a.inventory),load(a.records),root=a.root,digest_source=a.digest_source,
          source_path=a.source,config_path=a.config,output_dir=a.output_dir,
          producer_ids=tuple(a.producer_ids) if a.producer_ids else None)
        Path(a.output).write_text(json.dumps(result,indent=2,ensure_ascii=False)+"\n",encoding="utf-8")
    except (OSError,ValueError,json.JSONDecodeError) as e: p.error(str(e))
if __name__=="__main__": main()
