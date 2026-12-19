import unittest

from stored_observations import ObservationError, parse_stored_snapshots


def transcript(producer, ids=(73101,)):
    rows = ["LOAD\tok" if producer == "rust" else "VERSION\t4d6f6453656375726974792076332e302e3137",
            "TX\t0\ttx-one"]
    seen = []
    for phase in ("CONNECTION", "REQUEST_HEADERS", "REQUEST_BODY", "RESPONSE_HEADERS",
                  "RESPONSE_BODY", "LOGGING"):
        rows.append((f"PHASE\t0\ttx-one\t{phase}\t4f6b28436f6e74696e756529" if producer == "rust"
                     else f"PHASE\t0\ttx-one\t{phase}\t1\t0\t200\t0\t0\t-\t-"))
        if phase == "REQUEST_HEADERS":
            seen.extend(ids)
        for pos, rule_id in enumerate(seen):
            rows.append(f"MESSAGE\t0\ttx-one\t{phase}\t{pos}\t{rule_id}\t2\t7061796c6f6164")
        ordered = ",".join(str(value) for value in seen)
        rows.append(f"STORED\t0\ttx-one\t{phase}\t{len(seen)}\t{ordered}")
    rows.append("END\t0\ttx-one")
    return ("\n".join(rows) + "\n").encode()


def prefix_transcript(producer, count=1):
    rows = []
    for ordinal in range(count):
        tx = f"tx-{ordinal}"
        rows.append(f"TX\t{ordinal}\t{tx}")
        for phase in ("CONNECTION", "REQUEST_HEADERS", "REQUEST_BODY"):
            rows.append((f"PHASE\t{ordinal}\t{tx}\t{phase}\t4f6b28436f6e74696e756529"
                         if producer == "rust" else
                         f"PHASE\t{ordinal}\t{tx}\t{phase}\t1\t0\t200\t0\t0\t-\t-"))
            ids = "73101" if phase != "CONNECTION" else ""
            if ids:
                rows.append(f"MESSAGE\t{ordinal}\t{tx}\t{phase}\t0\t73101\t2\t7061796c6f6164")
            rows.append(f"STORED\t{ordinal}\t{tx}\t{phase}\t{int(bool(ids))}\t{ids}")
        rows.append(f"PREFIX_END\t{ordinal}\t{tx}")
    return ("\n".join(rows) + "\n").encode()


class StoredObservationsTests(unittest.TestCase):
    def test_request_prefix_is_partial_for_both_producers_and_multistage(self):
        for producer in ("rust", "native"):
            with self.subTest(producer=producer):
                rows = parse_stored_snapshots(prefix_transcript(producer, 2), producer, 2)
                self.assertEqual([row["request_prefix"] for row in rows], [True, True])
                self.assertEqual(rows[0]["phases"], ["CONNECTION", "REQUEST_HEADERS", "REQUEST_BODY"])
                self.assertEqual(rows[0]["snapshots"][-1]["ids"], [73101])
                with self.assertRaises(ObservationError):
                    parse_stored_snapshots(prefix_transcript(producer).replace(
                        b"PREFIX_END\t0\ttx-0\n", b""), producer, 1)

    def test_complete_empty_and_ordered_duplicate_snapshots_for_both_clients(self):
        for producer in ("rust", "native"):
            with self.subTest(producer=producer):
                positive = parse_stored_snapshots(transcript(producer, (73101, 73102, 73101)), producer, 1)
                self.assertEqual(positive[0]["snapshots"][-1]["ids"], [73101, 73102, 73101])
                empty = parse_stored_snapshots(transcript(producer, ()), producer, 1)
                self.assertEqual(empty[0]["snapshots"][-1], {"phase": "LOGGING", "ids": [], "count": 0})

    def test_rejects_absent_empty_reordered_and_conflicting_observations(self):
        raw = transcript("native", ())
        faults = (
            raw.replace(b"STORED\t0\ttx-one\tREQUEST_BODY\t0\t\n", b""),
            raw.replace(b"STORED\t0\ttx-one\tLOGGING\t0\t\n", b"STORED\t0\ttx-one\tLOGGING\t1\t73101\n"),
            raw.replace(b"PHASE\t0\ttx-one\tREQUEST_HEADERS", b"PHASE\t0\ttx-one\tREQUEST_BODY"),
            raw.replace(b"END\t0\ttx-one\n", b"MESSAGE\t0\ttx-one\tLOGGING\t0\t73101\t2\t7061796c6f6164\nEND\t0\ttx-one\n"),
            raw[:-1],
        )
        for bad in faults:
            with self.subTest(raw=bad[-100:]), self.assertRaises(ObservationError):
                parse_stored_snapshots(bad, "native", 1)

    def test_callback_records_never_fill_an_empty_stored_channel(self):
        raw = transcript("native", ())
        with_callbacks = raw.replace(b"STORED\t0\ttx-one\tLOGGING\t0\t\n",
                                     b"CALLBACK\ttx-one\t2\t73101\tcallback-only\n"
                                     b"STORED\t0\ttx-one\tLOGGING\t0\t\n")
        result = parse_stored_snapshots(with_callbacks, "native", 1)
        self.assertEqual(result[0]["snapshots"][-1]["ids"], [])

    def test_rejects_cross_transaction_and_wrong_producer_shapes(self):
        raw = transcript("rust", ())
        with self.assertRaisesRegex(ObservationError, "association"):
            parse_stored_snapshots(raw.replace(b"STORED\t0\ttx-one\tLOGGING", b"STORED\t1\ttx-one\tLOGGING"), "rust", 1)
        with self.assertRaises(ObservationError):
            parse_stored_snapshots(transcript("native", ()), "rust", 1)


if __name__ == "__main__":
    unittest.main()
