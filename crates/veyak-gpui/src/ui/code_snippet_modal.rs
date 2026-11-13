use crate::theme::VeyakTheme;
use gpui_kit::component::input::{Textarea, TextareaState};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::rc::Rc;
use veyak_models::{HttpMethod, RequestItem};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SnippetLang {
    Curl,
    Python,
    JavaScript,
    Rust,
    Go,
}

pub fn generate_snippet(lang: SnippetLang, req_item: &RequestItem) -> String {
    let (method, url, headers, body) = match req_item {
        RequestItem::Http(r) => {
            let m = match r.method {
                HttpMethod::Get => "GET",
                HttpMethod::Post => "POST",
                HttpMethod::Put => "PUT",
                HttpMethod::Delete => "DELETE",
                HttpMethod::Patch => "PATCH",
                HttpMethod::Head => "HEAD",
                HttpMethod::Options => "OPTIONS",
                HttpMethod::Query => "QUERY",
                HttpMethod::Ws => "WS",
            };
            let h: Vec<(String, String)> = r
                .headers
                .iter()
                .filter(|h| h.enabled && !h.key.is_empty())
                .map(|h| (h.key.clone(), h.value.clone()))
                .collect();
            let b = r.body.raw.clone().unwrap_or_default();
            (m, r.url.clone(), h, b)
        }
        RequestItem::Grpc(r) => (
            "GRPC",
            r.url.clone(),
            r.metadata
                .iter()
                .filter(|h| h.enabled && !h.key.is_empty())
                .map(|h| (h.key.clone(), h.value.clone()))
                .collect(),
            r.message.clone(),
        ),
        RequestItem::GraphQL(r) => (
            "POST",
            r.url.clone(),
            r.headers
                .iter()
                .filter(|h| h.enabled && !h.key.is_empty())
                .map(|h| (h.key.clone(), h.value.clone()))
                .collect(),
            format!(
                "{{\n  \"query\": {:?},\n  \"variables\": {}\n}}",
                r.query,
                if r.variables.trim().is_empty() {
                    "{}"
                } else {
                    &r.variables
                }
            ),
        ),
    };

    match lang {
        SnippetLang::Curl => {
            let mut s = format!("curl -X {} \"{}\"", method, url);
            for (k, v) in &headers {
                s.push_str(&format!(" \\\n  -H \"{}: {}\"", k, v));
            }
            if !body.trim().is_empty() {
                let escaped = body.replace('"', "\\\"");
                s.push_str(&format!(" \\\n  -d \"{}\"", escaped));
            }
            s
        }
        SnippetLang::Python => {
            let mut s = String::from("import requests\n\n");
            s.push_str(&format!("url = \"{}\"\n\n", url));
            s.push_str("headers = {\n");
            for (k, v) in &headers {
                s.push_str(&format!("    \"{}\": \"{}\",\n", k, v));
            }
            s.push_str("}\n\n");
            if !body.trim().is_empty() {
                s.push_str(&format!("payload = {}\n\n", body));
                s.push_str(&format!(
                    "response = requests.{}(url, headers=headers, json=payload)\n",
                    method.to_lowercase()
                ));
            } else {
                s.push_str(&format!(
                    "response = requests.{}(url, headers=headers)\n",
                    method.to_lowercase()
                ));
            }
            s.push_str("print(response.status_code)\nprint(response.text)\n");
            s
        }
        SnippetLang::JavaScript => {
            let mut s = String::from("const response = await fetch(\"");
            s.push_str(&url);
            s.push_str("\", {\n");
            s.push_str(&format!("  method: \"{}\",\n", method));
            s.push_str("  headers: {\n");
            for (k, v) in &headers {
                s.push_str(&format!("    \"{}\": \"{}\",\n", k, v));
            }
            s.push_str("  },\n");
            if !body.trim().is_empty() {
                s.push_str(&format!("  body: JSON.stringify({}),\n", body.trim()));
            }
            s.push_str("});\n\nconst data = await response.json();\nconsole.log(data);\n");
            s
        }
        SnippetLang::Rust => {
            let mut s = String::from(
                "use reqwest::Client;\n\n#[tokio::main]\nasync fn main() -> Result<(), Box<dyn std::error::Error>> {\n    let client = Client::new();\n",
            );
            s.push_str(&format!(
                "    let res = client.{}(\"{}\")\n",
                method.to_lowercase(),
                url
            ));
            for (k, v) in &headers {
                s.push_str(&format!("        .header(\"{}\", \"{}\")\n", k, v));
            }
            if !body.trim().is_empty() {
                s.push_str(&format!("        .body(r#\"{}\"#)\n", body));
            }
            s.push_str("        .send()\n        .await?;\n\n    println!(\"Status: {}\", res.status());\n    println!(\"{}\", res.text().await?);\n    Ok(())\n}\n");
            s
        }
        SnippetLang::Go => {
            let mut s = String::from("package main\n\nimport (\n    \"bytes\"\n    \"fmt\"\n    \"io\"\n    \"net/http\"\n)\n\nfunc main() {\n");
            s.push_str(&format!("    url := \"{}\"\n", url));
            if !body.trim().is_empty() {
                s.push_str(&format!(
                    "    payload := []byte(`{}`)\n    req, _ := http.NewRequest(\"{}\", url, bytes.NewBuffer(payload))\n",
                    body, method
                ));
            } else {
                s.push_str(&format!(
                    "    req, _ := http.NewRequest(\"{}\", url, nil)\n",
                    method
                ));
            }
            for (k, v) in &headers {
                s.push_str(&format!("    req.Header.Set(\"{}\", \"{}\")\n", k, v));
            }
            s.push_str("\n    client := &http.Client{}\n    res, err := client.Do(req)\n    if err != nil {\n        panic(err)\n    }\n    defer res.Body.Close()\n\n    b, _ := io.ReadAll(res.Body)\n    fmt.Println(string(b))\n}\n");
            s
        }
    }
}

pub fn render_code_snippet_modal(
    theme: &VeyakTheme,
    selected_lang: SnippetLang,
    snippet_input: &Entity<TextareaState>,
    on_select_lang: Rc<dyn Fn(SnippetLang, &MouseDownEvent, &mut Window, &mut App)>,
    on_copy: Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>,
    on_close: Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>,
) -> impl IntoElement {
    let languages = [
        (SnippetLang::Curl, "cURL"),
        (SnippetLang::Python, "Python (requests)"),
        (SnippetLang::JavaScript, "JavaScript (fetch)"),
        (SnippetLang::Rust, "Rust (reqwest)"),
        (SnippetLang::Go, "Go (net/http)"),
    ];

    div()
        .absolute()
        .inset_0()
        .bg(rgba(0x00000088))
        .flex()
        .items_center()
        .justify_center()
        // Modal Container
        .child(
            div()
                .w(px(740.0))
                .h(px(520.0))
                .rounded(px(10.0))
                .bg(theme.panel)
                .border_1()
                .border_color(theme.border)
                .shadow_lg()
                .flex()
                .flex_col()
                .overflow_hidden()
                // Modal Header
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .px_5()
                        .py_3()
                        .border_b_1()
                        .border_color(theme.border_muted)
                        .bg(theme.panel_raised)
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(div().text_size(px(16.0)).child("⚡"))
                                .child(
                                    div()
                                        .text_size(px(14.0))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(theme.text_primary)
                                        .child("Generate Client Code Snippet"),
                                ),
                        )
                        .child(
                            div()
                                .px_2()
                                .py_0p5()
                                .rounded(px(4.0))
                                .cursor_pointer()
                                .text_size(px(14.0))
                                .text_color(theme.text_muted)
                                .hover(|s| s.text_color(theme.text_primary))
                                .on_mouse_down(MouseButton::Left, {
                                    let close_cb = on_close.clone();
                                    move |e, w, cx| close_cb(e, w, cx)
                                })
                                .child("×"),
                        ),
                )
                // Language Selector Strip
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .px_3()
                        .h(px(36.0))
                        .border_b_1()
                        .border_color(theme.border_muted)
                        .bg(theme.bg)
                        .children(languages.iter().map(|(lang, label)| {
                            let is_active = selected_lang == *lang;
                            let l = *lang;
                            let cb = on_select_lang.clone();

                            div()
                                .px_3()
                                .py_1()
                                .rounded(px(4.0))
                                .text_size(px(12.0))
                                .cursor_pointer()
                                .bg(if is_active {
                                    theme.panel_raised
                                } else {
                                    theme.transparent
                                })
                                .text_color(if is_active {
                                    theme.text_primary
                                } else {
                                    theme.text_secondary
                                })
                                .hover(|s| s.text_color(theme.text_primary))
                                .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                                    cb(l, e, w, cx);
                                })
                                .child(label.to_string())
                        })),
                )
                // Code Textarea Body
                .child(
                    div()
                        .flex_1()
                        .p_4()
                        .bg(theme.panel)
                        .child(
                            div()
                                .size_full()
                                .p_2()
                                .rounded(px(6.0))
                                .bg(theme.bg)
                                .border_1()
                                .border_color(theme.border_muted)
                                .font_family("monospace")
                                .text_size(px(12.0))
                                .child(Textarea::new(snippet_input)),
                        ),
                )
                // Modal Footer with Copy Button
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_end()
                        .px_4()
                        .py_2p5()
                        .border_t_1()
                        .border_color(theme.border_muted)
                        .bg(theme.panel_raised)
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .px_4()
                                .py_1p5()
                                .rounded(px(5.0))
                                .bg(theme.primary)
                                .hover(|s| s.bg(theme.primary_hover))
                                .cursor_pointer()
                                .text_size(px(12.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(theme.panel)
                                .on_mouse_down(MouseButton::Left, {
                                    let copy_cb = on_copy.clone();
                                    move |e, w, cx| copy_cb(e, w, cx)
                                })
                                .child("Copy Code Snippet 📋"),
                        ),
                ),
        )
}
