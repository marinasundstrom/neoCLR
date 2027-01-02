"""Compare deterministic result lines while keeping raw timings in validation evidence."""
import re


def result_lines(output):
    pattern = r"(?m)^Finished in: [0-9]+\.[0-9]{3} s\r?\n\Z"
    if isinstance(output, bytes):
        return re.sub(pattern.encode("ascii"), b"", output)
    return re.sub(pattern, "", output)
