use super::{
    field::{FieldLabelIds, field_props, local},
    node_content::{RetainedJsValue, retain_js_value},
};
use crate::{CallbackProp, InputStatus, InputStatusType, theme};
use nsh_core::{
    element::{
        FileDropEvent, JsHost, JsIn, JsKind, JsOwned, PropError, Settles, TsTypes, pick_files,
    },
    file_dialog::FileFilter,
    picker::{FilePickRequest, PickedFile, PickedStatus},
    prelude::*,
};

/// A picked native file or the original File object supplied by a TSX owner.
#[derive(Clone, PartialEq)]
pub struct InputFile {
    pub name: SharedString,
    pub size: u64,
    data: FileData,
}
#[derive(Clone, PartialEq)]
enum FileData {
    Native(PickedFile),
    Script(RetainedJsValue),
}
impl std::fmt::Debug for InputFile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputFile")
            .field("name", &self.name)
            .field("size", &self.size)
            .finish_non_exhaustive()
    }
}
impl From<PickedFile> for InputFile {
    fn from(f: PickedFile) -> Self {
        Self {
            name: f.name.clone().into(),
            size: f.len,
            data: FileData::Native(f),
        }
    }
}
impl InputFile {
    pub fn native_file(&self) -> Option<&PickedFile> {
        if let FileData::Native(f) = &self.data {
            Some(f)
        } else {
            None
        }
    }
}
impl JsValue for InputFile {
    fn ts_type(_: &mut TsTypes) -> String {
        "File".into()
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        let name = SharedString::from_js(v.field("name")?.get())?;
        let size = v
            .field("size")?
            .get()
            .as_number()
            .ok_or_else(|| v.expected("a File with a byte size"))?;
        Ok(Self {
            name,
            size: size as u64,
            data: FileData::Script(retain_js_value(v)?),
        })
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match &self.data {
            FileData::Script(v) => v.to_js(h),
            FileData::Native(f) => Ok(JsOwned::new(
                h,
                h.new_file(&f.data, &f.mime, &f.name, f.last_modified)?,
            )),
        }
    }
}

#[derive(Default, Clone, PartialEq, Debug)]
pub enum FileInputValue {
    #[default]
    Empty,
    Single(InputFile),
    Multiple(Vec<InputFile>),
}
impl FileInputValue {
    fn names(&self) -> String {
        match self {
            Self::Empty => String::new(),
            Self::Single(f) => f.name.to_string(),
            Self::Multiple(files) => files
                .iter()
                .map(|f| f.name.as_ref())
                .collect::<Vec<_>>()
                .join(", "),
        }
    }
}
impl JsValue for FileInputValue {
    fn ts_type(_: &mut TsTypes) -> String {
        "File | File[] | null".into()
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        match v.kind() {
            JsKind::Null | JsKind::Undefined => Ok(Self::Empty),
            JsKind::Array => Vec::<InputFile>::from_js(v).map(Self::Multiple),
            _ => InputFile::from_js(v).map(Self::Single),
        }
    }
    fn to_js<'a>(&self, h: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Empty => Ok(JsOwned::new(h, h.null())),
            Self::Single(f) => f.to_js(h),
            Self::Multiple(v) => v.to_js(h),
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum FileInputMode {
    #[default]
    Input,
    Dropzone,
}

field_props!(FileInputProps {
    pub value:Prop<FileInputValue>,
    pub change_action:Prop<Option<CallbackProp<FileInputValue,Settles>>>,
    pub accept:Prop<Option<SharedString>>,
    #[prop(default)] pub is_multiple:Prop<bool>,
    pub max_size:Prop<Option<f64>>,
    pub max_files:Prop<Option<u32>>,
    pub disabled_message:Prop<Option<SharedString>>,
    #[prop(default)] pub is_loading:Prop<bool>,
    pub placeholder:Prop<Option<SharedString>>,
    #[prop(default)] pub mode:Prop<FileInputMode>,
});
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FileInputEvent {
    #[args(event)]
    Change(FileInputValue),
    #[args(event)]
    ActionError(SharedString),
}

fn accepts(f: &PickedFile, accept: &str) -> bool {
    accept.trim().is_empty()
        || accept.split(',').any(|s| {
            let s = s.trim().to_ascii_lowercase();
            if s.starts_with('.') {
                f.name.to_ascii_lowercase().ends_with(&s)
            } else if let Some(kind) = s.strip_suffix("/*") {
                f.mime
                    .split('/')
                    .next()
                    .is_some_and(|m| m.eq_ignore_ascii_case(kind))
            } else {
                f.mime.eq_ignore_ascii_case(&s)
            }
        })
}

#[component]
pub fn FileInput(props: FileInputProps, cx: Scope<FileInputEvent>) -> impl IntoElement {
    let mut field = props.field();
    let trigger = element_ref();
    let picking = signal(false);
    let lifecycle = super::action_lifecycle::OptimisticAction::<FileInputValue>::new();
    let busy = move || props.is_loading.get() || lifecycle.is_pending();
    let disabled = move || props.is_disabled.get() || busy() || picking.get();
    let display = move || lifecycle.value(|| props.value.get());
    let error = signal(None::<SharedString>);
    field.status = Prop::bind(move || {
        error
            .get()
            .map(|message| InputStatus {
                r#type: InputStatusType::Error,
                message: Some(message),
            })
            .or_else(|| props.status.get())
    });
    let send = move |value: FileInputValue, run_action: bool| {
        cx.emit(FileInputEvent::Change(value.clone()));
        if run_action && let Some(action) = props.change_action.get_untracked() {
            spawn(async move {
                if let Err(e) = lifecycle
                    .run_action(value.clone(), action.call(value))
                    .await
                {
                    cx.emit(FileInputEvent::ActionError(e.into()));
                }
            });
        }
    };
    let receive = move |files: Vec<PickedFile>| {
        if files.is_empty() {
            return;
        }
        let accept = props.accept.get_untracked().unwrap_or_default();
        let mut errors = Vec::new();
        let mut valid = Vec::new();
        for f in files {
            if !accepts(&f, &accept) {
                errors.push(format!(
                    "{} · {}",
                    f.name,
                    local("File type not accepted", "不支持的文件类型")
                ));
            } else if f.status == PickedStatus::TooLarge
                || props
                    .max_size
                    .get_untracked()
                    .is_some_and(|max| f.len as f64 > max)
            {
                errors.push(format!(
                    "{} · {}",
                    f.name,
                    local("File is too large", "文件过大")
                ));
            } else {
                valid.push(InputFile::from(f));
            }
        }
        let multiple = props.is_multiple.get_untracked();
        if multiple
            && let Some(limit) = props.max_files.get_untracked()
            && valid.len() > limit as usize
        {
            errors.push(format!(
                "{} {limit}",
                local("Maximum files:", "文件数量上限")
            ));
            valid.truncate(limit as usize);
        }
        let any = !valid.is_empty();
        error.set((!errors.is_empty()).then(|| errors.join(", ").into()));
        let value = if !any {
            FileInputValue::Empty
        } else if multiple {
            FileInputValue::Multiple(valid)
        } else {
            FileInputValue::Single(valid.remove(0))
        };
        if any && errors.is_empty() {
            nsh_core::element::announce_for_accessibility(format!(
                "{} {}",
                local("Selected", "已选择"),
                value.names()
            ));
        }
        send(value, any);
    };
    let request = move || {
        let mut req = FilePickRequest::new(props.is_multiple.get_untracked(), 0);
        req.max_size = props.max_size.get_untracked().map(|n| n.max(0.) as u64);
        if let Some(accept) = props.accept.get_untracked() {
            let entries: Vec<_> = accept.split(',').map(str::trim).collect();
            if entries.iter().all(|e| e.starts_with('.')) {
                req.filters.push(FileFilter::new(
                    local("Accepted files", "允许的文件"),
                    entries,
                ));
            }
        }
        req
    };
    let choose = move || {
        if disabled() {
            return;
        }
        picking.set(true);
        let reply = pick_files(request());
        spawn(async move {
            let files = reply.await;
            picking.set(false);
            if !disabled() {
                receive(files);
            }
        });
    };
    let control = view()
        .flex_row()
        .items_center()
        .gap(px(8.))
        .child(
            view()
                .element_ref(&trigger)
                .role(AccessibilityRole::Button)
                .focusable(true)
                .disabled(disabled)
                .label(move || field.name())
                .optional_hint(move || field.description(props.disabled_message.get(), false))
                .border_1()
                .rounded(px(10.))
                .border_color(move || field.status_color())
                .text_color(theme::foreground)
                .style_with(move |s| {
                    if props.mode.get() == FileInputMode::Dropzone {
                        s.flex_1().min_h(px(80.)).items_center().justify_center()
                    } else {
                        s.px(px(12.)).py(px(6.))
                    }
                })
                .focus_visible(|s| s.outline(px(2.)).outline_color(theme::focus))
                .on_press(choose)
                .child(
                    text(move || {
                        let names = display().names();
                        if !names.is_empty() {
                            return names.into();
                        }
                        props.placeholder.get().unwrap_or_else(|| {
                            if props.is_multiple.get() {
                                local("Choose files", "选择多个文件")
                            } else {
                                local("Choose file", "选择文件")
                            }
                            .into()
                        })
                    })
                    .text_size(px(14.)),
                ),
        )
        .child(when(
            move || !display().names().is_empty(),
            move || {
                crate::button(move || format!("{} {}", local("Clear", "清除"), props.label.get()))
                    .is_disabled(disabled)
                    .on_click(move || {
                        error.set(None);
                        send(FileInputValue::Empty, true);
                        trigger.focus();
                    })
            },
        ))
        .child(when(busy, crate::components::spinner::spinner));
    let body = view()
        .on_file_drop(move |e: &FileDropEvent| {
            if props.mode.get_untracked() != FileInputMode::Dropzone || disabled() {
                return;
            }
            if !e.files.is_empty() {
                receive(e.files.clone());
                return;
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                let paths = e
                    .uris
                    .iter()
                    .filter_map(|uri| nsh_core::access::file_url_path(uri))
                    .collect::<Vec<_>>();
                let req = request();
                let access = nsh_core::element::access();
                let data = nsh_core::element::data_dir().unwrap_or_default();
                picking.set(true);
                let reading = nsh_core::element::blocking(move || {
                    let readable = paths
                        .into_iter()
                        .filter_map(|p| match &access {
                            Some(a) => a.authorize_file(&p, &data, false).ok(),
                            None => Some(p),
                        })
                        .collect::<Vec<_>>();
                    nsh_core::picker::read_picked_files(&readable, &req)
                });
                spawn(async move {
                    let result = reading.await;
                    picking.set(false);
                    if !disabled()
                        && let Ok(files) = result
                    {
                        receive(files);
                    }
                });
            }
        })
        .child(control);
    field.wrap(
        body,
        move || trigger.focus(),
        None,
        FieldLabelIds::default(),
        cx.__host(),
    )
}
