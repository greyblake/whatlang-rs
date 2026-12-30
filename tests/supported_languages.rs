use whatlang::Lang;

#[test]
fn test_supported_languages_table_is_up_to_date() {
    let document = include_str!("../SUPPORTED_LANGUAGES.md");
    let actual: Vec<&str> = document
        .lines()
        .filter(|line| line.starts_with('|'))
        .collect();
    let expected = render_table();

    assert!(
        actual == expected,
        "SUPPORTED_LANGUAGES.md is outdated, replace its table with:\n\n{}\n",
        expected.join("\n")
    );
}

fn render_table() -> Vec<String> {
    let header = ["Language", "ISO 639-3", "Enum"].map(String::from);
    let langs = Lang::all().iter().map(|lang| {
        [
            lang.eng_name().to_string(),
            lang.code().to_string(),
            format!("`Lang::{lang:?}`"),
        ]
    });
    let mut rows: Vec<[String; 3]> = std::iter::once(header).chain(langs).collect();

    let widths = [0, 1, 2].map(|i| rows.iter().map(|row| row[i].len()).max().unwrap());
    rows.insert(1, widths.map(|width| "-".repeat(width)));

    rows.iter()
        .map(|[name, code, variant]| {
            let [w1, w2, w3] = widths;
            format!("| {name:<w1$} | {code:<w2$} | {variant:<w3$} |")
        })
        .collect()
}
