//! Postprocess the ASCII STEP file from OCCT. Intern identical
//! points and remove layout whitespace. Keep the original decimal tokens.
//! This reader is specific to the OCCT writer used by step_export.py.
use std::{
    env, fs,
    io::{self, BufWriter, Write},
};

fn number(s: &[u8]) -> (usize, usize) {
    let mut n = 0;
    let mut i = 0;
    while i < s.len() && s[i].is_ascii_digit() {
        n = n * 10 + (s[i] - b'0') as usize;
        i += 1
    }
    (n, i)
}

fn compact(src: &[u8], mut out: impl Write) -> io::Result<()> {
    let start = src
        .windows(7)
        .position(|s| s == b"\nDATA;\n")
        .expect("OCCT STEP header")
        + 7;
    out.write_all(&src[..start])?;
    let data = &src[start..];
    let mut map = vec![0];
    let mut points = std::collections::HashMap::<&[u8], usize>::new();
    let mut seq = 0;
    // The writer emits each surface followed by its Cartesian points.
    // Restrict interning to one contiguous run to keep memory bounded.
    for record in data.split(|&x| x == b';') {
        let record = record.trim_ascii();
        if record.first() != Some(&b'#') {
            continue;
        }
        let (id, n) = number(&record[1..]);
        assert_eq!(id, map.len());
        let body = record[1 + n..].trim_ascii();
        if body.starts_with(b"= CARTESIAN_POINT('',(") {
            if let Some(&first) = points.get(body) {
                map.push(first);
                continue;
            }
            points.insert(body, seq + 1);
        } else if !points.is_empty() {
            if points.capacity() > 16384 {
                points = std::collections::HashMap::new();
            } else {
                points.clear();
            }
        }
        seq += 1;
        map.push(seq);
    }
    let mut i = 0;
    let mut quoted = false;
    let mut line = Vec::with_capacity(100);
    let mut last = 0;
    while i < data.len() {
        let b = data[i];
        i += 1;
        if b == b'\'' {
            quoted = !quoted
        }
        if !quoted && b == b'#' {
            let (id, n) = number(&data[i..]);
            i += n;
            if i == 1 + n || data[i - n - 2] == b'\n' {
                if map[id] <= last {
                    i += data[i..].iter().position(|&x| x == b';').unwrap() + 1;
                    continue;
                }
                last = map[id];
            }
            write!(line, "#{}", map[id])?;
        } else if quoted || !b.is_ascii_whitespace() {
            line.push(b);
        }
        if !quoted && (b == b';' || (line.len() > 67 && b == b',')) {
            line.push(b'\n');
            out.write_all(&line)?;
            line.clear();
        }
    }
    assert!(!quoted && line.is_empty());
    assert_eq!(seq, last);
    out.flush()
}
// The two filters also build as independent Cargo examples.
#[allow(dead_code)]
mod share_controls;
#[allow(dead_code)]
mod step_labels;

fn pack_exchange(data: Vec<u8>, out: &mut impl Write) -> io::Result<()> {
    let mut compacted = Vec::new();
    compact(&data, &mut compacted)?;
    drop(data);
    let mut shared = Vec::new();
    share_controls::share(&compacted, &mut shared)?;
    drop(compacted);
    let text = std::str::from_utf8(&shared)
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
    step_labels::pack(text, out, true)
}

fn main() -> io::Result<()> {
    let args: Vec<_> = env::args_os().collect();
    let data = fs::read(&args[1])?;
    let mut out = BufWriter::new(fs::File::create(&args[2])?);
    if args.get(3).is_some_and(|s| s == "--packed") {
        pack_exchange(data, &mut out)?;
        out.flush()
    } else {
        compact(&data, out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn packed_output_keeps_shared_surface_references() {
        let data=b"ISO-10303-21;\nDATA;\n#1 = B_SPLINE_SURFACE_WITH_KNOTS(#2,#3);\n#2 = CARTESIAN_POINT('',(0.,0.,0.));\n#3 = CARTESIAN_POINT('',(0.,0.,0.));\n#4 = B_SPLINE_SURFACE_WITH_KNOTS(#5);\n#5 = CARTESIAN_POINT('',(0.,0.,0.));\nENDSEC;\nEND-ISO-10303-21;\n";
        let mut out = Vec::new();
        pack_exchange(data.to_vec(), &mut out).unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("BSSWK(#1,#1);"));
        assert!(text.contains("BSSWK(#1);"));
        assert_eq!(text.matches("CRTPNT(").count(), 1);
        assert!(text.ends_with("END-ISO-10303-21;\n"));
    }

    #[test]
    fn references_survive_renumbering() {
        let src=b"ISO-10303-21;\nDATA;\n#1 = ITEM('a #3',(#2,#3,#4));\n#2 = CARTESIAN_POINT('',(0.,0.,0.));\n#3 = CARTESIAN_POINT('',(0.,0.,0.));\n#4 = DIRECTION('',(1.,0.,0.));\nENDSEC;\n";
        let mut dst = Vec::new();
        compact(src, &mut dst).unwrap();
        let result = String::from_utf8(dst).unwrap();
        assert!(result.contains("#1=ITEM('a #3',(#2,#2,#3));"));
        assert!(result.contains("#3=DIRECTION"));
        assert_eq!(result.matches("CARTESIAN_POINT").count(), 1);
    }
}
