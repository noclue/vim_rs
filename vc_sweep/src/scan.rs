//! Scan `Debug` output for undeclared fields and unknown enum values.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Finding {
    UnknownField { path: String, key: String },
    UnknownVariant { path: String, value: String },
}

pub fn scan(text: &str) -> Vec<Finding> {
    let mut scanner = Scanner {
        bytes: text.as_bytes(),
        i: 0,
        findings: Vec::new(),
        path: Vec::new(),
    };
    scanner.skip_ws();
    scanner.parse_value();
    scanner.findings
}

#[derive(Clone)]
enum PathSeg {
    Field(String),
    Index(usize),
    Key(String),
}

struct Scanner<'a> {
    bytes: &'a [u8],
    i: usize,
    findings: Vec<Finding>,
    path: Vec<PathSeg>,
}

impl Scanner<'_> {
    fn parse_value(&mut self) {
        self.skip_ws();
        if self.starts_with(b"None") && !self.ident_continues(4) {
            self.i += 4;
            return;
        }
        if self.starts_with(b"Some") && self.peek_after_ident(4) == Some(b'(') {
            self.i += 4;
            self.skip_ws();
            self.expect(b'(');
            self.parse_value();
            self.skip_ws();
            self.expect(b')');
            return;
        }
        if self.peek() == Some(b'"') {
            let _ = self.parse_string();
            return;
        }
        if self.peek() == Some(b'[') {
            self.parse_array();
            return;
        }
        if self.peek() == Some(b'{') {
            self.parse_map(false);
            return;
        }
        if self
            .peek()
            .is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
        {
            let ident = self.parse_ident();
            self.skip_ws();
            if ident == "Other_" && self.peek() == Some(b'(') {
                self.i += 1;
                self.skip_ws();
                let value = if self.peek() == Some(b'"') {
                    self.parse_string()
                } else {
                    String::new()
                };
                self.skip_ws();
                self.expect(b')');
                self.findings.push(Finding::UnknownVariant {
                    path: self.path_string(),
                    value,
                });
                return;
            }
            if self.peek() == Some(b'{') {
                self.parse_struct();
                return;
            }
            if self.peek() == Some(b'(') {
                self.i += 1;
                self.parse_tuple_fields();
                return;
            }
            return;
        }
        self.skip_atom();
    }

    fn parse_struct(&mut self) {
        self.expect(b'{');
        loop {
            self.skip_ws();
            if self.peek() == Some(b'}') {
                self.i += 1;
                return;
            }
            if self.peek() == Some(b'.') {
                self.skip_rest_of_struct();
                return;
            }
            let mut field = self.parse_ident();
            if let Some(stripped) = field.strip_prefix("r#") {
                field = stripped.to_string();
            }
            self.skip_ws();
            self.expect(b':');
            if field == "additional_properties_" {
                self.skip_ws();
                if self.peek() == Some(b'{') {
                    self.parse_map(true);
                } else {
                    self.parse_value();
                }
            } else {
                self.path.push(PathSeg::Field(field.clone()));
                self.parse_value();
                self.path.pop();
            }
            self.skip_ws();
            if self.peek() == Some(b',') {
                self.i += 1;
                continue;
            }
            if self.peek() == Some(b'}') {
                self.i += 1;
                return;
            }
            self.skip_until_struct_end();
            return;
        }
    }

    fn parse_array(&mut self) {
        self.expect(b'[');
        let mut index = 0;
        loop {
            self.skip_ws();
            if self.peek() == Some(b']') {
                self.i += 1;
                return;
            }
            self.path.push(PathSeg::Index(index));
            self.parse_value();
            self.path.pop();
            index += 1;
            self.skip_ws();
            if self.peek() == Some(b',') {
                self.i += 1;
                continue;
            }
            if self.peek() == Some(b']') {
                self.i += 1;
                return;
            }
            self.skip_until(b']');
            return;
        }
    }

    fn parse_map(&mut self, extras: bool) {
        self.expect(b'{');
        loop {
            self.skip_ws();
            if self.peek() == Some(b'}') {
                self.i += 1;
                return;
            }
            let key = if self.peek() == Some(b'"') {
                self.parse_string()
            } else {
                self.parse_ident()
            };
            self.skip_ws();
            self.expect(b':');
            if extras {
                if !key.is_empty() {
                    self.findings.push(Finding::UnknownField {
                        path: self.path_string(),
                        key: key.clone(),
                    });
                }
                self.skip_value();
            } else {
                self.path.push(PathSeg::Key(key));
                self.parse_value();
                self.path.pop();
            }
            self.skip_ws();
            if self.peek() == Some(b',') {
                self.i += 1;
                continue;
            }
            if self.peek() == Some(b'}') {
                self.i += 1;
                return;
            }
            self.skip_until(b'}');
            return;
        }
    }

    fn parse_tuple_fields(&mut self) {
        loop {
            self.skip_ws();
            if self.peek() == Some(b')') {
                self.i += 1;
                return;
            }
            self.parse_value();
            self.skip_ws();
            if self.peek() == Some(b',') {
                self.i += 1;
                continue;
            }
            if self.peek() == Some(b')') {
                self.i += 1;
                return;
            }
            self.skip_until(b')');
            return;
        }
    }

    fn skip_value(&mut self) {
        self.skip_ws();
        match self.peek() {
            Some(b'"') => {
                let _ = self.parse_string();
            }
            Some(b'[') => {
                self.i += 1;
                self.skip_until_balanced(b'[', b']');
            }
            Some(b'{') => {
                self.i += 1;
                self.skip_until_balanced(b'{', b'}');
            }
            Some(b'(') => {
                self.i += 1;
                self.skip_until_balanced(b'(', b')');
            }
            Some(b) if b.is_ascii_alphabetic() || b == b'_' => {
                let _ = self.parse_ident();
                self.skip_ws();
                if self.peek() == Some(b'{') {
                    self.i += 1;
                    self.skip_until_balanced(b'{', b'}');
                } else if self.peek() == Some(b'(') {
                    self.i += 1;
                    self.skip_until_balanced(b'(', b')');
                }
            }
            _ => self.skip_atom(),
        }
    }

    fn skip_atom(&mut self) {
        while let Some(b) = self.peek() {
            if b.is_ascii_whitespace() || matches!(b, b',' | b'}' | b']' | b')') {
                break;
            }
            self.i += 1;
        }
    }

    fn skip_until_balanced(&mut self, open: u8, close: u8) {
        let mut depth = 1;
        while let Some(b) = self.peek() {
            if b == b'"' {
                let _ = self.parse_string();
                continue;
            }
            self.i += 1;
            if b == open {
                depth += 1;
            } else if b == close {
                depth -= 1;
                if depth == 0 {
                    return;
                }
            }
        }
    }

    fn skip_until(&mut self, end: u8) {
        while let Some(b) = self.peek() {
            if b == b'"' {
                let _ = self.parse_string();
                continue;
            }
            self.i += 1;
            if b == end {
                return;
            }
        }
    }

    fn skip_rest_of_struct(&mut self) {
        self.skip_until(b'}');
    }

    fn skip_until_struct_end(&mut self) {
        self.skip_until(b'}');
    }

    fn parse_string(&mut self) -> String {
        self.expect(b'"');
        let mut out = String::new();
        while let Some(b) = self.peek() {
            self.i += 1;
            match b {
                b'"' => return out,
                b'\\' => {
                    if let Some(esc) = self.peek() {
                        self.i += 1;
                        out.push(match esc {
                            b'n' => '\n',
                            b'r' => '\r',
                            b't' => '\t',
                            other => other as char,
                        });
                    }
                }
                other => out.push(other as char),
            }
        }
        out
    }

    fn parse_ident(&mut self) -> String {
        let start = self.i;
        if self.starts_with(b"r#") {
            self.i += 2;
        }
        while self
            .peek()
            .is_some_and(|b| b.is_ascii_alphanumeric() || b == b'_')
        {
            self.i += 1;
        }
        String::from_utf8_lossy(&self.bytes[start..self.i]).into_owned()
    }

    fn path_string(&self) -> String {
        let mut out = String::new();
        for seg in &self.path {
            match seg {
                PathSeg::Field(name) => {
                    if !out.is_empty() {
                        out.push('.');
                    }
                    out.push_str(name);
                }
                PathSeg::Index(index) => out.push_str(&format!("[{index}]")),
                PathSeg::Key(key) => out.push_str(&format!("[{key:?}]")),
            }
        }
        out
    }

    fn skip_ws(&mut self) {
        while self.peek().is_some_and(|b| b.is_ascii_whitespace()) {
            self.i += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.i).copied()
    }

    fn starts_with(&self, text: &[u8]) -> bool {
        self.bytes[self.i..].starts_with(text)
    }

    fn ident_continues(&self, len: usize) -> bool {
        self.bytes
            .get(self.i + len)
            .is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_')
    }

    fn peek_after_ident(&self, len: usize) -> Option<u8> {
        let mut i = self.i + len;
        while self.bytes.get(i).is_some_and(|b| b.is_ascii_whitespace()) {
            i += 1;
        }
        self.bytes.get(i).copied()
    }

    fn expect(&mut self, want: u8) {
        if self.peek() == Some(want) {
            self.i += 1;
        }
    }
}
