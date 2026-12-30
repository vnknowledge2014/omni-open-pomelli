use std::time::Duration;

use regex::Regex;
use serde_json::{Value, json};

use crate::crawler::{escape_xml, extract_meta, extract_tag_text, fetch_public_html, strip_html_to_text};
use crate::db::PomelliDb;
use crate::providers::{chat_complete, extract_json_object};
use crate::s1_bridge::evaluate_system1_batch;

#[must_use]
pub fn detect_ai_slop(text: &str) -> Vec<Value> {
    let patterns: &[(&str, &str)] = &[
        ("AI Contrast ('it's not X, it's Y')", r"(?i)\bit['’]?s\s+not\s+[^.,;!?]{2,40},\s*it['’]?s\b"),
        ("AI Triple Negation ('no X, no Y, no Z')", r"(?i)\bno\s+[a-z]{2,18},\s*no\s+[a-z]{2,18},\s*(?:just|no)\s+[a-z]{2,18}"),
        ("Cliché opener ('in today's fast-paced')", r"(?i)\bin\s+today['’]?s\s+(?:fast-paced|digital|modern|ever-changing)\b"),
        ("Generic hype ('unlock the power of')", r"(?i)\bunlock\s+the\s+(?:power|potential|secret)\s+of\b"),
        ("Buzzword ('game-changer' / 'revolutionary')", r"(?i)\b(?:game[- ]changer|game[- ]changing|revolutionary|paradigm shift)\b"),
        ("AI tell ('delve' / 'tapestry' / 'symphony')", r"(?i)\b(?:delve|tapestry|testament to|beacon of|realm of|symphony of)\b"),
        ("Overused adverb ('seamlessly' / 'effortlessly')", r"(?i)\b(?:seamlessly|effortlessly|unleash|elevate your|supercharge)\b"),
        ("Sales cliché ('look no further')", r"(?i)\blook\s+no\s+further\b"),
        ("Empty promise ('take … to the next level')", r"(?i)\btake\s+[^.!?]{2,30}\s+to\s+the\s+next\s+level\b"),
        ("Robotic transition ('moreover' / 'furthermore')", r"(?i)\b(?:moreover|furthermore|in conclusion|it is worth noting)\b"),
    ];
    let mut hits = Vec::new();
    for (label, pat) in patterns {
        if let Ok(re) = Regex::new(pat)
            && let Some(m) = re.find(text)
        {
            hits.push(json!({
                "label": label,
                "snippet": m.as_str().chars().take(64).collect::<String>(),
            }));
        }
    }
    hits
}

pub fn build_json_ld(business: &Value, catalog: &[Value], url: &str, faq_pairs: &[Value]) -> Value {
    let name = business.get("name").and_then(Value::as_str).unwrap_or("Brand");
    let desc = business
        .get("overview")
        .or_else(|| business.get("tagline"))
        .and_then(Value::as_str)
        .unwrap_or("");
    let target = if url.is_empty() {
        business.get("url").and_then(Value::as_str).unwrap_or("https://example.com")
    } else {
        url
    };
    let mut graph = vec![json!({
        "@type": "Organization",
        "name": name,
        "url": target,
        "description": desc,
    })];
    for item in catalog.iter().take(6) {
        let is_service = item.get("isService").and_then(Value::as_bool).unwrap_or(false);
        let title = item.get("title").and_then(Value::as_str).unwrap_or("Offering");
        let item_desc = item.get("description").and_then(Value::as_str).unwrap_or(desc);
        graph.push(json!({
            "@type": if is_service { "Service" } else { "Product" },
            "name": title,
            "description": item_desc,
        }));
    }
    if !faq_pairs.is_empty() {
        let main_entity: Vec<Value> = faq_pairs
            .iter()
            .map(|f| {
                json!({
                    "@type": "Question",
                    "name": f.get("question").and_then(Value::as_str).unwrap_or(""),
                    "acceptedAnswer": {
                        "@type": "Answer",
                        "text": f.get("answer").and_then(Value::as_str).unwrap_or(""),
                    }
                })
            })
            .collect();
        graph.push(json!({
            "@type": "FAQPage",
            "mainEntity": main_entity,
        }));
    }
    json!({
        "@context": "https://schema.org",
        "@graph": graph,
    })
}

pub fn build_llms_txt(business: &Value, catalog: &[Value], url: &str) -> String {
    let name = business.get("name").and_then(Value::as_str).unwrap_or("Brand");
    let tagline = business.get("tagline").and_then(Value::as_str).unwrap_or("");
    let overview = business.get("overview").and_then(Value::as_str).unwrap_or("");
    let values = str_list(business, "brandValues");
    let aesthetic = str_list(business, "brandAesthetic");
    let tone = str_list(business, "toneOfVoice");
    let offerings = if catalog.is_empty() {
        format!("- **Core Offering**: {tagline}")
    } else {
        catalog
            .iter()
            .take(10)
            .map(|c| {
                let t = c.get("title").and_then(Value::as_str).unwrap_or("Item");
                let p = c.get("price").and_then(Value::as_str).unwrap_or("");
                let d = c.get("description").and_then(Value::as_str).unwrap_or("Signature offering.");
                if p.is_empty() {
                    format!("- **{t}**: {d}")
                } else {
                    format!("- **{t}** ({p}): {d}")
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    let site = if url.is_empty() {
        business.get("url").and_then(Value::as_str).unwrap_or("https://example.com")
    } else {
        url
    };
    format!(
        "# {name}\n\n> {tagline}\n\n## About\n{overview}\n\n## Core Values & Voice\n- Values: {values}\n- Aesthetic: {aesthetic}\n- Tone: {tone}\n\n## Products & Services\n{offerings}\n\n## Primary Links\n- Website: {site}\n"
    )
}

#[must_use]
pub fn analyze_html_seo_deterministic(
    html: &str,
    url: &str,
    business: &Value,
    catalog: &[Value],
) -> Value {
    let title = extract_tag_text(html, "title").unwrap_or_default();
    let meta_desc = extract_meta(html, "name", "description").unwrap_or_default();
    let canonical = Regex::new(r#"(?is)<link[^>]+rel=["']canonical["'][^>]+href=["']([^"']*)["']"#)
        .ok()
        .and_then(|re| re.captures(html).and_then(|c| c.get(1)).map(|m| m.as_str().to_owned()))
        .unwrap_or_default();
    let viewport = Regex::new(r#"(?is)<meta[^>]+name=["']viewport["']"#)
        .ok()
        .is_some_and(|re| re.is_match(html));
    let robots = extract_meta(html, "name", "robots").unwrap_or_default();
    let h1_count = count_regex(html, r"(?is)<h1\b");
    let h2_count = count_regex(html, r"(?is)<h2\b");
    let h3_count = count_regex(html, r"(?is)<h3\b");
    let og_count = count_regex(html, r#"(?is)<meta[^>]+property=["']og:"#);
    let twitter_count = count_regex(html, r#"(?is)<meta[^>]+name=["']twitter:"#);

    let img_count = count_regex(html, r"(?is)<img\b");
    let img_with_alt = count_regex(html, r#"(?is)<img[^>]+alt=["'][^"']+["']"#);
    let alt_pct = if img_count == 0 {
        100
    } else {
        ((img_with_alt as f64 / img_count as f64) * 100.0).round() as i64
    };

    let mut json_ld_types = Vec::new();
    if let Ok(re) = Regex::new(r#"(?is)<script[^>]+type=["']application/ld\+json["'][^>]*>(.*?)</script>"#) {
        for cap in re.captures_iter(html) {
            if let Some(raw) = cap.get(1)
                && let Ok(parsed) = serde_json::from_str::<Value>(raw.as_str())
            {
                if let Some(arr) = parsed.get("@graph").and_then(Value::as_array) {
                    for node in arr {
                        if let Some(t) = node.get("@type").and_then(Value::as_str) {
                            json_ld_types.push(t.to_owned());
                        }
                    }
                } else if let Some(t) = parsed.get("@type").and_then(Value::as_str) {
                    json_ld_types.push(t.to_owned());
                }
            }
        }
    }

    let body_text = strip_html_to_text(html);
    let word_count = body_text.split_whitespace().count();
    let slop_hits = detect_ai_slop(&body_text);
    let mut checks = Vec::new();
    let mut tech_score: i64 = 0;
    let mut geo_score: i64 = 0;

    if (30..=65).contains(&title.len()) {
        tech_score += 18;
        checks.push(check("title", "On-Page", "Title tag length", "pass", &format!("{} chars", title.len()), "Ideal 30-65 character window for Google SERPs."));
    } else if !title.is_empty() {
        tech_score += 10;
        checks.push(check("title", "On-Page", "Title tag length", "warning", &format!("{} chars", title.len()), "Tighten title into 30-65 characters with brand + primary benefit."));
    } else {
        checks.push(check("title", "On-Page", "Title tag missing", "critical", "0 chars", "Add a descriptive <title> containing brand name and value prop."));
    }

    if (100..=165).contains(&meta_desc.len()) {
        tech_score += 16;
        checks.push(check("meta-desc", "On-Page", "Meta description", "pass", &format!("{} chars", meta_desc.len()), "Strong snippet length for click-through rate."));
    } else if !meta_desc.is_empty() {
        tech_score += 8;
        checks.push(check("meta-desc", "On-Page", "Meta description length", "warning", &format!("{} chars", meta_desc.len()), "Aim for 110-160 characters summarizing offer + concrete proof."));
    } else {
        checks.push(check("meta-desc", "On-Page", "Meta description missing", "critical", "Missing", "Add <meta name=\"description\"> to control search snippets."));
    }

    if h1_count == 1 {
        tech_score += 14;
        checks.push(check("h1", "On-Page", "Single H1 hierarchy", "pass", "1 H1", "Clear primary page topic for crawlers."));
    } else {
        if h1_count > 1 {
            tech_score += 6;
        }
        checks.push(check("h1", "On-Page", if h1_count == 0 { "Missing H1 heading" } else { "Multiple H1 headings" }, if h1_count == 0 { "critical" } else { "warning" }, &format!("{h1_count} H1"), "Keep exactly one descriptive H1 per landing page."));
    }

    if viewport {
        tech_score += 10;
        checks.push(check("viewport", "Technical", "Mobile viewport tag", "pass", "Present", "Ready for mobile-first indexing."));
    } else {
        checks.push(check("viewport", "Technical", "Mobile viewport missing", "critical", "Missing", "Add <meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">."));
    }

    if !canonical.is_empty() {
        tech_score += 10;
        checks.push(check("canonical", "Technical", "Canonical URL", "pass", &canonical, "Protects against duplicate URL indexing."));
    } else {
        tech_score += 2;
        checks.push(check("canonical", "Technical", "Canonical URL missing", "warning", "Missing", "Add <link rel=\"canonical\" href=\"...\">."));
    }

    if og_count >= 3 {
        tech_score += 12;
        checks.push(check("og", "On-Page", "OpenGraph social tags", "pass", &format!("{og_count} tags"), "Rich link previews ready for social platforms."));
    } else {
        tech_score += (og_count as i64 * 3).min(8);
        checks.push(check("og", "On-Page", "Incomplete OpenGraph metadata", "warning", &format!("{og_count} OG / {twitter_count} X"), "Include og:title, og:description, og:type, og:url, and og:image."));
    }

    if alt_pct >= 90 {
        tech_score += 10;
        checks.push(check("alt", "Technical", "Image alt coverage", "pass", &format!("{alt_pct}% ({img_with_alt}/{img_count})"), "Images carry descriptive context for accessibility and search."));
    } else {
        tech_score += ((alt_pct as f64 / 100.0) * 10.0).round() as i64;
        checks.push(check("alt", "Technical", "Missing image alt text", if alt_pct < 50 { "critical" } else { "warning" }, &format!("{alt_pct}% ({img_with_alt}/{img_count})"), "Describe every product/hero image concisely in alt attributes."));
    }

    if !robots.to_ascii_lowercase().contains("noindex") {
        tech_score += 10;
    }

    if !json_ld_types.is_empty() {
        geo_score += 35;
        checks.push(check("schema", "Schema", "Structured JSON-LD schema", "pass", &json_ld_types.join(", "), "Machine-readable entity graph available for AI engines."));
    } else {
        checks.push(check("schema", "Schema", "JSON-LD schema missing", "critical", "None", "Inject Organization, Product/Service, and FAQPage JSON-LD schema."));
    }

    if word_count >= 180 {
        geo_score += 25;
        checks.push(check("depth", "GEO / AI Search", "Topical content depth", "pass", &format!("{word_count} words"), "Strong factual density for AI citation engines."));
    } else {
        geo_score += ((word_count as f64 / 180.0) * 20.0).round() as i64;
        checks.push(check("depth", "GEO / AI Search", "Thin copy for AI citability", "warning", &format!("{word_count} words"), "Expand with concise FAQ answers, origin facts, and specs."));
    }

    if h2_count >= 2 {
        geo_score += 20;
        checks.push(check("headings", "GEO / AI Search", "Scannable H2/H3 structure", "pass", &format!("{h2_count} H2 / {h3_count} H3"), "AI extractors parse clear subheadings reliably."));
    } else {
        geo_score += 8;
        checks.push(check("headings", "GEO / AI Search", "Add clear H2 sections", "warning", &format!("{h2_count} H2 / {h3_count} H3"), "Break copy into Offerings, Proof, and FAQ sections."));
    }

    let has_faq = Regex::new(r"(?i)faq|frequently asked|how does|what is|where to buy")
        .ok()
        .is_some_and(|re| re.is_match(&body_text));
    if has_faq {
        geo_score += 20;
        checks.push(check("faq", "GEO / AI Search", "Direct Q&A answer blocks", "pass", "Detected", "Increases likelihood of appearing in AI Overviews."));
    } else {
        geo_score += 5;
        checks.push(check("faq", "GEO / AI Search", "No FAQ / direct answer block", "warning", "Missing", "Add 3-5 concrete Q&A pairs backed by brand facts."));
    }

    let unslop_score = (100 - (slop_hits.len() as i64 * 16)).max(0);
    checks.push(check(
        "unslop",
        "Voice / Unslop",
        "Human voice / anti-AI-slop check",
        if slop_hits.is_empty() { "pass" } else if slop_hits.len() <= 2 { "warning" } else { "critical" },
        &if slop_hits.is_empty() { "Clean (0 tells)".to_owned() } else { format!("{} AI tell(s)", slop_hits.len()) },
        if slop_hits.is_empty() {
            "Copy reads naturally with zero generic AI cliché markers."
        } else {
            "Rewrite flagged phrases with concrete facts and verbs."
        },
    ));

    let b_name = business.get("name").and_then(Value::as_str).unwrap_or("Brand");
    let b_tag = business.get("tagline").and_then(Value::as_str).unwrap_or("");
    let b_over = business.get("overview").and_then(Value::as_str).unwrap_or("");
    let faq_pairs = vec![
        json!({
            "question": format!("What makes {b_name} different?"),
            "answer": format!("{b_tag}. {}", b_over.chars().take(160).collect::<String>()),
        }),
        json!({
            "question": format!("What products or services does {b_name} offer?"),
            "answer": if catalog.is_empty() {
                format!("{b_name} focuses on crafted signature offerings.")
            } else {
                catalog.iter().take(4).filter_map(|c| c.get("title").and_then(Value::as_str)).collect::<Vec<_>>().join(", ")
            },
        }),
    ];

    let json_ld = build_json_ld(business, catalog, url, &faq_pairs);
    let llms_txt = build_llms_txt(business, catalog, url);
    let tech = tech_score.min(100);
    let geo = geo_score.min(100);
    let overall = ((tech as f64 * 0.45) + (geo as f64 * 0.35) + (unslop_score as f64 * 0.2)).round() as i64;
    let suggested_title: String = format!("{b_name} — {b_tag}").chars().take(62).collect();
    let suggested_meta: String = format!("{b_tag}. {b_over}").split_whitespace().collect::<Vec<_>>().join(" ").chars().take(158).collect();

    json!({
        "targetUrl": url,
        "technicalSeoScore": tech,
        "geoCitabilityScore": geo,
        "unslopVoiceScore": unslop_score,
        "overallScore": overall,
        "metrics": {
            "title": title,
            "titleLength": title.len(),
            "metaDescription": meta_desc,
            "metaDescriptionLength": meta_desc.len(),
            "h1Count": h1_count,
            "h2Count": h2_count,
            "h3Count": h3_count,
            "canonical": canonical,
            "viewport": viewport,
            "robots": robots,
            "ogTagCount": og_count,
            "twitterTagCount": twitter_count,
            "imageCount": img_count,
            "imagesWithAlt": img_with_alt,
            "altCoveragePct": alt_pct,
            "internalLinks": 0,
            "externalLinks": 0,
            "wordCount": word_count,
            "jsonLdTypes": json_ld_types,
            "aiSlopHits": slop_hits,
        },
        "checks": checks,
        "jsonLd": json_ld,
        "llmsTxt": llms_txt,
        "suggestedTitle": suggested_title,
        "suggestedMetaDescription": suggested_meta,
        "aiSummary": format!("Audited {word_count} words across {img_count} images ({alt_pct}% alt coverage). Technical SEO {tech}/100, GEO Citability {geo}/100, Unslop Voice {unslop_score}/100."),
        "faqPairs": faq_pairs,
    })
}

pub fn inject_seo_into_html(html: &str, business: &Value, catalog: &[Value], url: &str) -> String {
    let audit = analyze_html_seo_deterministic(html, url, business, catalog);
    let mut additions = String::new();
    let lower = html.to_ascii_lowercase();
    let s_title = audit.get("suggestedTitle").and_then(Value::as_str).unwrap_or("Brand");
    let s_meta = audit.get("suggestedMetaDescription").and_then(Value::as_str).unwrap_or("");
    if !lower.contains("<title") {
        additions.push_str(&format!("\n<title>{}</title>", escape_xml(s_title)));
    }
    if !lower.contains("name=\"description\"") && !lower.contains("name='description'") {
        additions.push_str(&format!("\n<meta name=\"description\" content=\"{}\" />", escape_xml(s_meta)));
    }
    if !lower.contains("property=\"og:title\"") {
        additions.push_str(&format!("\n<meta property=\"og:title\" content=\"{}\" />", escape_xml(s_title)));
    }
    if !lower.contains("property=\"og:description\"") {
        additions.push_str(&format!("\n<meta property=\"og:description\" content=\"{}\" />", escape_xml(s_meta)));
    }
    if !lower.contains("property=\"og:type\"") {
        additions.push_str("\n<meta property=\"og:type\" content=\"website\" />");
    }
    if !lower.contains("name=\"twitter:card\"") {
        additions.push_str("\n<meta name=\"twitter:card\" content=\"summary_large_image\" />");
    }
    if !lower.contains("rel=\"canonical\"") && !url.is_empty() {
        additions.push_str(&format!("\n<link rel=\"canonical\" href=\"{}\" />", escape_xml(url)));
    }
    if !lower.contains("application/ld+json")
        && let Some(ld) = audit.get("jsonLd")
    {
        additions.push_str(&format!(
            "\n<script type=\"application/ld+json\">{}</script>",
            serde_json::to_string(ld).unwrap_or_else(|_| "{}".to_owned())
        ));
    }
    if additions.is_empty() {
        return html.to_owned();
    }
    if let Some(pos) = lower.find("</head>") {
        format!("{}{additions}\n{}", &html[..pos], &html[pos..])
    } else {
        format!("{additions}\n{html}")
    }
}

pub fn evaluate_ad_compliance_deterministic(
    script: &str,
    platforms: &[String],
    category: &str,
    uses_ai_visuals: bool,
    uses_ai_voice: bool,
) -> Value {
    struct Rule {
        id: &'static str,
        platform: &'static str,
        source: &'static str,
        severity: &'static str,
        title: &'static str,
        pat: Option<&'static str>,
        ai_voice: bool,
        ai_visuals: bool,
        cats: &'static [&'static str],
        rec: &'static str,
    }
    const RULES: &[Rule] = &[
        Rule { id: "ftc-medical-cure", platform: "FTC (US)", source: "FTC Health Products Compliance Guidance", severity: "BLOCK", title: "Unsubstantiated medical / cure claim", pat: Some(r"(?i)\b(?:cures?|treats?\s+(?:cancer|diabetes|depression|acne|eczema|disease)|clinically\s+proven\s+to\s+heal|100%\s+cure|miracle\s+cure)\b"), ai_voice: false, ai_visuals: false, cats: &[], rec: "Remove disease/cure wording and describe observable cosmetic or lifestyle benefits backed by evidence." },
        Rule { id: "ftc-guaranteed-income", platform: "FTC (US)", source: "FTC Endorsement & Earnings Guides", severity: "BLOCK", title: "Guaranteed income or effortless wealth claim", pat: Some(r"(?i)\b(?:guaranteed\s+(?:income|profit|return|results?)|make\s+\$?\d+k?\s+overnight|get\s+rich\s+quick|risk[- ]free\s+profit)\b"), ai_voice: false, ai_visuals: false, cats: &[], rec: "Drop guaranteed financial claims; cite realistic typical outcomes and verifiable timeframes." },
        Rule { id: "ftc-fake-testimonial", platform: "FTC (US)", source: "FTC Rule on Fake Reviews & Testimonials (2024)", severity: "BLOCK", title: "AI persona claiming firsthand personal product use", pat: Some(r"(?i)\b(?:i\s+personally\s+used|changed\s+my\s+life\s+in\s+\d+\s+days|as\s+a\s+real\s+customer|my\s+doctor\s+told\s+me)\b"), ai_voice: true, ai_visuals: false, cats: &[], rec: "Never script a synthetic avatar as a 'real customer' claiming lived results." },
        Rule { id: "tiktok-price-urgency", platform: "TikTok Shop", source: "TikTok Shop Content Policy", severity: "FIX", title: "Hard-coded price or misleading countdown urgency", pat: Some(r"(?i)\b(?:\$\d+(?:\.\d{2})?\s+only\s+today|90%\s+off\s+right\s+now|last\s+chance\s+forever|fake\s+timer)\b"), ai_voice: false, ai_visuals: false, cats: &[], rec: "Use dynamic product cards for live pricing instead of burning static prices into video copy." },
        Rule { id: "tiktok-before-after", platform: "TikTok Shop", source: "TikTok Shop AI Product Rules", severity: "FIX", title: "Exaggerated before/after or impossible transformation", pat: Some(r"(?i)\b(?:before\s*(?:and|&|/)\s*after|instant(?:ly)?\s+(?:wrinkle|fat|weight)\s+gone|in\s+just\s+1\s+second\s+transformed)\b"), ai_voice: false, ai_visuals: true, cats: &[], rec: "Show unaltered product usage, texture, and ingredients." },
        Rule { id: "tiktok-superlative-absolute", platform: "TikTok Shop", source: "TikTok Ads Truthful Claims Policy", severity: "FIX", title: "Unsubstantiated absolute superlative", pat: Some(r"(?i)\b(?:#1\s+in\s+the\s+world|world['’]?s\s+best|zero\s+side\s+effects|guaranteed\s+100%)\b"), ai_voice: false, ai_visuals: false, cats: &[], rec: "Replace absolutes with specific verifiable specs (origin, grade, roast date, materials)." },
        Rule { id: "meta-personal-attributes", platform: "Meta", source: "Meta Advertising Standards (Personal Attributes)", severity: "FIX", title: "Calling out personal health/appearance flaws", pat: Some(r"(?i)\b(?:are\s+you\s+(?:fat|ugly|broke|bald|depressed)|hate\s+your\s+(?:skin|body|teeth))\b"), ai_voice: false, ai_visuals: false, cats: &[], rec: "Shift focus to positive outcome framing." },
        Rule { id: "meta-regulated-disclaimer", platform: "Meta", source: "Meta Regulated Goods Guidance", severity: "FIX", title: "Regulated category requires substantiated proof", pat: None, ai_voice: false, ai_visuals: false, cats: &["supplements", "medical", "finance"], rec: "Add standard category disclaimer and retain substantiation records." },
        Rule { id: "ny-synthetic-performer", platform: "NY Law", source: "NY Synthetic Performer Disclosure Law", severity: "FIX", title: "Synthetic performer / AI voice requires clear disclosure", pat: None, ai_voice: true, ai_visuals: false, cats: &[], rec: "Enable platform AI-generated disclosure toggle when realistic AI voices appear." },
        Rule { id: "eu-ai-act-art50", platform: "EU AI Act", source: "EU AI Act Article 50 Transparency", severity: "FIX", title: "Synthetic audio/video disclosure required for EU audiences", pat: None, ai_voice: false, ai_visuals: true, cats: &[], rec: "Tag synthetic visuals with C2PA metadata or clear AI-assistance disclosure." },
    ];

    let cat_lc = category.to_ascii_lowercase();
    let mut findings = Vec::new();
    for rule in RULES {
        let re_hit = rule
            .pat
            .and_then(|p| Regex::new(p).ok())
            .is_some_and(|re| re.is_match(script));
        let voice_hit = rule.ai_voice && uses_ai_voice;
        let vis_hit = rule.ai_visuals && uses_ai_visuals;
        let cat_hit = rule.cats.iter().any(|c| cat_lc.contains(c));
        let triggered = (rule.pat.is_some() && re_hit)
            || (rule.pat.is_none() && (voice_hit || vis_hit || cat_hit));
        if triggered {
            findings.push(json!({
                "ruleId": rule.id,
                "platform": rule.platform,
                "source": rule.source,
                "severity": rule.severity,
                "title": rule.title,
                "finding": if re_hit {
                    format!("Flagged phrase matched {} policy in submitted copy.", rule.platform)
                } else if voice_hit {
                    "Synthetic voice/avatar flag triggers disclosure or testimonial rules.".to_owned()
                } else if vis_hit {
                    "AI-generated visual flag triggers synthetic media transparency rules.".to_owned()
                } else {
                    format!("Category \"{category}\" requires substantiation and disclosure.")
                },
                "rewriteSuggestion": rule.rec,
            }));
        }
    }

    let mut disclosures = Vec::new();
    if uses_ai_visuals || uses_ai_voice {
        let lower_plats: Vec<String> = platforms.iter().map(|p| p.to_ascii_lowercase()).collect();
        if lower_plats.iter().any(|p| p.contains("tiktok")) {
            disclosures.push(json!({
                "platform": "TikTok / TikTok Shop",
                "label": "AI-generated content toggle ON",
                "reason": "Required for realistic synthetic visuals, avatars, or AI voices."
            }));
        }
        if lower_plats.iter().any(|p| p.contains("meta") || p.contains("instagram")) {
            disclosures.push(json!({
                "platform": "Meta (IG / FB)",
                "label": "AI Info label",
                "reason": "Required when photorealistic AI imagery or video depicts scenes/people."
            }));
        }
        if lower_plats.iter().any(|p| p.contains("youtube")) {
            disclosures.push(json!({
                "platform": "YouTube",
                "label": "Altered or synthetic content disclosure",
                "reason": "Required in YouTube Studio for realistic synthetic media."
            }));
        }
        if disclosures.is_empty() {
            disclosures.push(json!({
                "platform": "EU AI Act / NY Law",
                "label": "Visible \"Created with AI assistance\" note",
                "reason": "Ensures transparency across synthetic audio/video ad placements."
            }));
        }
    }

    let blocks = findings.iter().filter(|f| f.get("severity").and_then(Value::as_str) == Some("BLOCK")).count() as i64;
    let fixes = findings.iter().filter(|f| f.get("severity").and_then(Value::as_str) == Some("FIX")).count() as i64;
    let status = if blocks > 0 { "BLOCK" } else if fixes > 0 { "FIX" } else { "PASS" };
    let score = (100 - blocks * 35 - fixes * 12).max(0);

    json!({
        "status": status,
        "score": score,
        "platforms": platforms,
        "category": category,
        "findings": findings,
        "requiredDisclosures": disclosures,
        "disclaimer": "Automated pre-flight check based on vargHQ/skills compliance rulebook (TikTok Shop, Meta, YouTube, FTC, NY & EU AI Act). Not legal advice.",
    })
}

pub async fn run_seo_audit(db: &PomelliDb, business_id: &str, params: &Value) -> Result<Value, String> {
    let business = db
        .get_business(business_id)?
        .ok_or_else(|| "business not found".to_owned())?;
    let catalog = db.list_catalog(business_id)?;
    let websites = db.list_websites(business_id)?;

    let source = params.get("source").and_then(Value::as_str).unwrap_or("website");
    let target_url_in = params.get("targetUrl").and_then(Value::as_str).unwrap_or("").trim();
    let apply_to_website = params.get("applyToWebsite").and_then(Value::as_bool).unwrap_or(false);

    let mut html = String::new();
    let mut resolved_url = if target_url_in.is_empty() {
        business.get("url").and_then(Value::as_str).unwrap_or("").to_owned()
    } else {
        target_url_in.to_owned()
    };

    if (source == "website" || target_url_in.is_empty())
        && let Some(latest) = websites.first()
    {
        html = latest.get("htmlContent").and_then(Value::as_str).unwrap_or("").to_owned();
        if resolved_url.is_empty() {
            let slug = latest.get("slug").and_then(Value::as_str).unwrap_or("brand");
            resolved_url = format!("https://pomelli.local/website/{slug}");
        }
    }

    if html.is_empty() && !resolved_url.is_empty()
        && let Ok((final_u, fetched)) = fetch_public_html(&resolved_url, Duration::from_secs(10)).await
    {
        resolved_url = final_u;
        html = fetched;
    }

    if html.is_empty() {
        let name = business.get("name").and_then(Value::as_str).unwrap_or("Brand");
        let tag = business.get("tagline").and_then(Value::as_str).unwrap_or("");
        let ov = business.get("overview").and_then(Value::as_str).unwrap_or("");
        html = format!("<!doctype html><html><head><title>{}</title></head><body><h1>{}</h1><p>{}. {}</p></body></html>", escape_xml(name), escape_xml(name), escape_xml(tag), escape_xml(ov));
    }

    let audit = analyze_html_seo_deterministic(&html, &resolved_url, &business, &catalog);
    let mut updated_website = Value::Null;
    if apply_to_website && let Some(latest) = websites.first() {
        let enriched = inject_seo_into_html(
            latest.get("htmlContent").and_then(Value::as_str).unwrap_or(""),
            &business,
            &catalog,
            &resolved_url,
        );
        let max_v = websites
            .iter()
            .filter_map(|v| v.get("versionNumber").and_then(Value::as_i64))
            .max()
            .unwrap_or(1);
        let (created, _) = db.create_website_version(
            business_id,
            &json!({
                "slug": latest.get("slug").and_then(Value::as_str).unwrap_or("brand"),
                "versionNumber": max_v + 1,
                "prompt": "SEO & GEO Enhancement (Meta + OpenGraph + JSON-LD Schema)",
                "htmlContent": enriched,
                "published": false,
            }),
        )?;
        updated_website = created;
    }

    let b_name = business.get("name").and_then(Value::as_str).unwrap_or("Brand");
    let verdict = evaluate_system1_batch(
        db,
        &Value::String(format!("SEO Audit for {b_name}: {}", audit.get("aiSummary").and_then(Value::as_str).unwrap_or(""))),
        &json!({
            "seo_readiness": {
                "type": "score",
                "instructions": "Rate search and AI-answer-engine readiness based on these metrics",
                "criteria": ["broken", "weak", "fair", "strong", "dominant"]
            }
        }),
        None,
    )
    .await;

    let (report, _) = db.create_growth_report(
        business_id,
        &json!({
            "kind": "seo-geo",
            "title": format!("SEO & GEO Audit — {b_name}"),
            "targetUrl": resolved_url,
            "score": audit.get("overallScore").and_then(Value::as_i64).unwrap_or(0),
            "payload": audit,
            "system1Verdict": verdict,
        }),
    )?;

    Ok(json!({
        "report": report,
        "audit": audit,
        "updatedWebsiteVersion": updated_website,
    }))
}

pub async fn run_cro_copy(db: &PomelliDb, business_id: &str, params: &Value) -> Result<Value, String> {
    let business = db
        .get_business(business_id)?
        .ok_or_else(|| "business not found".to_owned())?;
    let b_name = business.get("name").and_then(Value::as_str).unwrap_or("Brand");
    let b_tag = business.get("tagline").and_then(Value::as_str).unwrap_or("");
    let b_ov = business.get("overview").and_then(Value::as_str).unwrap_or("");
    let mode = params.get("mode").and_then(Value::as_str).unwrap_or("audit");

    if mode == "ad-pack" {
        let offer = params.get("offer").and_then(Value::as_str).unwrap_or(b_tag).trim();
        let ai_res = chat_complete(
            db,
            "chat",
            "Create a 4-platform Ad Creative Testing Pack (coreyhaines31/marketingskills). Avoid AI clichés. Return ONLY JSON: { \"ads\": [{ \"angle\": string, \"platform\": \"Meta\"|\"Google Search\"|\"LinkedIn\"|\"TikTok\", \"headline\": string, \"primaryText\": string, \"cta\": string, \"hypothesis\": string, \"metric\": string, \"expectedDirection\": \"increase\"|\"decrease\" }] }.",
            &format!("Brand: {b_name}\nTagline: {b_tag}\nOffer: {offer}"),
            0.65,
            true,
            Duration::from_secs(35),
        )
        .await;
        let mut model_used = "deterministic-template".to_owned();
        let mut ads = Vec::new();
        if let Ok(comp) = ai_res {
            model_used = format!("{}:{}", comp.provider_id, comp.model);
            if let Ok(parsed) = extract_json_object(&comp.text)
                && let Some(arr) = parsed.get("ads").and_then(Value::as_array)
                && arr.len() >= 2
            {
                ads = arr.iter().take(4).cloned().collect();
            }
        }
        if ads.is_empty() {
            let short_offer: String = offer.chars().take(32).collect();
            ads = vec![
                json!({ "angle": "Craft & Proof", "platform": "Meta", "headline": format!("{b_name}: {short_offer}"), "primaryText": format!("{b_tag}. Built around intentional quality."), "cta": "Shop Now", "hypothesis": "Specific craft framing beats generic lifestyle copy.", "metric": "Outbound CTR", "expectedDirection": "increase" }),
                json!({ "angle": "High-Intent Search", "platform": "Google Search", "headline": format!("{b_name} Official | {short_offer}"), "primaryText": b_ov.chars().take(88).collect::<String>(), "cta": "Visit Site", "hypothesis": "Direct brand + offer pairing improves Quality Score.", "metric": "CPC & Search CVR", "expectedDirection": "increase" }),
                json!({ "angle": "Founder POV", "platform": "LinkedIn", "headline": format!("Why we built {b_name}"), "primaryText": format!("Every detail behind {short_offer} honors our core craft standards."), "cta": "Read Story", "hypothesis": "Authentic maker POV builds trust among higher-LTV readers.", "metric": "Engagement rate", "expectedDirection": "increase" }),
                json!({ "angle": "Visual Proof 0-2s", "platform": "TikTok", "headline": "Watch this detail in 2 seconds", "primaryText": format!("{short_offer} — grounded texture, real materials, zero fluff."), "cta": "See It Live", "hypothesis": "Immediate visual proof lifts 3-second hold rate.", "metric": "3s Thumb-Stop Rate", "expectedDirection": "increase" }),
            ];
        }
        let pack = json!({ "offer": offer, "modelUsed": model_used, "ads": ads });
        let (report, _) = db.create_growth_report(
            business_id,
            &json!({
                "kind": "ad-pack",
                "title": format!("Ad Testing Pack — {}", offer.chars().take(42).collect::<String>()),
                "targetUrl": business.get("url").and_then(Value::as_str).unwrap_or(""),
                "score": 90,
                "payload": pack,
                "system1Verdict": Value::Null,
            }),
        )?;
        return Ok(json!({ "report": report, "pack": pack }));
    }

    let copy_text = params.get("copyText").and_then(Value::as_str).unwrap_or(b_tag);
    let page_goal = params.get("pageGoal").and_then(Value::as_str).unwrap_or("Convert visitors to explore/buy");
    let slop_hits = detect_ai_slop(copy_text);
    let unslop_score = (100 - slop_hits.len() as i64 * 18).max(0);
    let word_count = copy_text.split_whitespace().count();

    let ai_parsed = match chat_complete(
        db,
        "chat",
        "You are a conversion copywriter (coreyhaines31/marketingskills). Avoid AI clichés. Return ONLY JSON: { \"headlineScore\": 0-100, \"clarityScore\": 0-100, \"rewrittenHero\": { \"headline\": string, \"subheadline\": string, \"cta\": string, \"rationale\": string }, \"croIssues\": [{ \"severity\": \"high\"|\"medium\"|\"low\", \"issue\": string, \"fix\": string }], \"abTests\": [{ \"name\": string, \"variantA\": string, \"variantB\": string, \"metric\": string, \"liftTarget\": string }] }.",
        &format!("Brand: {b_name}\nTagline: {b_tag}\nPage Goal: {page_goal}\nCopy:\n{copy_text}"),
        0.55,
        true,
        Duration::from_secs(35),
    )
    .await
    {
        Ok(c) => extract_json_object(&c.text).unwrap_or_else(|_| json!({})),
        Err(_) => json!({}),
    };

    let headline_score = ai_parsed.get("headlineScore").and_then(Value::as_i64).unwrap_or(if word_count >= 12 { 74 } else { 58 });
    let clarity_score = ai_parsed.get("clarityScore").and_then(Value::as_i64).unwrap_or(76);
    let overall = (headline_score as f64 * 0.35 + clarity_score as f64 * 0.35 + unslop_score as f64 * 0.3).round() as i64;
    let rewritten = ai_parsed.get("rewrittenHero").cloned().unwrap_or_else(|| json!({
        "headline": format!("{b_name}: {}", b_tag.split(',').next().unwrap_or("Crafted with Care")),
        "subheadline": b_ov.chars().take(140).collect::<String>(),
        "cta": "Explore Collection",
        "rationale": "Leads with concrete brand promise and one primary action without hype fillers.",
    }));
    let issues = ai_parsed.get("croIssues").cloned().filter(|v| v.as_array().is_some_and(|a| !a.is_empty())).unwrap_or_else(|| json!([
        {
            "severity": if slop_hits.is_empty() { "medium" } else { "high" },
            "issue": if slop_hits.is_empty() { "Proof points can be more specific.".to_owned() } else { format!("Detected {} generic AI phrase(s).", slop_hits.len()) },
            "fix": "Anchor headlines with origin, quantity, timeframe, or concrete customer outcome."
        },
        {
            "severity": "medium",
            "issue": "Ensure one primary CTA dominates above the fold.",
            "fix": "Replace generic 'Learn More' with action + value."
        }
    ]));
    let ab_tests = ai_parsed.get("abTests").cloned().filter(|v| v.as_array().is_some_and(|a| !a.is_empty())).unwrap_or_else(|| json!([
        { "name": "Hero Value Framing", "variantA": "Brand poetic tagline", "variantB": "Specific outcome + proof headline", "metric": "Hero CTA CTR", "liftTarget": "+10-18% CTR" },
        { "name": "CTA Micro-Copy", "variantA": "Learn More", "variantB": format!("Try {b_name}"), "metric": "Conversion rate", "liftTarget": "+6-12% CVR" }
    ]));

    let audit = json!({
        "headlineScore": headline_score,
        "clarityScore": clarity_score,
        "unslopScore": unslop_score,
        "overallScore": overall,
        "aiSlopHits": slop_hits,
        "rewrittenHero": rewritten,
        "croIssues": issues,
        "abTests": ab_tests,
    });
    let (report, _) = db.create_growth_report(
        business_id,
        &json!({
            "kind": "cro-copy",
            "title": format!("CRO Copy Audit — {b_name}"),
            "targetUrl": business.get("url").and_then(Value::as_str).unwrap_or(""),
            "score": overall,
            "payload": audit,
            "system1Verdict": Value::Null,
        }),
    )?;
    Ok(json!({ "report": report, "audit": audit }))
}

pub async fn run_ad_compliance(db: &PomelliDb, business_id: &str, params: &Value) -> Result<Value, String> {
    let business = db
        .get_business(business_id)?
        .ok_or_else(|| "business not found".to_owned())?;
    let b_name = business.get("name").and_then(Value::as_str).unwrap_or("Brand");
    let script = params.get("scriptOrCopy").and_then(Value::as_str).unwrap_or("");
    let platforms: Vec<String> = params
        .get("platforms")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect())
        .filter(|v: &Vec<String>| !v.is_empty())
        .unwrap_or_else(|| vec!["TikTok Shop".to_owned(), "Meta".to_owned(), "YouTube".to_owned()]);
    let category = params.get("category").and_then(Value::as_str).unwrap_or("General Consumer");
    let uses_ai_visuals = params.get("usesAiVisuals").and_then(Value::as_bool).unwrap_or(false);
    let uses_ai_voice = params.get("usesAiVoiceOrAvatar").and_then(Value::as_bool).unwrap_or(false);

    let compliance = evaluate_ad_compliance_deterministic(script, &platforms, category, uses_ai_visuals, uses_ai_voice);
    let status = compliance.get("status").and_then(Value::as_str).unwrap_or("PASS");
    let score = compliance.get("score").and_then(Value::as_i64).unwrap_or(100);
    let (report, _) = db.create_growth_report(
        business_id,
        &json!({
            "kind": "ad-compliance",
            "title": format!("Ad Compliance ({status}) — {b_name}"),
            "targetUrl": business.get("url").and_then(Value::as_str).unwrap_or(""),
            "score": score,
            "payload": compliance,
            "system1Verdict": Value::Null,
        }),
    )?;
    Ok(json!({ "report": report, "compliance": compliance }))
}

fn count_regex(haystack: &str, pat: &str) -> usize {
    Regex::new(pat).map_or(0, |re| re.find_iter(haystack).count())
}

fn check(id: &str, category: &str, title: &str, status: &str, value: &str, rec: &str) -> Value {
    json!({
        "id": id,
        "category": category,
        "title": title,
        "status": status,
        "value": value,
        "recommendation": rec,
    })
}

fn str_list(v: &Value, key: &str) -> String {
    v.get(key)
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", "))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Quality, craft".to_owned())
}
