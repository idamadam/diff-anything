use blitz_traits::node_id::NodeId;
use markup5ever::local_name;
use parley::{FloatedBox, FontContext, InlineBox, LayoutContext, WhiteSpaceCollapse};
use style::{
    computed_values::position::T as PositionProperty,
    values::{
        computed::{Display, Float},
        specified::box_::{DisplayInside, DisplayOutside},
    },
};
use stylo_taffy::CopyStyleGetters;

use crate::{
    NodeData,
    layout::list::BULLET_FONT_FAMILY,
    layout::replaced::is_inline_box_element,
    node::{
        InlineLayoutBox, InlineLayoutBoxKind, ListItemLayout, ListItemLayoutPosition, Marker,
        TextBrush, TextLayout,
    },
    text::parley::stylo_to_parley,
};
use parley_web::{CaseTransform, InlineBuilder, InlineBuilderScratch};

type Builder<'a> = InlineBuilder<'a, TextBrush>;

pub(crate) fn build_inline_layout_into(
    nodes: &crate::NodeTree,
    layout_ctx: &mut LayoutContext<TextBrush>,
    font_ctx: &mut FontContext,
    inline_scratch: &mut InlineBuilderScratch,
    text_layout: &mut TextLayout,
    scale: f32,
    inline_context_root_node_id: NodeId,
) {
    // Get the inline context's root node's text styles
    let root_node = &nodes[inline_context_root_node_id];
    let root_node_style = root_node.primary_styles().or_else(|| {
        root_node
            .parent
            .and_then(|parent_id| nodes[parent_id].primary_styles())
    });

    let parley_style = root_node_style
        .as_ref()
        .map(|s| stylo_to_parley::style(inline_context_root_node_id, s))
        .unwrap_or_else(|| parley::TextStyle {
            white_space_collapse: WhiteSpaceCollapse::Collapse,
            ..Default::default()
        });

    let text_transform = root_node_style
        .as_deref()
        .map(|s| stylo_to_parley::case_transform(s))
        .unwrap_or(CaseTransform::NONE);

    let runs = layout_ctx.style_run_builder(font_ctx, scale, true);
    let mut builder = InlineBuilder::new(
        runs,
        inline_scratch,
        parley_style,
        text_transform,
        std::mem::take(&mut text_layout.text),
    );
    if let Some(style) = root_node_style.as_deref() {
        builder.set_base_direction(stylo_to_parley::base_direction(
            style.clone_direction(),
            style.clone_unicode_bidi(),
        ));
    }

    // Render position-inside list items
    if let Some(ListItemLayout {
        marker,
        position: ListItemLayoutPosition::Inside,
        ..
    }) = root_node
        .element_data()
        .and_then(|el| el.list_item_data.as_deref())
    {
        let marker_id = inline_context_root_node_id.as_u64();
        match marker {
            // Bullet glyphs live in the bundled bullet font. The position-outside
            // path already asks for it; without the same span here a marker like
            // disclosure-closed (U+25B8) falls back to the element's own font and
            // renders as a missing glyph.
            Marker::Char(char) => {
                builder.push_modified_span(
                    [parley::StyleProperty::FontFamily(BULLET_FONT_FAMILY.into())],
                    CaseTransform::NONE,
                );
                builder.push_generated_text(marker_id, &format!("{char} "));
                builder.pop_span();
            }
            Marker::String(str) => builder.push_generated_text(marker_id, str),
        }
    };
    // The marker is a separate box, so words in the content don't continue from it.
    builder.push_word_boundary();
    let boxes = &mut text_layout.boxes;
    boxes.clear();

    build_inline_children(&mut builder, boxes, nodes, root_node);

    let (text, offset_map) = builder.build_into(&mut text_layout.layout);
    text_layout.text = text;
    text_layout.offset_map = offset_map;
    return;

    fn build_inline_children(
        builder: &mut Builder,
        boxes: &mut Vec<InlineLayoutBox>,
        nodes: &crate::NodeTree,
        node: &crate::Node,
    ) {
        if let Some(before_id) = node.before() {
            build_inline_layout_recursive(builder, boxes, nodes, before_id);
        }
        for &child_id in node.children.iter() {
            build_inline_layout_recursive(builder, boxes, nodes, child_id);
        }
        if let Some(after_id) = node.after() {
            build_inline_layout_recursive(builder, boxes, nodes, after_id);
        }
    }

    fn build_inline_layout_recursive(
        builder: &mut Builder,
        boxes: &mut Vec<InlineLayoutBox>,
        nodes: &crate::NodeTree,
        node_id: NodeId,
    ) {
        let node = &nodes[node_id];

        let style = node.primary_styles();
        let style = style.as_ref();

        let text_transform = style
            .map(|s| stylo_to_parley::case_transform(s))
            .unwrap_or(CaseTransform::NONE);

        match &node.data {
            NodeData::Element(element_data) | NodeData::AnonymousBlock(element_data) => {
                // if the input type is hidden, hide it
                if *element_data.name.local == *"input" {
                    if let Some("hidden") = element_data.kind().as_deref() {
                        return;
                    }
                }

                let display = node.display_style().unwrap_or(Display::inline());
                let tag_name = &element_data.name.local;
                match (display.outside(), display.inside()) {
                    (DisplayOutside::None, DisplayInside::None) => {}
                    (DisplayOutside::None, DisplayInside::Contents) => {
                        let properties = style.map(|s| {
                            [
                                parley::StyleProperty::WhiteSpaceCollapse(
                                    stylo_to_parley::white_space_collapse(
                                        s.clone_white_space_collapse(),
                                    ),
                                ),
                                parley::StyleProperty::TextWrapMode(
                                    stylo_to_parley::text_wrap_mode(s.clone_text_wrap_mode()),
                                ),
                                parley::StyleProperty::CollapsedSpace(
                                    stylo_to_parley::collapsed_space(s.clone_text_transform()),
                                ),
                            ]
                        });
                        builder
                            .push_modified_span(properties.into_iter().flatten(), text_transform);
                        build_inline_children(builder, boxes, nodes, node);
                        builder.pop_span();
                    }
                    (DisplayOutside::Inline, DisplayInside::Flow)
                        if !is_inline_box_element(tag_name) =>
                    {
                        if *tag_name == local_name!("br") {
                            // diff-anything: a span of its own, for how tall it is.
                            if let Some(s) = style {
                                builder.push_span(stylo_to_parley::style(node.id, s), text_transform);
                            }
                            builder.push_line_break(node_id.as_u64());
                            if style.is_some() {
                                builder.pop_span();
                            }
                        } else if node.before().is_some()
                            || !node.children.is_empty()
                            || node.after().is_some()
                        {
                            let style = style
                                .map(|s| stylo_to_parley::style(node.id, s))
                                .unwrap_or_else(|| parley::TextStyle {
                                    white_space_collapse: WhiteSpaceCollapse::Collapse,
                                    ..Default::default()
                                });
                            builder.push_span(style, text_transform);
                            // diff-anything: the margin, border and padding of what CSS puts before or after an element.
                            // Those of elements come as text of ours: see `room_of`.
                            let sides = if made(nodes, node) && !node.children.iter().any(|c| nodes[*c].text_data().is_some_and(|t| t.content == "\u{a0}")) { rooms(node) } else { (0.0, 0.0) };
                            let room = |builder: &mut Builder, wide: f32, after: bool| if wide != 0.0 {
                                builder.push_modified_span([parley::StyleProperty::FontSize(0.0), parley::StyleProperty::LineHeight(parley::LineHeight::Absolute(0.0)), parley::StyleProperty::LetterSpacing(wide), holds(after)], CaseTransform::NONE);
                                builder.push_room(node_id.as_u64(), "\u{a0}", after);
                                builder.pop_span();
                            };
                            room(builder, sides.0, false);
                            build_inline_children(builder, boxes, nodes, node);
                            room(builder, sides.1, true);
                            builder.pop_span();
                        } else if let Some(s) = style {
                            // diff-anything: where an element with nothing in it stands.
                            builder.push_span(stylo_to_parley::style(node.id, s), text_transform);
                            builder.push_out_of_flow_box(node_id.as_u64());
                            builder.pop_span();
                        }
                    }
                    (_, _) => {
                        let id = node_id.as_u64();
                        let position = style
                            .map(|s| s.clone_position())
                            .unwrap_or(PositionProperty::Static);
                        let float = style.map(|s| s.clone_float()).unwrap_or(Float::None);
                        let (kind, text_index) = if position.is_absolutely_positioned() {
                            (
                                InlineLayoutBoxKind::Absolute,
                                builder.push_out_of_flow_box(id),
                            )
                        } else if cfg!(feature = "floats") && float.is_floating() {
                            let floated_box = FloatedBox { id, index: 0 };
                            (
                                InlineLayoutBoxKind::Floated,
                                builder.push_floated_box(id, floated_box),
                            )
                        } else {
                            let inline_box = InlineBox {
                                id,
                                index: 0,
                                width: 0.0,
                                height: 0.0,
                                baseline: None,
                                vertical_align: style
                                    .map(|s| stylo_to_parley::vertical_align(s))
                                    .unwrap_or_default(),
                            };
                            (
                                InlineLayoutBoxKind::Inline,
                                builder.push_inline_box(id, inline_box),
                            )
                        };
                        boxes.push(InlineLayoutBox {
                            node_id,
                            text_index,
                            kind,
                        });
                    }
                };
            }
            NodeData::Text(data) => match room_of(nodes, node, &data.content) {
                Some(after) => {
                    builder.push_modified_span([holds(after)], CaseTransform::NONE);
                    builder.push_room(node_id.as_u64(), &data.content, after);
                    builder.pop_span();
                }
                None => builder.push_text(node_id.as_u64(), &data.content),
            },
            NodeData::Comment { .. } => {
                // node.remove_damage(CONSTRUCT_DESCENDENT | CONSTRUCT_FC | CONSTRUCT_BOX);
            }
            NodeData::Document(_) => unreachable!(),
        }
    }
}

/// diff-anything: whether this is what stands for the margin, border and padding of a span, before it or after it: one
/// no-break space without a size.
fn room_of(nodes: &crate::NodeTree, node: &crate::Node, text: &str) -> Option<bool> {
    let made = &nodes[node.parent.filter(|_| text == "\u{a0}")?];
    let of = &nodes[made.parent?];
    let after = of.after() == Some(made.id);
    // The white space before an element with nothing in it is not its own.
    let bare = of.children.iter().all(|c| nodes[*c].text_data().is_some_and(|t| t.content.is_empty()) || (!nodes[*c].is_element() && !nodes[*c].is_text_node()));
    (after || of.before() == Some(made.id)).then_some(after && !bare).filter(|_| {
        made.primary_styles().is_some_and(|s| s.slow_clone_font_size().used_size().px() == 0.0)
    })
}

/// diff-anything: tells the room at the end of a span, which no line starts with, from that at its start.
fn holds(after: bool) -> parley::StyleProperty<'static, crate::node::TextBrush> {
    parley::StyleProperty::OverflowWrap(if after { parley::OverflowWrap::Anywhere } else { parley::OverflowWrap::Normal })
}

/// diff-anything: whether this is what CSS puts before or after an element.
fn made(nodes: &crate::NodeTree, node: &crate::Node) -> bool {
    node.parent.is_some_and(|up| nodes[up].before() == Some(node.id) || nodes[up].after() == Some(node.id))
}

/// diff-anything: the margin, border and padding to the left and right of a span.
fn rooms(node: &crate::Node) -> (f32, f32) {
    let style = node.layout_style();
    use taffy::{CoreStyle, ResolveOrZero};
    let (m, p, b) = (style.margin(), style.padding(), style.border());
    let px = crate::layout::resolve_calc_value;
    (
        m.left.resolve_or_zero(Some(0.0), px) + p.left.resolve_or_zero(Some(0.0), px) + b.left.resolve_or_zero(Some(0.0), px),
        m.right.resolve_or_zero(Some(0.0), px) + p.right.resolve_or_zero(Some(0.0), px) + b.right.resolve_or_zero(Some(0.0), px),
    )
}
