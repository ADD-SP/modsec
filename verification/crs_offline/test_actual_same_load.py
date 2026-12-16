"""Synthetic known-answer coverage for the exact fixed-client output formats."""
import unittest

from actual_same_load import fields


class ActualLoadFieldTests(unittest.TestCase):
    def test_native_full_aggregate_is_lossless(self):
        line = ("profile_loaded=637 marker_placements=0 load_instance=n-1 unique_nonmarkers=47 groups_by_phase=1, 2,3,4,5,6,7,8,9 "+
                "invalid_phase=2 ids_sha256=" + "a" * 64 +
                " missing_ids=3 chains=4 retained_members_v1=52 extent_histogram_v1=1:43,2:3,3:1 standalone_groups_v1=40 settings=On,Off,131072,65536,On")
        instance, values = fields(line)
        self.assertEqual(instance, "n-1")
        self.assertEqual(values["groups_by_phase"], list(range(1, 10)))
        self.assertEqual(values["id_multiset_sha256"], "a" * 64)
        self.assertEqual(values["chain_starters"], 4)
        self.assertEqual(values["request_body_no_files_limit"], "65536")
        self.assertEqual(values["raw_aggregates"]["groups_by_phase"], "1, 2,3,4,5,6,7,8,9")
        self.assertEqual(values["raw_aggregates"]["profile_loaded"], "637")

    def test_rust_full_aggregate_preserves_option_settings_and_spaces(self):
        line = ("load=success load_instance=r-1 receipts=29 id_buckets=1 engine_on=Some(true) groups=6 groups_by_phase=[1, 2, 3] "+
                "invalid_phase=0 id_multiset_sha256=" + "b" * 64 +
                " missing_ids=0 chain_starters=6 retained_members_v1=6 extent_histogram_v1={1: 6} standalone_groups_v1=0 request_body_access=Some(false) "+
                "request_body_limit=Some(131072) request_body_no_files_limit=Some(65536) "+
                "response_body_access=Some(true)")
        instance, values = fields(line)
        self.assertEqual(instance, "r-1")
        self.assertEqual(values["groups_by_phase"], [1, 2, 3])
        self.assertEqual(values["id_multiset_sha256"], "b" * 64)
        self.assertEqual(values["chain_starters"], 6)
        self.assertEqual(values["response_body_access"], "true")
        self.assertEqual(values["raw_aggregates"]["groups_by_phase"], "[1, 2, 3]")
        self.assertEqual(values["raw_aggregates"]["id_buckets"], "1")
        self.assertEqual(values["raw_aggregates"]["request_body_limit"], "Some(131072)")

    def test_rejects_missing_contradictory_malformed_measurements(self):
        valid = ("load=success load_instance=r receipts=29 id_buckets=1 engine_on=Some(true) groups=1 groups_by_phase=[1] "+
                 "invalid_phase=0 id_multiset_sha256=" + "c" * 64 +
                 " missing_ids=0 chain_starters=0 retained_members_v1=1 extent_histogram_v1={1: 1} standalone_groups_v1=1 request_body_access=Some(false) "+
                 "request_body_limit=Some(1) request_body_no_files_limit=Some(1) "+
                 "response_body_access=Some(false)")
        zero_group = (valid.replace("groups=1 groups_by_phase=[1]", "groups=0 groups_by_phase=[0]")
                     .replace("retained_members_v1=1", "retained_members_v1=0")
                     .replace("extent_histogram_v1={1: 1}", "extent_histogram_v1={}")
                     .replace("standalone_groups_v1=1", "standalone_groups_v1=0"))
        native_zero_group = ("profile_loaded=1 marker_placements=0 load_instance=n unique_nonmarkers=0 groups_by_phase=0 invalid_phase=0 ids_sha256=" + "b" * 64 +
                             " missing_ids=0 chains=0 retained_members_v1=0 extent_histogram_v1= standalone_groups_v1=0 settings=On,Off,1,1,On")
        for output in (zero_group, native_zero_group,
                       valid.replace("chain_starters=0 ", ""),
                       valid.replace("groups_by_phase=[1]", "groups_by_phase=[x]"),
                       valid + " groups=2", valid.replace("request_body_limit=Some(1)", "request_body_limit=1"),
                       valid.replace("retained_members_v1=1 ", ""),
                       valid.replace("extent_histogram_v1={1: 1}", "extent_histogram_v1={x: 1}"),
                       valid.replace("retained_members_v1=1", "retained_members_v1=2"),
                       valid.replace("standalone_groups_v1=1", "standalone_groups_v1=2")):
            with self.subTest(output=output), self.assertRaises(RuntimeError):
                fields(output)

    def test_rejects_trailing_junk_invalid_domains_and_inconsistent_totals(self):
        rust = ("load=success load_instance=r receipts=29 id_buckets=1 engine_on=Some(true) groups=1 groups_by_phase=[1] "
                "invalid_phase=0 id_multiset_sha256=" + "a" * 64 +
                " missing_ids=0 chain_starters=0 retained_members_v1=1 extent_histogram_v1={1: 1} standalone_groups_v1=1 request_body_access=Some(false) "
                "request_body_limit=Some(1) request_body_no_files_limit=Some(1) response_body_access=Some(false)")
        native = ("profile_loaded=1 marker_placements=0 load_instance=n unique_nonmarkers=1 groups_by_phase=1 invalid_phase=0 ids_sha256=" + "b" * 64 +
                  " missing_ids=0 chains=0 retained_members_v1=1 extent_histogram_v1=1:1 standalone_groups_v1=1 settings=On,Off,1,1,On")
        cases = (rust.replace("groups=1", "groups=1junk"),
                 rust.replace("groups_by_phase=[1]", "groups_by_phase=[1]junk"),
                 rust.replace("engine_on=Some(true)", "engine_on=Some(maybe)"),
                 rust.replace("groups=1", "groups=2"),
                 native.replace("unique_nonmarkers=1", "unique_nonmarkers=1junk"),
                 native.replace("groups_by_phase=1", "groups_by_phase=1junk"),
                 native.replace("settings=On,Off,1,1,On", "settings=Maybe,Off,1,1,On"),
                 native.replace("unique_nonmarkers=1", "unique_nonmarkers=2"))
        for output in cases:
            with self.subTest(output=output), self.assertRaises(RuntimeError):
                fields(output)

    def test_rejects_valid_plus_malformed_duplicates_in_both_formats(self):
        rust = ("load=success load_instance=r receipts=29 id_buckets=1 engine_on=Some(true) groups=1 groups_by_phase=[1] "
                "invalid_phase=0 id_multiset_sha256=" + "d" * 64 +
                " missing_ids=0 chain_starters=0 retained_members_v1=1 extent_histogram_v1={1: 1} standalone_groups_v1=1 request_body_access=Some(false) "
                "request_body_limit=Some(1) request_body_no_files_limit=Some(1) "
                "response_body_access=Some(false)")
        native = ("profile_loaded=1 marker_placements=0 load_instance=n unique_nonmarkers=1 groups_by_phase=1,2,3 "
                  "invalid_phase=0 ids_sha256=" + "e" * 64 +
                  " missing_ids=0 chains=0 retained_members_v1=1 extent_histogram_v1=1:1 standalone_groups_v1=1 settings=On,Off,1,1,On")
        malformed = (
            rust + " groups=bogus",
            rust + " groups_by_phase=[x]",
            rust + " id_multiset_sha256=bad",
            rust + " request_body_limit=Some(nope)",
            native + " unique_nonmarkers=bogus",
            native + " groups_by_phase=1,x",
            native + " ids_sha256=bad",
            native + " settings=On,Off,bad,1,On",
        )
        for output in malformed:
            with self.subTest(output=output), self.assertRaises(RuntimeError):
                fields(output)

    def test_rust_effective_body_limits_require_bounded_decimal_values(self):
        valid = ("load=success load_instance=r receipts=29 id_buckets=1 engine_on=Some(true) groups=1 groups_by_phase=[1] "
                 "invalid_phase=0 id_multiset_sha256=" + "f" * 64 +
                 " missing_ids=0 chain_starters=0 retained_members_v1=1 extent_histogram_v1={1: 1} standalone_groups_v1=1 request_body_access=Some(false) "
                 "request_body_limit=Some(1) request_body_no_files_limit=Some(1) "
                 "response_body_access=Some(false)")
        for field in ("request_body_limit", "request_body_no_files_limit"):
            for value in ("junk", "1junk", "-1", "", "18446744073709551616"):
                bad = valid.replace(field + "=Some(1)", field + "=Some(" + value + ")")
                with self.subTest(field=field, value=value), self.assertRaisesRegex(
                    RuntimeError, "effective setting"
                ):
                    fields(bad)


if __name__ == "__main__":
    unittest.main()
