//! Strict LaTeX math → Typst math.
//!
//! Only constructs listed here are accepted. Anything else is an error: a
//! formula is never dropped or guessed at. Symbols are emitted as Unicode so the
//! result does not depend on Typst symbol names.

/// Result of converting one formula.
#[derive(Debug, Default)]
pub struct Math {
    /// Typst math-mode source (without the `$`).
    pub typst: String,
    /// `\label{..}` found inside the formula.
    pub label: Option<String>,
    /// `\nonumber` / `\notag`.
    pub unnumbered: bool,
}

const MAX_DEPTH: usize = 64;
const MAX_LEN: usize = 64 * 1024;

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Cmd(String),
    Ch(char),
    Open,
    Close,
    Sup,
    Sub,
    Amp,
    Space,
}

fn lex(src: &str) -> Vec<Tok> {
    let mut out = Vec::new();
    let mut chars = src.chars().peekable();
    while let Some(c) = chars.next() {
        out.push(match c {
            '\\' => match chars.next() {
                Some(n) if n.is_ascii_alphabetic() => {
                    let mut name = n.to_string();
                    while let Some(n) = chars.peek().filter(|n| n.is_ascii_alphabetic()) {
                        name.push(*n);
                        chars.next();
                    }
                    if chars.peek() == Some(&'*') && matches!(name.as_str(), "operatorname" | "tag") {
                        name.push('*');
                        chars.next();
                    }
                    Tok::Cmd(name)
                }
                Some(n) if n.is_whitespace() => Tok::Cmd(" ".into()),
                Some(n) => Tok::Cmd(n.to_string()),
                None => Tok::Cmd(String::new()),
            },
            '{' => Tok::Open,
            '}' => Tok::Close,
            '^' => Tok::Sup,
            '_' => Tok::Sub,
            '&' => Tok::Amp,
            '%' => {
                for n in chars.by_ref() {
                    if n == '\n' {
                        break;
                    }
                }
                Tok::Space
            }
            c if c.is_whitespace() => Tok::Space,
            c => Tok::Ch(c),
        });
    }
    out
}

fn symbol(name: &str) -> Option<&'static str> {
    Some(match name {
        // Greek
        "alpha" => "α",
        "beta" => "β",
        "gamma" => "γ",
        "delta" => "δ",
        "epsilon" => "ϵ",
        "varepsilon" => "ε",
        "zeta" => "ζ",
        "eta" => "η",
        "theta" => "θ",
        "vartheta" => "ϑ",
        "iota" => "ι",
        "kappa" => "κ",
        "lambda" => "λ",
        "mu" => "μ",
        "nu" => "ν",
        "xi" => "ξ",
        "omicron" => "ο",
        "pi" => "π",
        "varpi" => "ϖ",
        "rho" => "ρ",
        "varrho" => "ϱ",
        "sigma" => "σ",
        "varsigma" => "ς",
        "tau" => "τ",
        "upsilon" => "υ",
        "phi" => "ϕ",
        "varphi" => "φ",
        "chi" => "χ",
        "psi" => "ψ",
        "omega" => "ω",
        "Gamma" => "Γ",
        "Delta" => "Δ",
        "Theta" => "Θ",
        "Lambda" => "Λ",
        "Xi" => "Ξ",
        "Pi" => "Π",
        "Sigma" => "Σ",
        "Upsilon" => "Υ",
        "Phi" => "Φ",
        "Psi" => "Ψ",
        "Omega" => "Ω",
        // Large operators
        "sum" => "∑",
        "prod" => "∏",
        "coprod" => "∐",
        "int" => "∫",
        "iint" => "∬",
        "iiint" => "∭",
        "oint" => "∮",
        "bigcup" => "⋃",
        "bigcap" => "⋂",
        "bigvee" => "⋁",
        "bigwedge" => "⋀",
        "bigoplus" => "⨁",
        "bigotimes" => "⨂",
        // Binary operators
        "pm" => "±",
        "mp" => "∓",
        "times" => "×",
        "div" => "÷",
        "cdot" => "⋅",
        "ast" => "∗",
        "star" => "⋆",
        "circ" => "∘",
        "bullet" => "∙",
        "cup" => "∪",
        "cap" => "∩",
        "setminus" => "∖",
        "vee" => "∨",
        "lor" => "∨",
        "wedge" => "∧",
        "land" => "∧",
        "oplus" => "⊕",
        "ominus" => "⊖",
        "otimes" => "⊗",
        "odot" => "⊙",
        "uplus" => "⊎",
        "sqcup" => "⊔",
        "sqcap" => "⊓",
        "dagger" => "†",
        "ddagger" => "‡",
        // Relations
        "leq" | "le" => "≤",
        "geq" | "ge" => "≥",
        "leqslant" => "⩽",
        "geqslant" => "⩾",
        "neq" | "ne" => "≠",
        "equiv" => "≡",
        "approx" => "≈",
        "sim" => "∼",
        "simeq" => "≃",
        "cong" => "≅",
        "propto" => "∝",
        "ll" => "≪",
        "gg" => "≫",
        "prec" => "≺",
        "succ" => "≻",
        "preceq" => "⪯",
        "succeq" => "⪰",
        "subset" => "⊂",
        "supset" => "⊃",
        "subseteq" => "⊆",
        "supseteq" => "⊇",
        "subsetneq" => "⊊",
        "supsetneq" => "⊋",
        "in" => "∈",
        "ni" => "∋",
        "notin" => "∉",
        "mid" => "∣",
        "nmid" => "∤",
        "parallel" => "∥",
        "perp" => "⟂",
        "models" => "⊨",
        "vdash" => "⊢",
        "dashv" => "⊣",
        "doteq" => "≐",
        "triangleq" => "≜",
        "coloneqq" => "≔",
        "asymp" => "≍",
        // Arrows
        "to" | "rightarrow" => "→",
        "leftarrow" | "gets" => "←",
        "leftrightarrow" => "↔",
        "Rightarrow" => "⇒",
        "Leftarrow" => "⇐",
        "Leftrightarrow" => "⇔",
        "implies" => "⟹",
        "impliedby" => "⟸",
        "iff" => "⟺",
        "mapsto" => "↦",
        "longrightarrow" => "⟶",
        "longleftarrow" => "⟵",
        "longmapsto" => "⟼",
        "hookrightarrow" => "↪",
        "uparrow" => "↑",
        "downarrow" => "↓",
        "Uparrow" => "⇑",
        "Downarrow" => "⇓",
        "nearrow" => "↗",
        "searrow" => "↘",
        "rightleftharpoons" => "⇌",
        // Miscellaneous
        "infty" => "∞",
        "partial" => "∂",
        "nabla" => "∇",
        "forall" => "∀",
        "exists" => "∃",
        "nexists" => "∄",
        "neg" | "lnot" => "¬",
        "emptyset" => "∅",
        "varnothing" => "⌀",
        "aleph" => "ℵ",
        "hbar" => "ℏ",
        "ell" => "ℓ",
        "Re" => "ℜ",
        "Im" => "ℑ",
        "wp" => "℘",
        "angle" => "∠",
        "triangle" => "△",
        "square" => "□",
        "Box" => "□",
        "diamond" => "⋄",
        "top" => "⊤",
        "bot" => "⊥",
        "prime" => "′",
        "degree" => "°",
        "therefore" => "∴",
        "because" => "∵",
        "ldots" | "dots" | "dotsc" => "…",
        "cdots" | "dotsb" => "⋯",
        "vdots" => "⋮",
        "ddots" => "⋱",
        "imath" => "ı",
        "jmath" => "ȷ",
        "complement" => "∁",
        _ => return None,
    })
}

fn delimiter(name: &str) -> Option<&'static str> {
    Some(match name {
        "{" | "lbrace" => "{",
        "}" | "rbrace" => "}",
        "langle" => "⟨",
        "rangle" => "⟩",
        "lfloor" => "⌊",
        "rfloor" => "⌋",
        "lceil" => "⌈",
        "rceil" => "⌉",
        "lvert" | "rvert" | "vert" => "|",
        "|" | "Vert" | "lVert" | "rVert" => "‖",
        "lbrack" => "[",
        "rbrack" => "]",
        "backslash" => "\\",
        _ => return None,
    })
}

const OPERATORS: &[&str] = &[
    "arccos", "arcsin", "arctan", "arg", "cos", "cosh", "cot", "coth", "csc", "deg", "det", "dim", "exp",
    "gcd", "hom", "inf", "ker", "lg", "lim", "liminf", "limsup", "ln", "log", "max", "min", "Pr", "sec",
    "sin", "sinh", "sup", "tan", "tanh",
];

/// Characters with a special meaning in Typst math that must be literal.
fn literal(c: char) -> String {
    match c {
        '(' | ')' | ',' | ';' | ':' | '/' | '"' | '#' | '$' | '_' | '^' | '&' | '\\' | '.' | '[' | ']'
        | '{' | '}' | '~' | '`' | '@' => format!("\\{c}"),
        c if !c.is_ascii() && c.is_alphabetic() && !is_math_letter(c) => format!("\"{c}\""),
        c => c.to_string(),
    }
}

fn is_math_letter(c: char) -> bool {
    matches!(c, '\u{370}'..='\u{3ff}' | '\u{2100}'..='\u{214f}' | '\u{1d400}'..='\u{1d7ff}')
}

fn quote(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// An argument that must not be empty when passed to a Typst function.
fn arg(s: String) -> String {
    if s.trim().is_empty() { "\"\"".into() } else { s }
}

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
    depth: usize,
    out: Math,
}

#[derive(PartialEq, Clone, Copy, Debug)]
enum Stop {
    End,
    Close,
    Right,
    /// `&`, `\\` or `\end`
    Cell,
    Bracket,
}

type R<T> = Result<T, String>;

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }
    fn bump(&mut self) -> Option<Tok> {
        let t = self.toks.get(self.pos).cloned();
        self.pos += 1;
        t
    }
    fn skip_space(&mut self) {
        while self.peek() == Some(&Tok::Space) {
            self.pos += 1;
        }
    }

    /// Parse until the requested terminator, which is left unconsumed.
    fn seq(&mut self, stop: Stop) -> R<Vec<String>> {
        let mut atoms: Vec<String> = Vec::new();
        loop {
            self.skip_space();
            match self.peek() {
                None if stop == Stop::End => return Ok(atoms),
                None => return Err("unbalanced braces, \\left/\\right or environment".into()),
                Some(Tok::Close) if stop == Stop::Close => return Ok(atoms),
                Some(Tok::Close) => return Err("unmatched `}`".into()),
                Some(Tok::Ch(']')) if stop == Stop::Bracket => return Ok(atoms),
                Some(Tok::Cmd(c)) if c == "right" => {
                    return if stop == Stop::Right {
                        Ok(atoms)
                    } else {
                        Err("`\\right` without `\\left`".into())
                    };
                }
                Some(Tok::Amp) if stop == Stop::Cell => return Ok(atoms),
                Some(Tok::Cmd(c)) if stop == Stop::Cell && (c == "\\" || c == "end") => return Ok(atoms),
                Some(Tok::Sup | Tok::Sub) => {
                    let sup = self.bump() == Some(Tok::Sup);
                    let script = self.argument()?;
                    let base = atoms.pop().unwrap_or_else(|| "\"\"".into());
                    let op = if sup { '^' } else { '_' };
                    atoms.push(format!("{base}{op}({})", arg(script)));
                }
                Some(Tok::Ch('\'')) => {
                    self.pos += 1;
                    let base = atoms.pop().unwrap_or_else(|| "\"\"".into());
                    atoms.push(format!("{base}'"));
                }
                _ => {
                    let atom = self.atom()?;
                    if !atom.is_empty() {
                        atoms.push(atom);
                    }
                }
            }
        }
    }

    fn nested<T>(&mut self, f: impl FnOnce(&mut Self) -> R<T>) -> R<T> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err("formula is nested too deeply".into());
        }
        let r = f(self);
        self.depth -= 1;
        r
    }

    fn group(&mut self) -> R<String> {
        let atoms = self.nested(|p| p.seq(Stop::Close))?;
        self.pos += 1;
        Ok(atoms.join(" "))
    }

    /// The next single token or braced group.
    fn argument(&mut self) -> R<String> {
        self.skip_space();
        match self.peek() {
            Some(Tok::Open) => {
                self.pos += 1;
                self.group()
            }
            None | Some(Tok::Close | Tok::Amp | Tok::Sup | Tok::Sub) => Err("missing argument".into()),
            // A single digit, as in TeX: `x^12` is x¹ followed by 2.
            Some(Tok::Ch(c)) if c.is_ascii_digit() => {
                let c = *c;
                self.pos += 1;
                Ok(c.to_string())
            }
            _ => self.nested(|p| p.atom()),
        }
    }

    /// The raw text of a braced argument, for `\text`, `\begin`, `\label`.
    fn raw_group(&mut self) -> R<String> {
        self.skip_space();
        if self.bump() != Some(Tok::Open) {
            return Err("expected `{`".into());
        }
        let mut s = String::new();
        let mut depth = 0;
        loop {
            match self.bump().ok_or("unclosed `{`")? {
                Tok::Close if depth == 0 => return Ok(s),
                Tok::Close => depth -= 1,
                Tok::Open => depth += 1,
                Tok::Ch('$') => return Err("math inside `\\text{}` is not supported".into()),
                Tok::Ch(c) => s.push(c),
                Tok::Space => s.push(' '),
                Tok::Sub => s.push('_'),
                Tok::Sup => s.push('^'),
                Tok::Amp => s.push('&'),
                Tok::Cmd(c) if matches!(c.as_str(), "," | ":" | ";") => s.push('\u{2009}'),
                Tok::Cmd(c) if matches!(c.as_str(), "%" | "&" | "#" | "_" | "{" | "}" | "$" | " ") => {
                    s.push_str(&c)
                }
                Tok::Cmd(c) => return Err(format!("`\\{c}` is not supported inside a text argument")),
            }
        }
    }

    fn delim(&mut self) -> R<Option<String>> {
        self.skip_space();
        match self.bump() {
            Some(Tok::Ch('.')) => Ok(None),
            Some(Tok::Ch('<')) => Ok(Some("⟨".into())),
            Some(Tok::Ch('>')) => Ok(Some("⟩".into())),
            Some(Tok::Ch(c)) => Ok(Some(literal(c))),
            Some(Tok::Cmd(c)) => delimiter(&c)
                .map(|d| Some(d.chars().map(literal).collect()))
                .ok_or(format!("`\\{c}` is not a delimiter")),
            _ => Err("missing delimiter".into()),
        }
    }

    fn atom(&mut self) -> R<String> {
        self.skip_space();
        let tok = self.bump().ok_or("unexpected end of formula")?;
        Ok(match tok {
            Tok::Ch(c) if c.is_ascii_digit() => {
                let mut n = c.to_string();
                while let Some(Tok::Ch(d)) = self.peek() {
                    if d.is_ascii_digit()
                        || (*d == '.'
                            && matches!(self.toks.get(self.pos + 1), Some(Tok::Ch(e)) if e.is_ascii_digit()))
                    {
                        n.push(*d);
                        self.pos += 1;
                    } else {
                        break;
                    }
                }
                n
            }
            Tok::Ch(c) => literal(c),
            Tok::Open => self.group()?,
            Tok::Amp => "&".into(),
            Tok::Close => return Err("unmatched `}`".into()),
            Tok::Sup | Tok::Sub => return Err("unexpected `^` or `_`".into()),
            Tok::Space => String::new(),
            Tok::Cmd(name) => self.command(&name)?,
        })
    }

    fn call1(&mut self, f: &str) -> R<String> {
        Ok(format!("{f}({})", arg(self.argument()?)))
    }

    fn command(&mut self, name: &str) -> R<String> {
        if let Some(s) = symbol(name) {
            return Ok(s.to_string());
        }
        if let Some(d) = delimiter(name) {
            return Ok(d.chars().map(literal).collect());
        }
        if OPERATORS.contains(&name) {
            return Ok(match name {
                "liminf" => "op(\"lim inf\", limits: #true)".into(),
                "limsup" => "op(\"lim sup\", limits: #true)".into(),
                other => format!(
                    "op({}, limits: #{})",
                    quote(other),
                    matches!(other, "det" | "gcd" | "inf" | "lim" | "max" | "min" | "Pr" | "sup")
                ),
            });
        }
        let accent = match name {
            "hat" | "widehat" => Some("hat"),
            "tilde" | "widetilde" => Some("tilde"),
            "bar" => Some("macron"),
            "vec" | "overrightarrow" => Some("arrow"),
            "overline" => Some("overline"),
            "underline" => Some("underline"),
            "dot" => Some("dot"),
            "ddot" => Some("dot.double"),
            "breve" => Some("breve"),
            "check" => Some("caron"),
            "acute" => Some("acute"),
            "grave" => Some("grave"),
            "mathring" => Some("circle"),
            "mathbb" => Some("bb"),
            "mathcal" => Some("cal"),
            "mathfrak" => Some("frak"),
            "mathrm" => Some("upright"),
            "mathit" => Some("italic"),
            "mathsf" => Some("sans"),
            "mathtt" => Some("mono"),
            "boldsymbol" | "bm" => Some("bold"),
            _ => None,
        };
        if let Some(f) = accent {
            return self.call1(f);
        }
        Ok(match name {
            "mathbf" => format!("bold(upright({}))", arg(self.argument()?)),
            "frac" | "dfrac" | "tfrac" | "cfrac" | "binom" | "overset" | "underset" | "stackrel" => {
                let a = arg(self.argument()?);
                let b = arg(self.argument()?);
                match name {
                    "frac" => format!("frac({a}, {b})"),
                    "dfrac" | "cfrac" => format!("display(frac({a}, {b}))"),
                    "tfrac" => format!("inline(frac({a}, {b}))"),
                    "binom" => format!("binom({a}, {b})"),
                    "underset" => format!("limits({b})_({a})"),
                    _ => format!("limits({b})^({a})"),
                }
            }
            "sqrt" => {
                self.skip_space();
                if self.peek() == Some(&Tok::Ch('[')) {
                    self.pos += 1;
                    let n = self.nested(|p| p.seq(Stop::Bracket))?.join(" ");
                    self.pos += 1;
                    let x = self.argument()?;
                    format!("root({}, {})", arg(n), arg(x))
                } else {
                    self.call1("sqrt")?
                }
            }
            "overbrace" | "underbrace" => {
                let body = arg(self.argument()?);
                self.skip_space();
                let wanted = if name == "overbrace" { Tok::Sup } else { Tok::Sub };
                if self.peek() == Some(&wanted) {
                    self.pos += 1;
                    format!("{name}({body}, {})", arg(self.argument()?))
                } else {
                    format!("{name}({body})")
                }
            }
            "text" | "textrm" | "mbox" | "textnormal" => quote(&self.raw_group()?),
            "textbf" => format!("bold(upright({}))", quote(&self.raw_group()?)),
            "textit" => format!("italic({})", quote(&self.raw_group()?)),
            "operatorname" => format!("op({})", quote(&self.raw_group()?)),
            "operatorname*" => format!("op({}, limits: #true)", quote(&self.raw_group()?)),
            "left" => {
                let open = self.delim()?;
                let body = self.nested(|p| p.seq(Stop::Right))?.join(" ");
                self.pos += 1;
                let close = self.delim()?;
                format!("lr({} {} {})", open.unwrap_or_default(), body, close.unwrap_or_default())
            }
            "big" | "bigl" | "bigr" | "bigm" | "Big" | "Bigl" | "Bigr" | "bigg" | "biggl" | "biggr"
            | "Bigg" | "Biggl" | "Biggr" => {
                let size = match &name[..name.len().min(4)] {
                    n if n.starts_with("Bigg") => "3em",
                    n if n.starts_with("bigg") => "2.4em",
                    n if n.starts_with("Big") => "1.8em",
                    _ => "1.2em",
                };
                let d = self.delim()?.ok_or("`\\big.` is not supported")?;
                format!("lr(size: #{size}, {d})")
            }
            "begin" => self.environment()?,
            "\\" => "\\ ".into(),
            "," => "thin".into(),
            ":" | ">" => "med".into(),
            ";" => "thick".into(),
            " " => "space".into(),
            "quad" => "quad".into(),
            "qquad" => "wide".into(),
            "!" => "#h(-0.1667em)".into(),
            "{" => "\\{".into(),
            "}" => "\\}".into(),
            "%" | "#" | "&" | "_" | "$" => format!("\\{name}"),
            "colon" => "\\:".into(),
            "bmod" => "mod".into(),
            "pmod" => format!("quad \\( mod thin {} \\)", self.argument()?),
            "not" => {
                self.skip_space();
                let next = self.atom()?;
                format!("cancel({})", arg(next))
            }
            "limits" | "nolimits" => {
                return Err(format!("`\\{name}` must directly follow an operator and is not supported"));
            }
            "displaystyle" | "textstyle" => {
                return Err(format!("`\\{name}` is not supported; use `\\dfrac`/`\\tfrac`"));
            }
            "label" => {
                self.out.label = Some(self.raw_group()?);
                String::new()
            }
            "nonumber" | "notag" => {
                self.out.unnumbered = true;
                String::new()
            }
            other => return Err(format!("unsupported LaTeX command `\\{other}`")),
        })
    }

    /// Rows of cells up to `\end{..}`.
    fn rows(&mut self, env: &str) -> R<Vec<Vec<String>>> {
        let mut rows = vec![Vec::new()];
        loop {
            let cell = self.nested(|p| p.seq(Stop::Cell))?.join(" ");
            rows.last_mut().expect("row").push(cell);
            match self.bump() {
                Some(Tok::Amp) => {}
                Some(Tok::Cmd(c)) if c == "\\" => rows.push(Vec::new()),
                Some(Tok::Cmd(c)) if c == "end" => {
                    let name = self.raw_group()?;
                    if name != env {
                        return Err(format!("`\\begin{{{env}}}` closed by `\\end{{{name}}}`"));
                    }
                    break;
                }
                _ => return Err(format!("unterminated `{env}` environment")),
            }
        }
        // A trailing `\\` leaves an empty row behind.
        if rows.len() > 1 && rows.last().is_some_and(|r| r.iter().all(String::is_empty)) {
            rows.pop();
        }
        Ok(rows)
    }

    fn environment(&mut self) -> R<String> {
        let env = self.raw_group()?;
        let matrix = match env.as_str() {
            "matrix" | "smallmatrix" | "array" => Some("#none"),
            "pmatrix" => Some("\"(\""),
            "bmatrix" => Some("\"[\""),
            "Bmatrix" => Some("\"{\""),
            "vmatrix" => Some("\"|\""),
            "Vmatrix" => Some("\"‖\""),
            _ => None,
        };
        if env == "array" {
            let spec = self.raw_group()?;
            if spec.chars().any(|c| !matches!(c, 'c' | ' ')) {
                return Err("`array` supports centred (`c`) columns only".into());
            }
        }
        if let Some(delim) = matrix {
            let rows = self.rows(&env)?;
            let body: Vec<String> =
                rows.into_iter().map(|r| r.into_iter().map(arg).collect::<Vec<_>>().join(", ")).collect();
            return Ok(format!("mat(delim: {delim}, {})", body.join("; ")));
        }
        match env.as_str() {
            "cases" => {
                let rows = self.rows(&env)?;
                // LaTeX sets the condition a quad from the value; alignment alone
                // would set them touching.
                let body: Vec<String> = rows.into_iter().map(|r| arg(r.join(" & quad "))).collect();
                Ok(format!("cases({})", body.join(", ")))
            }
            "aligned" | "align" | "align*" | "split" | "gathered" | "gather" | "gather*" | "equation"
            | "equation*" => {
                if env.ends_with('*') {
                    self.out.unnumbered = true;
                }
                let rows = self.rows(&env)?;
                let body: Vec<String> = rows.into_iter().map(|r| r.join(" & ")).collect();
                Ok(body.join(" \\ "))
            }
            other => Err(format!("unsupported LaTeX environment `{other}`")),
        }
    }
}

pub fn convert(latex: &str) -> Result<Math, String> {
    if latex.len() > MAX_LEN {
        return Err("formula is too long".into());
    }
    let mut p = Parser { toks: lex(latex), pos: 0, depth: 0, out: Math::default() };
    let atoms = p.seq(Stop::End)?;
    if atoms.is_empty() {
        return Err("empty formula".into());
    }
    let mut out = p.out;
    out.typst = atoms.join(" ");
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::convert;

    #[test]
    fn converts_without_changing_meaning() {
        for (latex, typst) in [
            ("x^12", "x^(1) 2"),
            ("x^{12}", "x^(12)"),
            (r"\frac{a}{b}", "frac(a, b)"),
            (r"f(a,b)", "f \\( a \\, b \\)"),
            ("a <= b", "a < = b"),
            (r"a->b", "a - > b"),
            (r"\sqrt[3]{x}", "root(3, x)"),
            (r"ab", "a b"),
            (r"\begin{cases} a & b \\ c \end{cases}", "cases(a & quad b, c)"),
        ] {
            assert_eq!(convert(latex).unwrap().typst, typst, "{latex}");
        }
    }

    #[test]
    fn refuses_what_it_does_not_know() {
        assert!(convert(r"\newcommand{\x}{y}").unwrap_err().contains("newcommand"));
        assert!(convert(&"{".repeat(10_000)).is_err());
        assert!(convert(&"\\sqrt".repeat(10_000)).is_err());
        assert!(convert(&"x".repeat(100_000)).is_err());
    }
}
