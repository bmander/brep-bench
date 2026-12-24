//! Intern identical STEP surface control records across sewn panels.
//! Input is the compact OCCT writer's stream. Keep distinct surfaces,
//! curves and vertices. Equality includes every coordinate token.
//! Run only on the exchange copy and validate a complete readback.
use std::collections::HashMap;
use std::io::{self, Read, Write};

fn id(bytes: &[u8]) -> usize {
    std::str::from_utf8(bytes).unwrap().parse().unwrap()
}

pub(crate) fn share(src: &[u8], mut out: impl Write) -> io::Result<usize> {
    let head = src
        .windows(6)
        .position(|w| w == b"\nDATA;")
        .expect("OCCT DATA section")
        + 6;
    let mut records: Vec<_> = src[head..].split_inclusive(|c| *c == b';').collect();
    // All referenced points must be private to the writer's block.
    // First collect point tokens, before making any substitutions.
    let mut points = HashMap::<&[u8], usize>::new();
    let mut remap = vec![0usize; 1];
    let mut private = vec![false; 1];
    let mut in_surface = false;
    let mut removed = 0;
    for rec in &mut records {
        let s = rec.trim_ascii_start();
        if !s.starts_with(b"#") {
            continue;
        }
        let pos = s.iter().position(|&c| c == b'=').unwrap();
        let i = id(&s[1..pos]);
        let body = &s[pos + 1..];
        assert!(i >= remap.len());
        remap.resize(i + 1, 0);
        private.resize(i + 1, false);
        if body.starts_with(b"CARTESIAN_POINT(") {
            if in_surface {
                private[i] = true;
                let original = *points.entry(body).or_insert(i);
                if original != i {
                    remap[i] = original;
                    *rec = &[];
                    removed += 1;
                }
            }
        } else {
            in_surface = is_surface(body);
        }
    }
    drop(points);
    out.write_all(&src[..head])?;
    for rec in records {
        if rec.is_empty() {
            continue;
        }
        let Some(pos) = rec.iter().position(|&c| c == b'=') else {
            out.write_all(rec)?;
            continue;
        };
        let surface = is_surface(&rec[pos + 1..]);
        let mut start = 0;
        for (offset, _) in rec[pos + 1..]
            .iter()
            .enumerate()
            .filter(|(_, c)| **c == b'#')
        {
            let a = offset + pos + 2;
            let b = a + rec[a..].iter().take_while(|c| c.is_ascii_digit()).count();
            let j = id(&rec[a..b]);
            assert_eq!(surface, private[j], "unexpected cross-reference #{j}");
            if remap[j] != 0 {
                out.write_all(&rec[start..a])?;
                write!(out, "{}", remap[j])?;
                start = b;
            }
        }
        out.write_all(&rec[start..])?;
    }
    Ok(removed)
}

fn is_surface(body: &[u8]) -> bool {
    body.starts_with(b"B_SPLINE_SURFACE_WITH_KNOTS(")
        || body.starts_with(b"(BOUNDED_SURFACE()B_SPLINE_SURFACE(")
}
fn main() -> io::Result<()> {
    let mut src = Vec::new();
    io::stdin().read_to_end(&mut src)?;
    let mut out = io::BufWriter::new(io::stdout().lock());
    let count = share(&src, &mut out)?;
    out.flush()?;
    eprintln!("shared {} surface control points", count);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_identical_surface_controls_are_shared() {
        let data=b"step\nDATA;\n#1=B_SPLINE_SURFACE_WITH_KNOTS(#2);\n#2=CARTESIAN_POINT('',(0.,1.,2.));\n#3=B_SPLINE_SURFACE_WITH_KNOTS(#4,#5);\n#4=CARTESIAN_POINT('',(0.,1.,2.));\n#5=CARTESIAN_POINT('',(0.,1.,2.0000001));\n#6=B_SPLINE_CURVE_WITH_KNOTS(#7);\n#7=CARTESIAN_POINT('',(0.,1.,2.));\nENDSEC;";
        let mut result = Vec::new();
        assert_eq!(share(data, &mut result).unwrap(), 1);
        let expected = std::str::from_utf8(data)
            .unwrap()
            .replace("(#4,#5)", "(#2,#5)")
            .replace("\n#4=CARTESIAN_POINT('',(0.,1.,2.));", "");
        assert_eq!(result, expected.as_bytes());
    }

    #[test]
    #[should_panic(expected = "unexpected cross-reference")]
    fn rejects_external_use() {
        let data=b"step\nDATA;\n#1=B_SPLINE_SURFACE_WITH_KNOTS(#2);\n#2=CARTESIAN_POINT('',(0.,1.,2.));\n#3=VERTEX_POINT('',#2);";
        let _ = share(data, io::sink());
    }
}
