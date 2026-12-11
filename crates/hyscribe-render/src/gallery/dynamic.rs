// SPDX-License-Identifier: AGPL-3.0-or-later

//! A gallery that gets its images at render time (`dynamicContent`) and the
//! `randomOrder` shuffle of its images.

use hyscribe_kses::{esc_attr, esc_url, safecss_filter_attr};
use hyscribe_model::{Post, PostQuery, StatusFilter};
use hyscribe_phpser::{Key, Value, is_empty_string};

use crate::attachment::{ImageOptions, attachment_url, wp_get_attachment_image};
use crate::blocks::Block;
use crate::figure::Figures;
use crate::kses::wp_kses_post;
use crate::permalinks::permalink;
use crate::query_loop::order_by;
use crate::template::Renderer;

/// The most images a gallery shows from its source, as the editor's query.
const MAX_IMAGES: u32 = 100;

impl Renderer<'_> {
    /// The gallery `<figure>` `block_core_gallery_render()` builds from the
    /// images of `attributes`' `dynamicContent`, with `caption` (the saved
    /// markup, a bare figcaption or nothing) after them; `None` when no image
    /// resolves, which renders nothing.
    pub(super) fn dynamic_gallery(
        &mut self,
        block: &Block,
        attributes: &Value,
        flex: bool,
        caption: &[u8],
    ) -> Option<Vec<u8>> {
        let source = attributes.get_str("dynamicContent")?;
        let ids = self.dynamic_source(source);
        if ids.is_empty() {
            return None;
        }
        let images: Vec<u8> = ids
            .into_iter()
            .flat_map(|id| self.dynamic_image(id, attributes))
            .collect();
        let mut classes = "wp-block-gallery has-nested-images".to_string();
        if flex {
            match attributes.get_str("columns").filter(|c| **c != Value::Null) {
                Some(columns) => classes.push_str(&format!(" columns-{}", columns.to_int())),
                None => classes.push_str(" columns-default"),
            }
            if attributes
                .get_str("imageCrop")
                .is_none_or(|crop| *crop == Value::Null || !crop.is_empty())
            {
                classes.push_str(" is-cropped");
            }
        }
        let wrapper = crate::supports::get_block_wrapper_attributes(
            "core/gallery",
            block.attrs.as_deref().unwrap_or_default(),
            &[("class", Value::String(classes.into_bytes()))],
            &self.context.theme.global,
        );
        Some(
            [
                format!("<figure {wrapper}>").as_bytes(),
                &images,
                caption,
                b"</figure>",
            ]
            .concat(),
        )
    }

    /// `block_core_gallery_resolve_dynamic_source()`: the ids of the images.
    fn dynamic_source(&self, source: &Value) -> Vec<u64> {
        // `switch` compares loosely, so `true` is every name.
        let known = match source.get_str("source") {
            Some(Value::String(name)) => name == b"core/attached-media",
            Some(Value::Bool(true)) => true,
            _ => false,
        };
        let Some(post) = self.context.post_id.filter(|id| known && *id != 0) else {
            return Vec::new();
        };
        let args = source
            .get_str("args")
            .filter(|args| args.as_array().is_some());
        let arg = |name: &str| args.and_then(|args| args.get_str(name));
        let orderby = match arg("orderBy") {
            Some(Value::String(by)) if by == b"title" => "title",
            _ => "date",
        };
        let ascending = matches!(arg("order"), Some(Value::String(order)) if order.eq_ignore_ascii_case(b"asc"));
        let mut query = PostQuery {
            post_types: vec!["attachment".into()],
            statuses: vec![StatusFilter {
                status: "inherit".into(),
                author: None,
                post_type: None,
            }],
            mime_types: vec!["image/%".into()],
            parents: vec![post],
            limit: MAX_IMAGES,
            ..PostQuery::default()
        };
        query.order = order_by(&Value::String(orderby.into()), ascending, &query);
        self.context
            .site
            .query(&query)
            .iter()
            .map(|p: &Post| p.id)
            .collect()
    }

    /// `block_core_gallery_render_dynamic_image()`: the image block of one
    /// attachment, empty when it has no image.
    fn dynamic_image(&mut self, id: u64, attributes: &Value) -> Vec<u8> {
        let site = self.context.site;
        let text = |name: &str, default: &str| {
            attributes
                .get_str(name)
                .filter(|value| **value != Value::Null)
                .map_or_else(|| default.as_bytes().to_vec(), Value::to_php_string)
        };
        let size = String::from_utf8_lossy(&text("sizeSlug", "large")).into_owned();
        let ratio = text("aspectRatio", "auto");
        let ratioed = !is_empty_string(&ratio) && ratio != b"auto";
        let mut attr = vec![("class", format!("wp-image-{id}").into_bytes())];
        if ratioed {
            // The same filter every inline style goes through, so a value
            // cannot break out of the attribute.
            let style = [&b"aspect-ratio:"[..], &ratio, b";object-fit:cover;"].concat();
            attr.push(("style", safecss_filter_attr(&style)));
        }
        let markup = wp_get_attachment_image(
            site,
            &self.context.loading,
            id,
            &size,
            &attr,
            &ImageOptions::default(),
        );
        if markup.is_empty() {
            return Vec::new();
        }
        let mut image = vec![
            ("id", Value::Int(i64::try_from(id).unwrap_or_default())),
            ("data-id", Value::String(id.to_string().into_bytes())),
            ("sizeSlug", Value::String(size.clone().into_bytes())),
        ];
        let link = self.dynamic_link(id, attributes);
        let href = lookup_href(&link);
        let (target, rel) = (
            link.iter().find(|(name, _)| *name == "linkTarget"),
            link.iter().find(|(name, _)| *name == "rel"),
        );
        let mut markup = match &href {
            Some(href) => {
                let attr = |name: &str, value: Option<&(&str, Value)>| {
                    value.map_or(String::new(), |(_, value)| {
                        format!(" {name}=\"{}\"", esc_attr(&value.to_php_string()))
                    })
                };
                [
                    &b"<a href=\""[..],
                    &esc_url(href),
                    format!("\"{}{}>", attr("target", target), attr("rel", rel)).as_bytes(),
                    &markup,
                    b"</a>",
                ]
                .concat()
            }
            None => markup,
        };
        image.extend(link);
        if ratioed {
            image.push(("aspectRatio", Value::String(ratio)));
            image.push(("scale", Value::String(b"cover".to_vec())));
        }
        // The raw caption, as the editor's preview builds it.
        let caption = site.post(id).map(|post| post.excerpt).unwrap_or_default();
        if !caption.is_empty() {
            markup.extend_from_slice(b"<figcaption class=\"wp-element-caption\">");
            markup.extend(wp_kses_post(&caption, &self.context.upload_host()));
            markup.extend_from_slice(b"</figcaption>");
        }
        let figure = [
            format!(
                "<figure class=\"wp-block-image size-{}\">",
                esc_attr(size.as_bytes())
            )
            .as_bytes(),
            &markup,
            b"</figure>",
        ]
        .concat();
        let block = Block {
            name: Some("core/image".into()),
            attrs: Some(
                image
                    .into_iter()
                    .map(|(name, value)| (Key::String(name.as_bytes().to_vec()), value))
                    .collect(),
            ),
            inner_blocks: Vec::new(),
            inner_html: figure.clone(),
            inner_content: vec![Some(figure)],
        };
        self.block(&block)
    }

    /// `block_core_gallery_dynamic_image_link_attributes()`: the image
    /// attributes the gallery's `linkTo` and `linkTarget` give one image.
    fn dynamic_link(&self, id: u64, attributes: &Value) -> Vec<(&'static str, Value)> {
        let site = self.context.site;
        let string = |text: &str| Value::String(text.as_bytes().to_vec());
        let link_to = match attributes.get_str("linkTo") {
            Some(Value::String(link_to)) => link_to.as_slice(),
            _ => b"none",
        };
        let mut link = Vec::new();
        match link_to {
            b"media" | b"file" => {
                link.push((
                    "href",
                    attachment_url(site, id).map_or(Value::Bool(false), Value::String),
                ));
                link.push(("linkDestination", string("media")));
            }
            b"attachment" | b"post" => {
                link.push((
                    "href",
                    site.post(id).map_or(Value::Bool(false), |post| {
                        Value::String(permalink(site, &post))
                    }),
                ));
                link.push(("linkDestination", string("attachment")));
            }
            b"lightbox" => {
                link.push(("linkDestination", string("none")));
                link.push((
                    "lightbox",
                    Value::Array(vec![(Key::String(b"enabled".to_vec()), Value::Bool(true))]),
                ));
            }
            _ => {}
        }
        let linked = lookup_href(&link).is_some();
        if linked && attributes.get_str("linkTarget") == Some(&string("_blank")) {
            link.push(("linkTarget", string("_blank")));
            link.push(("rel", string("noopener")));
        }
        link
    }
}

/// The `href` of link attributes, as text.
fn lookup_href(link: &[(&str, Value)]) -> Option<Vec<u8>> {
    link.iter()
        .find_map(|(name, value)| (*name == "href").then(|| value.to_php_string()))
        .filter(|href| !is_empty_string(href))
}

/// The `randomOrder` shuffle: the gallery's image figures, in `html`, in
/// an order `below` draws; it gives a number under its argument.
pub(super) fn shuffle_images(html: &[u8], mut below: impl FnMut(usize) -> usize) -> Vec<u8> {
    let spans: Vec<(usize, usize)> = Figures::new(html, b"wp-block-image", false).collect();
    let mut images: Vec<&[u8]> = spans
        .iter()
        .map(|&(start, end)| html.get(start..end).unwrap_or_default())
        .collect();
    for at in (1..images.len()).rev() {
        images.swap(at, below(at + 1));
    }
    let mut out = Vec::with_capacity(html.len());
    let mut from = 0;
    for (&(start, end), image) in spans.iter().zip(images) {
        out.extend_from_slice(html.get(from..start).unwrap_or_default());
        out.extend_from_slice(image);
        from = end;
    }
    out.extend_from_slice(html.get(from..).unwrap_or_default());
    out
}

/// A number under `n`, drawn at random.
pub(super) fn random_below(n: usize) -> usize {
    use std::hash::{BuildHasher, RandomState};
    let drawn = RandomState::new().hash_one(n) % u64::try_from(n).unwrap_or(1);
    usize::try_from(drawn).unwrap_or_default()
}
