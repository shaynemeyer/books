//! Chapter 18: functions (ISO 32000-1, 7.10). Colour spaces use them as
//! tint transforms; shadings use them to turn a parameter into a colour.
//! Four kinds: sampled (0), exponential (2), stitching (3) and the small
//! PostScript calculator (4).

use crate::document::Document;
use crate::filters::decode_stream;
use crate::object::{Dictionary, Object};

#[derive(Debug, Clone)]
pub enum Function {
    Sampled { domain: Vec<f64>, range: Vec<f64>, size: Vec<usize>, bps: u32, encode: Vec<f64>, decode: Vec<f64>, samples: Vec<u8> },
    Exponential { domain: Vec<f64>, range: Option<Vec<f64>>, c0: Vec<f64>, c1: Vec<f64>, n: f64 },
    Stitching { domain: Vec<f64>, range: Option<Vec<f64>>, functions: Vec<Function>, bounds: Vec<f64>, encode: Vec<f64> },
    PostScript { domain: Vec<f64>, range: Vec<f64>, code: Vec<Ps> },
    /// An array of 1-in, 1-out functions, one per output (allowed for
    /// shadings and tint transforms).
    Array(Vec<Function>),
}

/// A PostScript calculator instruction.
#[derive(Debug, Clone, PartialEq)]
pub enum Ps {
    Num(f64),
    Bool(bool),
    Op(String),
    If(Vec<Ps>),
    IfElse(Vec<Ps>, Vec<Ps>),
}

fn nums(d: &Dictionary, key: &str) -> Option<Vec<f64>> {
    d.get(key)?.as_array()?.iter().map(Object::as_f64).collect()
}

/// Linear interpolation, written as ISO 32000-1 7.10.2 writes it.
pub fn interpolate(x: f64, xmin: f64, xmax: f64, ymin: f64, ymax: f64) -> f64 {
    if xmax == xmin { ymin } else { ymin + (x - xmin) * (ymax - ymin) / (xmax - xmin) }
}

fn clip(v: f64, lo: f64, hi: f64) -> f64 {
    if v.is_nan() { lo } else { v.max(lo).min(hi) }
}

const MAX_DEPTH: usize = crate::limits::FUNCTION_DEPTH;

impl Function {
    /// Load a function from a dictionary, a stream, or an array of them.
    pub fn load(doc: &Document, obj: &Object) -> Result<Function, String> {
        Self::load_depth(doc, obj, 0)
    }

    fn load_depth(doc: &Document, obj: &Object, depth: usize) -> Result<Function, String> {
        if depth > MAX_DEPTH {
            return Err("functions nested too deeply".into());
        }
        let obj = doc.resolve(obj).map_err(|e| e.to_string())?;
        if let Object::Array(list) = &obj {
            return Ok(Function::Array(list.iter().map(|f| Self::load_depth(doc, f, depth + 1)).collect::<Result<_, _>>()?));
        }
        let (d, data) = match &obj {
            Object::Stream(s) => (s.dict.clone(), Some(decode_stream(s).map_err(|e| e.to_string())?)),
            Object::Dictionary(d) => (d.clone(), None),
            o => return Err(format!("a function cannot be a {}", o.kind())),
        };
        let domain = nums(&d, "Domain").ok_or("function has no /Domain")?;
        let range = nums(&d, "Range");
        match d.get("FunctionType").and_then(Object::as_i64) {
            Some(0) => {
                let range = range.ok_or("type 0 function needs /Range")?;
                let size: Vec<usize> = nums(&d, "Size").ok_or("type 0 function needs /Size")?.iter().map(|v| *v as usize).collect();
                if size.len() * 2 != domain.len() || size.contains(&0) {
                    return Err("type 0 /Size does not match /Domain".into());
                }
                let bps = d.get("BitsPerSample").and_then(Object::as_i64).unwrap_or(8) as u32;
                if ![1, 2, 4, 8, 12, 16, 24, 32].contains(&bps) {
                    return Err(format!("BitsPerSample {bps} is not allowed"));
                }
                let encode = nums(&d, "Encode").unwrap_or_else(|| size.iter().flat_map(|s| [0.0, (*s - 1) as f64]).collect());
                let decode = nums(&d, "Decode").unwrap_or_else(|| range.clone());
                Ok(Function::Sampled { domain, range, size, bps, encode, decode, samples: data.ok_or("type 0 function must be a stream")? })
            }
            Some(2) => Ok(Function::Exponential {
                domain,
                range,
                c0: nums(&d, "C0").unwrap_or(vec![0.0]),
                c1: nums(&d, "C1").unwrap_or(vec![1.0]),
                n: d.get("N").and_then(Object::as_f64).ok_or("type 2 function needs /N")?,
            }),
            Some(3) => {
                let fs = d.get("Functions").ok_or("type 3 function needs /Functions")?;
                let fs = doc.resolve(fs).map_err(|e| e.to_string())?;
                let functions: Vec<Function> =
                    fs.as_array().ok_or("/Functions is not an array")?.iter().map(|f| Self::load_depth(doc, f, depth + 1)).collect::<Result<_, _>>()?;
                let bounds = nums(&d, "Bounds").unwrap_or_default();
                let encode = nums(&d, "Encode").unwrap_or_default();
                if bounds.len() + 1 != functions.len() || encode.len() != 2 * functions.len() {
                    return Err("type 3 /Bounds or /Encode has the wrong length".into());
                }
                Ok(Function::Stitching { domain, range, functions, bounds, encode })
            }
            Some(4) => {
                let range = range.ok_or("type 4 function needs /Range")?;
                let code = parse_ps(&data.ok_or("type 4 function must be a stream")?)?;
                Ok(Function::PostScript { domain, range, code })
            }
            other => Err(format!("unknown FunctionType {other:?}")),
        }
    }

    /// Evaluate. Inputs are clipped to /Domain and outputs to /Range.
    pub fn eval(&self, input: &[f64]) -> Vec<f64> {
        let clip_in = |domain: &[f64]| -> Vec<f64> {
            domain.chunks(2).enumerate().map(|(i, r)| clip(input.get(i).copied().unwrap_or(r[0]), r[0], r[1])).collect()
        };
        let clip_out = |out: Vec<f64>, range: Option<&Vec<f64>>| match range {
            Some(r) => out.iter().enumerate().map(|(i, v)| if 2 * i + 1 < r.len() { clip(*v, r[2 * i], r[2 * i + 1]) } else { *v }).collect(),
            None => out,
        };
        match self {
            Function::Array(fs) => fs.iter().map(|f| f.eval(input).first().copied().unwrap_or(0.0)).collect(),
            Function::Exponential { domain, range, c0, c1, n } => {
                let x = clip_in(domain)[0];
                let out = c0.iter().zip(c1).map(|(a, b)| a + x.powf(*n) * (b - a)).collect();
                clip_out(out, range.as_ref())
            }
            Function::Stitching { domain, range, functions, bounds, encode } => {
                let x = clip_in(domain)[0];
                // Subdomain i is [bounds[i-1], bounds[i]); the last one is closed.
                let i = bounds.iter().position(|b| x < *b).unwrap_or(bounds.len());
                let lo = if i == 0 { domain[0] } else { bounds[i - 1] };
                let hi = if i == bounds.len() { domain[1] } else { bounds[i] };
                let x2 = interpolate(x, lo, hi, encode[2 * i], encode[2 * i + 1]);
                clip_out(functions[i].eval(&[x2]), range.as_ref())
            }
            Function::Sampled { domain, range, size, bps, encode, decode, samples } => {
                let x = clip_in(domain);
                let max = (2f64).powi(*bps as i32) - 1.0;
                let nout = range.len() / 2;
                // Position in the sample grid, per input.
                let e: Vec<f64> = x
                    .iter()
                    .enumerate()
                    .map(|(i, v)| clip(interpolate(*v, domain[2 * i], domain[2 * i + 1], encode[2 * i], encode[2 * i + 1]), 0.0, (size[i] - 1) as f64))
                    .collect();
                // Multilinear interpolation over the 2^m corners.
                let m = e.len();
                let mut out = vec![0.0; nout];
                for corner in 0..(1usize << m) {
                    let mut weight = 1.0;
                    let mut index = 0usize;
                    let mut stride = 1usize;
                    for (i, ei) in e.iter().enumerate() {
                        let lo = ei.floor();
                        let frac = ei - lo;
                        let up = corner >> i & 1 == 1;
                        let pos = if up { (lo as usize + 1).min(size[i] - 1) } else { lo as usize };
                        weight *= if up { frac } else { 1.0 - frac };
                        index += pos * stride;
                        stride *= size[i];
                    }
                    if weight == 0.0 {
                        continue;
                    }
                    for (j, o) in out.iter_mut().enumerate() {
                        *o += weight * sample(samples, (index * nout + j) * *bps as usize, *bps) as f64;
                    }
                }
                let out = out.iter().enumerate().map(|(j, s)| interpolate(*s, 0.0, max, decode[2 * j], decode[2 * j + 1])).collect();
                clip_out(out, Some(range))
            }
            Function::PostScript { domain, range, code } => {
                let mut stack: Vec<Value> = clip_in(domain).into_iter().map(Value::Num).collect();
                if run_ps(code, &mut stack).is_err() {
                    return vec![0.0; range.len() / 2];
                }
                let n = range.len() / 2;
                let take = stack.len().saturating_sub(n);
                let out = stack[take..].iter().map(|v| v.num()).collect();
                clip_out(out, Some(range))
            }
        }
    }

    /// Number of outputs, where it is known.
    pub fn outputs(&self) -> Option<usize> {
        match self {
            Function::Array(fs) => Some(fs.len()),
            Function::Exponential { c0, .. } => Some(c0.len()),
            Function::Stitching { range: Some(r), .. } | Function::Sampled { range: r, .. } | Function::PostScript { range: r, .. } => Some(r.len() / 2),
            Function::Stitching { functions, .. } => functions.first()?.outputs(),
        }
    }
}

/// Read `bits` bits at bit offset `at`, most significant bit first.
fn sample(data: &[u8], at: usize, bits: u32) -> u32 {
    let mut v = 0u32;
    for k in 0..bits as usize {
        let bit = at + k;
        let byte = data.get(bit / 8).copied().unwrap_or(0);
        v = (v << 1) | ((byte >> (7 - bit % 8)) & 1) as u32;
    }
    v
}

// ------------------------------------------------- PostScript calculator

fn parse_ps(src: &[u8]) -> Result<Vec<Ps>, String> {
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < src.len() {
        let b = src[i];
        if b == b'{' || b == b'}' {
            tokens.push((b as char).to_string());
            i += 1;
        } else if b == b'%' {
            while i < src.len() && src[i] != b'\n' && src[i] != b'\r' {
                i += 1;
            }
        } else if b.is_ascii_whitespace() || b == 0 {
            i += 1;
        } else {
            let start = i;
            while i < src.len() && !src[i].is_ascii_whitespace() && src[i] != b'{' && src[i] != b'}' {
                i += 1;
            }
            tokens.push(String::from_utf8_lossy(&src[start..i]).into_owned());
        }
    }
    let mut pos = 0;
    if tokens.first().map(String::as_str) != Some("{") {
        return Err("calculator code must start with {".into());
    }
    pos += 1;
    block(&tokens, &mut pos)
}

fn block(t: &[String], pos: &mut usize) -> Result<Vec<Ps>, String> {
    let mut out = Vec::new();
    while *pos < t.len() {
        let tok = &t[*pos];
        *pos += 1;
        match tok.as_str() {
            "}" => return Ok(out),
            "{" => {
                let a = block(t, pos)?;
                if t.get(*pos).map(String::as_str) == Some("{") {
                    *pos += 1;
                    let b = block(t, pos)?;
                    if t.get(*pos).map(String::as_str) != Some("ifelse") {
                        return Err("two procedures not followed by ifelse".into());
                    }
                    *pos += 1;
                    out.push(Ps::IfElse(a, b));
                } else {
                    if t.get(*pos).map(String::as_str) != Some("if") {
                        return Err("procedure not followed by if".into());
                    }
                    *pos += 1;
                    out.push(Ps::If(a));
                }
            }
            "true" => out.push(Ps::Bool(true)),
            "false" => out.push(Ps::Bool(false)),
            s => match s.parse::<f64>() {
                Ok(v) => out.push(Ps::Num(v)),
                Err(_) => out.push(Ps::Op(s.to_string())),
            },
        }
    }
    Err("missing }".into())
}

#[derive(Debug, Clone, Copy)]
enum Value {
    Num(f64),
    Bool(bool),
}

impl Value {
    fn num(self) -> f64 {
        match self {
            Value::Num(v) => v,
            Value::Bool(b) => b as i32 as f64,
        }
    }
}

const PS_STACK: usize = 100;

fn run_ps(code: &[Ps], st: &mut Vec<Value>) -> Result<(), ()> {
    for ins in code {
        if st.len() > PS_STACK {
            return Err(());
        }
        match ins {
            Ps::Num(v) => st.push(Value::Num(*v)),
            Ps::Bool(b) => st.push(Value::Bool(*b)),
            Ps::If(a) => {
                if let Value::Bool(c) = st.pop().ok_or(())? {
                    if c {
                        run_ps(a, st)?;
                    }
                } else {
                    return Err(());
                }
            }
            Ps::IfElse(a, b) => {
                if let Value::Bool(c) = st.pop().ok_or(())? {
                    run_ps(if c { a } else { b }, st)?;
                } else {
                    return Err(());
                }
            }
            Ps::Op(op) => ps_op(op, st)?,
        }
    }
    Ok(())
}

fn pop(st: &mut Vec<Value>) -> Result<Value, ()> {
    st.pop().ok_or(())
}

fn ps_op(op: &str, st: &mut Vec<Value>) -> Result<(), ()> {
    macro_rules! num1 { ($f:expr) => {{ let a = pop(st)?.num(); st.push(Value::Num($f(a))); }} }
    macro_rules! num2 { ($f:expr) => {{ let b = pop(st)?.num(); let a = pop(st)?.num(); st.push(Value::Num($f(a, b))); }} }
    macro_rules! cmp { ($f:expr) => {{ let b = pop(st)?.num(); let a = pop(st)?.num(); st.push(Value::Bool($f(a, b))); }} }
    match op {
        "abs" => num1!(f64::abs),
        "add" => num2!(|a, b| a + b),
        "sub" => num2!(|a, b| a - b),
        "mul" => num2!(|a, b| a * b),
        "div" => {
            let b = pop(st)?.num();
            let a = pop(st)?.num();
            if b == 0.0 {
                return Err(());
            }
            st.push(Value::Num(a / b));
        }
        "idiv" | "mod" => {
            let b = pop(st)?.num() as i64;
            let a = pop(st)?.num() as i64;
            if b == 0 {
                return Err(());
            }
            st.push(Value::Num(if op == "idiv" { a / b } else { a % b } as f64));
        }
        "neg" => num1!(|a: f64| -a),
        "ceiling" => num1!(f64::ceil),
        "floor" => num1!(f64::floor),
        "round" => num1!(|a: f64| (a + 0.5).floor()),
        "truncate" => num1!(f64::trunc),
        "cvi" => num1!(f64::trunc),
        "cvr" => num1!(|a| a),
        "sqrt" => num1!(f64::sqrt),
        "sin" => num1!(|a: f64| a.to_radians().sin()),
        "cos" => num1!(|a: f64| a.to_radians().cos()),
        "atan" => num2!(|num: f64, den: f64| {
            let d = num.atan2(den).to_degrees();
            if d < 0.0 { d + 360.0 } else { d }
        }),
        "exp" => num2!(f64::powf),
        "ln" => num1!(f64::ln),
        "log" => num1!(f64::log10),
        "eq" | "ne" => {
            let b = pop(st)?;
            let a = pop(st)?;
            let same = match (a, b) {
                (Value::Bool(x), Value::Bool(y)) => x == y,
                _ => a.num() == b.num(),
            };
            st.push(Value::Bool(if op == "eq" { same } else { !same }));
        }
        "gt" => cmp!(|a, b| a > b),
        "ge" => cmp!(|a, b| a >= b),
        "lt" => cmp!(|a, b| a < b),
        "le" => cmp!(|a, b| a <= b),
        "and" | "or" | "xor" => {
            let b = pop(st)?;
            let a = pop(st)?;
            st.push(match (a, b) {
                (Value::Bool(x), Value::Bool(y)) => Value::Bool(match op { "and" => x && y, "or" => x || y, _ => x ^ y }),
                _ => {
                    let (x, y) = (a.num() as i64, b.num() as i64);
                    Value::Num(match op { "and" => x & y, "or" => x | y, _ => x ^ y } as f64)
                }
            });
        }
        "not" => {
            let a = pop(st)?;
            st.push(match a {
                Value::Bool(x) => Value::Bool(!x),
                Value::Num(v) => Value::Num(!(v as i64) as f64),
            });
        }
        "bitshift" => {
            let s = pop(st)?.num() as i64;
            let a = pop(st)?.num() as i64;
            st.push(Value::Num(if s >= 0 { a << s.min(62) } else { a >> (-s).min(62) } as f64));
        }
        "true" => st.push(Value::Bool(true)),
        "false" => st.push(Value::Bool(false)),
        "pop" => {
            pop(st)?;
        }
        "exch" => {
            let b = pop(st)?;
            let a = pop(st)?;
            st.push(b);
            st.push(a);
        }
        "dup" => {
            let a = *st.last().ok_or(())?;
            st.push(a);
        }
        "copy" => {
            let n = pop(st)?.num() as usize;
            if n > st.len() {
                return Err(());
            }
            let from = st.len() - n;
            st.extend_from_within(from..);
        }
        "index" => {
            let n = pop(st)?.num() as usize;
            if n >= st.len() {
                return Err(());
            }
            let v = st[st.len() - 1 - n];
            st.push(v);
        }
        "roll" => {
            let j = pop(st)?.num() as i64;
            let n = pop(st)?.num() as usize;
            if n > st.len() {
                return Err(());
            }
            if n > 0 {
                let from = st.len() - n;
                let k = j.rem_euclid(n as i64) as usize;
                st[from..].rotate_right(k);
            }
        }
        _ => return Err(()),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ps(src: &str, input: &[f64], range: &[f64]) -> Vec<f64> {
        let f = Function::PostScript { domain: [-1000.0, 1000.0].repeat(input.len()), range: range.to_vec(), code: parse_ps(src.as_bytes()).unwrap() };
        f.eval(input)
    }

    #[test]
    fn exponential() {
        let f = Function::Exponential { domain: vec![0.0, 1.0], range: None, c0: vec![1.0, 0.0, 0.0], c1: vec![0.0, 0.0, 1.0], n: 1.0 };
        assert_eq!(f.eval(&[0.25]), vec![0.75, 0.0, 0.25]);
        assert_eq!(f.eval(&[2.0]), vec![0.0, 0.0, 1.0]); // clipped to Domain
    }

    #[test]
    fn stitching() {
        let a = Function::Exponential { domain: vec![0.0, 1.0], range: None, c0: vec![0.0], c1: vec![1.0], n: 1.0 };
        let b = Function::Exponential { domain: vec![0.0, 1.0], range: None, c0: vec![1.0], c1: vec![0.0], n: 1.0 };
        let f = Function::Stitching { domain: vec![0.0, 1.0], range: None, functions: vec![a, b], bounds: vec![0.5], encode: vec![0.0, 1.0, 0.0, 1.0] };
        assert_eq!(f.eval(&[0.25]), vec![0.5]);
        assert_eq!(f.eval(&[0.5]), vec![1.0]);
        assert_eq!(f.eval(&[0.75]), vec![0.5]);
    }

    #[test]
    fn sampled_1d_and_2d() {
        // Three 8-bit samples 0, 255, 0 across [0 1].
        let f = Function::Sampled { domain: vec![0.0, 1.0], range: vec![0.0, 1.0], size: vec![3], bps: 8, encode: vec![0.0, 2.0], decode: vec![0.0, 1.0], samples: vec![0, 255, 0] };
        assert_eq!(f.eval(&[0.5]), vec![1.0]);
        assert!((f.eval(&[0.25])[0] - 0.5).abs() < 1e-9);
        // 2x2 grid; first dimension varies fastest: (0,0)=0 (1,0)=255 (0,1)=255 (1,1)=0
        let g = Function::Sampled { domain: vec![0.0, 1.0, 0.0, 1.0], range: vec![0.0, 1.0], size: vec![2, 2], bps: 8, encode: vec![0.0, 1.0, 0.0, 1.0], decode: vec![0.0, 1.0], samples: vec![0, 255, 255, 0] };
        assert_eq!(g.eval(&[1.0, 0.0]), vec![1.0]);
        assert_eq!(g.eval(&[0.5, 0.5]), vec![0.5]);
        // 4-bit packing
        let h = Function::Sampled { domain: vec![0.0, 1.0], range: vec![0.0, 1.0], size: vec![2], bps: 4, encode: vec![0.0, 1.0], decode: vec![0.0, 1.0], samples: vec![0x0F] };
        assert_eq!(h.eval(&[1.0]), vec![1.0]);
    }

    #[test]
    fn calculator() {
        // ISO 32000-1 7.10.5 example shape: a spot function.
        assert_eq!(ps("{ 2 copy add 3 1 roll mul }", &[2.0, 3.0], &[-100.0, 100.0, -100.0, 100.0]), vec![5.0, 6.0]);
        assert_eq!(ps("{ dup 0.5 gt { pop 1 } { pop 0 } ifelse }", &[0.7], &[0.0, 1.0]), vec![1.0]);
        assert_eq!(ps("{ 1 exch sub }", &[0.25], &[0.0, 1.0]), vec![0.75]);
        assert_eq!(ps("{ 90 sin 0 cos add 1 1 atan }", &[0.0], &[-1000.0, 1000.0, -1000.0, 1000.0, -1000.0, 1000.0]), vec![0.0, 2.0, 45.0]);
        // The PostScript manual's own atan examples.
        let r = [-1000.0, 1000.0].repeat(4);
        assert_eq!(ps("{ 0 1 atan 1 0 atan -100 0 atan 4 4 atan }", &[], &r), vec![0.0, 90.0, 270.0, 45.0]);
        // A stack underflow gives zeros rather than a panic.
        assert_eq!(ps("{ pop pop pop }", &[1.0], &[0.0, 1.0]), vec![0.0]);
    }
}
