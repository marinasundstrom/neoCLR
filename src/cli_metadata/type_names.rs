//! Bounded CLI serialized type-name syntax. Resolution is deliberately separate:
//! assembly text names a metadata scope, never a host type to load.
use super::{Fault, invalid};

#[derive(Debug, PartialEq, Eq, serde::Deserialize)]
pub(super) struct SerializedTypeName {
    /// Escaped nominal definition name, including nesting and generic arity.
    pub name: String,
    pub arguments: Vec<Self>,
    pub vectors: usize,
    pub assembly: Option<String>,
}

impl SerializedTypeName {
    pub fn parse(input: &str) -> Result<Self, Fault> {
        if input.len() > 65536 || input.chars().any(char::is_control) {
            return Err(invalid(
                "serialized type name exceeds limits or contains control characters",
            ));
        }
        let mut parser = Parser {
            input,
            offset: 0,
            nodes: 0,
        };
        let value = parser.ty(true, 0)?;
        if parser.offset != input.len() {
            return Err(invalid("trailing serialized type name data"));
        }
        Ok(value)
    }

    /// Canonical bracketed generic arguments preserve each argument's own scope.
    #[cfg(test)]
    pub fn encode(&self) -> String {
        let mut result = self.name.clone();
        if !self.arguments.is_empty() {
            result.push('[');
            for (index, argument) in self.arguments.iter().enumerate() {
                if index != 0 {
                    result.push(',');
                }
                result.push('[');
                result.push_str(&argument.encode());
                result.push(']');
            }
            result.push(']');
        }
        for _ in 0..self.vectors {
            result.push_str("[]");
        }
        if let Some(assembly) = &self.assembly {
            result.push_str(", ");
            result.push_str(assembly);
        }
        result
    }
}

struct Parser<'a> {
    input: &'a str,
    offset: usize,
    nodes: usize,
}
impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.input.as_bytes().get(self.offset).copied()
    }
    fn take(&mut self, expected: u8) -> Result<(), Fault> {
        if self.peek() != Some(expected) {
            return Err(invalid("invalid serialized type name delimiter"));
        }
        self.offset += 1;
        Ok(())
    }
    fn ty(&mut self, qualified: bool, depth: usize) -> Result<SerializedTypeName, Fault> {
        self.nodes += 1;
        if depth >= 16 || self.nodes > 256 {
            return Err(invalid("serialized type name nesting/node limit"));
        }
        while self.peek() == Some(b' ') {
            self.offset += 1;
        }
        let start = self.offset;
        let mut component_start = start;
        while let Some(byte) = self.peek() {
            match byte {
                b'\\' => {
                    self.offset += 1;
                    if !matches!(
                        self.peek(),
                        Some(b'\\' | b'+' | b',' | b'[' | b']' | b'*' | b'&')
                    ) {
                        return Err(invalid("invalid serialized type name escape"));
                    }
                    self.offset += 1;
                }
                b'+' => {
                    if self.offset == component_start {
                        return Err(invalid("empty nested type name"));
                    }
                    self.offset += 1;
                    component_start = self.offset;
                }
                b'[' | b']' | b',' | b'*' | b'&' => break,
                _ => self.offset += 1,
            }
        }
        let name = &self.input[start..self.offset];
        if name.is_empty() || name.trim() != name || self.offset == component_start {
            return Err(invalid("invalid serialized nominal name"));
        }
        let mut result = SerializedTypeName {
            name: name.into(),
            arguments: vec![],
            vectors: 0,
            assembly: None,
        };
        if self.peek() == Some(b'[') && self.input.as_bytes().get(self.offset + 1) != Some(&b']') {
            self.offset += 1;
            loop {
                let bracketed = self.peek() == Some(b'[');
                if bracketed {
                    self.offset += 1;
                }
                result.arguments.push(self.ty(bracketed, depth + 1)?);
                if bracketed {
                    self.take(b']')?;
                }
                if self.peek() != Some(b',') {
                    break;
                }
                self.offset += 1;
            }
            self.take(b']')?;
        }
        while self.peek() == Some(b'[') {
            self.offset += 1;
            self.take(b']')?;
            result.vectors += 1;
            self.nodes += 1;
            if self.nodes > 256 || result.vectors + depth >= 16 {
                return Err(invalid("serialized vector nesting limit"));
            }
        }
        if qualified && self.peek() == Some(b',') {
            self.offset += 1;
            let start = self.offset;
            while let Some(byte) = self.peek() {
                if byte == b']' {
                    break;
                }
                if byte == b'[' || byte == b'\\' {
                    return Err(invalid("unsupported assembly scope escaping"));
                }
                self.offset += 1;
            }
            let assembly = self.input[start..self.offset].trim();
            if assembly.is_empty() {
                return Err(invalid("empty serialized type assembly scope"));
            }
            result.assembly = Some(assembly.into());
        }
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(serde::Deserialize)]
    struct Case {
        input: String,
        expected: SerializedTypeName,
    }

    #[test]
    fn matches_dotnet_type_name_projection() {
        let cases: Vec<Case> = serde_json::from_str(include_str!(
            "../../tests/fixtures/cli-type-names/dotnet.json"
        ))
        .unwrap();
        for case in cases {
            let parsed = SerializedTypeName::parse(&case.input).unwrap();
            assert_eq!(parsed, case.expected, "{}", case.input);
            assert_eq!(SerializedTypeName::parse(&parsed.encode()).unwrap(), parsed);
        }
    }

    #[test]
    fn rejects_invalid_or_outside_profile_names() {
        for value in [
            "",
            "X,",
            "X[",
            "X[[Y]",
            "X[Y,]",
            "X\\",
            "X\\q",
            "X&",
            "X*",
            "X[,]",
            "X[*]",
            "+X",
            "X+",
            "X++Y",
            "X\0",
            "X[]garbage",
        ] {
            assert!(SerializedTypeName::parse(value).is_err(), "{value}");
        }
        assert!(SerializedTypeName::parse(&"X".repeat(65537)).is_err());
        assert!(SerializedTypeName::parse(&format!("X{}", "[]".repeat(16))).is_err());
        assert!(
            SerializedTypeName::parse(&format!("G`256[{}]", vec!["X"; 256].join(","))).is_err()
        );
        let mut nested = "X".to_owned();
        for _ in 0..16 {
            nested = format!("G`1[[{nested}]]");
        }
        assert!(SerializedTypeName::parse(&nested).is_err());
    }
}
