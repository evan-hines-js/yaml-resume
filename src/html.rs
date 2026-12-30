//! The one writer of HTML. Text goes in through [`Html::text`] and
//! [`Html::link`], which escape it; tags and classes are the program's own.

pub struct Html(String);

impl Html {
    /// A whole page with `css` and what `body` writes.
    pub fn page(title: &str, css: &'static str, body: impl FnOnce(&mut Self)) -> String {
        let mut html = Self(String::from(
            "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n\
             <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n",
        ));
        html.element("title", "", |html| html.text(title));
        html.0.push_str("<style>");
        html.0.push_str(css);
        html.0.push_str("</style>\n</head>\n<body>\n");
        body(&mut html);
        html.0.push_str("</body>\n</html>\n");
        html.0
    }

    pub fn element(
        &mut self,
        tag: &'static str,
        class: &'static str,
        inside: impl FnOnce(&mut Self),
    ) {
        self.0.push('<');
        self.0.push_str(tag);
        if !class.is_empty() {
            self.0.push_str(" class=\"");
            self.0.push_str(class);
            self.0.push('"');
        }
        self.0.push('>');
        inside(self);
        self.0.push_str("</");
        self.0.push_str(tag);
        self.0.push_str(">\n");
    }

    pub fn link(&mut self, url: &str, label: &str) {
        self.0.push_str("<a href=\"");
        self.text(url);
        self.0.push_str("\">");
        self.text(label);
        self.0.push_str("</a>");
    }

    pub fn text(&mut self, text: &str) {
        for c in text.trim().chars() {
            match c {
                '&' => self.0.push_str("&amp;"),
                '<' => self.0.push_str("&lt;"),
                '>' => self.0.push_str("&gt;"),
                '"' => self.0.push_str("&quot;"),
                c => self.0.push(c),
            }
        }
    }
}
