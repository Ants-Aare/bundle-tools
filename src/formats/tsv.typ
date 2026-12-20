// Tab-separated values.

#import "csv.typ" as csv-format
#import "../utility.typ": to-bytes

/// TSV from rows; the options of `csv.encode` apply.
#let encode(rows, ..args) = csv-format.encode(rows, delimiter: "\t", ..args)

/// Reads TSV.
#let decode(data, ..args) = std.csv(to-bytes(data), delimiter: "\t", ..args)
