"""XAML literals shared by layout and the managed/native projections."""
import re


def thickness(text):
    parts = [part.strip() for part in text.split(",")]
    if len(parts) not in (1, 2, 4) or any(
        not re.fullmatch(r"[0-9]+", part) or int(part) > 8192 for part in parts
    ):
        raise ValueError(f"invalid thickness {text!r}: expected 1, 2 or 4 integers in 0..8192")
    values = tuple(map(int, parts))
    return values * (4 // len(values))


def color(text):
    if not re.fullmatch(r"#(?:[0-9a-fA-F]{6}|[0-9a-fA-F]{8})", text):
        raise ValueError(f"invalid solid color {text!r}: expected #RRGGBB or #AARRGGBB")
    digits = text[1:]
    return "(uint)0x" + ("ff" if len(digits) == 6 else "") + digits.lower()
