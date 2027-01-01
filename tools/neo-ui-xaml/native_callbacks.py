"""Resolve a noncapturing callback from its compiled Raven body for scalar AOT."""
import json
import re
from pathlib import Path
from pointer import emit_tree
from text_assignment import emit_text_assignment


def emit_callbacks(listing, bindings, output, text_output, project_text=True):
    module = json.JSONDecoder().raw_decode(listing.split(".module ", 1)[1])[0]
    types = [t for t in module["types"] if t.get("origin", {}).get("name") == bindings["class"]]
    if len(types) != 1:
        raise ValueError("expected one merged window class")
    owner = {"Named": types[0]["name"]}
    methods = {}
    for match in re.finditer(r"^\.method #\d+ (\{.*?^\})\n\.code\n(.*?)^\.end$", listing, re.M | re.S):
        method = json.loads(match[1])
        instructions = [line.split(": ", 1)[1] for line in match[2].splitlines() if line.strip()]
        methods[method["name"]] = (method, instructions)
    adapters = []
    for event, signature, args in [
        ("Click", "func NativeClick(model: int) -> int", ["model"]),
        ("Draw", "unsafe func NativeDraw(canvas: *unit, paint: *unit, model: int, width: int, height: int) -> unit",
         ["canvas", "paint", "model", "width", "height"]),
    ]:
        name = bindings[event]
        members = [(m, ops) for m, ops in methods.values()
                   if m["owner"] == owner and m["origin"]["name"] == name]
        if len(members) != 1:
            raise ValueError(f"{name}: expected one code-behind event handler")
        member, body = members[0]
        if not member["instance"] or member["is_virtual"] or len(member["parameters"]) != len(args):
            raise ValueError(f"{name}: unsupported native handler signature")
        nargs = len(args)
        expected = [f"ldarg {i+1}" for i in range(nargs)]
        if (body[:nargs] != expected or len(body) != nargs + 2 or not body[nargs].startswith("call ")
                or body[-1] != "ret"):
            raise ValueError(f"{name}: scalar AOT requires one forwarded call with the original arguments")
        call = json.loads(body[nargs][5:])
        target = methods.get(call["name"])
        if not target or target[0]["owner"] is not None or call["instance"]:
            raise ValueError(f"{name}: expected a module function in the compiled application")
        target_name = target[0]["origin"]["name"]
        if not re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]*", target_name):
            raise ValueError(f"{name}: unsupported native target name")
        prefix = "return " if event == "Click" else ""
        adapters.append(f"{signature} {{ {prefix}{target_name}({', '.join(args)}) }}")
    Path(output).write_text("\n".join(adapters) + "\n", encoding="utf-8")
    if not project_text:
        return
    setter = emit_text_assignment(methods, owner, "UpdatePosition", bindings["TextBlock"])
    nodes = bindings["pointerTree"]
    names = sorted({name for node in nodes for name in node["handlers"] if name})
    handlers = {}
    chunks = ['#pragma once\n#include "PointerRoute.h"', setter]
    if names:
        def ui_type(name):
            matches = [t for t in module["types"] if t.get("origin", {}).get("name") == f"Neo.UI.{name}"]
            if len(matches) != 1:
                raise ValueError(f"expected one Neo.UI.{name}")
            return {"Named": matches[0]["name"]}
        signature = [ui_type("Control"), ui_type("PointerEventArgs")]
        for index, name in enumerate(names):
            handlers[name] = f"pointerHandler{index}"
            chunks.append(emit_text_assignment(methods, owner, name, bindings["TextBlock"],
                                               signature, handlers[name]))
    chunks.append(emit_tree(nodes, handlers))
    Path(text_output).write_text("\n".join(chunks), encoding="utf-8")
