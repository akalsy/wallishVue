use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

const UA: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36";

/// 分级词库是整份 JSON（可达数 MB），jsdelivr 有时很慢，给足超时。
const DICT_TIMEOUT_SECS: u64 = 60;

#[derive(Clone, Debug, Default)]
pub struct LevelWord {
    pub word: String,
    pub dictionary_url: String,
    pub audio_url: String,
    pub lines: Vec<String>,
}

/// 填字游戏用的一条词目：单词 + 音标 + 中文释义行 + 词典/发音地址。
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuizWord {
    pub word: String,
    pub phone: String,
    pub lines: Vec<String>,
    pub dictionary_url: String,
    pub audio_url: String,
}

#[derive(Clone, Debug)]
pub struct Wallpaper {
    pub url: String,
    pub copyright: String,
}

#[derive(Deserialize)]
struct QwertyWord {
    name: String,
    #[serde(default)]
    trans: Vec<String>,
    #[serde(default)]
    usphone: Option<String>,
    #[serde(default)]
    ukphone: Option<String>,
    /// 日语词库里的表记（假名/汉字），如「番号(ばんごう)」「ひまわり」。
    #[serde(default)]
    notation: Option<String>,
}

#[derive(Deserialize)]
struct YoudaoResp {
    blng_sents_part: Option<BlngPart>,
    auth_sents_part: Option<AuthPart>,
}

#[derive(Deserialize)]
struct BlngPart {
    #[serde(default, rename = "sentence-pair")]
    pairs: Vec<SentencePair>,
}

#[derive(Deserialize)]
struct SentencePair {
    sentence: Option<String>,
    #[serde(rename = "sentence-translation")]
    translation: Option<String>,
}

#[derive(Deserialize)]
struct AuthPart {
    #[serde(default)]
    sent: Vec<AuthSent>,
}

#[derive(Deserialize)]
struct AuthSent {
    foreign: Option<String>,
}

fn strip_tags(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut in_tag = false;
    for ch in raw.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out.replace("&amp;", "&")
        .replace("&nbsp;", " ")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn client() -> reqwest::Client {
    reqwest::Client::builder()
        .user_agent(UA)
        .build()
        .unwrap_or_else(|_| reqwest::Client::new())
}

fn proxy_client() -> Option<reqwest::Client> {
    let proxy = detected_proxy()?;
    let proxy = reqwest::Proxy::all(&proxy).ok()?;
    reqwest::Client::builder()
        .user_agent(UA)
        .proxy(proxy)
        .build()
        .ok()
}

/// 有的源只能直连（Picsum 走代理反而失败），有的必须走代理（Wallhaven/NASA）。
/// 这里按来源决定先直连还是先代理，失败再换另一条，两条都失败才算失败。
async fn request(url: &str, timeout_secs: u64, prefer_proxy: bool) -> Result<reqwest::Response, String> {
    let direct = client();
    let proxied = proxy_client();
    let mut tries: Vec<reqwest::Client> = Vec::new();
    if prefer_proxy {
        if let Some(proxy) = &proxied {
            tries.push(proxy.clone());
        }
        tries.push(direct);
    } else {
        tries.push(direct);
        if let Some(proxy) = &proxied {
            tries.push(proxy.clone());
        }
    }
    let mut last = "网络请求失败".to_string();
    for candidate in tries {
        match candidate.get(url).timeout(Duration::from_secs(timeout_secs)).send().await {
            Ok(response) => {
                if response.status().is_success() {
                    return Ok(response);
                }
                last = format!("HTTP {}", response.status());
            }
            Err(err) => last = err.to_string(),
        }
    }
    Err(last)
}

/// macOS 上系统代理开着时 reqwest 不会自动走，浏览器却会，导致"浏览器能开、App 连不上"。
/// 这里先认环境变量，再探测本机常见的 Clash/Surge 混合代理端口，探测结果缓存一次。
fn detected_proxy() -> Option<String> {
    use std::net::{Ipv4Addr, SocketAddr, TcpStream};
    use std::sync::OnceLock;
    use std::time::Duration;

    static CACHE: OnceLock<Option<String>> = OnceLock::new();
    CACHE
        .get_or_init(|| {
            for key in ["HTTPS_PROXY", "https_proxy", "ALL_PROXY", "all_proxy", "HTTP_PROXY", "http_proxy"] {
                if let Ok(value) = std::env::var(key) {
                    let value = value.trim();
                    if !value.is_empty() {
                        return Some(value.to_string());
                    }
                }
            }
            for port in [7897u16, 7890, 7891, 6152, 6153, 8889, 10808] {
                let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
                if TcpStream::connect_timeout(&addr, Duration::from_millis(120)).is_ok() {
                    return Some(format!("http://127.0.0.1:{port}"));
                }
            }
            None
        })
        .clone()
}

fn now_micros() -> u64 {
    // macOS 时钟只到微秒，subsec_nanos 总是 1000 的倍数，对 8 取模恒为 0，会一直选中今天。
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|time| time.as_micros() as u64)
        .unwrap_or(0)
}

fn level_file(level: &str) -> &'static str {
    match level {
        "cet6" => "CET6_T.json",
        "kaoyan" => "KaoYan_3_T.json",
        "ielts" => "IELTS_3_T.json",
        "toefl" => "TOEFL_3_T.json",
        "gre" => "GRE_3_T.json",
        "jp-n5" => "JapVocabList.N5_zh.json",
        "jp-n4" => "JapVocabList.N4_zh.json",
        "jp-n3" => "JapVocabList.N3_zh.json",
        "jp-n2" => "JapVocabList.N2_zh.json",
        "jp-n1" => "JapVocabList.N1_zh.json",
        _ => "CET4_T.json",
    }
}

/// 去掉假名注音括号：「番号(ばんごう)」→「番号」，「男(おとこ)の子(こ)」→「男の子」。
fn strip_furigana(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut depth = 0u32;
    for ch in text.chars() {
        match ch {
            '(' | '（' => depth += 1,
            ')' | '）' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(ch),
            _ => {}
        }
    }
    out.trim().to_string()
}

/// 用有道的免费接口给单词取一句双语例句，返回 [英文, 中文]（拿不到中文时只返回英文）。
pub async fn fetch_example(word: &str) -> Vec<String> {
    let url = format!("https://dict.youdao.com/jsonapi?q={word}");
    let Ok(response) = client().get(url).timeout(Duration::from_secs(10)).send().await else {
        return Vec::new();
    };
    if !response.status().is_success() {
        return Vec::new();
    }
    let Ok(data) = response.json::<YoudaoResp>().await else {
        return Vec::new();
    };
    if let Some(part) = data.blng_sents_part {
        for pair in part.pairs {
            let en = strip_tags(&pair.sentence.unwrap_or_default());
            if !en.is_empty() {
                let cn = strip_tags(&pair.translation.unwrap_or_default());
                return if cn.is_empty() { vec![en] } else { vec![en, cn] };
            }
        }
    }
    if let Some(part) = data.auth_sents_part {
        for sent in part.sent {
            let en = strip_tags(&sent.foreign.unwrap_or_default());
            if !en.is_empty() {
                return vec![en];
            }
        }
    }
    Vec::new()
}

/// 从 qwerty-learner 的分级词库里随机取一个词，返回单词、词典地址、发音地址和释义行。
pub async fn fetch_level_word(level: &str) -> Result<LevelWord, String> {
    let url = format!(
        "https://cdn.jsdelivr.net/gh/Kaiyiwing/qwerty-learner@master/public/dicts/{}",
        level_file(level)
    );
    let list: Vec<QwertyWord> = request(&url, DICT_TIMEOUT_SECS, false)
        .await
        .map_err(|err| format!("词库下载失败（{err}）"))?
        .json()
        .await
        .map_err(|err| format!("词库解析失败（{err}）"))?;
    if list.is_empty() {
        return Err("词库是空的".into());
    }
    let word = &list[now_micros() as usize % list.len()];

    if level.starts_with("jp-") {
        let raw = word
            .notation
            .clone()
            .filter(|text| !text.trim().is_empty())
            .unwrap_or_else(|| word.name.clone());
        let display = strip_furigana(&raw);
        let reading = word.name.trim();
        let title = if reading.is_empty() || reading == display {
            display.clone()
        } else {
            format!("{}  /{}/", display, reading)
        };
        let mut lines = vec![title];
        for text in word.trans.iter().take(2) {
            let text = text.trim();
            if !text.is_empty() {
                lines.push(text.to_string());
            }
        }
        return Ok(LevelWord {
            word: display.clone(),
            dictionary_url: format!("https://jisho.org/search/{}", display),
            audio_url: String::new(),
            lines,
        });
    }

    let phone = word
        .usphone
        .clone()
        .or_else(|| word.ukphone.clone())
        .map(|value| value.trim().trim_matches('/').to_string())
        .unwrap_or_default();
    let title = if phone.is_empty() {
        word.name.clone()
    } else {
        format!("{}  /{}/", word.name, phone)
    };
    let mut lines = vec![title];
    for text in word.trans.iter().take(2) {
        let text = text.trim();
        if !text.is_empty() {
            lines.push(text.to_string());
        }
    }
    lines.extend(fetch_example(&word.name).await);
    lines.truncate(5);
    Ok(LevelWord {
        word: word.name.clone(),
        dictionary_url: format!("https://dict.youdao.com/w/eng/{}/", word.name),
        audio_url: format!("https://dict.youdao.com/dictvoice?audio={}&type=2", word.name),
        lines,
    })
}

fn to_quiz_word(word: &QwertyWord) -> QuizWord {
    let phone = word
        .usphone
        .clone()
        .or_else(|| word.ukphone.clone())
        .map(|value| value.trim().trim_matches('/').to_string())
        .unwrap_or_default();
    QuizWord {
        word: word.name.clone(),
        phone,
        lines: word
            .trans
            .iter()
            .take(2)
            .map(|text| text.trim().to_string())
            .filter(|text| !text.is_empty())
            .collect(),
        dictionary_url: format!("https://dict.youdao.com/w/eng/{}/", word.name),
        audio_url: format!("https://dict.youdao.com/dictvoice?audio={}&type=2", word.name),
    }
}

/// 查单词：一条词目的完整信息（音标、英美发音、词性释义、词形、双语例句）。
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DictEntry {
    pub word: String,
    pub phonetic: String,
    pub uk_audio: String,
    pub us_audio: String,
    pub senses: Vec<DictSense>,
    pub forms: Vec<DictForm>,
    pub examples: Vec<DictExample>,
    pub web_url: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DictSense {
    pub pos: String,
    pub text: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DictForm {
    pub name: String,
    pub value: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DictExample {
    pub en: String,
    pub zh: String,
}

fn encode_component(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(byte as char),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// 把 "vt. 疏忽，漏做" 拆成 ("vt.", "疏忽，漏做")；没有词性前缀时 pos 为空。
fn split_pos(text: &str) -> (String, String) {
    let trimmed = text.trim();
    let mut head = 0usize;
    for (index, ch) in trimmed.char_indices() {
        if ch.is_ascii_alphabetic() || ch == '&' || ch == '/' {
            head = index + ch.len_utf8();
        } else if ch == ' ' {
            continue;
        } else if ch == '.' && head > 0 {
            return (trimmed[..head].to_string(), trimmed[index + 1..].trim().to_string());
        } else {
            break;
        }
    }
    (String::new(), trimmed.to_string())
}

fn collect_text(value: &serde_json::Value, out: &mut Vec<String>) {
    match value {
        serde_json::Value::String(text) => {
            let clean = strip_tags(text);
            if !clean.is_empty() {
                out.push(clean);
            }
        }
        serde_json::Value::Array(items) => items.iter().for_each(|item| collect_text(item, out)),
        _ => {}
    }
}

fn parse_dict(query: &str, value: &serde_json::Value) -> DictEntry {
    let first = &value["ec"]["word"][0];
    let word = first["return-phrase"].as_str().unwrap_or(query).trim().to_string();
    let word = if word.is_empty() { query.trim().to_string() } else { word };
    let uk = first["ukphone"].as_str().unwrap_or_default().trim().to_string();
    let us = first["usphone"].as_str().unwrap_or_default().trim().to_string();
    let phonetic = if uk.is_empty() { us.clone() } else { uk.clone() };

    let mut senses: Vec<DictSense> = Vec::new();
    if let Some(rows) = first["trs"].as_array() {
        let mut lines = Vec::new();
        for row in rows {
            if let Some(items) = row["tr"].as_array() {
                items.iter().for_each(|item| collect_text(&item["l"]["i"], &mut lines));
            }
        }
        for line in lines {
            let (pos, text) = split_pos(&line);
            if text.is_empty() {
                continue;
            }
            if senses.iter().any(|item| item.pos == pos && item.text == text) {
                continue;
            }
            senses.push(DictSense { pos, text });
        }
    }

    let mut forms: Vec<DictForm> = Vec::new();
    if let Some(items) = first["wfs"].as_array() {
        for item in items {
            let name = item["wf"]["name"].as_str().unwrap_or_default().trim().to_string();
            let value = item["wf"]["value"].as_str().unwrap_or_default().trim().to_string();
            if name.is_empty() || value.is_empty() || forms.iter().any(|form| form.value == value) {
                continue;
            }
            forms.push(DictForm { name, value });
        }
    }

    let mut examples: Vec<DictExample> = Vec::new();
    if let Some(pairs) = value["blng_sents_part"]["sentence-pair"].as_array() {
        for pair in pairs.iter().take(4) {
            let en = strip_tags(pair["sentence"].as_str().unwrap_or_default());
            if en.is_empty() {
                continue;
            }
            let zh = strip_tags(pair["sentence-translation"].as_str().unwrap_or_default());
            if !examples.iter().any(|item| item.en == en) {
                examples.push(DictExample { en, zh });
            }
        }
    }
    if examples.is_empty() {
        if let Some(items) = value["auth_sents_part"]["sent"].as_array() {
            for item in items.iter().take(3) {
                let en = strip_tags(item["foreign"].as_str().unwrap_or_default());
                if !en.is_empty() && !examples.iter().any(|pair| pair.en == en) {
                    examples.push(DictExample { en, zh: String::new() });
                }
            }
        }
    }

    let encoded = encode_component(&word);
    DictEntry {
        uk_audio: format!("https://dict.youdao.com/dictvoice?audio={encoded}&type=1"),
        us_audio: format!("https://dict.youdao.com/dictvoice?audio={encoded}&type=2"),
        web_url: format!("https://dict.youdao.com/result?word={encoded}&lang=en"),
        word,
        phonetic,
        senses,
        forms,
        examples,
    }
}

pub async fn fetch_dict(word: &str) -> Result<DictEntry, String> {
    let query = word.trim();
    if query.is_empty() {
        return Err("先输入一个单词".into());
    }
    let url = format!(
        "https://dict.youdao.com/jsonapi?q={}&keyfrom=mac.main&client=6&vendor=app&app=web",
        encode_component(query)
    );
    let response = client()
        .get(url)
        .timeout(Duration::from_secs(12))
        .send()
        .await
        .map_err(|err| format!("词典连不上（{err}）"))?;
    if !response.status().is_success() {
        return Err("词典服务暂时不可用".into());
    }
    let value: serde_json::Value = response
        .json()
        .await
        .map_err(|_| "词典返回的数据读不懂".to_string())?;
    let entry = parse_dict(query, &value);
    if entry.senses.is_empty() && entry.examples.is_empty() {
        return Err(format!("没有查到 {query}"));
    }
    Ok(entry)
}

/// 给填字游戏抽词：整表下载一次，随机抽 count 个不重复的条目（不含短语）。
pub async fn fetch_quiz_words(level: &str, count: usize) -> Result<Vec<QuizWord>, String> {
    let url = format!(
        "https://cdn.jsdelivr.net/gh/Kaiyiwing/qwerty-learner@master/public/dicts/{}",
        level_file(level)
    );
    let list: Vec<QwertyWord> = request(&url, DICT_TIMEOUT_SECS, false)
        .await
        .map_err(|err| format!("词库下载失败（{err}）"))?
        .json()
        .await
        .map_err(|err| format!("词库解析失败（{err}）"))?;
    // 填字要求一个词一串字母：留 3~12 个纯小写字母、有中文释义的条目。
    let candidates: Vec<&QwertyWord> = list
        .iter()
        .filter(|word| {
            (3..=12).contains(&word.name.len())
                && word.name.chars().all(|ch| ch.is_ascii_lowercase())
                && word.trans.iter().any(|text| !text.trim().is_empty())
        })
        .collect();
    if candidates.is_empty() {
        return Err("词库里没有合适的单词".into());
    }
    let mut picked: Vec<QuizWord> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for attempt in 0..4000u64 {
        if picked.len() >= count || picked.len() >= candidates.len() {
            break;
        }
        // 同一微秒内连抽会撞同一个下标，掺进进程号和次数打散。
        let seed = now_micros() ^ ((attempt + 1) << 23) ^ (std::process::id() as u64);
        let word = candidates[seed as usize % candidates.len()];
        if seen.insert(word.name.clone()) {
            picked.push(to_quiz_word(word));
        }
    }
    if picked.is_empty() {
        return Err("没有凑出单词".into());
    }
    Ok(picked)
}

fn absolute_bing(url: &str) -> String {
    if url.starts_with("http") {
        url.to_string()
    } else {
        format!("https://www.bing.com{url}")
    }
}

#[derive(Deserialize)]
struct BingArchive {
    images: Option<Vec<BingEntry>>,
}

#[derive(Deserialize)]
struct BingEntry {
    copyright: Option<String>,
    url: Option<String>,
}

/// Bing 每日壁纸，免 key。`count` 越大越能拿到前几天。
pub async fn list_bing(count: u8) -> Vec<Wallpaper> {
    let url = format!("https://www.bing.com/HPImageArchive.aspx?format=js&idx=0&n={count}&mkt=zh-CN");
    let Ok(response) = request(&url, 8, false).await else {
        return Vec::new();
    };
    let Ok(info) = response.json::<BingArchive>().await else {
        return Vec::new();
    };
    info.images
        .unwrap_or_default()
        .into_iter()
        .filter_map(|image| {
            let url = image.url?;
            Some(Wallpaper {
                copyright: image.copyright.unwrap_or_default(),
                url: absolute_bing(&url),
            })
        })
        .collect()
}

#[derive(Deserialize)]
struct WallhavenResp {
    data: Option<Vec<WallhavenItem>>,
}

/// Wallhaven 壁纸站，免 key（purity=100 仅安全图）。图片直链在 `path`（w.wallhaven.cc）。
pub async fn list_wallhaven(count: u8, keyword: &str) -> Vec<Wallpaper> {
    let raw = format!("{:x}", now_micros());
    let seed = &raw[raw.len().saturating_sub(6)..];
    let query = keyword.trim();
    let search = if query.is_empty() {
        String::new()
    } else {
        format!("&q={}", encode_component(query))
    };
    let url = format!(
        "https://wallhaven.cc/api/v1/search?categories=111&purity=100&ratios=16x9&sorting=random&atleast=1920x1080&per_page={}&seed={seed}{search}",
        count.clamp(1, 24)
    );
    let Ok(response) = request(&url, 15, true).await else {
        return Vec::new();
    };
    let Ok(info) = response.json::<WallhavenResp>().await else {
        return Vec::new();
    };
    info.data
        .unwrap_or_default()
        .into_iter()
        .filter_map(|item| {
            let path = item.path?;
            let resolution = item.resolution.unwrap_or_default();
            Some(Wallpaper {
                url: path,
                copyright: if resolution.is_empty() {
                    "Wallhaven".into()
                } else {
                    format!("Wallhaven · {resolution}")
                },
            })
        })
        .collect()
}

#[derive(Deserialize)]
struct PicsumItem {
    id: Option<String>,
    author: Option<String>,
}

/// Lorem Picsum 随机摄影图，免 key。
pub async fn list_picsum(count: u8) -> Vec<Wallpaper> {
    let page = (now_micros() % 30) + 1;
    let url = format!("https://picsum.photos/v2/list?page={page}&limit={}", count.clamp(1, 100));
    let Ok(response) = request(&url, 10, false).await else {
        return Vec::new();
    };
    let Ok(list) = response.json::<Vec<PicsumItem>>().await else {
        return Vec::new();
    };
    list.into_iter()
        .filter_map(|item| {
            let id = item.id?;
            Some(Wallpaper {
                url: format!("https://picsum.photos/id/{id}/2560/1440"),
                copyright: item.author.unwrap_or_default(),
            })
        })
        .collect()
}

#[derive(Deserialize)]
struct WallhavenItem {
    path: Option<String>,
    resolution: Option<String>,
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    thumbs: Option<WallhavenThumbs>,
}

#[derive(Deserialize)]
struct WallhavenThumbs {
    #[serde(default)]
    large: Option<String>,
    #[serde(default)]
    original: Option<String>,
}

/// 首页搜索用：一条候选壁纸（带缩略图直链和原图直链）。
#[derive(Clone, Debug)]
pub struct WallpaperHit {
    pub id: String,
    pub url: String,
    pub thumb: String,
    pub label: String,
}

/// 按关键词在 Wallhaven 搜索，返回带缩略图的候选列表（需代理）。
pub async fn search_wallhaven(keyword: &str, count: u8) -> Vec<WallpaperHit> {
    let raw = format!("{:x}", now_micros());
    let seed = &raw[raw.len().saturating_sub(6)..];
    let query = keyword.trim();
    let search = if query.is_empty() {
        String::new()
    } else {
        format!("&q={}", encode_component(query))
    };
    let url = format!(
        "https://wallhaven.cc/api/v1/search?categories=111&purity=100&ratios=16x9&sorting=relevance&atleast=1920x1080&per_page={}&seed={seed}{search}",
        count.clamp(1, 24)
    );
    let Ok(response) = request(&url, 18, true).await else {
        return Vec::new();
    };
    let Ok(info) = response.json::<WallhavenResp>().await else {
        return Vec::new();
    };
    info.data
        .unwrap_or_default()
        .into_iter()
        .filter_map(|item| {
            let path = item.path?;
            let thumbs = item.thumbs?;
            let thumb = thumbs.large.or(thumbs.original)?;
            let id = item.id.unwrap_or_else(|| path.clone());
            let resolution = item.resolution.unwrap_or_default();
            Some(WallpaperHit {
                id,
                url: path,
                thumb,
                label: if resolution.is_empty() { "Wallhaven".into() } else { resolution },
            })
        })
        .collect()
}

/// 一个可下载的视频版本。
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoVariant {
    pub url: String,
    pub label: String,
    pub duration: Option<f64>,
}

/// 解析出的视频信息（支持 X / Instagram）。
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoInfo {
    pub author: String,
    pub handle: String,
    pub text: String,
    pub thumbnail: String,
    pub variants: Vec<VideoVariant>,
}

/// 从推文链接里取出数字 status id（支持 x.com / twitter.com / 短链跳转后的长链）。
fn x_status_id(link: &str) -> Option<String> {
    let marker = "/status/";
    let start = link.find(marker)? + marker.len();
    let digits: String = link[start..].chars().take_while(|ch| ch.is_ascii_digit()).collect();
    if digits.is_empty() {
        None
    } else {
        Some(digits)
    }
}

fn video_label(width: u64, height: u64) -> String {
    if width > 0 && height > 0 {
        format!("{width} × {height}")
    } else {
        "原始画质".to_string()
    }
}

fn parse_fx(value: &serde_json::Value) -> Option<VideoInfo> {
    let tweet = &value["tweet"];
    let videos = tweet["media"]["videos"].as_array()?;
    let mut variants = Vec::new();
    let mut thumbnail = String::new();
    for item in videos {
        let Some(url) = item["url"].as_str().filter(|text| !text.is_empty()) else {
            continue;
        };
        if thumbnail.is_empty() {
            thumbnail = item["thumbnail_url"].as_str().unwrap_or("").to_string();
        }
        variants.push(VideoVariant {
            url: url.to_string(),
            label: video_label(item["width"].as_u64().unwrap_or(0), item["height"].as_u64().unwrap_or(0)),
            duration: item["duration"].as_f64(),
        });
    }
    if variants.is_empty() {
        return None;
    }
    Some(VideoInfo {
        author: tweet["author"]["name"].as_str().unwrap_or("").to_string(),
        handle: tweet["author"]["screen_name"].as_str().unwrap_or("").to_string(),
        text: tweet["text"].as_str().unwrap_or("").to_string(),
        thumbnail,
        variants,
    })
}

fn parse_vx(value: &serde_json::Value) -> Option<VideoInfo> {
    let items = value["media_extended"].as_array()?;
    let mut variants = Vec::new();
    let mut thumbnail = String::new();
    for item in items {
        let kind = item["type"].as_str().unwrap_or("");
        if kind != "video" && kind != "gif" {
            continue;
        }
        let Some(url) = item["url"].as_str().filter(|text| !text.is_empty()) else {
            continue;
        };
        if thumbnail.is_empty() {
            thumbnail = item["thumbnail_url"].as_str().unwrap_or("").to_string();
        }
        variants.push(VideoVariant {
            url: url.to_string(),
            label: video_label(
                item["size"]["width"].as_u64().unwrap_or(0),
                item["size"]["height"].as_u64().unwrap_or(0),
            ),
            duration: None,
        });
    }
    if variants.is_empty() {
        return None;
    }
    Some(VideoInfo {
        author: value["user_name"].as_str().unwrap_or("").to_string(),
        handle: value["user_screen_name"].as_str().unwrap_or("").to_string(),
        text: value["text"].as_str().unwrap_or("").to_string(),
        thumbnail,
        variants,
    })
}

/// 解析 X 视频直链：先用 fxtwitter，失败再用 vxtwitter，都是免 key 的公开接口（X 需代理）。
pub async fn resolve_x_video(link: &str) -> Result<VideoInfo, String> {
    let trimmed = link.trim();
    if trimmed.is_empty() {
        return Err("先粘贴一条 X 视频链接".into());
    }
    let normalized = if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    };
    let id = match x_status_id(&normalized) {
        Some(id) => id,
        None => {
            // t.co 短链：跟随跳转后再取 ID。
            let resolved = request(&normalized, 15, true)
                .await
                .map(|response| response.url().to_string())
                .unwrap_or_default();
            x_status_id(&resolved).ok_or_else(|| "这个链接里没有推文 ID".to_string())?
        }
    };
    let fx = format!("https://api.fxtwitter.com/status/{id}");
    if let Ok(response) = request(&fx, 15, true).await {
        if let Ok(value) = response.json::<serde_json::Value>().await {
            if let Some(info) = parse_fx(&value) {
                return Ok(info);
            }
        }
    }
    let vx = format!("https://api.vxtwitter.com/status/{id}");
    if let Ok(response) = request(&vx, 15, true).await {
        if let Ok(value) = response.json::<serde_json::Value>().await {
            if let Some(info) = parse_vx(&value) {
                return Ok(info);
            }
        }
    }
    Err("没在这个链接里找到视频（可能是纯图片/文字推文，或需要开着代理）".into())
}

/// 从链接里判断是哪个平台。
pub fn video_platform(link: &str) -> &'static str {
    let lower = link.to_lowercase();
    if lower.contains("instagram.com") {
        "instagram"
    } else if lower.contains("twitter.com") || lower.contains("x.com") || lower.contains("t.co") {
        "x"
    } else {
        "unknown"
    }
}

fn instagram_shortcode(link: &str) -> Option<String> {
    for marker in ["/reel/", "/reels/", "/p/", "/tv/", "/share/"] {
        if let Some(start) = link.find(marker) {
            let rest = &link[start + marker.len()..];
            let code: String = rest
                .chars()
                .take_while(|ch| ch.is_ascii_alphanumeric() || *ch == '_' || *ch == '-')
                .collect();
            if !code.is_empty() {
                return Some(code);
            }
        }
    }
    None
}

/// 跑一次 yt-dlp，返回标准输出。yt-dlp 未安装时给出明确提示。
fn run_yt_dlp(args: &[&str]) -> Result<String, String> {
    use std::process::Command;
    let output = Command::new("yt-dlp")
        .args(args)
        .output()
        .map_err(|err| format!("需要 yt-dlp 才能下载 Instagram（未找到命令：{err}）"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let reason = stderr
            .lines()
            .rev()
            .find(|line| !line.trim().is_empty())
            .unwrap_or("未知错误")
            .trim()
            .to_string();
        return Err(format!("yt-dlp 执行失败：{reason}"));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn yt_dlp_json(link: &str) -> Result<serde_json::Value, String> {
    let raw = run_yt_dlp(&["--no-playlist", "--no-warnings", "--skip-download", "-j", link])?;
    serde_json::from_str(&raw).map_err(|err| format!("读取 yt-dlp 结果失败（{err}）"))
}

/// 解析 Instagram 视频：用本机 yt-dlp 提取标题/封面/画质（免登录，公开帖即可）。
pub async fn resolve_instagram_video(link: &str) -> Result<VideoInfo, String> {
    let trimmed = link.trim();
    if trimmed.is_empty() {
        return Err("先粘贴一条 Instagram 链接".into());
    }
    let normalized = if trimmed.starts_with("http") {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    };
    if instagram_shortcode(&normalized).is_none() {
        return Err("这个链接里没有识别到 Instagram 帖子".into());
    }
    let info = yt_dlp_json(&normalized)?;

    let thumbnail = info["thumbnail"]
        .as_str()
        .map(|text| text.to_string())
        .or_else(|| {
            info["thumbnails"]
                .as_array()
                .and_then(|list| list.last())
                .and_then(|item| item["url"].as_str())
                .map(|text| text.to_string())
        })
        .unwrap_or_default();
    let author = info["uploader"]
        .as_str()
        .or_else(|| info["channel"].as_str())
        .unwrap_or("Instagram")
        .to_string();
    let handle = info["uploader_id"]
        .as_str()
        .or_else(|| info["channel"].as_str())
        .unwrap_or("")
        .to_string();
    let text = info["title"]
        .as_str()
        .or_else(|| info["description"].as_str())
        .unwrap_or("")
        .lines()
        .next()
        .unwrap_or("")
        .to_string();

    let width = info["width"].as_u64().unwrap_or(0);
    let height = info["height"].as_u64().unwrap_or(0);
    let duration = info["duration"].as_f64();
    let label = if width > 0 && height > 0 {
        format!("{} × {}", width, height)
    } else {
        "最高画质".to_string()
    };

    Ok(VideoInfo {
        author,
        handle,
        text,
        thumbnail,
        // Instagram 交给 yt-dlp 下载，所以这里存原始链接（下载命令据此走 yt-dlp）。
        variants: vec![VideoVariant {
            url: normalized,
            label,
            duration,
        }],
    })
}

/// 按平台解析视频信息。
pub async fn resolve_video(link: &str) -> Result<VideoInfo, String> {
    match video_platform(link) {
        "instagram" => resolve_instagram_video(link).await,
        "x" => resolve_x_video(link).await,
        _ => Err("只支持 X / Twitter 和 Instagram 的视频链接".into()),
    }
}

/// 下载原始字节（视频用，不做图片转码）。
pub async fn download_raw(url: &str, timeout_secs: u64, prefer_proxy: bool) -> Result<Vec<u8>, String> {
    let response = request(url, timeout_secs, prefer_proxy)
        .await
        .map_err(|err| format!("下载失败（{err}）"))?;
    let bytes = response
        .bytes()
        .await
        .map_err(|err| format!("下载失败（{err}）"))?
        .to_vec();
    if bytes.is_empty() {
        return Err("下载失败（内容为空）".into());
    }
    Ok(bytes)
}

/// 用 yt-dlp 把视频下载到指定路径（路径可无扩展名，会自动补），返回实际落盘路径。
pub fn download_with_yt_dlp(link: &str, target: &str) -> Result<String, String> {
    run_yt_dlp(&[
        "--no-playlist",
        "--no-warnings",
        "-f",
        "bv*+ba/b",
        "--merge-output-format",
        "mp4",
        "-o",
        target,
        link,
    ])?;
    // yt-dlp 会自动补扩展名，这里按常见格式找实际文件。
    for ext in ["", ".mp4", ".webm", ".mkv", ".mov", ".m4v"] {
        let candidate = format!("{target}{ext}");
        if std::path::Path::new(&candidate).exists() {
            return Ok(candidate);
        }
    }
    Err("yt-dlp 已完成，但没有找到保存的文件".into())
}

pub fn same_place(left: &str, right: &str) -> bool {
    let a: String = left.chars().filter(|ch| !ch.is_whitespace()).collect();
    let b: String = right.chars().filter(|ch| !ch.is_whitespace()).collect();
    if a.chars().count() < 6 || b.chars().count() < 6 {
        return false;
    }
    let a12: String = a.chars().take(12).collect();
    let b12: String = b.chars().take(12).collect();
    a.contains(&b12) || b.contains(&a12)
}

pub fn pick_recent(images: &[Wallpaper], copyright: &str, avoid_copyright: &str, avoid_url: &str) -> Option<String> {
    if images.is_empty() {
        return None;
    }
    let candidates: Vec<&Wallpaper> = images
        .iter()
        .filter(|image| avoid_url.is_empty() || image.url != avoid_url)
        .collect();
    let candidates = if candidates.is_empty() { images.iter().collect() } else { candidates };
    if let Some(matched) = candidates
        .iter()
        .find(|image| same_place(&image.copyright, copyright) && !same_place(&image.copyright, avoid_copyright))
    {
        return Some(matched.url.clone());
    }
    let others: Vec<&Wallpaper> = candidates
        .iter()
        .copied()
        .filter(|image| !same_place(&image.copyright, avoid_copyright))
        .collect();
    let pool = if others.is_empty() { candidates } else { others };
    Some(pool[now_micros() as usize % pool.len()].url.clone())
}

pub fn find_clean<'a>(images: &'a [Wallpaper], copyright: &str, today: bool) -> Option<&'a str> {
    let matched = images.iter().find(|image| same_place(copyright, &image.copyright));
    let chosen = matched.or(if today { images.first() } else { None });
    chosen.map(|image| image.url.as_str())
}

/// 下载壁纸并确保是 JPEG：webp/png 等会用 image crate 转码，兼容 alcy(webp)、Wallhaven(png) 等。
pub async fn download_image(url: &str, timeout_secs: u64, prefer_proxy: bool) -> Result<Vec<u8>, String> {
    let response = request(url, timeout_secs, prefer_proxy)
        .await
        .map_err(|err| format!("图片下载失败（{err}）"))?;
    let bytes = response
        .bytes()
        .await
        .map_err(|err| format!("图片下载失败（{err}）"))?
        .to_vec();
    if bytes.len() < 1000 {
        return Err("图片下载失败（内容为空）".into());
    }
    if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        return Ok(bytes);
    }
    let image = crate::image_ops::open_image(&bytes)?;
    let image = crate::image_ops::limit_edge(image);
    crate::image_ops::to_jpeg(&image, 90)
}

/// 旧版把壁纸来源写进 EXIF，非 ASCII 会被转义。读取历史数据时还原一下。
pub fn restore_exif_text(text: &str) -> String {
    if !text.contains("\\x") {
        return text.to_string();
    }
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'\\' && index + 1 < bytes.len() {
            match bytes[index + 1] {
                b'x' if index + 3 < bytes.len() => {
                    if let Ok(hex) = std::str::from_utf8(&bytes[index + 2..index + 4]) {
                        if let Ok(byte) = u8::from_str_radix(hex, 16) {
                            out.push(byte);
                            index += 4;
                            continue;
                        }
                    }
                }
                b'\\' => {
                    out.push(b'\\');
                    index += 2;
                    continue;
                }
                b'"' => {
                    out.push(b'"');
                    index += 2;
                    continue;
                }
                _ => {}
            }
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8(out).unwrap_or_else(|_| text.to_string())
}

#[cfg(test)]
mod tests {
    use super::{parse_fx, parse_vx, pick_recent, restore_exif_text, strip_furigana, x_status_id, Wallpaper};

    fn sample() -> Vec<Wallpaper> {
        (0..8)
            .map(|index| Wallpaper {
                copyright: format!("地点{index}的一段足够长的说明文字"),
                url: format!("https://example.com/{index}.jpg"),
            })
            .collect()
    }

    #[test]
    fn past_wallpaper_skips_the_current_photo() {
        let images = sample();
        for _ in 0..30 {
            let url = pick_recent(&images, "另一处完全不同的风景名称说明", "也不相同的旧地点说明文字", &images[0].url)
                .expect("有其它壁纸");
            assert_ne!(url, images[0].url);
        }
    }

    #[test]
    fn copyright_utf8_is_restored() {
        let raw = "粉红色的苹果花, 阿维拉海滩, 加利福尼亚州, 美国";
        let escaped = r"\xe7\xb2\x89\xe7\xba\xa2\xe8\x89\xb2\xe7\x9a\x84\xe8\x8b\xb9\xe6\x9e\x9c\xe8\x8a\xb1, \xe9\x98\xbf\xe7\xbb\xb4\xe6\x8b\x89\xe6\xb5\xb7\xe6\xbb\xa9, \xe5\x8a\xa0\xe5\x88\xa9\xe7\xa6\x8f\xe5\xb0\xbc\xe4\xba\x9a\xe5\xb7\x9e, \xe7\xbe\x8e\xe5\x9b\xbd";
        assert_eq!(restore_exif_text(escaped), raw);
        assert_eq!(restore_exif_text("scarlet"), "scarlet");
    }

    #[test]
    fn furigana_is_stripped() {
        assert_eq!(strip_furigana("男(おとこ)の子(こ)"), "男の子");
        assert_eq!(strip_furigana("番号(ばんごう)"), "番号");
        assert_eq!(strip_furigana("ひまわり"), "ひまわり");
        assert_eq!(strip_furigana("会(あ)う"), "会う");
    }

    #[test]
    fn x_status_id_is_extracted() {
        assert_eq!(x_status_id("https://x.com/foo/status/1234567890"), Some("1234567890".into()));
        assert_eq!(x_status_id("https://twitter.com/foo/status/12345/photo/1"), Some("12345".into()));
        assert_eq!(x_status_id("https://x.com/i/status/789012"), Some("789012".into()));
        assert_eq!(x_status_id("https://x.com/foo/notastatus/123"), None);
    }

    #[test]
    fn fx_video_is_parsed() {
        let json = serde_json::json!({
            "code": 200,
            "tweet": {
                "author": {"name": "Example", "screen_name": "ex"},
                "text": "hello video",
                "media": {
                    "videos": [
                        {
                            "url": "https://video.twimg.com/a.mp4",
                            "width": 1280,
                            "height": 720,
                            "duration": 12.5,
                            "thumbnail_url": "https://pbs.twimg.com/thumb.jpg"
                        }
                    ]
                }
            }
        });
        let info = parse_fx(&json).expect("fx parse");
        assert_eq!(info.author, "Example");
        assert_eq!(info.handle, "ex");
        assert_eq!(info.variants.len(), 1);
        assert_eq!(info.variants[0].label, "1280 × 720");
        assert_eq!(info.variants[0].duration, Some(12.5));
    }

    #[test]
    fn vx_video_is_parsed() {
        let json = serde_json::json!({
            "user_name": "Example",
            "user_screen_name": "ex",
            "text": "hello video",
            "media_extended": [
                {"type": "photo", "url": "https://pbs.twimg.com/p.jpg"},
                {
                    "type": "video",
                    "url": "https://video.twimg.com/b.mp4",
                    "thumbnail_url": "https://pbs.twimg.com/thumb.jpg",
                    "size": {"width": 640, "height": 360}
                }
            ]
        });
        let info = parse_vx(&json).expect("vx parse");
        assert_eq!(info.author, "Example");
        assert_eq!(info.variants.len(), 1);
        assert_eq!(info.variants[0].label, "640 × 360");
        assert!(info.variants[0].duration.is_none());
    }
}
