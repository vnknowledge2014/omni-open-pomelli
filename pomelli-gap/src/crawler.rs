use std::collections::{BTreeSet, HashMap};
use std::time::Duration;

use gap_net::HttpRequest;
use http::header::ACCEPT;
use regex::Regex;
use serde_json::{Value, json};

use crate::providers::build_public_crawler_client;

#[derive(Debug, Clone)]
pub struct CrawlResult {
    pub final_url: String,
    pub title: String,
    pub site_name: String,
    pub description: String,
    pub logo_url: String,
    pub hero_images: Vec<String>,
    pub css_colors: Vec<String>,
    pub css_fonts: Vec<String>,
    pub socials: Value,
    pub cta_links: Vec<Value>,
    pub products: Vec<Value>,
    pub text_excerpt: String,
    pub preview_svg: String,
}

#[must_use]
pub fn normalize_url(raw: &str) -> String {
    let t = raw.trim();
    if t.is_empty() {
        return String::new();
    }
    let lower = t.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        t.to_owned()
    } else {
        format!("https://{t}")
    }
}

pub fn escape_xml(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

#[must_use]
pub fn build_website_preview_svg(
    name: &str,
    tagline: &str,
    url: &str,
    bg: &str,
    accent: &str,
    text: &str,
) -> String {
    let safe_bg = if bg.is_empty() { "#181c04" } else { bg };
    let safe_accent = if accent.is_empty() { "#c5d18c" } else { accent };
    let safe_text = if text.is_empty() { "#f5f5f0" } else { text };
    let short_url: String = url.chars().take(56).collect();
    let short_name: String = name.chars().take(28).collect();
    let short_tag: String = tagline.chars().take(62).collect();
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 360" width="640" height="360">
  <defs>
    <linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="{}"/>
      <stop offset="100%" stop-color="#131314"/>
    </linearGradient>
    <radialGradient id="a" cx="80%" cy="20%" r="55%">
      <stop offset="0%" stop-color="{}" stop-opacity="0.38"/>
      <stop offset="100%" stop-color="{}" stop-opacity="0"/>
    </radialGradient>
  </defs>
  <rect width="640" height="360" rx="16" fill="url(#g)"/>
  <rect width="640" height="360" rx="16" fill="url(#a)"/>
  <rect x="28" y="24" width="584" height="36" rx="10" fill="rgba(255,255,255,0.06)"/>
  <circle cx="48" cy="42" r="5" fill="#ff5f57"/>
  <circle cx="64" cy="42" r="5" fill="#febc2e"/>
  <circle cx="80" cy="42" r="5" fill="#28c840"/>
  <text x="108" y="47" fill="{}" fill-opacity="0.72" font-family="system-ui, sans-serif" font-size="13">{}</text>
  <text x="44" y="150" fill="{}" font-family="Georgia, serif" font-style="italic" font-size="40">{}</text>
  <text x="44" y="190" fill="{}" fill-opacity="0.8" font-family="system-ui, sans-serif" font-size="16">{}</text>
  <rect x="44" y="220" width="144" height="40" rx="20" fill="{}"/>
  <text x="116" y="245" text-anchor="middle" fill="#131314" font-family="system-ui, sans-serif" font-weight="600" font-size="13">Explore Brand</text>
  <rect x="44" y="288" width="170" height="46" rx="10" fill="rgba(255,255,255,0.08)"/>
  <rect x="234" y="288" width="170" height="46" rx="10" fill="rgba(255,255,255,0.08)"/>
  <rect x="424" y="288" width="170" height="46" rx="10" fill="rgba(255,255,255,0.08)"/>
</svg>"##,
        escape_xml(safe_bg),
        escape_xml(safe_accent),
        escape_xml(safe_accent),
        escape_xml(safe_text),
        escape_xml(&short_url),
        escape_xml(safe_text),
        escape_xml(&short_name),
        escape_xml(safe_text),
        escape_xml(&short_tag),
        escape_xml(safe_accent),
    )
}

pub async fn fetch_public_html(raw_url: &str, timeout: Duration) -> Result<(String, String), String> {
    let url = normalize_url(raw_url);
    if url.is_empty() {
        return Err("URL is empty".to_owned());
    }
    let client = build_public_crawler_client(timeout)?;
    let req = HttpRequest::get(&url)
        .with_timeout(timeout)
        .with_max_redirects(3)
        .with_header(ACCEPT, http::HeaderValue::from_static("text/html,application/xhtml+xml,*/*;q=0.8"))
        .with_header_str(
            "User-Agent",
            "Mozilla/5.0 (compatible; PomelliGAP/2.2; +https://github.com/vnknowledge2014/GraphProtocol)",
        )
        .map_err(|e| e.to_string())?;
    let resp = client
        .send(req)
        .await
        .map_err(|e| format!("fetch `{url}` failed: {e}"))?;
    if !resp.status.is_success() {
        return Err(format!("HTTP {} from `{url}`", resp.status.as_u16()));
    }
    let html = String::from_utf8_lossy(&resp.body).into_owned();
    Ok((url, html))
}

pub async fn crawl_website(raw_url: &str) -> Result<CrawlResult, String> {
    let (final_url, html) = fetch_public_html(raw_url, Duration::from_secs(12)).await?;
    Ok(parse_html_snapshot(&final_url, &html))
}

#[must_use]
pub fn parse_html_snapshot(final_url: &str, html: &str) -> CrawlResult {
    let title = extract_meta(html, "property", "og:title")
        .or_else(|| extract_tag_text(html, "title"))
        .unwrap_or_else(|| host_of(final_url));
    let site_name = extract_meta(html, "property", "og:site_name")
        .unwrap_or_else(|| {
            title
                .split(['|', '-', '–', '—'])
                .next()
                .map_or_else(|| host_of(final_url), |s| s.trim().to_owned())
        });
    let description = extract_meta(html, "property", "og:description")
        .or_else(|| extract_meta(html, "name", "description"))
        .unwrap_or_default();
    let mut hero_images = Vec::new();
    let mut seen_imgs = BTreeSet::new();
    if let Some(og_img) = extract_meta(html, "property", "og:image") {
        let abs = resolve_relative(&og_img, final_url);
        if !abs.is_empty() && seen_imgs.insert(abs.clone()) {
            hero_images.push(abs);
        }
    }
    if let Ok(re) = Regex::new(r#"(?i)<img[^>]+src=["']([^"']+)["']"#) {
        for cap in re.captures_iter(html) {
            if hero_images.len() >= 12 {
                break;
            }
            let raw = cap.get(1).map_or("", |m| m.as_str());
            let abs = resolve_relative(raw, final_url);
            if !abs.is_empty()
                && !abs.to_ascii_lowercase().contains(".svg")
                && !abs.to_ascii_lowercase().contains("pixel")
                && seen_imgs.insert(abs.clone())
            {
                hero_images.push(abs);
            }
        }
    }
    let logo_url = hero_images
        .iter()
        .find(|u| u.to_ascii_lowercase().contains("logo"))
        .cloned()
        .unwrap_or_default();

    let css_colors = extract_hex_colors(html);
    let css_fonts = extract_font_families(html);
    let text_excerpt: String = strip_html_to_text(html).chars().take(6500).collect();

    let mut products = Vec::new();
    if let Ok(re) = Regex::new(r#"(?is)<script[^>]+type=["']application/ld\+json["'][^>]*>(.*?)</script>"#) {
        for cap in re.captures_iter(html) {
            let raw_json = cap.get(1).map_or("", |m| m.as_str());
            if let Ok(val) = serde_json::from_str::<Value>(raw_json) {
                collect_products(&val, final_url, &mut products);
            }
        }
    }

    let bg = css_colors
        .iter()
        .find(|c| c.as_str() != "#ffffff" && c.as_str() != "#000000")
        .map_or("#181c04", String::as_str);
    let accent = css_colors.get(1).map_or("#c5d18c", String::as_str);
    let preview_svg = build_website_preview_svg(
        &site_name,
        if description.is_empty() { final_url } else { &description },
        final_url,
        bg,
        accent,
        "#f5f5f0",
    );

    CrawlResult {
        final_url: final_url.to_owned(),
        title,
        site_name,
        description,
        logo_url,
        hero_images,
        css_colors,
        css_fonts,
        socials: json!({
            "facebook": "",
            "instagram": "",
            "x": "",
            "youtube": "",
            "linkedin": "",
            "tiktok": ""
        }),
        cta_links: Vec::new(),
        products,
        text_excerpt,
        preview_svg,
    }
}

pub async fn scrape_product_url(raw_url: &str) -> Result<Value, String> {
    let (final_url, html) = fetch_public_html(raw_url, Duration::from_secs(10)).await?;
    let title = extract_meta(&html, "property", "og:title")
        .or_else(|| extract_tag_text(&html, "h1"))
        .or_else(|| extract_tag_text(&html, "title"))
        .unwrap_or_else(|| "Imported Product".to_owned());
    let description = extract_meta(&html, "property", "og:description")
        .or_else(|| extract_meta(&html, "name", "description"))
        .unwrap_or_default();
    let image = extract_meta(&html, "property", "og:image")
        .map(|s| resolve_relative(&s, &final_url))
        .unwrap_or_default();
    let price = Regex::new(r"(\$|€|£|₫)\s?\d{1,3}(?:[,.]\d{2,3})*")
        .ok()
        .and_then(|re| re.find(&strip_html_to_text(&html)).map(|m| m.as_str().to_owned()))
        .unwrap_or_default();
    Ok(json!({
        "title": title.chars().take(90).collect::<String>(),
        "description": description.chars().take(260).collect::<String>(),
        "price": price,
        "productUrl": final_url,
        "category": "Product",
        "isService": false,
        "images": if image.is_empty() { json!([]) } else { json!([image]) },
    }))
}

fn collect_products(val: &Value, base_url: &str, out: &mut Vec<Value>) {
    if out.len() >= 10 {
        return;
    }
    if let Some(arr) = val.as_array() {
        for item in arr {
            collect_products(item, base_url, out);
        }
        return;
    }
    if let Some(graph) = val.get("@graph").and_then(Value::as_array) {
        for item in graph {
            collect_products(item, base_url, out);
        }
        return;
    }
    if val.get("@type").and_then(Value::as_str) == Some("Product")
        && let Some(name) = val.get("name").and_then(Value::as_str)
    {
        let price = val
            .pointer("/offers/price")
            .or_else(|| val.pointer("/offers/0/price"))
            .and_then(|p| match p {
                Value::String(s) => Some(s.clone()),
                Value::Number(n) => Some(n.to_string()),
                _ => None,
            })
            .unwrap_or_default();
        let img = val
            .get("image")
            .and_then(|i| i.as_str().or_else(|| i.as_array().and_then(|a| a.first()).and_then(Value::as_str)))
            .map(|s| resolve_relative(s, base_url))
            .unwrap_or_default();
        out.push(json!({
            "title": name.chars().take(80).collect::<String>(),
            "description": val.get("description").and_then(Value::as_str).unwrap_or("").chars().take(220).collect::<String>(),
            "price": if price.is_empty() { String::new() } else { format!("${price}") },
            "productUrl": base_url,
            "category": val.get("category").and_then(Value::as_str).unwrap_or("Product"),
            "isService": false,
            "images": if img.is_empty() { json!([]) } else { json!([img]) },
        }));
    }
}

pub fn extract_meta(html: &str, attr_name: &str, attr_val: &str) -> Option<String> {
    let pat1 = format!(r#"(?is)<meta[^>]+{attr_name}=["']{}["'][^>]+content=["']([^"']*)["']"#, regex::escape(attr_val));
    let pat2 = format!(r#"(?is)<meta[^>]+content=["']([^"']*)["'][^>]+{attr_name}=["']{}["']"#, regex::escape(attr_val));
    for pat in [pat1, pat2] {
        if let Ok(re) = Regex::new(&pat)
            && let Some(cap) = re.captures(html)
            && let Some(m) = cap.get(1)
        {
            let t = decode_basic_entities(m.as_str().trim());
            if !t.is_empty() {
                return Some(t);
            }
        }
    }
    None
}

pub fn extract_tag_text(html: &str, tag: &str) -> Option<String> {
    let pat = format!(r"(?is)<{tag}[^>]*>(.*?)</{tag}>");
    let re = Regex::new(&pat).ok()?;
    let cap = re.captures(html)?;
    let inner = cap.get(1)?.as_str();
    let cleaned = strip_html_to_text(inner);
    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned)
    }
}

pub fn strip_html_to_text(html: &str) -> String {
    let mut s = html.to_owned();
    for tag in ["script", "style", "noscript", "svg"] {
        let pat = format!(r"(?is)<{tag}\b[^>]*>.*?</{tag}>");
        if let Ok(re) = Regex::new(&pat) {
            s = re.replace_all(&s, " ").into_owned();
        }
    }
    if let Ok(re) = Regex::new(r"(?s)<[^>]+>") {
        s = re.replace_all(&s, " ").into_owned();
    }
    let decoded = decode_basic_entities(&s);
    decoded.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn decode_basic_entities(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ")
}

fn extract_hex_colors(html: &str) -> Vec<String> {
    let Ok(re) = Regex::new(r"#[0-9a-fA-F]{6}\b") else {
        return Vec::new();
    };
    let mut counts: HashMap<String, usize> = HashMap::new();
    for m in re.find_iter(html) {
        *counts.entry(m.as_str().to_ascii_lowercase()).or_insert(0) += 1;
    }
    let mut pairs: Vec<(String, usize)> = counts.into_iter().collect();
    pairs.sort_by_key(|a| std::cmp::Reverse(a.1));
    pairs.into_iter().take(10).map(|(c, _)| c).collect()
}

fn extract_font_families(html: &str) -> Vec<String> {
    let mut out = BTreeSet::new();
    if let Ok(re) = Regex::new(r#"(?i)family=([A-Za-z0-9+%:\-]+)"#) {
        for cap in re.captures_iter(html) {
            if let Some(m) = cap.get(1) {
                let name = m
                    .as_str()
                    .split(':')
                    .next()
                    .unwrap_or("")
                    .replace('+', " ")
                    .trim()
                    .to_owned();
                if !name.is_empty() && name.len() < 36 {
                    out.insert(name);
                }
            }
        }
    }
    out.into_iter().take(6).collect()
}

fn resolve_relative(candidate: &str, base: &str) -> String {
    let t = candidate.trim();
    if t.is_empty() || t.starts_with("data:") {
        return String::new();
    }
    let lower = t.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        return t.to_owned();
    }
    if t.starts_with("//") {
        return format!("https:{t}");
    }
    if let Some(scheme_end) = base.find("://") {
        let rest = &base[scheme_end + 3..];
        let origin_end = rest.find('/').map_or(base.len(), |i| scheme_end + 3 + i);
        let origin = &base[..origin_end];
        if t.starts_with('/') {
            return format!("{origin}{t}");
        }
        return format!("{origin}/{t}");
    }
    t.to_owned()
}

fn host_of(url: &str) -> String {
    let no_scheme = url
        .split_once("://")
        .map_or(url, |(_, r)| r);
    no_scheme
        .split('/')
        .next()
        .unwrap_or("brand")
        .to_owned()
}
