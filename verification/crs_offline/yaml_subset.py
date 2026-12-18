#!/usr/bin/env python3
""" deliberately scoped, dependency-free YAML loader for CRS FTW fixtures.

Supports indentation mappings/sequences, flow sequences/maps, quoted and plain
scalars, comments, and literal/folded block strings. Unsupported YAML is an
explicit error; this is not a general YAML implementation.
"""
from __future__ import annotations

import ast
import re
from typing import Any


class YamlSubsetError(ValueError):
    """Unsupported or malformed input, annotated with a source line."""


class YamlInteger(int):
    """Plain decimal integer retaining its original YAML token spelling."""

    def __new__(cls, token: str):
        value = super().__new__(cls, token)
        value.yaml_token = token
        return value


class YamlPlainScalar(str):
    """Unquoted non-numeric scalar, retaining its lexical provenance."""


def loads(text: str) -> Any:
    # YAML flow collections may span physical lines. Fold their physical
    # line breaks to whitespace before the indentation parser sees them.
    # Keep comments out of the folded content (but retain quoted # values).
    physical = text.splitlines()
    lines: list[tuple[str, int]] = []
    pending: str | None = None
    pending_line = 0
    flow_depth = 0
    quote: str | None = None
    for number, raw in enumerate(physical, 1):
        segment = raw
        scan_quote = quote
        escaped = False
        cut = len(segment)
        # Outside an already-open collection, delimiters in a plain scalar
        # (for example the Shellshock header value `() {`) are just text.
        flow_candidate = bool(re.match(r"^\s*(?:[-?]\s+)?[^:#]*:\s*[\[{]", segment)) or bool(re.match(r"^\s*[-?]\s*[\[{]", segment))
        for i, ch in enumerate(segment):
            if escaped:
                escaped = False
                continue
            if scan_quote == '"' and ch == "\\":
                escaped = True
                continue
            if scan_quote:
                if ch == scan_quote:
                    scan_quote = None
            elif ch in "'\"":
                scan_quote = ch
            elif ch == "#" and (i == 0 or segment[i - 1].isspace()):
                cut = i
                break
            elif ch in "[{" and (flow_depth > 0 or flow_candidate):
                flow_depth += 1
            elif ch in "]}" and flow_depth > 0:
                flow_depth -= 1
        segment = segment[:cut].rstrip()
        quote = scan_quote
        if pending is not None:
            pending += " " + segment.strip()
            if flow_depth == 0:
                lines.append((pending, pending_line))
                pending = None
                quote = None
        elif flow_depth:
            pending, pending_line = segment, number
        else:
            lines.append((segment, number))
    if pending is not None or flow_depth:
        raise YamlSubsetError(f"line {pending_line}: unterminated flow collection")
    meaningful: list[tuple[int, str, int]] = []
    for raw, number in lines:
        if "\t" in raw[:len(raw) - len(raw.lstrip())]:
            raise YamlSubsetError(f"line {number}: tabs in indentation are unsupported")
        indent = len(raw) - len(raw.lstrip(" "))
        value = raw[indent:]
        if not value or value.startswith("#") or value in ("---", "..."):
            continue
        if value.startswith("%") or value.startswith("!", 0):
            raise YamlSubsetError(f"line {number}: directives and tags are unsupported")
        meaningful.append((indent, value, number))
    if not meaningful:
        return None
    pos = 0

    def parse_scalar(s: str, line: int) -> Any:
        s = s.strip()
        if not s:
            return None
        if s[0] in "[{":
            if s[0] == "{":
                if not s.endswith("}"): raise YamlSubsetError(f"line {line}: malformed flow mapping")
                result={}
                if not s[1:-1].strip():
                    return result
                for part in split_flow(s[1:-1], line):
                    kv=keyval(part,line)
                    if kv is None:
                        key = parse_scalar(part, line)
                        if not isinstance(key, str):
                            raise YamlSubsetError(f"line {line}: mapping key must be text")
                        result[key] = None
                        continue
                    k,v=kv; result[k]=parse_scalar(v,line)
                return result
            if not s.endswith("]"):
                raise YamlSubsetError(f"line {line}: malformed flow sequence")
            return [parse_scalar(x, line) for x in split_flow(s[1:-1], line)] if s[1:-1].strip() else []
        if s[0] in "'\"":
            try:
                if s[0] == "'":
                    if len(s) < 2 or s[-1] != "'":
                        raise ValueError("unterminated single-quoted scalar")
                    return s[1:-1].replace("''", "'")
                return ast.literal_eval(s)
            except (ValueError, SyntaxError) as e:
                raise YamlSubsetError(f"line {line}: malformed quoted scalar: {e}") from e
        s = strip_comment(s)
        if s in ("null", "Null", "NULL", "~"): return None
        if s.lower() == "true": return True
        if s.lower() == "false": return False
        if re.fullmatch(r"[-+]?(?:0|[1-9][0-9]*)", s): return YamlInteger(s)
        if re.fullmatch(r"[-+]?(?:[0-9]+\.[0-9]*|\.[0-9]+)(?:[eE][-+]?[0-9]+)?", s): return float(s)
        if s.startswith(("&", "*", "|", ">")):
            raise YamlSubsetError(f"line {line}: anchors, aliases, and block indicators must be mapping values")
        return YamlPlainScalar(s)

    def split_flow(s: str, line: int) -> list[str]:
        pieces=[]; start=0; quote=None; depth=0; escaped=False
        for i,ch in enumerate(s):
            if escaped: escaped=False; continue
            if ch == "\\" and quote == '"': escaped=True; continue
            if quote:
                if ch == quote: quote=None
            elif ch in "'\"": quote=ch
            elif ch in "[{": depth+=1
            elif ch in "]}": depth-=1
            elif ch == "," and depth == 0: pieces.append(s[start:i].strip()); start=i+1
        if quote or depth: raise YamlSubsetError(f"line {line}: malformed flow sequence")
        pieces.append(s[start:].strip())
        return pieces

    def strip_comment(s: str) -> str:
        quote=None
        for i,ch in enumerate(s):
            if quote:
                if ch == quote: quote=None
            elif ch in "'\"": quote=ch
            elif ch == "#" and (i == 0 or s[i-1].isspace()): return s[:i].rstrip()
        return s

    def keyval(s: str, line: int) -> tuple[str, str] | None:
        quote=None; depth=0
        for i,ch in enumerate(s):
            if quote:
                if ch == quote: quote=None
            elif ch in "'\"": quote=ch
            elif ch in "[{": depth+=1
            elif ch in "]}": depth-=1
            elif ch == ":" and depth == 0:
                k=parse_scalar(s[:i],line)
                if not isinstance(k,str): raise YamlSubsetError(f"line {line}: mapping key must be text")
                return k, s[i+1:].strip()
        return None

    def block(indent: int) -> Any:
        nonlocal pos
        if pos >= len(meaningful) or meaningful[pos][0] < indent: return None
        is_seq=meaningful[pos][1] == "-" or meaningful[pos][1].startswith("- ")
        out=[] if is_seq else {}
        while pos < len(meaningful) and meaningful[pos][0] == indent:
            _, content, ln=meaningful[pos]
            if is_seq:
                if not (content == "-" or content.startswith("- ")): break
                tail=strip_comment(content[1:].strip()).strip(); pos+=1
                if not tail:
                    value=block(meaningful[pos][0]) if pos<len(meaningful) and meaningful[pos][0]>indent else None
                elif keyval(tail,ln):
                    k,v=keyval(tail,ln)
                    if v:
                        value = {k: parse_scalar(v, ln)}
                    elif pos < len(meaningful) and meaningful[pos][0] > indent + 2:
                        child_indent = meaningful[pos][0]
                        value = {k: block(child_indent)}
                    else:
                        value = {k: None}
                    if pos<len(meaningful) and meaningful[pos][0]>indent:
                        more=block(meaningful[pos][0])
                        if not isinstance(more,dict): raise YamlSubsetError(f"line {ln}: expected mapping continuation")
                        value.update(more)
                else: value=parse_scalar(tail,ln)
                out.append(value)
            else:
                kv=keyval(content,ln)
                if kv is None: raise YamlSubsetError(f"line {ln}: expected mapping key")
                k,v=kv; pos+=1
                if v in ("|", ">", "|-", ">-", "|+", ">+"):
                    chunks=[]
                    while pos<len(meaningful) and meaningful[pos][0]>indent:
                        chunks.append(meaningful[pos][1]); pos+=1
                    out[k]=("\n" if v[0]=="|" else " ").join(chunks)+("\n" if not v.endswith("-") else "")
                elif v: out[k]=parse_scalar(v,ln)
                elif pos<len(meaningful) and meaningful[pos][0]>indent: out[k]=block(meaningful[pos][0])
                elif pos<len(meaningful) and meaningful[pos][0]==indent and (meaningful[pos][1]=="-" or meaningful[pos][1].startswith("- ")): out[k]=block(indent)
                else: out[k]=None
        return out

    result=block(meaningful[0][0])
    if pos != len(meaningful):
        raise YamlSubsetError(f"line {meaningful[pos][2]}: unexpected indentation or mixed collection")
    return result
