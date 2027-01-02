"""Arrange a fixed logical design in integer coordinates before scalar AOT."""
from dataclasses import dataclass, field
import re
from appearance import thickness
from partial import POINTER_EVENTS


@dataclass
class Node:
    kind: str
    attrs: dict
    values: int
    children: list = field(default_factory=list)
    bounds: tuple = ()
    button_index: int = 0
    visual: object = None
    states: dict = field(default_factory=dict)


def number(value, name, minimum=0, maximum=8192):
    if not re.fullmatch(r"-?[0-9]+", value) or not minimum <= int(value) <= maximum:
        raise ValueError(f"{name} must be an integer in {minimum}..{maximum}")
    return int(value)


def tracks(definitions, extent, spacing):
    specs = definitions.split(",")
    available = extent - spacing * (len(specs) - 1)
    sizes, weights = [], []
    for spec in map(str.strip, specs):
        star = spec.endswith("*")
        sizes.append(0 if star else number(spec, "track size"))
        weights.append(number(spec[:-1] or "1", "star weight", 1) if star else 0)
    remaining = available - sum(sizes)
    if remaining < 0:
        raise ValueError("fixed tracks and spacing exceed grid bounds")
    # Cumulative integer division assigns each leftover pixel exactly once.
    weight = sum(weights)
    used = 0
    for i, part in enumerate(weights):
        if part:
            sizes[i] = remaining * (used + part) // weight - remaining * used // weight
            used += part
    return sizes


def cell(sizes, spacing, start, span):
    if start + span > len(sizes):
        raise ValueError("grid child lies outside its track definitions")
    return sum(sizes[:start]) + start * spacing, sum(sizes[start:start + span]) + (span - 1) * spacing


def arrange(root):
    schema = {"Window": {"Title", "x:Class"}, "Grid": {"Rows", "Columns", "RowSpacing", "ColumnSpacing"},
              "StackPanel": {"Orientation", "Spacing"}, "Canvas": set(),
              "Button": {"Click", "Content", "Background", "Foreground", "VisualStates", "Visual", "Style"}, "TextBlock": {"FontSize", "Text"}, "Rectangle": {"Fill"}, "Ellipse": {"Fill"}, "DrawingSurface": {"Draw"}}
    leaves = {}
    if root.kind != "Window" or not root.attrs.get("Title"):
        raise ValueError("a titled Window is required")

    def visit(node, box, parent, enabled, visible):
        x, y, w, h = box
        a = node.attrs
        if node.kind not in schema:
            raise ValueError(f"unexpected control {node.kind}")
        allowed = {"x:Name", "Width", "Height", "IsEnabled", "IsVisible"} | schema[node.kind]
        allowed.update(POINTER_EVENTS)
        if node.kind in ("Window", "Canvas", "Grid", "StackPanel"):
            allowed.update(("Padding", "Background"))
        if parent is not None:
            allowed.add("Margin")
        if parent in ("Window", "Canvas"):
            allowed.update(("Left", "Top"))
        if parent == "Grid":
            allowed.update(("Grid.Row", "Grid.Column", "Grid.RowSpan", "Grid.ColumnSpan"))
        unknown = a.keys() - allowed
        if unknown:
            raise ValueError(f"{node.kind}: unknown properties {sorted(unknown)}")
        left, top, right, bottom = thickness(a.get("Margin", "0"))
        x, y = x + left, y + top
        available_w, available_h = w - left - right, h - top - bottom
        w, h = available_w, available_h
        w = number(a.get("Width", str(w)), "Width", 1)
        h = number(a.get("Height", str(h)), "Height", 1)
        if w > available_w or h > available_h:
            raise ValueError(f"{node.kind} exceeds its allocated cell")
        node.bounds = (x, y, w, h)
        inherited = enabled, visible
        enabled = enabled and a.get("IsEnabled") != "false"
        visible = visible and a.get("IsVisible") != "false"
        if node.kind in ("Button", "DrawingSurface", "TextBlock"):
            if node.kind == "Button":
                buttons = leaves.setdefault("buttons", [])
                node.button_index = len(buttons)
                buttons.append((node, node.bounds, *inherited))
                return
            if node.kind in leaves:
                raise ValueError("sample native view supports one " + node.kind)
            leaves[node.kind] = (node, (x, y, w, h), *inherited)
            return
        if node.kind in ("Rectangle", "Ellipse"):
            return
        left, top, right, bottom = thickness(a.get("Padding", "0"))
        x, y, w, h = x + left, y + top, w - left - right, h - top - bottom
        if min(w, h) <= 0:
            raise ValueError("container padding leaves no content area")
        if node.kind == "Grid":
            rs = number(a.get("RowSpacing", "0"), "RowSpacing")
            cs = number(a.get("ColumnSpacing", "0"), "ColumnSpacing")
            rows = tracks(a.get("Rows", "*"), h, rs)
            cols = tracks(a.get("Columns", "*"), w, cs)
        elif node.kind == "StackPanel":
            orientation = a.get("Orientation", "Vertical")
            if orientation not in ("Vertical", "Horizontal"):
                raise ValueError("StackPanel.Orientation must be Vertical or Horizontal")
            vertical = orientation == "Vertical"
            spacing = number(a.get("Spacing", "0"), "Spacing")
            offset = 0
        for child in node.children:
            ca = child.attrs
            if node.kind == "Grid":
                dx, cw = cell(cols, cs, number(ca.get("Grid.Column", "0"), "column"), number(ca.get("Grid.ColumnSpan", "1"), "column span", 1))
                dy, ch = cell(rows, rs, number(ca.get("Grid.Row", "0"), "row"), number(ca.get("Grid.RowSpan", "1"), "row span", 1))
                bounds = (x + dx, y + dy, cw, ch)
            elif node.kind == "StackPanel":
                axis = "Height" if vertical else "Width"
                if axis not in ca:
                    raise ValueError(f"StackPanel child {child.kind} requires {axis}")
                length = number(ca[axis], axis, 1)
                ml, mt, mr, mb = thickness(ca.get("Margin", "0"))
                length += mt + mb if vertical else ml + mr
                if offset + length > (h if vertical else w):
                    raise ValueError("StackPanel children exceed its bounds")
                bounds = (x, y + offset, w, length) if vertical else (x + offset, y, length, h)
                offset += length + spacing
            else:
                dx = number(ca.get("Left", "0"), "Left")
                dy = number(ca.get("Top", "0"), "Top")
                bounds = (x + dx, y + dy, w - dx, h - dy)
            visit(child, bounds, node.kind, enabled, visible)
    if "Width" not in root.attrs or "Height" not in root.attrs:
        raise ValueError("Window requires Width and Height")
    visit(root, (0, 0, number(root.attrs["Width"], "Width", 1), number(root.attrs["Height"], "Height", 1)), None, True, True)
    if leaves.keys() != {"buttons", "TextBlock", "DrawingSurface"}:
        raise ValueError("sample view requires a Button, TextBlock and DrawingSurface")
    return leaves
