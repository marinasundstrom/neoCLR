"""Describe pointer bindings and the fixed control tree for the scalar presenter."""
from partial import POINTER_EVENTS, identifier


def pointer_tree(root):
    nodes = []

    def visit(node, parent):
        index = len(nodes)
        primary = node.kind == "Button" and node.button_index == 0
        enabled = primary or node.attrs.get("IsEnabled") != "false"
        nodes.append({
            "parent": parent,
            "bounds": node.bounds,
            "interactive": node.attrs.get("IsVisible") != "false" and enabled,
            "button": primary,
            "handlers": [identifier(node.attrs[event]) if event in node.attrs else None for event in POINTER_EVENTS],
        })
        for child in node.children:
            visit(child, index)

    visit(root, -1)
    return nodes


def emit_tree(nodes, handlers):
    lines = ["static constexpr PointerNode pointerNodes[] = {"]
    for node in nodes:
        # The button's current enabled value comes from its live property store.
        fields = [str(n) for n in [node["parent"], *node["bounds"]]]
        fields += [str(node[key]).lower() for key in ("interactive", "button")]
        callbacks = [handlers.get(name, "nullptr") for name in node["handlers"]]
        lines.append("    {" + ", ".join(fields) + ", {" + ", ".join(callbacks) + "}},")
    return "\n".join([*lines, "};", ""])
