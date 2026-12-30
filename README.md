# yaml-resume

Write your resume in YAML and get a clean page that's ready to print. It's one file of HTML with its style built in.

## Getting started

You need [Rust](https://rustup.rs). Clone the repository, then put your resume in a file such as `me.yaml`:

```yaml
name: Ada Byron
title: Software Engineer

contact:
  email: ada@example.com
  location: London
  links:
    - https://example.com

summary: I write programs for machines that don't exist yet.

experience:
  - company: Analytical Engines
    role: Engineer
    dates: 1842 - Present
    highlights:
      - Published the first program

skills:
  - category: Languages
    items: [Punched cards, Mathematics]
```

Turn it into a page:

```sh
cargo run -- me.yaml --output me.html
```

Open `me.html` in a browser and print it, or save it as a PDF. Without `--output`, the page is written to `resume.html`.

For a complete resume, see [`resume.yaml`](resume.yaml) and the page it makes, [`resume.html`](resume.html).

## What you can write

`name`, `title`, `contact` and `summary` are required. Every other section is optional, and one you leave out isn't on the page.

| Section | Fields |
| --- | --- |
| `contact` | `email`, and optionally `phone`, `location` and `links` |
| `experience` | `company`, `role`, `dates`, `highlights` |
| `education` | `school`, `degree`, and optionally `gpa` |
| `skills` | `category`, `items` |
| `projects` | `name`, `description`, and optionally `url` and `highlights` |
| `certifications`, `awards` | `name`, and optionally `date` |

Nothing is dropped without telling you: a misspelled field, or a link that doesn't start with `https://`, is an error that says where it is.

## Changing the look

The page's style is [`src/style.css`](src/style.css). The colors and fonts are at the top.

## License

[MIT](LICENSE)
