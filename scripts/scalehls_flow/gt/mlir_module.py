#!/usr/bin/env python3
"""
A small text-level model of the MLIR the Lemonade fixer emits.

Not a general MLIR parser.  The fixer's output is machine-generated and highly
regular (one op per line, `func.func` at one level of nesting, no regions other
than `scf.for`/`scf.if` bodies), which is all this needs.  Anything that does
not match the expected shape raises rather than being silently ignored -- a
wrong parse here would show up as a bogus PPA number much later.
"""

from __future__ import annotations

import re
from dataclasses import dataclass, field

# `memref<32x8xi32>` / `memref<64xi32>`.  Unranked or strided-layout memrefs
# never appear in fixer output; if one does, MEMREF_RE simply will not match and
# the caller will report the type as opaque instead of guessing at it.
MEMREF_RE = re.compile(r"memref<([0-9]+(?:x[0-9]+)*)x([a-z][a-z0-9]*)>")

FUNC_RE = re.compile(
    r"^(?P<indent>\s*)func\.func\s+(?P<private>private\s+)?@(?P<name>[A-Za-z0-9_]+)\("
)

# Handles both `func.call @f(..) : (..) -> ()` and the value-producing form
# `%v = func.call @f(..) : (..) -> i32`, whose return type carries no parens.
CALL_RE = re.compile(
    r"(?P<lead>\s*)(?P<res>%[A-Za-z0-9_]+\s*=\s*)?(?:func\.)?call\s+"
    r"@(?P<callee>[A-Za-z0-9_]+)\((?P<args>[^)]*)\)\s*:\s*"
    r"\((?P<types>[^)]*)\)\s*->\s*(?P<ret>\([^)]*\)|\S+)\s*$"
)


class ParseError(RuntimeError):
    pass


def memref_shape(ty: str) -> tuple[tuple[int, ...], str] | None:
    """(dims, element type) for a ranked memref, else None."""
    m = MEMREF_RE.fullmatch(ty.strip())
    if m is None:
        return None
    return tuple(int(d) for d in m.group(1).split("x")), m.group(2)


def make_memref(dims: tuple[int, ...], elem: str) -> str:
    return "memref<" + "x".join(str(d) for d in dims) + "x" + elem + ">"


def split_types(text: str) -> list[str]:
    """Split a comma-separated MLIR type list.  Types here never nest commas."""
    return [t.strip() for t in text.split(",") if t.strip()]


@dataclass
class Func:
    name: str
    private: bool
    params: list[tuple[str, str]]           # (ssa name, type)
    attrs: str                              # text between `)` and `{`, e.g. attributes {...}
    body: list[str]                         # lines strictly inside the braces
    indent: str = "  "

    def param_types(self) -> list[str]:
        return [t for _, t in self.params]

    def param_index(self, ssa: str) -> int | None:
        for i, (name, _) in enumerate(self.params):
            if name == ssa:
                return i
        return None

    def render(self) -> str:
        sig = ", ".join(f"{n}: {t}" for n, t in self.params)
        vis = "private " if self.private else ""
        attrs = f" {self.attrs}" if self.attrs else ""
        head = f"{self.indent}func.func {vis}@{self.name}({sig}){attrs} {{"
        return "\n".join([head, *self.body, self.indent + "}"])

    def calls(self) -> list[re.Match[str]]:
        out = []
        for line in self.body:
            m = CALL_RE.match(line)
            if m is not None:
                out.append(m)
        return out


@dataclass
class Module:
    funcs: list[Func] = field(default_factory=list)
    header: str = "module {"
    footer: str = "}"

    def by_name(self, name: str) -> Func | None:
        for f in self.funcs:
            if f.name == name:
                return f
        return None

    def render(self) -> str:
        return "\n".join([self.header, *(f.render() for f in self.funcs), self.footer]) + "\n"


def _split_signature(text: str) -> tuple[list[tuple[str, str]], str]:
    """`%a: memref<..>, %b: index) attributes {..} {` -> (params, attrs)."""
    depth = 0
    for i, ch in enumerate(text):
        if ch in "<([":
            depth += 1
        elif ch in ">)]":
            if depth == 0 and ch == ")":
                sig, rest = text[:i], text[i + 1 :]
                break
            depth -= 1
    else:
        raise ParseError(f"unterminated signature: {text[:80]!r}")

    params: list[tuple[str, str]] = []
    for chunk in _split_top_level(sig):
        if not chunk.strip():
            continue
        name, _, ty = chunk.partition(":")
        if not _:
            raise ParseError(f"parameter without a type: {chunk!r}")
        params.append((name.strip(), ty.strip()))

    rest = rest.strip()
    if not rest.endswith("{"):
        raise ParseError(f"function head does not open a body: {rest!r}")
    return params, rest[:-1].strip()


def _split_top_level(text: str) -> list[str]:
    """Split on commas that are not inside <>/()/[]."""
    out, depth, cur = [], 0, []
    for ch in text:
        if ch in "<([":
            depth += 1
        elif ch in ">)]":
            depth -= 1
        if ch == "," and depth == 0:
            out.append("".join(cur))
            cur = []
        else:
            cur.append(ch)
    out.append("".join(cur))
    return out


def parse_module(text: str) -> Module:
    lines = text.splitlines()
    mod = Module()

    # `module {` may be absent (the fixer always emits it, but the standalone
    # --fix-mlir output of a single function does not).
    start = 0
    if lines and lines[0].strip().startswith("module"):
        mod.header = lines[0]
        start = 1
    else:
        mod.header = "module {"

    i = start
    while i < len(lines):
        line = lines[i]
        m = FUNC_RE.match(line)
        if m is None:
            if line.strip() in ("}", ""):
                i += 1
                continue
            raise ParseError(f"line {i + 1}: not a func.func and not blank: {line!r}")

        # A signature may wrap over several lines (the golden encoder MLIR does).
        head = line[m.end() :]
        while True:
            try:
                params, attrs = _split_signature(head)
                break
            except ParseError:
                i += 1
                if i >= len(lines):
                    raise ParseError(f"unterminated signature for @{m.group('name')}")
                head += " " + lines[i].strip()

        body: list[str] = []
        depth = 1
        i += 1
        while i < len(lines):
            cur = lines[i]
            depth += cur.count("{") - cur.count("}")
            if depth == 0:
                break
            body.append(cur)
            i += 1
        else:
            raise ParseError(f"unterminated body for @{m.group('name')}")

        mod.funcs.append(
            Func(
                name=m.group("name"),
                private=bool(m.group("private")),
                params=params,
                attrs=attrs,
                body=body,
                indent=m.group("indent"),
            )
        )
        i += 1

    if not mod.funcs:
        raise ParseError("module contains no functions")
    return mod


def normalize_shapes(text: str) -> str:
    """Replace every ranked memref type with a shape-free placeholder.

    Two functions that differ only in the extents of their buffers -- which is
    exactly how the fixer emits `fn_N` / `fn_N_v1` signature variants -- become
    textually identical under this.
    """
    return MEMREF_RE.sub(lambda m: f"memref<*x{m.group(2)}>", text)
