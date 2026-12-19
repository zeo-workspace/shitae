//! The drawing part of Zeo's `context_usage_card.rs` (patch 0114, Zeo 0.64.0's tree), as written
//! by hand: the reference the redrawn card must match. Only the data access is changed, to read
//! the same props as the generated view.

use gpui::{App, Div, Hsla};
use ui::{IconButton, IconName, IconSize, Label, LabelSize, Tooltip, prelude::*};

use crate::generated::context_usage::{ContextUsageCategoriesItem, ContextUsageProps};

pub fn context_usage(props: &ContextUsageProps, cx: &App) -> Div {
    let colors = cx.theme().colors();
    let header = h_flex()
        .w_full()
        .justify_between()
        .child(
            h_flex()
                .gap_2()
                .child(Label::new("Context Usage").size(LabelSize::Small))
                .child(
                    Button::new("context-usage-view-report", "View Report")
                        .label_size(LabelSize::Small)
                        .color(Color::Muted)
                        .disabled(!props.ready)
                        .tooltip(Tooltip::text("Open the full report in an editor tab")),
                ),
        )
        .child(
            IconButton::new("context-usage-hide", IconName::Dash)
                .icon_size(IconSize::Small)
                .icon_color(Color::Muted)
                .aria_label("Hide Context Usage")
                .tooltip(Tooltip::text("Hide Context Usage")),
        );
    let body = if props.ready {
        body(props, cx)
    } else if props.failed {
        Label::new(props.note.clone())
            .size(LabelSize::Small)
            .color(Color::Error)
            .into_any_element()
    } else {
        Label::new(props.note.clone())
            .size(LabelSize::Small)
            .color(Color::Muted)
            .into_any_element()
    };
    v_flex()
        .p_2()
        .gap_1p5()
        .rounded_md()
        .border_1()
        .border_color(colors.border)
        .bg(colors.panel_background)
        .shadow_sm()
        .child(header)
        .child(body)
}

fn body(props: &ContextUsageProps, cx: &App) -> AnyElement {
    let colors = cx.theme().colors();
    let bar = h_flex()
        .w_full()
        .h(px(6.))
        .gap_px()
        .rounded_sm()
        .overflow_hidden()
        .bg(colors.element_background)
        .children(
            props
                .categories
                .iter()
                .map(|category| (category.share as f32 / 10_000., paint(category, cx)))
                .filter(|(fraction, _)| *fraction > 0.)
                .map(|(fraction, paint)| {
                    div().h_full().w(relative(fraction)).flex_none().bg(paint)
                }),
        );
    let rows = props
        .categories
        .iter()
        .enumerate()
        .map(|(ix, category)| row(ix, category, cx));
    v_flex()
        .gap_1p5()
        .child(
            h_flex()
                .w_full()
                .justify_between()
                .child(
                    Label::new(props.full.clone())
                        .size(LabelSize::XSmall)
                        .color(Color::Muted),
                )
                .child(
                    Label::new(props.tokens.clone())
                        .size(LabelSize::XSmall)
                        .color(Color::Muted),
                ),
        )
        .child(bar)
        .child(v_flex().children(rows))
        .when(props.estimated, |this| {
            this.child(
                Label::new(
                    "Estimated while the agent works. Reopen the card when the turn ends \
                     for the full count.",
                )
                .size(LabelSize::XSmall)
                .color(Color::Muted),
            )
        })
        .into_any_element()
}

fn row(ix: usize, category: &ContextUsageCategoriesItem, cx: &App) -> impl IntoElement {
    h_flex()
        .id(("context-usage-row", ix))
        .w_full()
        .px_1()
        .py_0p5()
        .justify_between()
        .rounded_sm()
        .hover(|style| style.bg(cx.theme().colors().element_hover))
        .child(
            h_flex()
                .gap_2()
                .child(
                    div()
                        .size(px(10.))
                        .rounded_xs()
                        .flex_none()
                        .bg(paint(category, cx)),
                )
                .child(Label::new(category.name.clone()).size(LabelSize::Small)),
        )
        .child(
            Label::new(category.tokens.clone())
                .size(LabelSize::Small)
                .color(Color::Muted),
        )
}

fn paint(category: &ContextUsageCategoriesItem, cx: &App) -> Hsla {
    let Ok(slot) = usize::try_from(category.paint) else {
        return cx.theme().colors().text_muted;
    };
    let accents = &cx.theme().accents().0;
    if accents.is_empty() {
        cx.theme().colors().text_accent
    } else {
        accents[slot % accents.len()]
    }
}
