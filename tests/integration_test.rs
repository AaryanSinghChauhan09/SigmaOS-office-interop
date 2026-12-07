use office_interop::{convert_document, detect_format, OfficeFormat};

#[test]
fn test_end_to_end_markdown_and_csv_interop_aaa() {
    // Arrange
    let src_fmt = detect_format("report.md").expect("md should be detected");
    let md = "# Weekly Report\n\n- Build green\n- Zero stubs";

    // Act
    let html = convert_document(md, src_fmt, OfficeFormat::Html).expect("conversion ok");
    let plain = convert_document(&html, OfficeFormat::Html, OfficeFormat::PlainText)
        .expect("strip tags ok");

    // Assert
    assert!(html.contains("<h1>Weekly Report</h1>"));
    assert!(plain.contains("Weekly Report"));
    assert!(plain.contains("Zero stubs"));
}
