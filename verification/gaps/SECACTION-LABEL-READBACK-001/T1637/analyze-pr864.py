from pathlib import Path
import csv, json

root = Path(__file__).resolve().parent


def parse(path):
    lines = path.read_text().splitlines()
    tx = []
    accepted = any(
        (line.startswith("load_raw=") and int(line[9:]) >= 0)
        or line == "load=accepted"
        for line in lines
    )
    for line in lines:
        if line.startswith("tx="):
            tx.append({"header": line, "events": []})
        elif "|" in line and line.split("|")[0].isdigit():
            tx[-1]["events"].append(line)
    return {"accepted": accepted, "transactions": tx}


records = []
for fixture in sorted((root / "fixtures").glob("*.conf")):
    name = fixture.stem
    native = parse(root / "raw-final-115193" / f"{name}.native.stdout")
    rust = parse(root / "raw-final-115193" / f"{name}.rust-final.stdout")
    records.append({"fixture": name, "native": native, "rust_after": rust})

(root / "ordered-observations-final-pr864.json").write_text(
    json.dumps(records, indent=2) + "\n"
)
with (root / "comparison-final-pr864.tsv").open("w") as output:
    writer = csv.writer(output, delimiter="\t")
    writer.writerow(
        [
            "fixture",
            "transaction",
            "native_accepted",
            "rust_accepted",
            "native_events_ordered",
            "rust_events_ordered",
            "equal_event_projection",
        ]
    )
    for record in records:
        native = record["native"]
        rust = record["rust_after"]
        for index in range(max(len(native["transactions"]), len(rust["transactions"]), 1)):
            native_events = (
                native["transactions"][index]["events"]
                if index < len(native["transactions"])
                else []
            )
            rust_events = (
                rust["transactions"][index]["events"]
                if index < len(rust["transactions"])
                else []
            )
            writer.writerow(
                [
                    record["fixture"],
                    index + 1,
                    native["accepted"],
                    rust["accepted"],
                    " ; ".join(native_events),
                    " ; ".join(rust_events),
                    native_events == rust_events,
                ]
            )

statuses = (root / "raw-final-115193" / "status.tsv").read_text().splitlines()
equal = sum(
    record["native"]["accepted"] == record["rust_after"]["accepted"]
    and [tx["events"] for tx in record["native"]["transactions"]]
    == [tx["events"] for tx in record["rust_after"]["transactions"]]
    for record in records
)
assert len(records) == 134
assert len(statuses) == 268 and all(line.endswith("\t0") for line in statuses)
assert sum(record["native"]["accepted"] for record in records) == 131
assert sum(record["rust_after"]["accepted"] for record in records) == 131
assert sum(len(record["native"]["transactions"]) for record in records) == 524
assert sum(len(record["rust_after"]["transactions"]) for record in records) == 524
assert equal == 134
print(
    "PASS: 134 fixtures; both clients accepted 131, ran 524 ordered transactions; "
    "all 268 processes exited 0; all 134 fixture event projections equal."
)
