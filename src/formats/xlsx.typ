// Excel workbooks (.xlsx).

#import "../utility.typ": encode as cbor-arg, plugin

/// A workbook.
/// - sheets: dictionary from sheet name to rows. Rows are arrays, or
///   dictionaries whose keys become a bold header row. Cells are text, numbers,
///   booleans, datetimes, none, `(formula: "=SUM(A1:A3)")`, or
///   `(value: .., bold: true, italic: true, color: "#c00000", fill: "#ffff00", number-format: "0.00")`.
/// - created: creation datetime in the file properties (none: 1980-01-01).
/// - freeze-header: keep the header row visible when scrolling.
/// - autofit: fit the column widths to their contents.
#let encode(sheets, created: none, freeze-header: true, autofit: true) = plugin.xlsx_encode(
  cbor-arg(sheets),
  cbor-arg((created: created, freeze-header: freeze-header, autofit: autofit)),
)
