/// Files that mark the document root of an iWork package, any generation.
const ROOT_MARKERS: [&str; 8] = [
    "Index.zip",
    "Index/Document.iwa",
    "index.apxl",
    "index.apxl.gz",
    "presentation.apxl",
    "presentation.apxl.gz",
    "index.xml",
    "index.xml.gz",
];

/// Removes one folder that wraps the whole package (a zipped bundle such as
/// `Talk.key/Index/...`), but only when the root markers appear after removing it and
/// not before.
pub(crate) fn strip(names: Vec<(String, usize)>) -> Vec<(String, usize)> {
    if has_marker(names.iter().map(|(n, _)| n.as_str())) {
        return names;
    }
    let Some(prefix) = names
        .first()
        .and_then(|(n, _)| n.split_once('/'))
        .map(|(p, _)| format!("{p}/"))
    else {
        return names;
    };
    if !names.iter().all(|(n, _)| n.starts_with(&prefix)) {
        return names;
    }
    if !has_marker(names.iter().map(|(n, _)| &n[prefix.len()..])) {
        return names;
    }
    names
        .into_iter()
        .map(|(n, i)| (n[prefix.len()..].to_owned(), i))
        .collect()
}

fn has_marker<'a>(mut names: impl Iterator<Item = &'a str>) -> bool {
    names.any(|n| ROOT_MARKERS.contains(&n))
}

#[cfg(test)]
mod tests {
    use super::strip;

    fn names(list: &[&str]) -> Vec<(String, usize)> {
        list.iter()
            .enumerate()
            .map(|(i, n)| ((*n).to_owned(), i))
            .collect()
    }

    #[test]
    fn keeps_a_flat_index_folder() {
        let flat = names(&["Index/Document.iwa", "Index/Slide.iwa"]);
        assert_eq!(strip(flat.clone()), flat);
    }

    #[test]
    fn strips_a_wrapping_bundle_folder() {
        let wrapped = strip(names(&["Old.key/index.apxl.gz", "Old.key/thumbs/st0.tiff"]));
        assert_eq!(wrapped[0].0, "index.apxl.gz");
        assert_eq!(wrapped[1].0, "thumbs/st0.tiff");
    }

    #[test]
    fn keeps_folders_without_a_root_marker() {
        let other = names(&["a/b.txt", "a/c.txt"]);
        assert_eq!(strip(other.clone()), other);
    }
}
