use crate::platform::safe;
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    env,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Deserialize, Serialize, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Scope {
    All,
    Codex,
    Dev,
    Folder,
}
#[derive(Clone, Debug)]
pub struct Root {
    pub path: PathBuf,
    pub label: String,
    pub codex: bool,
}
fn var(key: &str) -> Option<PathBuf> {
    env::var_os(key)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}
fn add(out: &mut Vec<Root>, p: PathBuf, label: &str, codex: bool) {
    if p.parent().is_some() && safe(&p) && p.is_dir() && !out.iter().any(|r| r.path == p) {
        out.push(Root {
            path: p,
            label: label.into(),
            codex,
        })
    }
}
trait Provider {
    fn detect(&self, out: &mut Vec<Root>) -> Result<(), String>;
}
struct Codex;
impl Provider for Codex {
    fn detect(&self, out: &mut Vec<Root>) -> Result<(), String> {
        for p in [
            var("CODEX_HOME"),
            var("USERPROFILE").map(|p| p.join(".codex")),
        ]
        .into_iter()
        .flatten()
        {
            add(out, p, "Codex", true)
        }
        for base in [var("LOCALAPPDATA"), var("APPDATA")].into_iter().flatten() {
            for name in [
                "Codex",
                "OpenAI/Codex",
                "com.openai.codex",
                "Programs/Codex/User Data",
                "Code/User/globalStorage/openai.chatgpt",
                "Cursor/User/globalStorage/openai.chatgpt",
            ] {
                add(out, base.join(name), "Codex 应用", true)
            }
        }
        if let Some(packages) = var("LOCALAPPDATA")
            .map(|p| p.join("Packages"))
            .filter(|p| safe(p))
        {
            for d in std::fs::read_dir(packages).into_iter().flatten().flatten() {
                if d.file_name()
                    .to_string_lossy()
                    .to_lowercase()
                    .starts_with("openai.codex_")
                {
                    add(out, d.path(), "Codex 桌面端", true)
                }
            }
        }
        Ok(())
    }
}
pub fn category(root: &Root, path: &Path) -> String {
    if !root.codex {
        return root.label.clone();
    }
    let rel = path
        .strip_prefix(&root.path)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
        .to_ascii_lowercase();
    let name = rel.rsplit('/').next().unwrap_or("");
    let parts: Vec<_> = rel.split('/').collect();
    let class = if parts.contains(&"worktrees") || parts.contains(&".git") {
        "Git 工作树"
    } else if name.contains(".sqlite")
        || name.ends_with(".db")
        || name.ends_with("-wal")
        || name.ends_with("-shm")
    {
        "数据库"
    } else if parts.contains(&"archived_sessions") {
        "归档会话"
    } else if parts.contains(&"sessions") {
        "历史会话"
    } else if name == "history.jsonl" {
        "历史索引"
    } else if parts.contains(&"shell_snapshots") {
        "Shell 快照"
    } else if parts.contains(&"crashpad") || name.ends_with(".dmp") {
        "崩溃报告"
    } else if parts.contains(&"logs") || parts.contains(&"log") || name.ends_with(".log") {
        "日志"
    } else if parts.contains(&"tmp") || parts.contains(&"temp") {
        "临时文件"
    } else if parts.contains(&"code cache") {
        "代码缓存"
    } else if parts.contains(&"gpucache") {
        "GPU 缓存"
    } else if parts.iter().any(|n| n.ends_with("cache") || *n == "caches") {
        "缓存"
    } else {
        "其他数据"
    };
    format!("Codex · {class}")
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Rule {
    id: String,
    name: String,
    variable: String,
    base: String,
    fallback: String,
    child: String,
    platform: String,
    risk: String,
    method: String,
    selected: bool,
    r#match: String,
    exclude: String,
    min_days: u32,
    impact: String,
}
fn rules(raw: &str) -> Result<Vec<Rule>, String> {
    let rules: Vec<Rule> = serde_json::from_str(raw).map_err(|_| "规则格式错误")?;
    let mut ids = HashSet::new();
    for r in &rules {
        if r.id.is_empty()
            || !ids.insert(&r.id)
            || r.platform != "windows"
            || r.risk != "Protected"
            || r.method != "analysis"
            || r.selected
            || r.r#match != "metadata"
            || r.exclude != "links-offline"
            || r.min_days != 0
            || r.impact.is_empty()
            || r.name.is_empty()
            || !matches!(r.base.as_str(), "USERPROFILE" | "LOCALAPPDATA")
            || r.variable.is_empty()
            || !r
                .variable
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_')
            || r.fallback.is_empty()
            || [&r.child, &r.fallback].iter().any(|v| {
                Path::new(v)
                    .components()
                    .any(|c| !matches!(c, std::path::Component::Normal(_)))
            })
        {
            return Err("规则未通过只读校验".into());
        }
    }
    Ok(rules)
}
// Read only known Go variables from the user GOENV file, never run project tools.
fn go_config() -> HashMap<String, PathBuf> {
    let mut map = HashMap::new();
    if let Some(path) = var("GOENV")
        .or_else(|| var("APPDATA").map(|p| p.join("go/env")))
        .filter(|p| safe(p) && p.metadata().is_ok_and(|m| m.is_file() && m.len() < 65536))
        && let Ok(s) = std::fs::read_to_string(path)
    {
        for line in s.lines() {
            if let Some((k, v)) = line.split_once('=')
                && matches!(k, "GOCACHE" | "GOMODCACHE" | "GOPATH")
            {
                map.insert(k.into(), v.into());
            }
        }
    }
    map
}
impl Provider for Rule {
    fn detect(&self, out: &mut Vec<Root>) -> Result<(), String> {
        let config = self
            .id
            .starts_with("go-")
            .then(go_config)
            .unwrap_or_default();
        let get = |k: &str| var(k).or_else(|| config.get(k).cloned());
        let path = get(&self.variable)
            .or_else(|| {
                if self.id == "go-mod" {
                    get("GOPATH")
                        .and_then(|p| env::split_paths(&p).next())
                        .map(|p| p.join("pkg/mod"))
                } else {
                    None
                }
            })
            .or_else(|| var(&self.base).map(|p| p.join(&self.fallback)));
        if let Some(mut p) = path {
            if !self.child.is_empty() {
                p.push(&self.child)
            }
            add(out, p, &self.name, false)
        }
        Ok(())
    }
}
pub fn detect(scope: Scope, path: Option<String>) -> Result<Vec<Root>, String> {
    let mut roots = vec![];
    if scope == Scope::Folder {
        let p = PathBuf::from(path.unwrap_or_default());
        if !safe(&p) || !p.is_dir() {
            return Err("请选择可访问的本地绝对目录，不能包含链接或云占位符".into());
        }
        roots.push(Root {
            path: p,
            label: "自选目录".into(),
            codex: false,
        });
    }
    if matches!(scope, Scope::All | Scope::Codex) {
        Codex.detect(&mut roots)?
    }
    if matches!(scope, Scope::All | Scope::Dev) {
        for r in rules(include_str!("../../rules/developer.json"))? {
            r.detect(&mut roots)?
        }
    }
    roots.sort_by_key(|r| std::cmp::Reverse(r.path.components().count()));
    Ok(roots)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn schema() {
        let raw = include_str!("../../rules/developer.json");
        assert!(rules(raw).unwrap().len() >= 10);
        assert!(rules(&raw.replace("Protected", "Safe")).is_err());
        assert!(rules(&raw.replace("analysis", "shell")).is_err())
    }
    #[test]
    fn classify() {
        let r = Root {
            path: "home".into(),
            label: String::new(),
            codex: true,
        };
        for (p, c) in [
            ("sessions/a.jsonl", "历史会话"),
            ("state.sqlite-wal", "数据库"),
            ("auth.json", "其他数据"),
            ("GPUCache/a", "GPU 缓存"),
        ] {
            assert!(category(&r, &r.path.join(p)).ends_with(c))
        }
    }
}
