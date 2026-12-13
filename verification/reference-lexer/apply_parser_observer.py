#!/usr/bin/env python3
"""Apply a fail-closed semantic-token hook to pinned generated Bison source."""
import argparse
from pathlib import Path

CALL = '            symbol_type yylookahead (yylex (driver));\n'
REPLACEMENT = '''            symbol_type yylookahead (yylex (driver));
            const auto& observed_kind = yylookahead.kind ();
            (void) observed_kind;
            observe_parser_token (yylookahead.name (),
                                  yylookahead.location.begin.line,
                                  yylookahead.location.begin.column,
                                  yylookahead.location.end.line,
                                  yylookahead.location.end.column);
'''
INCLUDE_MARKER = '// DO NOT RELY ON FEATURES THAT ARE NOT DOCUMENTED'


def apply(path: Path) -> None:
    source = path.read_text(encoding="utf-8")
    if source.count(CALL) != 1 or "observe_parser_token" in source:
        raise ValueError("unexpected generated parser source shape; refusing patch")
    source = source.replace(INCLUDE_MARKER, '''#include <cstdio>
#include <cstdlib>
#include <string>

static void observe_json_string (FILE *stream, const std::string& value)
{
  std::fputc ('"', stream);
  for (unsigned char byte : value)
    {
      if (byte == 34 || byte == 92)
        std::fputc (92, stream);
      if (byte < 0x20)
        std::fprintf (stream, "\\\\u%04x", byte);
      else
        std::fputc (byte, stream);
    }
  std::fputc ('"', stream);
}

static void observe_parser_token (const std::string& kind,
                                  int first_line, int first_column,
                                  int last_line, int last_column)
{
  static FILE *stream = nullptr;
  static bool initialized = false;
  if (!initialized)
    {
      initialized = true;
      const char *path = std::getenv ("MODSEC_LEX_TOKEN_OBSERVATION_FILE");
      if (path && *path)
        stream = std::fopen (path, "ab");
    }
  if (stream)
    {
      std::fputs ("{\\\"kind\\\":\\\"token\\\",\\\"symbol\\\":", stream);
      observe_json_string (stream, kind);
      std::fprintf (stream,
                    ",\\\"line\\\":%d,\\\"column\\\":%d,\\\"end_line\\\":%d,\\\"end_column\\\":%d}\\n",
                    first_line, first_column, last_line, last_column);
      std::fflush (stream);
    }
}

''' + INCLUDE_MARKER, 1)
    source = source.replace(CALL, REPLACEMENT, 1)
    path.write_text(source, encoding="utf-8")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("parser_source", type=Path)
    args = parser.parse_args()
    apply(args.parser_source)


if __name__ == "__main__":
    main()
