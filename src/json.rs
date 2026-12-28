// A small reader of JSON, so that the library needs no other.
#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    List(Vec<Json>),
    Map(Vec<(String, Json)>),
}

pub fn parse(text: &str) -> Result<Json, String> {
    let mut r = Reader { b: text.as_bytes(), at: 0 };
    let v = r.value(0)?;
    r.space();
    if r.at < r.b.len() { r.wrong("more after the end") } else { Ok(v) }
}

/// A text as JSON writes it, with its quotes.
pub fn quoted(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            c if (c as u32) < 32 => out += &format!("\\u{:04x}", c as u32),
            c => out.push(c),
        }
    }
    out + "\""
}

struct Reader<'a> {
    b: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn wrong<T>(&self, what: &str) -> Result<T, String> {
        let line = 1 + self.b[..self.at.min(self.b.len())].iter().filter(|c| **c == b'\n').count();
        Err(format!("the JSON is broken in line {line}: {what}"))
    }

    fn space(&mut self) {
        while self.b.get(self.at).is_some_and(|c| c.is_ascii_whitespace()) {
            self.at += 1;
        }
    }

    fn eat(&mut self, c: u8) -> bool {
        self.space();
        let yes = self.b.get(self.at) == Some(&c);
        self.at += yes as usize;
        yes
    }

    fn value(&mut self, deep: usize) -> Result<Json, String> {
        self.space();
        if deep > 50 {
            return self.wrong("too deep");
        }
        for (word, v) in [("null", Json::Null), ("true", Json::Bool(true)), ("false", Json::Bool(false))] {
            if self.b[self.at..].starts_with(word.as_bytes()) {
                self.at += word.len();
                return Ok(v);
            }
        }
        match self.b.get(self.at) {
            Some(b'"') => Ok(Json::Str(self.text()?)),
            Some(b'[') => {
                self.at += 1;
                let mut all = Vec::new();
                if self.eat(b']') {
                    return Ok(Json::List(all));
                }
                loop {
                    all.push(self.value(deep + 1)?);
                    if self.eat(b']') {
                        return Ok(Json::List(all));
                    }
                    if !self.eat(b',') {
                        return self.wrong("a , or ] is missing");
                    }
                }
            }
            Some(b'{') => {
                self.at += 1;
                let mut all = Vec::new();
                if self.eat(b'}') {
                    return Ok(Json::Map(all));
                }
                loop {
                    self.space();
                    if self.b.get(self.at) != Some(&b'"') {
                        return self.wrong("a name in quotes is missing");
                    }
                    let name = self.text()?;
                    if !self.eat(b':') {
                        return self.wrong("a : is missing");
                    }
                    all.push((name, self.value(deep + 1)?));
                    if self.eat(b'}') {
                        return Ok(Json::Map(all));
                    }
                    if !self.eat(b',') {
                        return self.wrong("a , or } is missing");
                    }
                }
            }
            Some(b'-' | b'0'..=b'9') => {
                let from = self.at;
                while self.b.get(self.at).is_some_and(|c| matches!(c, b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9')) {
                    self.at += 1;
                }
                let n = std::str::from_utf8(&self.b[from..self.at]).ok().and_then(|s| s.parse::<f64>().ok()).filter(|n| n.is_finite());
                n.map_or_else(|| self.wrong("not a number"), |n| Ok(Json::Num(n)))
            }
            None => self.wrong("it ends too early"),
            _ => self.wrong("not a value"),
        }
    }

    fn text(&mut self) -> Result<String, String> {
        self.at += 1;
        let mut out = Vec::new();
        loop {
            let Some(&c) = self.b.get(self.at) else { return self.wrong("a text has no end") };
            self.at += 1;
            match c {
                // A control character would reach the terminal with the letters, so each is a blank, as a new line is.
                b'"' => return String::from_utf8(out).map(|s| s.replace(char::is_control, " ")).or_else(|_| self.wrong("a text is not UTF-8")),
                b'\\' => {
                    let c = self.b.get(self.at).copied().unwrap_or(0);
                    self.at += 1;
                    let one = match c {
                        b'n' | b't' | b'r' | b'b' | b'f' => ' ',
                        b'"' | b'\\' | b'/' => c as char,
                        b'u' => {
                            let mut n = self.hex()?;
                            // Two halves make one letter beyond the first 65536.
                            if (0xd800..0xdc00).contains(&n) && self.b[self.at..].starts_with(b"\\u") {
                                self.at += 2;
                                n = 0x10000 + ((n - 0xd800) << 10) + (self.hex()?.wrapping_sub(0xdc00) & 0x3ff);
                            }
                            char::from_u32(n).unwrap_or('\u{fffd}')
                        }
                        _ => return self.wrong("an unknown \\"),
                    };
                    out.extend(one.encode_utf8(&mut [0; 4]).bytes());
                }
                c => out.push(c),
            }
        }
    }

    fn hex(&mut self) -> Result<u32, String> {
        let n = self.b.get(self.at..self.at + 4).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u32::from_str_radix(h, 16).ok());
        self.at += 4;
        n.map_or_else(|| self.wrong("a \\u needs four digits"), Ok)
    }
}
