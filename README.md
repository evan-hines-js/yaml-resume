# yaml-resume

Turns a YAML file into a print-ready HTML resume.

```sh
cargo run -- resume.yaml
```

Open `resume.html` in a browser and print it to PDF.

[`resume.yaml`](resume.yaml) is a complete example, and [`src/schema.rs`](src/schema.rs) lists every field. A misspelled field is refused.
