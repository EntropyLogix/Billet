const MISSING: &[u8] = b"\x01missing";

struct Side {
    keys: Vec<Vec<u8>>,
    fields: Vec<(Vec<u8>, Vec<u8>)>,
    body: Vec<u8>,
    history: Vec<Vec<u8>>,
    notes: Vec<Vec<u8>>,
}

fn lines_of(data: &[u8]) -> Vec<&[u8]> {
    let mut lines: Vec<&[u8]> = data.split(|b| *b == b'\n').collect();
    if data.last() == Some(&b'\n') {
        lines.pop();
    }
    lines
}

fn side(data: &[u8]) -> Option<Side> {
    let lines = lines_of(data);
    if lines.len() < 3 || lines[0] != b"---" {
        return None;
    }
    let mut keys = Vec::new();
    let mut fields: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
    let mut i = 1;
    while i < lines.len() && lines[i] != b"---" {
        let line = lines[i];
        let (key, val) = if let Some(p) = line.windows(2).position(|w| w == b": ") {
            (&line[..p], &line[p + 2..])
        } else if line.last() == Some(&b':') {
            (&line[..line.len() - 1], &[][..])
        } else {
            return None;
        };
        if !fields.iter().any(|(k, _)| k == key) {
            keys.push(key.to_vec());
        }
        if let Some(slot) = fields.iter_mut().find(|(k, _)| k == key) {
            slot.1 = val.to_vec();
        } else {
            fields.push((key.to_vec(), val.to_vec()));
        }
        i += 1;
    }
    if i >= lines.len() {
        return None;
    }
    let e = i;
    let h = (e + 1..lines.len())
        .rev()
        .find(|&j| lines[j] == b"## History")?;
    let nt = (h + 1..lines.len()).find(|&j| lines[j] == b"## Notes")?;
    let mut body = Vec::new();
    for line in &lines[e + 1..h] {
        body.extend_from_slice(line);
        body.push(b'\n');
    }
    let entries = |from: usize, to: usize| {
        let mut out: Vec<Vec<u8>> = Vec::new();
        for line in &lines[from..to] {
            if line.starts_with(b"- ") {
                out.push(line.to_vec());
            } else if !line.is_empty()
                && let Some(last) = out.last_mut()
            {
                last.push(b'\n');
                last.extend_from_slice(line);
            }
        }
        out
    };
    Some(Side {
        keys,
        fields,
        body,
        history: entries(h + 1, nt),
        notes: entries(nt + 1, lines.len()),
    })
}

fn value<'a>(side: &'a Side, key: &[u8]) -> &'a [u8] {
    side.fields
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_slice())
        .unwrap_or(MISSING)
}

fn three<'a>(b: &'a [u8], o: &'a [u8], t: &'a [u8]) -> Option<&'a [u8]> {
    if o == t || t == b {
        Some(o)
    } else if o == b {
        Some(t)
    } else {
        None
    }
}

fn later<'a>(o: &'a [u8], t: &'a [u8]) -> &'a [u8] {
    if o == b"null" {
        t
    } else if t == b"null" {
        o
    } else {
        o.max(t)
    }
}

fn merged_lines(theirs: &[Vec<u8>], ours: &[Vec<u8>]) -> Vec<Vec<u8>> {
    let mut out: Vec<Vec<u8>> = Vec::new();
    for entry in theirs.iter().chain(ours) {
        if !out.iter().any(|seen| seen == entry) {
            out.push(entry.clone());
        }
    }
    fn key(entry: &[u8]) -> &[u8] {
        entry.get(2..25).unwrap_or(&entry[2.min(entry.len())..])
    }
    for i in 1..out.len() {
        let tmp = out[i].clone();
        let tkey = key(&tmp).to_vec();
        let mut j = i;
        while j >= 1 && key(&out[j - 1]) > tkey.as_slice() {
            out[j] = out[j - 1].clone();
            j -= 1;
        }
        out[j] = tmp;
    }
    out
}

pub(crate) fn issue_merge(base: &[u8], ours: &[u8], theirs: &[u8]) -> Option<Vec<u8>> {
    let base = side(base)?;
    let ours = side(ours)?;
    let theirs = side(theirs)?;
    let mut order = theirs.keys.clone();
    for key in &ours.keys {
        if !order.contains(key) {
            order.push(key.clone());
        }
    }
    let mut out = b"---\n".to_vec();
    for key in &order {
        let b = value(&base, key);
        let o = value(&ours, key);
        let t = value(&theirs, key);
        let r = match three(b, o, t) {
            Some(r) => r,
            None if key == b"updated_at" => later(o, t),
            None => return None,
        };
        if r != MISSING {
            out.extend_from_slice(key);
            out.extend_from_slice(b": ");
            out.extend_from_slice(r);
            out.push(b'\n');
        }
    }
    out.extend_from_slice(b"---\n");
    let body = three(&base.body, &ours.body, &theirs.body)?;
    out.extend_from_slice(body);
    let history = merged_lines(&theirs.history, &ours.history);
    out.extend_from_slice(b"## History\n\n");
    for entry in &history {
        out.extend_from_slice(entry);
        out.push(b'\n');
    }
    if !history.is_empty() {
        out.push(b'\n');
    }
    let notes = merged_lines(&theirs.notes, &ours.notes);
    out.extend_from_slice(b"## Notes\n\n");
    for entry in &notes {
        out.extend_from_slice(entry);
        out.push(b'\n');
    }
    if !notes.is_empty() {
        out.push(b'\n');
    }
    Some(out)
}
