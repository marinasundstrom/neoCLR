"""Compile a Neo.UI Canvas containing a TextBlock, Button and DrawingSurface."""
import argparse
import json
from pathlib import Path
import re
import subprocess
from appearance import color
from visual_states import bind_states, color_functions, face_function, COLORS
from pointer import pointer_tree
from partial import emit, identifier
from layout import Node, arrange, number


def read_controls(sdk, reader, path):
    core = sdk / "lib/System.Runtime.dll"
    command = [sdk / "bin/neoclr", "run", reader, "--execution", "interpreter",
               "--instructions", "30000000", "--system", sdk / "lib/System.runtime.neox",
               "--object-root", core, "--module", core, "--module", sdk / "lib/System.Data.dll"]
    xml = path.read_text(encoding="utf-8")
    if len(xml.encode("utf-8")) > 1024 or "\0" in xml:
        raise ValueError("expected XML within the reader's 1024-byte limit and without NUL")
    result = subprocess.run([*command, "--", xml], capture_output=True, text=True)
    lines = result.stdout.rstrip("\n").split("\n")
    if result.returncode or lines[-1] != "END":
        raise ValueError((result.stderr or result.stdout).strip() or "XML reader failed")
    tokens = iter(lines[:-1])
    def node(kind):
        attrs = {}
        for name in tokens:
            if name == "VALUES":
                break
            attrs[json.loads(name)] = json.loads(next(tokens))
        item = Node(kind, attrs, int(next(tokens)))
        for child in tokens:
            if child == "CLOSE":
                return item
            item.children.append(node(child))
        raise ValueError("incomplete control tree")
    return node(next(tokens))


def handler(node, key):
    value = node.attrs.get(key, "")
    if not re.fullmatch(r"[A-Za-z_][A-Za-z_0-9]*", value):
        raise ValueError(f"{node.kind}.{key} must name a Raven function")
    return value


def generate(root):
    controls = arrange(root)
    bn, button, button_enabled, button_visible = controls["Button"]
    sn, surface, surface_enabled, surface_visible = controls["DrawingSurface"]
    tn, text_box, text_enabled, text_visible = controls["TextBlock"]
    locals_, surface_values, text_values = bn.values, sn.values, tn.values
    click, draw = handler(bn, "Click"), handler(sn, "Draw")
    content = bn.attrs["Content"]
    caption = tn.attrs["Text"]
    if not content:
        raise ValueError("Button.Content requires nonempty text")
    box = ", ".join(map(str, button))
    area = ", ".join(map(str, surface))
    x, y, w, h = surface
    tx, ty, _, _ = text_box
    size = number(tn.attrs.get("FontSize", "16"), "FontSize", 1, 512)
    painters = {"Button": "PaintButton(canvas, paint, content, values, state)",
                "TextBlock": "PaintText(canvas, paint, caption)",
                "DrawingSurface": "PaintSurface(canvas, layer, paint, model)"}
    paint = []
    def paint_node(node):
        if node.attrs.get("IsVisible") == "false":
            return
        fill = node.attrs.get("Fill", node.attrs.get("Background"))
        if fill is not None and node.kind != "Button":
            bounds = ", ".join(map(str, node.bounds))
            draw_shape = "FillEllipse" if node.kind == "Ellipse" else "FillRectangle"
            paint.append(f"{draw_shape}(canvas, paint, {bounds}, {color(fill)})")
        if node.kind in painters:
            paint.append(painters[node.kind])
        for child in node.children:
            paint_node(child)
    paint_node(root)
    paint_body = "\n    ".join(paint)
    # The scalar presenter has the same rectangular, reverse-paint-order hit
    # targets as the live tree. Only the button and surface have built-in actions.
    hit_tests = []
    def add_hit(node):
        if node.attrs.get("IsVisible") == "false":
            return
        if node.kind != "Button" and node.attrs.get("IsEnabled") == "false":
            return
        for child in reversed(node.children):
            add_hit(child)
        bounds = ", ".join(map(str, node.bounds))
        target = {"Button": 1, "DrawingSurface": 2}.get(node.kind, 0)
        condition = "AcceptsInput(values) && " if node.kind == "Button" else ""
        hit_tests.append(f"if {condition}Contains({bounds}, x, y) {{ return {target} }}")
    add_hit(root)
    hit_body = "\n    ".join(hit_tests)
    code = f'''// Generated from XAML. Native callbacks are resolved by Raven.
import Neo.Skia.*
import Neo.UI.Input.*
import Neo.UI.PropertyValues.*
import Neo.UI.Skia.*

{face_function(bn)}

func ViewInitialValues() -> int {{ return {locals_} }}
func ViewInputTarget(values: int, x: int, y: int) -> int {{
    {hit_body}
    return 0
}}
func ViewPress(values: int, x: int, y: int) -> int {{
    return Press(values, ViewInputTarget(values, x, y) == 1)
}}
func ViewTrack(values: int, state: int, x: int, y: int) -> int {{
    return Track(values, state, ViewInputTarget(values, x, y) == 1)
}}
func ViewRelease(values: int, model: int, state: int, x: int, y: int) -> int {{
    if ClickOnRelease(values, state, ViewInputTarget(values, x, y) == 1) {{ return NativeClick(model) }}
    return model
}}
unsafe func CreateViewLayer(canvas: *unit) -> *unit {{ return CreateLayer(canvas, {w}, {h}) }}
unsafe func PaintButton(canvas: *unit, paint: *unit, content: *unit, values: int, state: int) -> unit {{
    if {str(button_visible).lower()} && EffectiveValue(values, VisibleKey()) {{
        let visual = CommonState({str(button_enabled).lower()} && EffectiveValue(values, EnabledKey()), state)
        PaintButtonFace(canvas, paint, content, visual,
            ButtonBackground(visual, {color(bn.attrs.get("Background", COLORS["Background"]))}),
            ButtonForeground(visual, {color(bn.attrs.get("Foreground", COLORS["Foreground"]))}), {box})
    }}
}}
unsafe func PaintText(canvas: *unit, paint: *unit, caption: *unit) -> unit {{
    if {str(text_visible).lower()} && EffectiveValue({text_values}, VisibleKey()) {{
        DrawTextBlock(canvas, paint, caption, {tx}, {ty}, {size}, {str(text_enabled).lower()} && EffectiveValue({text_values}, EnabledKey()))
    }}
}}
'''
    native_paint = f'''import Neo.UI.Skia.*
import Neo.Skia.*
import Neo.UI.PropertyValues.*

unsafe func PaintSurface(canvas: *unit, layer: *unit, paint: *unit, model: int) -> unit {{
    if {str(surface_visible).lower()} && EffectiveValue({surface_values}, VisibleKey()) {{
        let token = BeginDrawing(GetCanvas(layer), 0, 0, {w}, {h})
        NativeDraw(token, model, {w}, {h})
        EndDrawing(token)
        DrawLayer(canvas, layer, {area})
    }}
}}

unsafe func PaintView(canvas: *unit, layer: *unit, paint: *unit, model: int, content: *unit, caption: *unit, values: int, state: int) -> unit {{
    {paint_body}
}}
'''
    resources = ["#pragma once", f"enum {{ viewWidth = {int(root.attrs['Width'])}, viewHeight = {int(root.attrs['Height'])} }};",
                 f"enum {{ buttonLeft = {button[0]}, buttonTop = {button[1]} }};",
                 f"enum {{ surfaceLeft = {x}, surfaceTop = {y}, boardWidth = {w}, boardHeight = {h} }};",
                 f"enum {{ labelLeft = {tx}, labelTop = {ty}, labelWidth = {text_box[2]}, labelHeight = {text_box[3]} }};"]
    for symbol, text in [("viewContent", content), ("viewText", caption)]:
        data = ", ".join(str(byte) for byte in text.encode("utf-8") + bytes(1))
        resources.append(f"static unsigned char {symbol}[] = {{{data}}};")
    return code, native_paint, "\n".join(resources) + "\n", f'''{color_functions(bn)}
func WindowWidth() -> int {{ return {int(root.attrs["Width"])} }}
func WindowHeight() -> int {{ return {int(root.attrs["Height"])} }}
func SurfaceLeft() -> int {{ return {x} }}
func SurfaceTop() -> int {{ return {y} }}
func SurfaceWidth() -> int {{ return {w} }}
func SurfaceHeight() -> int {{ return {h} }}
'''


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("xaml", type=Path)
    parser.add_argument("--sdk", required=True, type=Path)
    parser.add_argument("--reader", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    try:
        root = read_controls(args.sdk, args.reader, args.xaml)
        bind_states(root, args.xaml.parent, lambda path: read_controls(args.sdk, args.reader, path))
        code, native_paint, header, geometry = generate(root)
        class_name = identifier(root.attrs.get("x:Class", ""))
        if args.xaml.stem != class_name:
            raise ValueError("x:Class must match the .xaml filename")
        merged = emit(root)
    except (ValueError, OSError) as exc:
        parser.exit(1, f"{args.xaml}: {exc}\n")
    args.output.mkdir(parents=True, exist_ok=True)
    leaves = arrange(root)
    bindings = {"pointerTree": pointer_tree(root), "class": class_name, "Click": leaves["Button"][0].attrs["Click"],
                "Draw": leaves["DrawingSurface"][0].attrs["Draw"],
                "TextBlock": leaves["TextBlock"][0].attrs["x:Name"]}
    (args.output / "bindings.json").write_text(json.dumps(bindings), encoding="utf-8")
    (args.output / (class_name + ".g.rvn")).write_text(merged, encoding="utf-8")
    (args.output / "Geometry.g.rvn").write_text(geometry, encoding="utf-8")
    (args.output / "View.g.rvn").write_text(code, encoding="utf-8")
    (args.output / "Paint.native.g.rvn").write_text(native_paint, encoding="utf-8")
    (args.output / "ViewContent.g.h").write_text(header, encoding="utf-8")


if __name__ == "__main__":
    main()
