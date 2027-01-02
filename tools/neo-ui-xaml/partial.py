"""Generate the Raven half of an x:Class and its build-time object tree."""
from appearance import color, thickness
import json
import re


POINTER_EVENTS = ("PointerPressed", "PointerMoved", "PointerReleased")


def identifier(value):
    if not re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]*", value):
        raise ValueError(f"invalid Raven identifier: {value!r}")
    return value


def literal(text):
    return json.dumps(text, ensure_ascii=False).replace("$", r"\u0024")


def emit(root):
    name = identifier(root.attrs.get("x:Class", ""))
    fields, body, names = [], [], set()
    index = 0
    buttons = []
    draw = None

    def add(node, parent):
        nonlocal index, draw
        a = node.attrs
        if parent is None:
            var = "self"
            body.append(f"Title = {literal(a['Title'])}")
        else:
            index += 1
            var = f"element{index}"
            arg = literal(a["Content"]) if node.kind == "Button" else literal(a["Text"]) if node.kind == "TextBlock" else ""
            if node.kind == "Button":
                body.append(f"let {var} = {name}ClickButton{node.button_index or ''}(self, {arg})")
            elif node.kind == "DrawingSurface":
                body.append(f"let {var} = {name}Surface(self)")
            elif node.kind == "TextBlock" and "x:Name" in a:
                body.append(f"let {var} = {identifier(a['x:Name'])}")
            else:
                body.append(f"let {var} = {node.kind}({arg})")
            body.append(f"{parent}.Add({var})")
        for prop in ("Margin", "Padding"):
            if prop in a:
                sides = ", ".join(map(str, thickness(a[prop])))
                body.append(f"{var}.{prop} = Thickness({sides})")
        for prop in ("Fill", "Background", "Foreground"):
            if prop in a:
                body.append(f"{var}.{prop} = Color({color(a[prop])})")
        for event in POINTER_EVENTS:
            if event in a:
                body.append(f"{var}.{event} = self.{identifier(a[event])}")
        for prop, val in zip(("Left", "Top", "Width", "Height"), node.bounds):
            body.append(f"{var}.{prop} = {val}")
        if node.kind == "TextBlock":
            body.append(f"{var}.FontSize = {int(a.get('FontSize', '16'))}")
        for prop in ("IsEnabled", "IsVisible"):
            if prop in a:
                body.append(f"{var}.SetValue(Control.{prop}Property, {a[prop]})")
        if "x:Name" in a:
            member = identifier(a["x:Name"])
            if member in names:
                raise ValueError(f"duplicate x:Name: {member}")
            names.add(member)
            if node.kind == "TextBlock":
                fields.append(f"    val {member}: TextBlock = TextBlock({literal(a['Text'])})")
            else:
                fields.append(f"    private var named{member}: {node.kind}?\n"
                              f"    val {member}: {node.kind}? => named{member}")
                body.append(f"named{member} = {var}")
        if node.kind == "Button":
            buttons.append(node)

        if node.kind == "DrawingSurface":
            draw = identifier(a["Draw"])

        for child in node.children:
            add(child, var)

    add(root, None)
    lines = ["// Generated from XAML. Edit the markup or the authored partial.",
             "import Neo.UI.*", "", f"public partial class {name} {{", *fields,
             "    private func InitializeComponent() {"]
    lines.extend("        " + statement for statement in body)
    lines.extend(["    }", "    internal var RenderModel: int = 0", "}", ""])
    lines.extend([f"internal class {name}Surface : DrawingSurface {{", f"    private val owner: {name}",
                  f"    init(window: {name}): base() {{ owner = window }}",
                  "    override func Render(context: DrawingContext) {",
                  f"        owner.{draw}(context, owner.RenderModel, Width, Height)", "    }", "}", ""])
    for button in buttons:
        click = identifier(button.attrs["Click"])
        suffix = button.button_index or ""
        prefix = button_painter_prefix(button, buttons)
        lines.extend([f"internal class {name}ClickButton{suffix} : Button {{", f"    private val owner: {name}",
                  f"    init(window: {name}, text: string): base(text) {{ owner = window }}",
                  f"    override func ResolveBackground(state: ButtonVisualState, baseColor: uint) -> uint => {prefix}ButtonBackground((int)state, baseColor)",
                  f"    override func ResolveForeground(state: ButtonVisualState, baseColor: uint) -> uint => {prefix}ButtonForeground((int)state, baseColor)",
                  f"    override func InvokeClick(model: int) -> int => owner.{click}(model)", "}", ""])
    return "\n".join(lines)


def button_painter_prefix(button, buttons):
    for other in buttons:
        if other.states == button.states and other.visual == button.visual:
            return f"Style{other.button_index}" if other.button_index else ""
    raise ValueError("missing button painter")
