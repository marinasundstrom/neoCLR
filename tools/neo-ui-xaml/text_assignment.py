"""Lower a compiled named TextBlock.Text assignment with Int32 interpolation."""
import json


def emit_text_assignment(methods, owner, update_name, label_name, pointer_types=None, symbol="updatePositionText"):
    def member(declaring_type, name):
        matches = [(m, ops) for m, ops in methods.values()
                   if m["owner"] == declaring_type and m["origin"]["name"] == name]
        if len(matches) != 1:
            raise ValueError(f"{update_name}: could not resolve {name}")
        return matches[0]

    method, instructions = member(owner, update_name)
    getter, _ = member(owner, "get_" + label_name)
    setter, _ = member(getter["returns"], "set_Text")
    if not method["instance"] or method["parameters"] != (pointer_types or ["Int32", "Int32"]) or method["returns"] != "Void":
        raise ValueError(f"{update_name} has an unsupported signature")
    ops = iter(instructions)
    def take():
        return next(ops, "")
    def expect(value):
        if take() != value:
            raise ValueError(f"{update_name}: expected {value} in the compiled assignment")
    def call():
        op = take()
        if not op.startswith("call "):
            raise ValueError(f"{update_name}: expected a call, got {op}")
        return json.loads(op[5:])

    expect("ldarg 0")
    if call()["name"] != getter["name"]:
        raise ValueError(f"{update_name} must assign to {label_name}.Text")

    begin = call()
    writer = begin["owner"]["Named"]
    encoded_type = "T_" + "System.Runtime.CompilerServices".encode().hex().upper() + "_" + "InterpolationWriter".encode().hex().upper()
    def writer_call(ref, name):
        return ref["name"] == writer + ".M_" + name.encode().hex().upper()
    if not writer.endswith("." + encoded_type) or not writer_call(begin, "Begin"):
        raise ValueError(f"{update_name}: expected a Raven interpolated string")

    lines = [f"inline {'bool' if pointer_types else 'void'} {symbol}(std::string& text, int x, int y) {{", "    text.clear();"]
    for op in ops:
        if op.startswith("ldstr "):
            literal = json.loads(op[6:]).encode("utf-8")
            if 0 in literal:
                raise ValueError("the Skia text adapter requires NUL-free labels")
            escaped = "".join(f"\\x{b:02x}" for b in literal)
            lines.append(f'    text.append("{escaped}", {len(literal)});')
            if not writer_call(call(), "AppendText"):
                raise ValueError(f"{update_name}: expected AppendText")
        elif op in ("ldarg 1", "ldarg 2"):
            arg = "x" if op == "ldarg 1" else "y"
            if pointer_types:
                if op != "ldarg 2":
                    raise ValueError(f"{update_name}: expected pointer event arguments")
                coord = call()["name"]
                coordinates = {member(pointer_types[1], "get_X")[0]["name"]: "x",
                               member(pointer_types[1], "get_Y")[0]["name"]: "y"}
                if coord not in coordinates:
                    raise ValueError(f"{update_name}: expected X or Y")
                arg = coordinates[coord]
            expect('box "Int32"')
            if not writer_call(call(), "AppendValue"):
                raise ValueError(f"{update_name}: expected AppendValue")
            lines.append(f"    text += std::to_string({arg});")
        elif op.startswith("call ") and writer_call(json.loads(op[5:]), "Finish"):
            break
        else:
            raise ValueError(f"{update_name}: unsupported interpolation instruction: {op}")
    else:
        raise ValueError(f"{update_name}: missing interpolation result")
    if call()["name"] != setter["name"]:
        raise ValueError(f"{update_name}: expected TextBlock.Text assignment")
    end = take()
    handled = False
    if pointer_types and end == "ldarg 2":
        expect("ldc.bool true")
        if call()["name"] != member(pointer_types[1], "set_Handled")[0]["name"]:
            raise ValueError(f"{update_name}: expected Handled assignment")
        handled = True
        end = take()
    if end != "ret":
        raise ValueError(f"{update_name}: unsupported instruction after text assignment: {end}")
    if pointer_types:
        lines.append("    return " + str(handled).lower() + ";")
    if take():
        raise ValueError(f"{update_name}: extra instructions after assignment")
    return "\n".join([*lines, "}", ""])
