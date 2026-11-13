use crate::state::tabs::{RequestTab, ResponseSubtab};
use crate::theme::VeyakTheme;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

pub fn render_response_panel(
    theme: &VeyakTheme,
    tab: &RequestTab,
    on_select_subtab: impl Fn(ResponseSubtab, &MouseDownEvent, &mut Window, &mut App) + 'static + Clone,
    on_copy_body: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static + Clone,
) -> impl IntoElement {
    let test_summary = tab
        .response
        .as_ref()
        .and_then(|r| r.test_results.as_ref())
        .map(|tests| {
            let passed = tests.iter().filter(|t| t.passed).count();
            format!("Tests ({}/{})", passed, tests.len())
        })
        .unwrap_or_else(|| "Tests".to_string());

    let console_label = tab
        .response
        .as_ref()
        .and_then(|r| r.console_output.as_ref())
        .map(|logs| format!("Console ({})", logs.len()))
        .unwrap_or_else(|| "Console".to_string());

    let subtabs = [
        (ResponseSubtab::Body, "Body".to_string()),
        (ResponseSubtab::Headers, "Headers".to_string()),
        (ResponseSubtab::Cookies, "Cookies".to_string()),
        (ResponseSubtab::Tests, test_summary),
        (ResponseSubtab::Console, console_label),
        (ResponseSubtab::Timeline, "Timeline".to_string()),
    ];

    div()
        .flex()
        .flex_col()
        .size_full()
        .bg(theme.panel)
        .border_l_1()
        .border_color(theme.border_muted)
        // Response Subtab Navigation & Metrics Bar
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .px_3()
                .h(px(32.0))
                .border_b_1()
                .border_color(theme.border_muted)
                .bg(theme.panel)
                // Left: Tabs
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .children(subtabs.into_iter().map(|(subtab, label)| {
                            let is_active = tab.active_response_subtab == subtab;
                            let s = subtab;
                            let cb = on_select_subtab.clone();
                            div()
                                .px_2p5()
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
                                .hover(|st| st.text_color(theme.text_primary))
                                .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                                    cb(s, e, w, cx);
                                })
                                .child(label)
                        })),
                )
                // Right: Metrics (Status, Time, Size, Copy)
                .when_some(tab.response.as_ref(), |d, resp| {
                    let status_color = if resp.status >= 200 && resp.status < 300 {
                        theme.success
                    } else if resp.status >= 400 {
                        theme.error
                    } else {
                        theme.warning
                    };

                    let latency_color = if resp.time_ms < 200 {
                        theme.success
                    } else if resp.time_ms < 1000 {
                        theme.warning
                    } else {
                        theme.error
                    };

                    let copy_cb = on_copy_body.clone();

                    d.child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .text_size(px(11.0))
                            // Status code
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .child(
                                        div()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(status_color)
                                            .child(format!("{} {}", resp.status, resp.status_text)),
                                    ),
                            )
                            // Latency
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_color(theme.text_muted)
                                            .child("Time:"),
                                    )
                                    .child(
                                        div()
                                            .text_color(latency_color)
                                            .child(format!("{} ms", resp.time_ms)),
                                    ),
                            )
                            // Size
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_color(theme.text_muted)
                                            .child("Size:"),
                                    )
                                    .child(
                                        div()
                                            .text_color(theme.text_secondary)
                                            .child(format!("{} B", resp.size_bytes)),
                                    ),
                            )
                            // Copy button
                            .child(
                                div()
                                    .px_2()
                                    .py_0p5()
                                    .rounded(px(3.0))
                                    .bg(theme.panel_raised)
                                    .cursor_pointer()
                                    .text_color(theme.text_secondary)
                                    .hover(|s| s.bg(theme.border).text_color(theme.text_primary))
                                    .on_mouse_down(MouseButton::Left, move |e, w, cx| {
                                        copy_cb(e, w, cx);
                                    })
                                    .child("Copy 📋"),
                            ),
                    )
                }),
        )
        // Response Body Content or Empty State
        .child(
            div()
                .flex_1()
                .overflow_hidden()
                .child(match (&tab.response, tab.is_sending) {
                    (_, true) => div()
                        .flex()
                        .size_full()
                        .items_center()
                        .justify_center()
                        .gap_2()
                        .child(
                            div()
                                .text_size(px(13.0))
                                .text_color(theme.primary)
                                .child("Sending request..."),
                        )
                        .into_any_element(),
                    (Some(resp), false) => match tab.active_response_subtab {
                        ResponseSubtab::Body => div()
                            .size_full()
                            .p_3()
                            .overflow_y_scrollbar()
                            .bg(theme.bg)
                            .font_family("monospace")
                            .text_size(px(12.0))
                            .text_color(theme.text_primary)
                            .child(resp.body.clone())
                            .into_any_element(),
                        ResponseSubtab::Headers => div()
                            .size_full()
                            .p_3()
                            .overflow_y_scrollbar()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .children(resp.headers.iter().map(|(k, v)| {
                                div()
                                    .flex()
                                    .gap_2()
                                    .text_size(px(12.0))
                                    .child(
                                        div()
                                            .w(px(160.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(theme.text_secondary)
                                            .child(k.clone()),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .text_color(theme.text_primary)
                                            .child(v.clone()),
                                    )
                            }))
                            .into_any_element(),
                        ResponseSubtab::Tests => {
                            if let Some(tests) = resp.test_results.as_ref() {
                                let passed_count = tests.iter().filter(|t| t.passed).count();
                                let all_passed = passed_count == tests.len();

                                div()
                                    .size_full()
                                    .p_4()
                                    .overflow_y_scrollbar()
                                    .flex()
                                    .flex_col()
                                    .gap_3()
                                    // Test Summary Card
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .p_3()
                                            .rounded(px(6.0))
                                            .bg(theme.panel_raised)
                                            .border_1()
                                            .border_color(if all_passed {
                                                theme.success
                                            } else {
                                                theme.error
                                            })
                                            .child(
                                                div()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(if all_passed {
                                                        theme.success
                                                    } else {
                                                        theme.error
                                                    })
                                                    .child(format!(
                                                        "{} of {} tests passed",
                                                        passed_count,
                                                        tests.len()
                                                    )),
                                            ),
                                    )
                                    // Test List Items
                                    .children(tests.iter().map(|test| {
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap_1()
                                            .p_3()
                                            .rounded(px(6.0))
                                            .bg(theme.panel_raised)
                                            .border_1()
                                            .border_color(theme.border_muted)
                                            .child(
                                                div()
                                                    .flex()
                                                    .items_center()
                                                    .gap_2()
                                                    .child(
                                                        div()
                                                            .px_2()
                                                            .py_0p5()
                                                            .rounded(px(3.0))
                                                            .text_size(px(10.0))
                                                            .font_weight(FontWeight::BOLD)
                                                            .bg(if test.passed {
                                                                theme.success
                                                            } else {
                                                                theme.error
                                                            })
                                                            .text_color(theme.bg)
                                                            .child(if test.passed {
                                                                "✔ PASS"
                                                            } else {
                                                                "✖ FAIL"
                                                            }),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_size(px(12.0))
                                                            .font_weight(FontWeight::MEDIUM)
                                                            .text_color(theme.text_primary)
                                                            .child(test.name.clone()),
                                                    ),
                                            )
                                            .children(test.error.as_ref().map(|err| {
                                                div()
                                                    .mt_1()
                                                    .p_2()
                                                    .rounded(px(4.0))
                                                    .bg(theme.bg)
                                                    .border_1()
                                                    .border_color(theme.error)
                                                    .font_family("monospace")
                                                    .text_size(px(11.0))
                                                    .text_color(theme.error)
                                                    .child(err.clone())
                                            }))
                                    }))
                                    .into_any_element()
                            } else {
                                div()
                                    .p_4()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(theme.text_primary)
                                            .child("Test Results"),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(12.0))
                                            .text_color(theme.text_muted)
                                            .child("No test assertions executed for this request. Add assertions in the Scripts tab using:"),
                                    )
                                    .child(
                                        div()
                                            .p_3()
                                            .rounded(px(6.0))
                                            .bg(theme.bg)
                                            .border_1()
                                            .border_color(theme.border_muted)
                                            .font_family("monospace")
                                            .text_size(px(12.0))
                                            .text_color(theme.primary)
                                            .child("pm.test(\"Status code is 200\", () => {\n    pm.response.to.have.status(200);\n});"),
                                    )
                                    .into_any_element()
                            }
                        }
                        ResponseSubtab::Console => {
                            if let Some(logs) = resp.console_output.as_ref() {
                                div()
                                    .size_full()
                                    .p_3()
                                    .overflow_y_scrollbar()
                                    .bg(theme.bg)
                                    .font_family("monospace")
                                    .text_size(px(11.5))
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .children(logs.iter().enumerate().map(|(idx, line)| {
                                        let line_color = if line.contains("[error]")
                                            || line.contains("Error")
                                        {
                                            theme.error
                                        } else if line.contains("[warn]") {
                                            theme.warning
                                        } else {
                                            theme.text_primary
                                        };

                                        div()
                                            .flex()
                                            .gap_2()
                                            .child(
                                                div()
                                                    .w(px(24.0))
                                                    .text_color(theme.text_muted)
                                                    .child(format!("{}", idx + 1)),
                                            )
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .text_color(line_color)
                                                    .child(line.clone()),
                                            )
                                    }))
                                    .into_any_element()
                            } else {
                                div()
                                    .p_4()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(theme.text_primary)
                                            .child("Script Console"),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(12.0))
                                            .text_color(theme.text_muted)
                                            .child("No console logs captured. Use console.log(...) in your scripts to inspect data:"),
                                    )
                                    .child(
                                        div()
                                            .p_3()
                                            .rounded(px(6.0))
                                            .bg(theme.bg)
                                            .border_1()
                                            .border_color(theme.border_muted)
                                            .font_family("monospace")
                                            .text_size(px(12.0))
                                            .text_color(theme.primary)
                                            .child("console.log(\"Response body:\", pm.response.json());"),
                                    )
                                    .into_any_element()
                            }
                        }
                        ResponseSubtab::Cookies => {
                            if !resp.cookies.is_empty() {
                                div()
                                    .size_full()
                                    .p_3()
                                    .overflow_y_scrollbar()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .children(resp.cookies.iter().map(|c| {
                                        div()
                                            .flex()
                                            .gap_2()
                                            .text_size(px(12.0))
                                            .child(
                                                div()
                                                    .w(px(140.0))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(theme.text_secondary)
                                                    .child(c.name.clone()),
                                            )
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .text_color(theme.text_primary)
                                                    .child(c.value.clone()),
                                            )
                                    }))
                                    .into_any_element()
                            } else {
                                div()
                                    .p_4()
                                    .text_size(px(12.0))
                                    .text_color(theme.text_muted)
                                    .child("No cookies received with this response.")
                                    .into_any_element()
                            }
                        }
                        ResponseSubtab::Timeline => div()
                            .p_4()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(
                                div()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(theme.text_primary)
                                    .child("Network Timing & Metrics"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .p_3()
                                    .rounded(px(6.0))
                                    .bg(theme.panel_raised)
                                    .border_1()
                                    .border_color(theme.border_muted)
                                    .child(div().flex().justify_between().text_size(px(12.0)).child(div().text_color(theme.text_secondary).child("Total Latency")).child(div().text_color(theme.text_primary).font_weight(FontWeight::BOLD).child(format!("{} ms", resp.time_ms))))
                                    .child(div().flex().justify_between().text_size(px(12.0)).child(div().text_color(theme.text_secondary).child("Payload Size")).child(div().text_color(theme.text_primary).font_weight(FontWeight::BOLD).child(format!("{} bytes", resp.size_bytes))))
                                    .child(div().flex().justify_between().text_size(px(12.0)).child(div().text_color(theme.text_secondary).child("Status")).child(div().text_color(theme.success).font_weight(FontWeight::BOLD).child(format!("{} {}", resp.status, resp.status_text)))),
                            )
                            .into_any_element(),
                        ResponseSubtab::History => div()
                            .p_4()
                            .text_size(px(12.0))
                            .text_color(theme.text_muted)
                            .child("Request history tracking enabled.")
                            .into_any_element(),
                    },
                    (None, false) => div()
                        .flex()
                        .flex_col()
                        .size_full()
                        .items_center()
                        .justify_center()
                        .gap_2()
                        .child(
                            div()
                                .text_size(px(24.0))
                                .child("⚡"),
                        )
                        .child(
                            div()
                                .text_size(px(13.0))
                                .text_color(theme.text_muted)
                                .child("Send a request to inspect response status, headers, and body"),
                        )
                        .into_any_element(),
                }),
        )
}
