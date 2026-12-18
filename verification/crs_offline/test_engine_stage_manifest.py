import unittest
from types import SimpleNamespace

from engine_stage import encode_stage_records


class EngineStageManifestTests(unittest.TestCase):
    def test_preparsed_ordered_stage_records_preserve_empty_duplicate_fields(self):
        case = SimpleNamespace(stages=[
            SimpleNamespace(index=0, input={"method": "GET", "uri": "/one",
                "version": "HTTP/1.1", "headers": [["X-Test", ""], ["X-Test", "two"]],
                "response_status": 200, "response_body": ""}, predictions={"log": {"expect_id": 73101}}),
            SimpleNamespace(index=1, input={"method": "POST", "uri": "/two",
                "version": "HTTP/1.1", "data": "x=1"}, predictions=None),
        ])
        wire, unsupported = encode_stage_records(b"", case)
        self.assertEqual(wire.decode().splitlines(), [
            "RULES\t", "STAGE\t0\t474554\t2f6f6e65\t485454502f312e31",
            "HEADER\t0\t582d54657374\t", "HEADER\t0\t582d54657374\t74776f",
            "RESPONSE_STATUS\t0\t200", "RESPONSE_BODY\t0\t",
            "STAGE\t1\t504f5354\t2f74776f\t485454502f312e31",
            "BODY\t1\t783d31",
        ])
        self.assertEqual(unsupported, ["stage_0:assertions_not_evaluated"])

    def test_preparsed_encoder_rejects_bad_order_and_invalid_headers(self):
        for stage, message in [
            (SimpleNamespace(index=1, input={"method": "GET"}, predictions=None), "stage ordering"),
            (SimpleNamespace(index=0, input={"method": "GET", "headers": ["bad"]}, predictions=None), "malformed header pair"),
        ]:
            with self.subTest(message=message), self.assertRaisesRegex(ValueError, message):
                encode_stage_records(b"", SimpleNamespace(stages=[stage]))

    def test_preparsed_encoder_applies_go_ftw_method_default(self):
        stage = SimpleNamespace(index=0, input={"uri": "/"}, predictions=None)
        wire, _ = encode_stage_records(b"", SimpleNamespace(stages=[stage]))
        self.assertIn(b"STAGE\t0\t474554\t2f\t485454502f312e31", wire)

    def test_response_without_status_is_explicitly_unsupported(self):
        stage = SimpleNamespace(index=0, input={"method": "GET", "uri": "/",
            "response_body": "body"}, predictions=None)
        wire, unsupported = encode_stage_records(b"", SimpleNamespace(stages=[stage]))
        self.assertNotIn(b"RESPONSE_BODY", wire)
        self.assertEqual(unsupported, ["stage_0:response_body"])


if __name__ == "__main__":
    unittest.main()
