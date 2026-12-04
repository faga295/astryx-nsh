//! CodeBlock tokens have line-relative UTF-16 offsets, including when used from Rust.
use super::grammars;
use crate::{CallbackProp, MarkdownCodeLanguage, MarkdownCodeToken};
use nsh_core::{
    element::{Callback, JsHost, JsIn, JsOwned, PropError, TsTypes},
    prelude::*,
};
use regress::Regex;
use std::{
    cell::RefCell,
    collections::HashMap,
    rc::Rc,
    task::{Context, Poll, Waker},
    time::Duration,
};

pub type CodeLanguage = MarkdownCodeLanguage;
pub type SyntaxToken = MarkdownCodeToken;
pub type CodeLanguageToken = SyntaxToken;
pub type TokenLine = Vec<SyntaxToken>;
pub type CodeLanguageTokenize = CallbackProp<(SharedString, SharedString), Vec<SyntaxToken>>;
pub const SYNC_TOKENIZE_THRESHOLD: usize = 2000;
pub const TOKEN_TYPES: &[&str] = &[
    "keyword",
    "string",
    "comment",
    "number",
    "function",
    "type",
    "tag",
    "attribute",
    "property",
    "operator",
    "constant",
    "punctuation",
    "variable",
];

#[derive(Clone, Debug, PartialEq)]
pub enum CodeLanguageInput {
    Identifier(SharedString),
    Language(CodeLanguage),
}
impl Default for CodeLanguageInput {
    fn default() -> Self {
        Self::Identifier("plaintext".into())
    }
}
impl CodeLanguageInput {
    pub(super) fn label(&self) -> &SharedString {
        match self {
            Self::Identifier(id) => id,
            Self::Language(language) => &language.name,
        }
    }
}
impl From<&str> for CodeLanguageInput {
    fn from(value: &str) -> Self {
        Self::Identifier(value.to_owned().into())
    }
}
impl From<CodeLanguage> for CodeLanguageInput {
    fn from(value: CodeLanguage) -> Self {
        Self::Language(value)
    }
}
impl JsValue for CodeLanguageInput {
    fn ts_type(types: &mut TsTypes) -> String {
        declare_token_types(types);
        format!("string | {}", CodeLanguage::ts_type(types))
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        if let Some(id) = value.as_string() {
            Ok(Self::Identifier(id.into()))
        } else {
            CodeLanguage::from_js(value).map(Self::Language)
        }
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Identifier(id) => id.to_js(host),
            Self::Language(lang) => lang.to_js(host),
        }
    }
}

fn declare_token_types(types: &mut TsTypes) {
    let token = SyntaxToken::ts_type(types);
    types.declare("SyntaxToken", |_| {
        format!("export type SyntaxToken = {token};")
    });
    types.declare("TokenLine", |_| {
        "export type TokenLine = SyntaxToken[];".into()
    });
    types.declare("CodeLanguageToken", |_| {
        "export type CodeLanguageToken = SyntaxToken;".into()
    });
    types.declare("CodeLanguageTokenize", |_| "export type CodeLanguageTokenize = (code: string, language: string) => CodeLanguageToken[];".into());
}

#[derive(Clone, Debug, PartialEq)]
pub struct CreateCodeLanguageOptions {
    pub name: SharedString,
    pub identifiers: Vec<SharedString>,
    pub file_extensions: Option<Vec<SharedString>>,
    pub file_names: Option<Vec<SharedString>>,
    pub tokenize: CodeLanguageTokenize,
}
impl nsh_core::element::Arg for CreateCodeLanguageOptions {
    fn ts_type(types: &mut TsTypes) -> String {
        declare_token_types(types);
        types.declare("CreateCodeLanguageOptions", |_| "export interface CreateCodeLanguageOptions {name:string; identifiers:ReadonlyArray<string>; fileExtensions?:ReadonlyArray<string>; fileNames?:ReadonlyArray<string>; tokenize:CodeLanguageTokenize}".into())
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        Ok(Self {
            name: JsValue::from_js(value.field("name")?.get())?,
            identifiers: JsValue::from_js(value.field("identifiers")?.get())?,
            file_extensions: JsValue::from_js(value.field("fileExtensions")?.get())?,
            file_names: JsValue::from_js(value.field("fileNames")?.get())?,
            tokenize: JsValue::from_js(value.field("tokenize")?.get())?,
        })
    }
}
pub fn create_code_language(options: CreateCodeLanguageOptions) -> CodeLanguage {
    let mut language = CodeLanguage::new(options.name, options.identifiers, options.tokenize);
    language.file_extensions = options.file_extensions.unwrap_or_default();
    language.file_names = options.file_names.unwrap_or_default();
    language
}

#[derive(Debug)]
pub(crate) struct Grammar {
    pub(crate) default_type: SharedString,
    pub(crate) rules: Vec<(SharedString, Regex)>,
}
impl PartialEq for Grammar {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}
fn grammar(language: &CodeLanguageInput) -> Option<Rc<Grammar>> {
    let id = match language {
        CodeLanguageInput::Identifier(id) => id,
        CodeLanguageInput::Language(lang) => return lang.grammar().cloned(),
    };
    thread_local! { static GRAMMARS: RefCell<HashMap<&'static str,Rc<Grammar>>> = RefCell::default(); }
    let (canonical, default_type, patterns) = grammars::definition(id)?;
    Some(GRAMMARS.with(|cache| {
        cache
            .borrow_mut()
            .entry(canonical)
            .or_insert_with(|| {
                let rules = patterns
                    .iter()
                    .map(|&(kind, pattern, flags)| {
                        (
                            kind.into(),
                            sticky_regex(pattern, flags).expect("valid built-in CodeBlock grammar"),
                        )
                    })
                    .collect();
                Rc::new(Grammar {
                    default_type: default_type.into(),
                    rules,
                })
            })
            .clone()
    }))
}

/// An empty final alternative always matches at the requested offset. This
/// preserves lookbehind and anchors while preventing a search of the suffix.
pub(crate) fn sticky_regex(source: &str, flags: &str) -> Result<Regex, regress::Error> {
    Regex::with_flags(&format!("(?:{source})|"), flags)
}

pub(crate) fn tokenize_line(code: &str, start: usize, end: usize, grammar: &Grammar) -> TokenLine {
    let mut tokens = Vec::new();
    let mut pos = start;
    let mut offset = 0;
    while pos < end {
        let matched = grammar.rules.iter().find_map(|(kind, regex)| {
            let found = regex.find_from(code, pos).next()?;
            (found.start() == pos && found.end() > pos).then_some((kind.as_ref(), found.end()))
        });
        let (kind, next) =
            matched.unwrap_or_else(|| ("", pos + code[pos..].chars().next().unwrap().len_utf8()));
        let next_offset = offset + code[pos..next].encode_utf16().count();
        if !kind.is_empty() && kind != grammar.default_type.as_ref() {
            tokens.push(SyntaxToken {
                r#type: kind.to_owned().into(),
                start: offset,
                end: next_offset,
            });
        }
        pos = next;
        offset = next_offset;
    }
    tokens
}

pub fn flat_tokens_to_lines(tokens: Vec<SyntaxToken>, code: &str) -> Vec<TokenLine> {
    let mut starts = vec![0];
    let mut offset = 0;
    for ch in code.chars() {
        offset += ch.len_utf16();
        if ch == '\n' {
            starts.push(offset);
        }
    }
    let mut lines = vec![Vec::new(); starts.len()];
    for mut token in tokens {
        let index = starts.partition_point(|start| *start <= token.start) - 1;
        token.start -= starts[index];
        token.end = token.end.saturating_sub(starts[index]);
        lines[index].push(token);
    }
    lines
}

pub fn tokenize(code: &str, language: &CodeLanguageInput) -> Result<Vec<TokenLine>, String> {
    if let Some(grammar) = grammar(language) {
        let mut start = 0;
        return Ok(code
            .split('\n')
            .map(|line| {
                let end = start + line.len();
                let tokens = tokenize_line(code, start, end, &grammar);
                start = end + 1;
                tokens
            })
            .collect());
    }
    match language {
        CodeLanguageInput::Identifier(_) => Ok(vec![]),
        CodeLanguageInput::Language(lang) => {
            let mut future =
                Box::pin(lang.tokens(code, crate::components::callback::CallFrame::Active));
            match future
                .as_mut()
                .poll(&mut Context::from_waker(Waker::noop()))
            {
                Poll::Ready(tokens) => Ok(flat_tokens_to_lines(tokens?, code)),
                Poll::Pending => {
                    Err("A synchronous tokenizer must return tokens immediately".into())
                }
            }
        }
    }
}

/// Feed batches of about 800 UTF-16 units to a consumer. The async array
/// API retains the last processed batch on abort; the streaming API discards it.
async fn batches<F, Fut, A, Check>(
    code: &str,
    language: &CodeLanguageInput,
    mut on_batch: F,
    mut aborted: A,
    keep_partial: bool,
) -> Result<(), String>
where
    F: FnMut(Vec<TokenLine>, usize) -> Fut,
    Fut: Future<Output = Result<(), String>>,
    A: FnMut() -> Check,
    Check: Future<Output = Result<bool, String>>,
{
    let Some(grammar) = grammar(language) else {
        return match language {
            CodeLanguageInput::Identifier(_) => Ok(()),
            CodeLanguageInput::Language(lang) => {
                on_batch(
                    flat_tokens_to_lines(
                        lang.tokens(code, crate::components::callback::CallFrame::Posted)
                            .await?,
                        code,
                    ),
                    0,
                )
                .await
            }
        };
    };
    let mut batch = Vec::new();
    let mut pos = 0;
    let mut start_line = 0;
    let mut units = 0;
    for line in code.split('\n') {
        let end = pos + line.len();
        batch.push(tokenize_line(code, pos, end, &grammar));
        units += line.encode_utf16().count() + 1;
        pos = end + 1;
        if units >= 800 && end < code.len() {
            let stop = aborted().await?;
            if stop && !keep_partial {
                return Ok(());
            }
            let count = batch.len();
            on_batch(std::mem::take(&mut batch), start_line).await?;
            start_line += count;
            if stop {
                return Ok(());
            }
            units = 0;
            timer(Duration::ZERO).await;
        }
    }
    if !batch.is_empty() {
        on_batch(batch, start_line).await?;
    }
    Ok(())
}
pub async fn tokenize_streaming<F, Fut>(
    code: &str,
    language: &CodeLanguageInput,
    on_batch: F,
    mut aborted: impl FnMut() -> bool,
) -> Result<(), String>
where
    F: FnMut(Vec<TokenLine>, usize) -> Fut,
    Fut: Future<Output = Result<(), String>>,
{
    batches(
        code,
        language,
        on_batch,
        || std::future::ready(Ok(aborted())),
        false,
    )
    .await
}
async fn collect_batches<A, Check>(
    code: &str,
    language: &CodeLanguageInput,
    aborted: A,
) -> Result<Vec<TokenLine>, String>
where
    A: FnMut() -> Check,
    Check: Future<Output = Result<bool, String>>,
{
    let mut all = vec![];
    batches(
        code,
        language,
        |batch, _| {
            all.extend(batch);
            std::future::ready(Ok(()))
        },
        aborted,
        true,
    )
    .await?;
    Ok(all)
}
pub async fn tokenize_async(
    code: &str,
    language: &CodeLanguageInput,
    mut aborted: impl FnMut() -> bool,
) -> Result<Vec<TokenLine>, String> {
    collect_batches(code, language, || std::future::ready(Ok(aborted()))).await
}

#[module]
pub(crate) struct TokenizerFunctions;
#[module(flat)]
impl TokenizerFunctions {
    pub const SYNC_TOKENIZE_THRESHOLD: usize = SYNC_TOKENIZE_THRESHOLD;
    /// List the thirteen native syntax token names.
    pub fn token_types() -> Vec<String> {
        TOKEN_TYPES.iter().map(|s| s.to_string()).collect()
    }
    /// Create a reusable language from a UTF-16 tokenizer.
    pub fn create_code_language(options: CreateCodeLanguageOptions) -> CodeLanguage {
        create_code_language(options)
    }
    /// Convert source-relative UTF-16 tokens to line-relative tokens.
    pub fn flat_tokens_to_lines(tokens: Vec<SyntaxToken>, code: String) -> Vec<TokenLine> {
        flat_tokens_to_lines(tokens, &code)
    }
    /// Tokenize a source string synchronously.
    pub fn tokenize(code: String, language: CodeLanguageInput) -> Result<Vec<TokenLine>, String> {
        tokenize(&code, &language)
    }
    /// Tokenize in yielding batches, optionally stopping on abort.
    pub async fn tokenize_async(
        code: String,
        language: CodeLanguageInput,
        signal: Option<AbortProbe>,
    ) -> Result<Vec<TokenLine>, String> {
        collect_batches(&code, &language, || is_aborted(signal.as_ref())).await
    }
    /// Report each token batch and its first line index.
    pub async fn tokenize_streaming(
        code: String,
        language: CodeLanguageInput,
        on_batch: Callback<(Vec<TokenLine>, usize)>,
        signal: Option<AbortProbe>,
    ) -> Result<(), String> {
        batches(
            &code,
            &language,
            |lines, at| on_batch.call_async((lines, at)),
            || is_aborted(signal.as_ref()),
            false,
        )
        .await
    }
}
// Read the live AbortSignal in the JS call frame that serializes the posted
// argument. No event listener survives a completed or cancelled tokenize job.
use crate::components::node_content::RetainedJsValue;
#[derive(Clone)]
struct Aborted(RetainedJsValue);
impl JsValue for Aborted {
    fn ts_type(_: &mut TsTypes) -> String {
        "boolean".into()
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        RetainedJsValue::from_js(value).map(Self)
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.0.to_js(host)?.get().field("aborted")
    }
}
pub struct AbortProbe {
    signal: Aborted,
    read: Callback<Aborted, bool>,
}
async fn is_aborted(probe: Option<&AbortProbe>) -> Result<bool, String> {
    match probe {
        Some(p) => p.read.call_async(p.signal.clone()).await,
        None => Ok(false),
    }
}
/// Reads cancellation state while the engine serializes a posted callback.
#[class]
pub(crate) struct AbortProbeBridge;
#[class]
impl AbortProbeBridge {
    /// Return the current AbortSignal state.
    pub fn read(aborted: bool) -> bool {
        aborted
    }
}
impl JsValue for AbortProbe {
    fn ts_type(_: &mut TsTypes) -> String {
        "AbortSignal".into()
    }
    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        use nsh_core::element::{Instance, Ret};
        let signal = Aborted::from_js(value)?;
        let bridge = Instance::new(AbortProbeBridge).into_js(value.host())?;
        let read = bridge.get().field("constructor")?.get().field("read")?;
        Ok(Self {
            signal,
            read: <Callback<Aborted, bool> as nsh_core::element::Arg>::from_js(read.get())?,
        })
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        self.signal.0.to_js(host)
    }
}
