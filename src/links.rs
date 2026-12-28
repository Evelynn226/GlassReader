//! Markdown link cards use only bounded plain text, never remote WebView content.
use anyhow::{Context, Result, ensure};
use reqwest::{blocking::Client, header, redirect};
use scraper::{Html, Selector};
use serde_json::{Value, json};
use std::{
    io::Read,
    net::{IpAddr, ToSocketAddrs},
    time::Duration,
};
use url::Url;

pub fn web_url(raw: &str) -> Result<Url> {
    ensure!(
        raw.len() <= 8192 && !raw.contains(['\\', '"']) && !raw.chars().any(char::is_control),
        "网址格式无效"
    );
    let u = Url::parse(raw)?;
    ensure!(
        matches!(u.scheme(), "http" | "https")
            && u.has_host()
            && u.username().is_empty()
            && u.password().is_none(),
        "仅支持 HTTP 和 HTTPS 网页链接"
    );
    Ok(u)
}

fn public(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(a) => {
            let [x, y, z, _] = a.octets();
            !a.is_private()
                && !a.is_loopback()
                && !a.is_link_local()
                && !a.is_documentation()
                && x != 0
                && x < 224
                && !(x == 100 && (64..128).contains(&y))
                && !(x == 198 && (y == 18 || y == 19))
                && !(x == 192 && (y == 0 && z == 0 || y == 88 && z == 99))
        }
        IpAddr::V6(a) => {
            let [x, y, ..] = a.segments();
            (0x2000..0x4000).contains(&x)
                && x != 0x2002
                && !(x == 0x2001 && (y < 0x200 || y == 0xdb8))
        }
    }
}
// Some TUN clients return paired benchmarking addresses for public names.
// Only allow that mapping over HTTPS with normal hostname verification.
fn mapped_pair(sockets: &[std::net::SocketAddr]) -> bool {
    let mut v4 = false;
    let mut v6 = false;
    for addr in sockets {
        match addr.ip() {
            IpAddr::V4(a) if matches!(a.octets(), [198, 18 | 19, ..]) => v4 = true,
            IpAddr::V6(a) if matches!(a.segments(), [0x2001, 2, 0, ..]) => v6 = true,
            _ => return false,
        }
    }
    v4 && v6
}
fn metadata(html: &str) -> Value {
    let page = Html::parse_document(html);
    let meta = |key: &str| {
        page.select(&Selector::parse("meta[content]").unwrap())
            .find_map(|n| {
                let name = n.attr("property").or_else(|| n.attr("name"))?;
                name.eq_ignore_ascii_case(key)
                    .then(|| n.attr("content").unwrap().to_owned())
            })
    };
    let clean = |text: String, limit: usize| {
        text.split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .chars()
            .take(limit)
            .collect::<String>()
    };
    let title = meta("og:title")
        .or_else(|| {
            page.select(&Selector::parse("title").unwrap())
                .next()
                .map(|t| t.text().collect())
        })
        .unwrap_or_default();
    let description = meta("og:description")
        .or_else(|| meta("description"))
        .or_else(|| {
            page.select(&Selector::parse("p").unwrap())
                .next()
                .map(|p| p.text().collect())
        })
        .unwrap_or_default();
    json!({"title":clean(title,150),"description":clean(description,320)})
}
pub fn preview(raw: &str) -> Result<Value> {
    let mut url = web_url(raw)?;
    url.set_fragment(None);
    // Resolve and pin each hop. No browser cookies, credentials, ambient proxy
    // or automatic redirects to local services.
    for _ in 0..3 {
        let host = url.domain().context("仅预览公共网站")?;
        ensure!(
            url.port().is_none()
                && host.contains('.')
                && !host.trim_end_matches('.').ends_with(".local"),
            "仅预览公共网站"
        );
        let sockets: Vec<_> = (host, url.port_or_known_default().unwrap())
            .to_socket_addrs()?
            .collect();
        ensure!(
            !sockets.is_empty()
                && (sockets.iter().all(|s| public(s.ip()))
                    || (url.scheme() == "https" && mapped_pair(&sockets))),
            "不预览本地地址"
        );
        let client = Client::builder()
            .no_proxy()
            .redirect(redirect::Policy::none())
            .resolve_to_addrs(host, &sockets)
            .connect_timeout(Duration::from_secs(3))
            .timeout(Duration::from_secs(5))
            .user_agent(concat!("GlassReader/", env!("CARGO_PKG_VERSION")))
            .build()?;
        let res = client
            .get(url.clone())
            .header(header::ACCEPT, "text/html,application/xhtml+xml")
            .send()?;
        if res.status().is_redirection() {
            let next = url.join(
                res.headers()
                    .get(header::LOCATION)
                    .context("缺少跳转地址")?
                    .to_str()?,
            )?;
            ensure!(
                url.scheme() != "https" || next.scheme() == "https",
                "非安全跳转"
            );
            url = web_url(next.as_str())?;
            continue;
        }
        let mime = res
            .headers()
            .get(header::CONTENT_TYPE)
            .context("未知网页格式")?
            .to_str()?
            .to_ascii_lowercase();
        ensure!(
            res.status().is_success()
                && matches!(
                    mime.split(';').next().unwrap().trim(),
                    "text/html" | "application/xhtml+xml"
                ),
            "没有网页预览"
        );
        let mut body = Vec::new();
        res.take(128 * 1024).read_to_end(&mut body)?;
        let encoding = mime
            .split_once("charset=")
            .and_then(|(_, s)| {
                encoding_rs::Encoding::for_label(
                    s.split(';').next()?.trim_matches([' ', '"']).as_bytes(),
                )
            })
            .unwrap_or(encoding_rs::UTF_8);
        return Ok(metadata(&encoding.decode(&body).0));
    }
    anyhow::bail!("跳转次数过多")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_web_destinations() {
        for bad in [
            "file:///C:/test",
            "javascript:alert(1)",
            "https://user:pw@example.org/",
            "shell:AppsFolder",
            "data:text/html,hi",
            "https://example.com/\0test",
            "//example.com",
        ] {
            assert!(web_url(bad).is_err());
        }
        assert_eq!(
            web_url("https://example.org/a b?x=1#top").unwrap().as_str(),
            "https://example.org/a%20b?x=1#top"
        );
    }
    #[test]
    fn exclude_local_networks() {
        for addr in [
            "127.0.0.1",
            "::1",
            "::ffff:192.168.0.3",
            "169.254.169.254",
            "100.64.0.1",
            "fc00::2",
            "10.0.0.2",
        ] {
            assert!(!public(addr.parse().unwrap()))
        }
        assert!(public("1.1.1.1".parse().unwrap()));
    }
    #[test]
    fn extract_plain_text() {
        let card = metadata(
            r#"<title>test</title><meta content="标题 &amp; 文字" property="og:title"><meta name="description" content="一    二"><script>bad()</script>"#,
        );
        assert_eq!(card, json!({"title":"标题 & 文字","description":"一 二"}));
    }
    #[test]
    #[ignore = "live public webpage"]
    fn public_preview() -> Result<()> {
        let card = preview("https://example.com/")?;
        println!("{card}");
        ensure!(card["title"] == "Example Domain", "标题不匹配");
        Ok(())
    }
}
