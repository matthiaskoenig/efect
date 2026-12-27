"""The types of the extension module against the module itself.

`_core.pyi` is written by hand beside a module compiled from Rust: nothing but this test
keeps its names, parameters and docstrings the ones of the module.
"""

from __future__ import annotations

import ast
import inspect
from pathlib import Path

import efect
from efect import _core

STUB = ast.parse(Path(_core.__file__).with_name("_core.pyi").read_text())


def parameters(node: ast.FunctionDef) -> list[tuple[str, bool]]:
    """The names of the parameters of a stub, each with whether it has a default."""
    args = node.args
    positional = [*args.posonlyargs, *args.args]
    first = len(positional) - len(args.defaults)
    listed = [(arg.arg, i >= first) for i, arg in enumerate(positional)]
    listed += [
        (arg.arg, default is not None)
        for arg, default in zip(args.kwonlyargs, args.kw_defaults, strict=True)
    ]
    return [entry for entry in listed if entry[0] not in ("self", "cls")]


def keyword_only(node: ast.FunctionDef) -> list[str]:
    return [arg.arg for arg in node.args.kwonlyargs]


def check_callable(node: ast.FunctionDef, runtime: object, name: str) -> None:
    signature = inspect.signature(runtime)  # type: ignore[arg-type]
    expected = [
        (parameter.name, parameter.default is not inspect.Parameter.empty)
        for parameter in signature.parameters.values()
        if parameter.name not in ("self", "cls")
    ]
    assert parameters(node) == expected, name
    assert keyword_only(node) == [
        parameter.name
        for parameter in signature.parameters.values()
        if parameter.kind is inspect.Parameter.KEYWORD_ONLY
    ], name


def test_the_stub_declares_the_module() -> None:
    declared: set[str] = set()
    for node in STUB.body:
        if isinstance(node, ast.AnnAssign):
            assert isinstance(node.target, ast.Name)
            declared.add(node.target.id)
        elif isinstance(node, ast.FunctionDef):
            declared.add(node.name)
            runtime = getattr(_core, node.name)
            assert ast.get_docstring(node) == inspect.getdoc(runtime), node.name
            check_callable(node, runtime, node.name)
        elif isinstance(node, ast.ClassDef):
            declared.add(node.name)
            cls = getattr(_core, node.name)
            assert ast.get_docstring(node) == inspect.getdoc(cls), node.name
            members = set()
            for member in node.body:
                if not isinstance(member, ast.FunctionDef):
                    continue
                name = f"{node.name}.{member.name}"
                members.add(member.name)
                runtime = getattr(cls, member.name)
                if member.name.startswith("__"):
                    if member.name == "__new__":
                        check_callable(member, cls, name)
                    continue
                assert ast.get_docstring(member) == inspect.getdoc(runtime), name
                if callable(runtime):
                    check_callable(member, runtime, name)
            public = {name for name in vars(cls) if not name.startswith("_")}
            assert public <= members, node.name
    public = {name for name in vars(_core) if not name.startswith("_")}
    assert declared == public


def test_the_package_exports_the_module() -> None:
    public = {name for name in vars(_core) if not name.startswith("_")}
    # `ExternalSimulator` is the one name written in Python (`efect/_external.py`)
    assert set(efect.__all__) == public | {"__version__", "ExternalSimulator"}
    for name in public:
        assert getattr(efect, name) is getattr(_core, name)
    assert efect.__version__ == "0.2.1"
    assert (efect.EFECT_LEVEL, efect.EFECT_VERSION) == (0, 0)
