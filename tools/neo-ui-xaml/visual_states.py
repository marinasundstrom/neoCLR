"""Compile a Button visual and CommonStates setters for both presenters."""
from appearance import color
from layout import number

GROUPS = "VisualStateManager.VisualStateGroups"
STATES = ("Normal", "Pressed", "PointerOver", "Disabled")
COLORS = {"Background": "#24354A", "Foreground": "#F9D6AD"}


def parse_groups(root):
    if root.kind != GROUPS or root.attrs or len(root.children) != 1:
        raise ValueError("expected one CommonStates group in " + GROUPS)
    group, = root.children
    if group.kind != "VisualStateGroup" or group.attrs != {"x:Name": "CommonStates"}:
        raise ValueError("Button requires a VisualStateGroup named CommonStates")
    states = {}
    for state in group.children:
        name = state.attrs.get("x:Name")
        if state.kind != "VisualState" or set(state.attrs) != {"x:Name"} or name not in STATES or name in states:
            raise ValueError(f"unknown or duplicate button state {name!r}")
        setters = states[name] = {}
        for setter in state.children:
            prop = setter.attrs.get("Property")
            target = setter.attrs.get("TargetName")
            keys = {"Property", "Value"}
            if target is not None:
                keys.add("TargetName")
            key = (target, prop) if target is not None else prop
            supported = prop == "Top" if target is not None else prop in COLORS
            if (setter.kind != "Setter" or set(setter.attrs) != keys or setter.children
                    or not supported or key in setters):
                raise ValueError(f"{name}: invalid or duplicate setter {prop!r}")
            setters[key] = str(number(setter.attrs["Value"], "Top")) if target is not None else color(setter.attrs["Value"])
    return states


def bind_states(node, directory, read, styles=None):
    if styles is None:
        styles = {}
    if node.kind == "Button":
        if "Style" in node.attrs:
            path = (directory / node.attrs["Style"]).resolve()
            if path.parent != directory.resolve() or path.suffix != ".xaml":
                raise ValueError("Style requires a sibling XAML file")
            if node.children or "VisualStates" in node.attrs or "Visual" in node.attrs:
                raise ValueError("a styled button gets its visual and state group from the style")
            if path not in styles:
                style = read(path)
                if (style.kind != "Style" or style.attrs.get("TargetType") != "Button"
                        or style.attrs.keys() - {"TargetType", "Visual"} or len(style.children) != 1):
                    raise ValueError("expected a Button Style with one visual state group collection")
                states = parse_groups(style.children[0])
                visual = None
                if "Visual" in style.attrs:
                    face = (directory / style.attrs["Visual"]).resolve()
                    if face.parent != directory.resolve():
                        raise ValueError("Visual requires a sibling XAML file")
                    visual = read(face)
                styles[path] = states, visual
            node.states, node.visual = styles[path]
            return
        source = node.attrs.get("VisualStates")
        if source is not None:
            if node.children or not source or (directory / source).resolve().parent != directory.resolve():
                raise ValueError("VisualStates requires a sibling XAML file or one inline group")
            node.states = parse_groups(read(directory / source))
        elif node.children:
            if len(node.children) != 1:
                raise ValueError("Button accepts one inline visual state group collection")
            node.states = parse_groups(node.children[0])
            node.children.clear()
        if "Visual" in node.attrs:
            visual = directory / node.attrs["Visual"]
            if visual.resolve().parent != directory.resolve():
                raise ValueError("Visual requires a sibling XAML file")
            node.visual = read(visual)
        return
    for child in node.children:
        bind_states(child, directory, read, styles)


def color_functions(button, prefix=""):
    lines = []
    for prop in COLORS:
        lines.append(f"func {prefix}Button{prop}(state: int, baseColor: uint) -> uint {{")
        for index, name in enumerate(STATES):
            value = button.states.get(name, {}).get(prop)
            if value is not None:
                lines.append(f"    if state == {index} {{ return {value} }}")
        lines.extend(["    return baseColor", "}"])
    return "\n".join(lines)


def owner_binding(prop):
    return "{Binding " + prop + ", RelativeSource={RelativeSource AncestorType=Button}}"


def face_function(button, prefix=""):
    signature = (f"unsafe func {prefix}PaintButtonFace(canvas: *unit, paint: *unit, content: *unit, visual: int, "
                 "background: uint, foreground: uint, left: int, top: int, width: int, height: int) -> unit {")
    if button.visual is None:
        if any(isinstance(key, tuple) for setters in button.states.values() for key in setters):
            raise ValueError("a named setter requires a button visual")
        return signature + "\n    DrawButton(canvas, paint, content, visual == 1, background, foreground, left, top, width, height)\n}"
    root = button.visual
    if root.kind != "Canvas" or root.attrs or not root.children:
        raise ValueError("Button.Visual expects a Canvas containing drawing elements")
    names = set()
    lines = [signature]
    for index, part in enumerate(root.children):
        attrs = part.attrs
        allowed = {"x:Name", "Left", "Top"}
        if part.kind in ("Rectangle", "Ellipse"):
            allowed.update(("Width", "Height", "Fill"))
            if part.kind == "Rectangle":
                allowed.add("CornerRadius")
        elif part.kind == "TextBlock":
            allowed.update(("Text", "FontSize", "Foreground"))
        else:
            raise ValueError(f"unsupported button visual element {part.kind}")
        if part.children or attrs.keys() - allowed:
            raise ValueError(f"unsupported content on {part.kind} in Button.Visual")
        name = attrs.get("x:Name")
        if name is not None:
            if not name or name in names:
                raise ValueError(f"duplicate or empty button visual name {name!r}")
            names.add(name)
        x = f"left + {number(attrs.get('Left', '0'), 'Left')}"
        y = f"top + {number(attrs.get('Top', '0'), 'Top')}"
        positions = [(i, button.states.get(state, {}).get((name, "Top"))) for i, state in enumerate(STATES)]
        if any(value is not None for _, value in positions):
            lines.append(f"    var y{index} = {y}")
            for state, value in positions:
                if value is not None:
                    lines.append(f"    if visual == {state} {{ y{index} = top + {value} }}")
            y = f"y{index}"
        fill = attrs.get("Foreground", owner_binding("Foreground")) if part.kind == "TextBlock" else attrs.get("Fill", "#00000000")
        bindings = {owner_binding(prop): prop.lower() for prop in COLORS}
        ink = bindings[fill] if fill in bindings else color(fill)
        if part.kind == "TextBlock":
            if attrs.get("Text") != owner_binding("Content"):
                raise ValueError("button visual TextBlock.Text must bind to Button.Content")
            size = number(attrs.get("FontSize", "16"), "FontSize", 1, 512)
            lines.extend([f"    SetColor(paint, {ink})", f"    DrawText(canvas, content, {x}, {y} + {size}, {size}, paint)"])
        else:
            w = number(attrs.get("Width", ""), "Width", 1)
            h = number(attrs.get("Height", ""), "Height", 1)
            if part.kind == "Ellipse":
                lines.append(f"    FillEllipse(canvas, paint, {x}, {y}, {w}, {h}, {ink})")
            else:
                radius = number(attrs.get("CornerRadius", "0"), "CornerRadius")
                lines.extend([f"    SetColor(paint, {ink})",
                              f"    DrawRoundRect(canvas, {x}, {y}, {w}, {h}, {radius}, paint)"])
    for setters in button.states.values():
        for key in setters:
            if isinstance(key, tuple) and key[0] not in names:
                raise ValueError(f"unknown button visual setter target {key[0]!r}")
    return "\n".join([*lines, "}"])
