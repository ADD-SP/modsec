"""Focused known-answer tests for the deliberately limited offline YAML parser."""
from __future__ import annotations

import unittest

from yaml_subset import YamlSubsetError, loads


class YamlSubsetTests(unittest.TestCase):
    def test_flow_collections_accept_bare_keys_and_nesting(self) -> None:
        self.assertEqual(loads('value: {enabled, nested: [1, {name: "a,b"}]}'), {
            "value": {"enabled": None, "nested": [1, {"name": "a,b"}]},
        })

    def test_multiline_flow_collections_fold_lines_and_keep_comments(self) -> None:
        source = '''stages: [
  { stage: request,
    headers: [[X-Fruit, apple], # nested sequence
              [X-Color, blue]],
    text: "keep # inside" },
  { stage: response }
]
'''
        self.assertEqual(loads(source), {
            "stages": [
                {"stage": "request", "headers": [["X-Fruit", "apple"], ["X-Color", "blue"]], "text": "keep # inside"},
                {"stage": "response"},
            ],
        })

    def test_rejects_unterminated_multiline_flow_collection(self) -> None:
        with self.assertRaises(YamlSubsetError):
            loads("stages: [\n  one\n")

    def test_sequence_mapping_continuation_and_comment_only_item(self) -> None:
        self.assertEqual(loads("items:\n  - # note\n    id: 1\n    next:\n      value: yes\n"), {
            "items": [{"id": 1, "next": {"value": "yes"}}],
        })

    def test_common_scalars_quotes_comments_and_block_text(self) -> None:
        self.assertEqual(loads('a: true\nb: 2\nc: null\nd: "a\\n\\\"b" # ok\ne: |-\n  body\n'), {
            "a": True, "b": 2, "c": None, "d": 'a\n"b', "e": "body",
        })

    def test_rejects_unterminated_quoted_scalar(self) -> None:
        with self.assertRaises(YamlSubsetError):
            loads("key: 'unterminated\n")


if __name__ == "__main__":
    unittest.main()
