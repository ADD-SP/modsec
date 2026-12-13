import tempfile
import unittest
from pathlib import Path

from apply_parser_observer import apply

SOURCE = '''// DO NOT RELY ON FEATURES THAT ARE NOT DOCUMENTED\n            symbol_type yylookahead (yylex (driver));\n            yyla.move (yylookahead);\n'''


class ParserObserverPatchTests(unittest.TestCase):
    def test_adds_const_kind_observation_before_move(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "parser.cc"
            path.write_text(SOURCE, encoding="utf-8")
            apply(path)
            patched = path.read_text(encoding="utf-8")
            self.assertIn("const auto& observed_kind = yylookahead.kind ()", patched)
            self.assertIn("symbol_name (observed_kind)", patched)
            self.assertLess(patched.index("observe_parser_token (seclang_parser"), patched.index("yyla.move (yylookahead)"))
            with self.assertRaises(ValueError):
                apply(path)

    def test_refuses_unexpected_call_site_count(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "parser.cc"
            path.write_text(SOURCE + SOURCE, encoding="utf-8")
            with self.assertRaises(ValueError):
                apply(path)


if __name__ == "__main__":
    unittest.main()
