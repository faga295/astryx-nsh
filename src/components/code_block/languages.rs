//! Opt-in Rust counterparts of Astryx CodeBlock/languages at d63c249.
//! Copyright (c) 2026 Meta Platforms, Inc. See ASTRYX-LICENSE.
use super::tokenizer::{CodeLanguage, Grammar, sticky_regex};
use std::rc::Rc;

fn language(
    name: &str,
    ids: &[&str],
    extensions: &[&str],
    files: &[&str],
    default_type: &str,
    patterns: &[super::grammars::Pattern],
) -> CodeLanguage {
    let strings = |list: &[&str]| list.iter().map(|s| s.to_string().into()).collect();
    let rules = patterns
        .iter()
        .map(|&(kind, pattern, flags)| {
            (
                kind.into(),
                sticky_regex(pattern, flags).expect("valid opt-in CodeBlock grammar"),
            )
        })
        .collect();
    CodeLanguage::with_grammar(
        name,
        strings(ids),
        strings(extensions),
        strings(files),
        Rc::new(Grammar {
            default_type: default_type.to_owned().into(),
            rules,
        }),
    )
}

/// The opt-in dockerfile grammar and file metadata.
pub fn dockerfile() -> CodeLanguage {
    const PATTERNS: &[super::grammars::Pattern] = &[
        ("comment", r###"#[^\n]*"###, ""),
        (
            "keyword",
            r###"^[ \t]*(?:FROM|RUN|CMD|LABEL|EXPOSE|ENV|ADD|COPY|ENTRYPOINT|VOLUME|USER|WORKDIR|ARG|ONBUILD|STOPSIGNAL|HEALTHCHECK|SHELL)\b"###,
            "im",
        ),
        ("keyword", r###"\bAS\b"###, ""),
        ("string", r###""(?:[^"\\\n]|\\.)*""###, ""),
        ("string", r###"'(?:[^'\\\n]|\\.)*'"###, ""),
        ("variable", r###"\$\{?\w+\}?"###, ""),
        (
            "number",
            r###"\b(?:0[xX][\da-fA-F_]+|0[bB][01_]+|0[oO][0-7_]+|\d[\d_]*\.?[\d_]*(?:[eE][+-]?\d+)?)[a-zA-Z]*\b"###,
            "",
        ),
        ("operator", r###"[&|\\=]+"###, ""),
    ];
    thread_local! {
        static LANGUAGE: CodeLanguage = language(
            "dockerfile", &["dockerfile", "docker"], &["dockerfile"], &["Dockerfile", "Containerfile"], "variable", PATTERNS,
        );
    }
    LANGUAGE.with(Clone::clone)
}

/// The opt-in graphql grammar and file metadata.
pub fn graphql() -> CodeLanguage {
    const PATTERNS: &[super::grammars::Pattern] = &[
        ("comment", r###"#[^\n]*"###, ""),
        ("variable", r###"\$\w+"###, ""),
        ("constant", r###"@\w+"###, ""),
        ("string", r###""""[\s\S]*?""""###, ""),
        ("string", r###""(?:[^"\\\n]|\\.)*""###, ""),
        ("string", r###"'(?:[^'\\\n]|\\.)*'"###, ""),
        (
            "number",
            r###"\b(?:0[xX][\da-fA-F_]+|0[bB][01_]+|0[oO][0-7_]+|\d[\d_]*\.?[\d_]*(?:[eE][+-]?\d+)?)[a-zA-Z]*\b"###,
            "",
        ),
        (
            "keyword",
            r###"\b(?:query|mutation|subscription|fragment|on|type|input|enum|interface|union|scalar|schema|extend|directive|implements|repeatable|true|false|null)\b"###,
            "",
        ),
        ("function", r###"\b[a-zA-Z_$][\w$]*(?=\s*\()"###, ""),
        ("type", r###"\b[A-Z][a-zA-Z0-9_]*\b"###, ""),
        ("operator", r###"[+\-*/%=!<>&|^~?:]+"###, ""),
        ("punctuation", r###"[{}()\[\];,.@]"###, ""),
    ];
    thread_local! {
        static LANGUAGE: CodeLanguage = language(
            "graphql", &["graphql", "gql"], &["graphql", "gql"], &[], "variable", PATTERNS,
        );
    }
    LANGUAGE.with(Clone::clone)
}

/// The opt-in java grammar and file metadata.
pub fn java() -> CodeLanguage {
    const PATTERNS: &[super::grammars::Pattern] = &[
        ("comment", r###"\/\*[\s\S]*?\*\/"###, ""),
        ("comment", r###"\/\/[^\n]*"###, ""),
        ("constant", r###"@\w+"###, ""),
        ("string", r###""""[\s\S]*?""""###, ""),
        ("string", r###""(?:[^"\\\n]|\\.)*""###, ""),
        ("string", r###"'(?:[^'\\\n]|\\.)*'"###, ""),
        (
            "number",
            r###"\b(?:0[xX][\da-fA-F_]+|0[bB][01_]+|0[oO][0-7_]+|\d[\d_]*\.?[\d_]*(?:[eE][+-]?\d+)?)[a-zA-Z]*\b"###,
            "",
        ),
        (
            "keyword",
            r###"\b(?:abstract|assert|boolean|break|byte|case|catch|char|class|const|continue|default|do|double|else|enum|extends|final|finally|float|for|if|implements|import|instanceof|int|interface|long|native|new|package|private|protected|public|return|short|static|super|switch|synchronized|this|throw|throws|transient|try|var|void|volatile|while|record|sealed|permits|yield|true|false|null)\b"###,
            "",
        ),
        ("function", r###"\b[a-zA-Z_$][\w$]*(?=\s*\()"###, ""),
        ("type", r###"\b[A-Z][a-zA-Z0-9_]*\b"###, ""),
        ("operator", r###"[+\-*/%=!<>&|^~?:]+"###, ""),
        ("punctuation", r###"[{}()\[\];,.@]"###, ""),
    ];
    thread_local! {
        static LANGUAGE: CodeLanguage = language(
            "java", &["java"], &["java"], &[], "variable", PATTERNS,
        );
    }
    LANGUAGE.with(Clone::clone)
}

/// The opt-in lua grammar and file metadata.
pub fn lua() -> CodeLanguage {
    const PATTERNS: &[super::grammars::Pattern] = &[
        ("comment", r###"--\[(=*)\[[\s\S]*?\]\1\]"###, ""),
        ("comment", r###"--[^\n]*"###, ""),
        ("string", r###"\[(=*)\[[\s\S]*?\]\1\]"###, ""),
        ("string", r###""(?:[^"\\\n]|\\.)*""###, ""),
        ("string", r###"'(?:[^'\\\n]|\\.)*'"###, ""),
        (
            "number",
            r###"\b(?:0[xX][\da-fA-F_]+|0[bB][01_]+|0[oO][0-7_]+|\d[\d_]*\.?[\d_]*(?:[eE][+-]?\d+)?)[a-zA-Z]*\b"###,
            "",
        ),
        (
            "keyword",
            r###"\b(?:and|break|do|else|elseif|end|false|for|function|goto|if|in|local|nil|not|or|repeat|return|then|true|until|while)\b"###,
            "",
        ),
        ("function", r###"\b[a-zA-Z_$][\w$]*(?=\s*\()"###, ""),
        ("type", r###"\b[A-Z][a-zA-Z0-9_]*\b"###, ""),
        ("operator", r###"[+\-*/%=!<>&|^~?:]+"###, ""),
        ("punctuation", r###"[{}()\[\];,.@]"###, ""),
    ];
    thread_local! {
        static LANGUAGE: CodeLanguage = language(
            "lua", &["lua"], &["lua"], &[], "variable", PATTERNS,
        );
    }
    LANGUAGE.with(Clone::clone)
}

/// The opt-in objective-c grammar and file metadata.
pub fn objective_c() -> CodeLanguage {
    const PATTERNS: &[super::grammars::Pattern] = &[
        ("comment", r###"\/\*[\s\S]*?\*\/"###, ""),
        ("comment", r###"\/\/[^\n]*"###, ""),
        ("keyword", r###"^[ \t]*#\s*\w+"###, "m"),
        ("string", r###"@"(?:[^"\\\n]|\\.)*""###, ""),
        ("keyword", r###"@\w+"###, ""),
        ("string", r###""(?:[^"\\\n]|\\.)*""###, ""),
        ("string", r###"'(?:[^'\\\n]|\\.)*'"###, ""),
        (
            "number",
            r###"\b(?:0[xX][\da-fA-F_]+|0[bB][01_]+|0[oO][0-7_]+|\d[\d_]*\.?[\d_]*(?:[eE][+-]?\d+)?)[a-zA-Z]*\b"###,
            "",
        ),
        (
            "keyword",
            r###"\b(?:auto|break|case|char|const|continue|default|do|double|else|enum|extern|float|for|goto|if|inline|int|long|register|restrict|return|short|signed|sizeof|static|struct|switch|typedef|union|unsigned|void|volatile|while|bool|true|false|NULL|nullptr|alignas|alignof|catch|class|concept|constexpr|consteval|co_await|co_return|co_yield|decltype|delete|explicit|export|friend|mutable|namespace|new|noexcept|operator|override|private|protected|public|requires|static_assert|template|this|throw|try|typename|using|virtual|final|id|self|super|nil|Nil|YES|NO|SEL|BOOL|instancetype)\b"###,
            "",
        ),
        ("function", r###"\b[a-zA-Z_$][\w$]*(?=\s*\()"###, ""),
        ("type", r###"\b[A-Z][a-zA-Z0-9_]*\b"###, ""),
        ("operator", r###"[+\-*/%=!<>&|^~?:]+"###, ""),
        ("punctuation", r###"[{}()\[\];,.@]"###, ""),
    ];
    thread_local! {
        static LANGUAGE: CodeLanguage = language(
            "objective-c", &["objective-c", "objc", "m", "mm"], &["m", "mm"], &[], "variable", PATTERNS,
        );
    }
    LANGUAGE.with(Clone::clone)
}

/// The opt-in powershell grammar and file metadata.
pub fn powershell() -> CodeLanguage {
    const PATTERNS: &[super::grammars::Pattern] = &[
        ("comment", r###"#[^\n]*"###, ""),
        ("comment", r###"<#[\s\S]*?#>"###, ""),
        ("variable", r###"\$[\w:]+"###, ""),
        ("function", r###"\b[A-Z][a-z]+-[A-Z]\w*"###, ""),
        ("operator", r###"-[a-z]+\b"###, ""),
        ("string", r###""(?:[^"\\\n]|\\.)*""###, ""),
        ("string", r###"'(?:[^'\\\n]|\\.)*'"###, ""),
        (
            "number",
            r###"\b(?:0[xX][\da-fA-F_]+|0[bB][01_]+|0[oO][0-7_]+|\d[\d_]*\.?[\d_]*(?:[eE][+-]?\d+)?)[a-zA-Z]*\b"###,
            "",
        ),
        (
            "keyword",
            r###"\b(?:begin|break|catch|class|continue|data|do|dynamicparam|else|elseif|end|exit|filter|finally|for|foreach|function|if|in|param|process|return|switch|throw|trap|try|until|using|while)\b"###,
            "",
        ),
        ("function", r###"\b[a-zA-Z_$][\w$]*(?=\s*\()"###, ""),
        ("type", r###"\b[A-Z][a-zA-Z0-9_]*\b"###, ""),
        ("operator", r###"[+\-*/%=!<>&|^~?:]+"###, ""),
        ("punctuation", r###"[{}()\[\];,.@]"###, ""),
    ];
    thread_local! {
        static LANGUAGE: CodeLanguage = language(
            "powershell", &["powershell", "ps1", "pwsh"], &["ps1", "psm1", "psd1"], &[], "variable", PATTERNS,
        );
    }
    LANGUAGE.with(Clone::clone)
}

/// The opt-in ruby grammar and file metadata.
pub fn ruby() -> CodeLanguage {
    const PATTERNS: &[super::grammars::Pattern] = &[
        ("comment", r###"#[^\n]*"###, ""),
        ("constant", r###":\w+"###, ""),
        ("variable", r###"@{1,2}\w+|\$\w+"###, ""),
        ("string", r###""(?:[^"\\\n]|\\.)*""###, ""),
        ("string", r###"'(?:[^'\\\n]|\\.)*'"###, ""),
        (
            "number",
            r###"\b(?:0[xX][\da-fA-F_]+|0[bB][01_]+|0[oO][0-7_]+|\d[\d_]*\.?[\d_]*(?:[eE][+-]?\d+)?)[a-zA-Z]*\b"###,
            "",
        ),
        (
            "keyword",
            r###"\b(?:alias|and|begin|break|case|class|def|defined|do|else|elsif|end|ensure|false|for|if|in|module|next|nil|not|or|redo|rescue|retry|return|self|super|then|true|undef|unless|until|when|while|yield|require|attr_accessor)\b"###,
            "",
        ),
        ("function", r###"\b[a-zA-Z_$][\w$]*(?=\s*\()"###, ""),
        ("type", r###"\b[A-Z][a-zA-Z0-9_]*\b"###, ""),
        ("operator", r###"[+\-*/%=!<>&|^~?:]+"###, ""),
        ("punctuation", r###"[{}()\[\];,.@]"###, ""),
    ];
    thread_local! {
        static LANGUAGE: CodeLanguage = language(
            "ruby", &["ruby", "rb"], &["rb", "rake", "gemspec"], &["Gemfile", "Rakefile"], "variable", PATTERNS,
        );
    }
    LANGUAGE.with(Clone::clone)
}

/// The opt-in thrift grammar and file metadata.
pub fn thrift() -> CodeLanguage {
    const PATTERNS: &[super::grammars::Pattern] = &[
        ("comment", r###"\/\*[\s\S]*?\*\/"###, ""),
        ("comment", r###"\/\/[^\n]*"###, ""),
        ("comment", r###"#[^\n]*"###, ""),
        ("string", r###""(?:[^"\\\n]|\\.)*""###, ""),
        ("string", r###"'(?:[^'\\\n]|\\.)*'"###, ""),
        (
            "number",
            r###"\b(?:0[xX][\da-fA-F_]+|0[bB][01_]+|0[oO][0-7_]+|\d[\d_]*\.?[\d_]*(?:[eE][+-]?\d+)?)[a-zA-Z]*\b"###,
            "",
        ),
        (
            "keyword",
            r###"\b(?:namespace|include|cpp_include|typedef|enum|struct|union|exception|service|extends|oneway|void|throws|const|required|optional|bool|byte|i8|i16|i32|i64|double|string|binary|list|set|map|true|false)\b"###,
            "",
        ),
        ("function", r###"\b[a-zA-Z_$][\w$]*(?=\s*\()"###, ""),
        ("type", r###"\b[A-Z][a-zA-Z0-9_]*\b"###, ""),
        ("operator", r###"[+\-*/%=!<>&|^~?:]+"###, ""),
        ("punctuation", r###"[{}()\[\];,.@]"###, ""),
    ];
    thread_local! {
        static LANGUAGE: CodeLanguage = language(
            "thrift", &["thrift"], &["thrift"], &[], "variable", PATTERNS,
        );
    }
    LANGUAGE.with(Clone::clone)
}

/// The opt-in toml grammar and file metadata.
pub fn toml() -> CodeLanguage {
    const PATTERNS: &[super::grammars::Pattern] = &[
        ("comment", r###"#[^\n]*"###, ""),
        ("tag", r###"^[ \t]*\[\[?[^\]\n]+\]\]?"###, "m"),
        ("property", r###"^[ \t]*[\w."'-]+(?=\s*=)"###, "m"),
        ("string", r###""""[\s\S]*?"""|'''[\s\S]*?'''"###, ""),
        ("string", r###""(?:[^"\\\n]|\\.)*""###, ""),
        ("string", r###"'[^'\n]*'"###, ""),
        ("constant", r###"\b(?:true|false)\b"###, ""),
        ("number", r###"[+-]?\b\d[\d_:.TZ+-]*\b"###, ""),
        ("operator", r###"="###, ""),
        ("punctuation", r###"[\[\]{},.]"###, ""),
    ];
    thread_local! {
        static LANGUAGE: CodeLanguage = language(
            "toml", &["toml"], &["toml"], &[], "variable", PATTERNS,
        );
    }
    LANGUAGE.with(Clone::clone)
}
