//! Re-encode compact OCCT DATA records. Use stable frequency ordering so
//! the most frequently referenced entities receive the shortest labels.
//! Accept only this writer's unambiguous subset. No general STEP parsing.
use std::io::{self, Read, Write};

fn label(s: &str) -> usize {
    let end = s.bytes().take_while(u8::is_ascii_digit).count();
    assert!((1..=8).contains(&end));
    s[..end].parse().unwrap()
}

fn parts(body: &str) -> impl Iterator<Item = &str> {
    let mut quoted = false;
    body.split(move |c| {
        if c == '\'' {
            quoted = !quoted;
        }
        c == '#' && !quoted
    })
}

pub(crate) fn pack(src: &str, mut out: impl Write, short: bool) -> io::Result<()> {
    let (header, rest) = src.split_once("\nDATA;").unwrap();
    let (data, trailer) = rest.rsplit_once("\nENDSEC;").unwrap();
    assert!(!data.contains("/*") && !data.contains('"'));
    let mut rows = Vec::new();
    let mut counts = vec![0u32];
    for record in data.split_terminator(';') {
        let row = record.trim_ascii().strip_prefix('#').unwrap();
        let (id, body) = row.split_once('=').unwrap();
        let id: usize = id.parse().unwrap();
        assert!(id > 0 && id < 100_000_000);
        assert_eq!(body.matches('\'').count() % 2, 0);
        rows.push((id, body));
        for n in std::iter::once(id).chain(parts(body).skip(1).map(label)) {
            if n >= counts.len() {
                counts.resize(n + 1, 0);
            }
            counts[n] += 1;
        }
    }
    let mut order: Vec<_> = rows.iter().map(|r| r.0).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(counts[i]));
    let mut map = vec![0; counts.len()];
    for (i, n) in order.into_iter().enumerate() {
        assert_eq!(map[n], 0);
        map[n] = i + 1;
    }
    assert!(counts.iter().zip(&map).all(|(&c, &n)| c == 0 || n > 0));
    writeln!(out, "{header}\nDATA;")?;
    let mut width = 0;
    for (id, body) in rows {
        let mut pieces = parts(body);
        let first = pieces.next().unwrap();
        let (name, args) = first.split_once('(').unwrap();
        let name = if short {
            match name {
                "CARTESIAN_POINT" => "CRTPNT",
                "B_SPLINE_CURVE_WITH_KNOTS" => "BSCWK",
                "B_SPLINE_SURFACE_WITH_KNOTS" => "BSSWK",
                _ => name,
            }
        } else {
            name
        };
        write!(out, "#{}={name}({args}", map[id])?;
        for part in pieces {
            let old = label(part);
            let tail = part.trim_start_matches(|c: char| c.is_ascii_digit());
            write!(out, "#{}{tail}", map[old])?;
        }
        out.write_all(b";")?;
        width += body.len() + 10;
        if width > 2048 {
            out.write_all(b"\n")?;
            width = 0;
        }
    }
    write!(out, "\nENDSEC;{trailer}")
}
fn main() -> io::Result<()> {
    let mut src = String::new();
    io::stdin().read_to_string(&mut src)?;
    pack(
        &src,
        io::BufWriter::new(io::stdout().lock()),
        std::env::args().any(|x| x == "--short"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn labels_follow_frequency_and_preserve_strings() {
        let input = "x\nDATA;\n#71=CARTESIAN_POINT('',(0.,0.));\n#9=CARTESIAN_POINT('',(2.,0.));\n#28=POLYLINE('a''#71',(#9,#71,#9));\nENDSEC;\ny";
        let mut out = Vec::new();
        pack(input, &mut out, true).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(),
                   "x\nDATA;\n#2=CRTPNT('',(0.,0.));#1=CRTPNT('',(2.,0.));#3=POLYLINE('a''#71',(#1,#2,#1));\nENDSEC;\ny");
    }

    #[test]
    #[should_panic]
    fn no_dangling_references() {
        pack("x\nDATA;\n#1=LINE('',#2,#3);\nENDSEC;", io::sink(), false).unwrap();
    }

    #[test]
    #[should_panic]
    fn no_duplicate_labels() {
        pack("x\nDATA;\n#1=XYZ();#1=XYZ();\nENDSEC;", io::sink(), false).unwrap();
    }
}
