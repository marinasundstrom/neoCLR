pub fn cases() -> Vec<(&'static str, &'static str, i32)> {
    vec![
        (
            "comparison result is I4",
            ".module B\n.entry Main\n.function Main() -> Int32\nldc.bool true\nldc.i4 1\nceq\nldc.i4 41\nadd\nret\n.end",
            42,
        ),
        (
            "Boolean is an integer operand",
            ".module B\n.entry Main\n.function Main() -> Int32\nldc.bool true\nldc.i4 2\nor\nret\n.end",
            3,
        ),
        (
            "local truncates and zero extends",
            ".module B\n.entry Main\n.function Main() -> Int32\n.local Boolean value\nldc.i4 258\nstloc value\nldloc value\nret\n.end",
            2,
        ),
        (
            "local truncation can become zero",
            ".module B\n.entry Main\n.function Main() -> Int32\n.local Boolean value\nldc.i4 256\nstloc value\nldloc value\nret\n.end",
            0,
        ),
        (
            "negative byte zero extends",
            ".module B\n.entry Main\n.function Main() -> Int32\n.local Boolean value\nldc.i4 -1\nstloc value\nldloc value\nret\n.end",
            255,
        ),
        (
            "argument and return retain raw byte",
            ".module B\n.entry Main\n.function Echo(Boolean value) -> Boolean\nldarg value\nret\n.end\n.function Main() -> Int32\nldc.i4 258\ncall Echo(Boolean)\nret\n.end",
            2,
        ),
        (
            "noninlined call retains Boolean storage",
            ".module B\n.entry Main\n.function Echo(Boolean value) -> Boolean\n.methodimpl NoInlining\nldarg value\nret\n.end\n.function Main() -> Int32\nldc.i4 258\ncall Echo(Boolean)\nret\n.end",
            2,
        ),
        (
            "return truncates raw I4",
            ".module B\n.entry Main\n.function Get() -> Boolean\nldc.i4 258\nret\n.end\n.function Main() -> Int32\ncall Get()\nret\n.end",
            2,
        ),
        (
            "Boolean identity survives erasure",
            ".module B\n.entry Main\n.function Main() -> Int32\nldc.i4 258\nvalue.pack Boolean\nvalue.unpack Boolean\nret\n.end",
            2,
        ),
        (
            "Boolean record field truncates",
            ".module B\n.entry Main\n.type Cell\n.field flag Boolean\n.end\n.function Main() -> Int32\nldc.i4 258\nnewobj Cell\nldfld 0\nret\n.end",
            2,
        ),
        (
            "Boolean managed reference retains byte",
            ".module B\n.entry Main\n.function Main() -> Int32\n.local Boolean value\n.local Value profile\nldloca value\nldc.i4 258\nstobj Boolean\nldloca value\nldobj Boolean\nret\n.end",
            2,
        ),
        (
            "Boolean bitwise complement uses I4",
            ".module B\n.entry Main\n.function Main() -> Int32\nldc.bool true\nnot\nret\n.end",
            -2,
        ),
        (
            "Boolean and Int32 join as one stack category",
            ".module B\n.entry Main\n.function Main() -> Int32\nldc.bool true\nbrtrue yes\nldc.i4 2\nbr join\nyes:\nldc.bool true\njoin:\nldc.i4 41\nadd\nret\n.end",
            42,
        ),
        (
            "branch tests nonzero rather than one",
            ".module B\n.entry Main\n.function Main() -> Int32\nldc.i4 2\nbrtrue yes\nldc.i4 0\nret\nyes:\nldc.i4 42\nret\n.end",
            42,
        ),
    ]
}
