bundle-tools turns data into bytes which you can save to files with
[bundle export](https://typst.app/docs/reference/bundle).

```typ
#import "@preview/bundle-tools:0.1.0" as bt

#let grades = ((name: "Ann", grade: 1.3), (name: "Bo", grade: 2.0))
#asset("grades.csv", bt.csv.encode(grades))
```

To get the expected results you need to compile with the bundle feature turned on
```sh
typst compile --features bundle --format bundle main.typ out
```

Every format is a module with `encode`, which returns `bytes`, and `decode` where the format can be read back. The output is deterministic for all functions.

## Examples

### Tables

```typ
#import "@preview/bundle-tools:0.1.0" as bt

#let grades = ((name: "Ann", grade: 1.3), (name: "Bo", grade: 2.0))

#asset("grades.csv", bt.csv.encode(grades, bom: true))
#asset("grades.tsv", bt.tsv.encode(grades))
#asset("grades.xlsx", bt.xlsx.encode((
  Grades: grades,
  Summary: (("Best", (formula: "=MIN(Grades!B2:B3)", bold: true, fill: "#e2efda")),),
)))
#asset("grades.sqlite", bt.sqlite.encode(
  (students: grades),
  before: "CREATE TABLE students (name TEXT PRIMARY KEY, grade REAL NOT NULL)",
  after: "CREATE INDEX ix_grade ON students (grade)",
))
```

### Structured data

```typ
#import "@preview/bundle-tools:0.1.0" as bt

#let talk = (title: "Typst for lab journals", date: datetime(year: 2027, month: 3, day: 4), tags: ("typst", "lab"))

#asset("talk.json", bt.json.encode(talk))
#asset("talk.yaml", bt.yaml.encode(talk))
#asset("talk.toml", bt.toml.encode(talk))
#asset("talk.cbor", bt.cbor.encode(talk))
#asset("sitemap.xml", bt.xml.encode(
  ((tag: "urlset", attrs: (xmlns: "http://www.sitemaps.org/schemas/sitemap/0.9"), children: (
    (tag: "url", children: ((tag: "loc", children: ("https://example.org/talk",)),)),
  )),),
  indent: 2,
))
```

### Calendars and contacts

```typ
#import "@preview/bundle-tools:0.1.0" as bt

#asset("exams.ics", bt.ics.encode(
  (
    (
      summary: "Bioinformatics exam",
      start: datetime(year: 2027, month: 2, day: 3, hour: 9, minute: 0, second: 0),
      end: datetime(year: 2027, month: 2, day: 3, hour: 11, minute: 0, second: 0),
      location: "Room 1.23",
      alarm: 60,
    ),
  ),
  timezone: "Europe/Berlin",
))
#asset("team.vcf", bt.vcard.encode((
  (given: "Ann", family: "Example", email: (value: "ann@uni.example", type: "work"), phone: "+49 531 123"),
)))
```

### Archives and compression

```typ
#import "@preview/bundle-tools:0.1.0" as bt

#let files = ("data/results.csv": "sample,value\nA,1.2\n", "README.txt": "Measured on 2027-03-04.")
#let log = "12:00:01 temperature 21.4\n" * 1000

#asset("supplement.zip", bt.zip.encode(files))
#asset("supplement.tar.gz", bt.gzip.encode(bt.tar.encode(files)))
#asset("log.txt.bz2", bt.bzip2.encode(log))
#asset("log.txt.xz", bt.xz.encode(log, level: 9))
#asset("log.txt.zst", bt.zstd.encode(log, level: 19))
#let stream = bt.zlib.encode(log)
#let raw = bt.deflate.encode(log)
```

### Hashes and encodings

```typ
#import "@preview/bundle-tools:0.1.0" as bt

#let data = bt.csv.encode(((sample: "A", value: 1.2),))

#asset("SHA256SUMS", bt.hash.sha256(data) + "  data.csv\n")
#asset("data.csv", data)
#let link = "data:text/csv;base64," + bt.base64.encode(data)
#let signature = bt.hex.encode(bt.zip.encode((a: "b")).slice(0, 4)) // "504b0304"
```

## Reference

| Module | Options of `encode` |
| --- | --- |
| `csv`, `tsv` | `delimiter`, `header` (auto, names or false), `line-ending`, `bom` |
| `xlsx` | `freeze-header`, `autofit`, `created`; cells can be `(formula: ..)` or `(value: .., bold:, italic:, color:, fill:, number-format:)` |
| `sqlite` | `before` and `after`: SQL as a string or an array of strings and `(sql, params)` pairs |
| `json`, `yaml`, `toml`, `cbor` | uses Typst std `encode` |
| `xml` | `declaration`, `indent` |
| `ics` | `name`, `timezone`, `stamp`; events: `summary`, `start`, `end`, `location`, `description`, `url`, `categories`, `status`, `rrule`, `alarm`, `uid` |
| `vcard` | `version` ("4.0" or "3.0"); contacts: `name` or `given`/`family`, `org`, `title`, `email`, `phone`, `url`, `address`, `birthday`, `note`, `photo`, … |
| `zip`, `tar` | `modified`; zip also `compression` ("deflate" or "stored") and `level` |
| `gzip`, `zlib`, `deflate`, `bzip2`, `xz`, `zstd` | `level` |
| `hash` | `sha256`, `sha512`, `sha1`, `md5` (hex text), `crc32` (integer) |
| `base64`, `hex` | base64 `url: true` for the URL-safe alphabet |

Data can be strings, numbers, booleans, `none`, arrays, dictionaries, bytes and datetimes but content cannot be encoded.