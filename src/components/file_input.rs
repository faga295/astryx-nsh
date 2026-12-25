use super::{
    field::{
        FieldLabelIds, accent_muted, control_foreground, control_surface, effective_rtl,
        field_props, inline_row, input_clear_button, local, tip,
    },
    interaction::{self, DisabledTabStop},
    node_content::{RetainedJsValue, retain_js_value},
};
use crate::{
    CallbackProp, FieldSize, FieldStatusPlacement, IconColor, IconSize, InputStatus,
    InputStatusType, theme,
};
use nsh_core::{
    PointerEvents,
    element::{
        FileDragEvent, FileDropEvent, JsHost, JsIn, JsKind, JsOwned, PropError, Settles, TsTypes,
        pick_files,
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

pub type FileInputSize = FieldSize;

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
    /// Shared control size in input mode (sm/md/lg). Inherits from enclosing InputGroup or ActionGroup, else md.
    pub size:Prop<Option<FileInputSize>>,
    /// NSH utility classes applied to the control surface.
    pub control_class_name:Prop<Option<SharedString>>,
    /// Native style applied to the control surface.
    #[prop(default)] pub control_style:Prop<nsh_core::element::Style>,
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
    let input_group = use_context::<super::input_group::InputGroupState>();
    let inherited_size = use_context::<super::action_group::ElementSizeContext>();
    let effective_size = computed(move || {
        props
            .size
            .get()
            .or_else(|| input_group.map(|g| g.size.get()))
            .or_else(|| inherited_size.map(|c| c.0.get()))
            .unwrap_or_default()
    });
    let trigger = element_ref();
    let picking = signal(false);
    let lifecycle = super::action_lifecycle::OptimisticAction::<FileInputValue>::new();
    let busy = move || props.is_loading.get() || lifecycle.is_pending();
    let disabled = move || props.is_disabled.get() || busy() || picking.get();
    let display = move || lifecycle.value(|| props.value.get());
    let error = signal(None::<SharedString>);
    field.status = Prop::bind(move || {
        props.status.get().or_else(|| {
            error.get().map(|message| InputStatus {
                r#type: InputStatusType::Error,
                message: Some(message),
            })
        })
    });
    // Dropzone mode cannot use an attached flush box beneath a dashed dropzone:
    // resolve Attached -> Detached via the shared FieldParts helper while preserving Tooltip.
    field = field.with_detached_when(move || props.mode.get() == FileInputMode::Dropzone);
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
    let drag_over = signal(false);
    let drag_depth = signal(0_i32);
    let focused = signal(false);
    let is_dropzone = move || props.mode.get() == FileInputMode::Dropzone;
    let is_rtl = effective_rtl;
    let has_files = move || !display().names().is_empty();
    let display_text = move || -> SharedString {
        let names = display().names();
        if !names.is_empty() {
            return names.into();
        }
        if is_dropzone() && drag_over.get() && !disabled() {
            return local("Drop files here", "拖放文件到此处").into();
        }
        props.placeholder.get().unwrap_or_else(|| {
            if props.is_multiple.get() {
                local("Choose files", "选择多个文件")
            } else {
                local("Choose file", "选择文件")
            }
            .into()
        })
    };

    let trigger_content = interaction::guarded_press(
        interaction::apply_disabled_contract(
            view()
                .element_ref(&trigger)
                .role(AccessibilityRole::Button)
                .accessibility_state(move || AccessibilityState {
                    invalid: field.invalid(),
                    busy: busy(),
                    ..Default::default()
                })
                .label(move || {
                    let names = display().names();
                    if names.is_empty() {
                        field.name()
                    } else {
                        format!("{}: {}", field.name(), names).into()
                    }
                })
                .optional_accessibility_description(move || {
                    field.description(props.disabled_message.get(), false)
                })
                .on_focus(move || focused.set(true))
                .on_blur(move || focused.set(false))
                .min_w(px(0.))
                .style_with(move |s| {
                    if is_dropzone() {
                        s.w(relative(1.))
                            .self_stretch()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .gap(px(8.))
                            .py(px(24.))
                            .px(px(16.))
                    } else {
                        inline_row(s, is_rtl())
                            .flex_1()
                            .self_stretch()
                            .items_center()
                            .gap(px(8.))
                    }
                })
                .child(dynamic(move || {
                    if is_dropzone() && (busy() || has_files()) {
                        return None;
                    }
                    let size = if is_dropzone() {
                        IconSize::Md
                    } else {
                        IconSize::Sm
                    };
                    Some(crate::icon("upload").size(size).color(IconColor::Secondary))
                }))
                .child(dynamic(move || {
                    if is_dropzone() && busy() {
                        return super::button::spinner_sized(px(20.), theme::secondary_foreground)
                            .into_element();
                    }
                    text(display_text)
                        .text_size(px(14.))
                        .text_color(move || {
                            if has_files() {
                                control_foreground()
                            } else if is_dropzone() {
                                theme::secondary_foreground_elevated()
                            } else {
                                theme::secondary_foreground()
                            }
                        })
                        .into_element()
                })),
            disabled,
            DisabledTabStop::Focusable,
        ),
        disabled,
        move |_| choose(),
    );

    let control_surface_view = interaction::interactive_cursor(
        interaction::non_button_pointer_activate(
            view()
                .app_class(props.control_class_name)
                .inline_style(props.control_style)
                .z_index(1)
                .relative()
                .w(relative(1.))
                .min_w(px(0.))
                .border_1()
                .rounded(theme::radius_element)
                .border_color(move || {
                    if is_dropzone() && drag_over.get() && !disabled() {
                        theme::accent()
                    } else {
                        field.status_color()
                    }
                })
                .bg(move || {
                    if is_dropzone() && drag_over.get() && !disabled() {
                        accent_muted()
                    } else {
                        control_surface()
                    }
                })
                .text_color(control_foreground)
                .project_data("disabled", props.is_disabled)
                .project_data("size-sm", move || effective_size.get() == FieldSize::Sm)
                .project_data("size-md", move || effective_size.get() == FieldSize::Md)
                .project_data("size-lg", move || effective_size.get() == FieldSize::Lg)
                .style_with(move |s| {
                    let s = theme::transition_surface(s, theme::MotionSpec::FAST);
                    if is_dropzone() {
                        s.border_dashed()
                            .flex_col()
                            .items_stretch()
                            .justify_center()
                            .p(px(0.))
                    } else {
                        let v_pad = match effective_size.get() {
                            FieldSize::Sm => 2.,
                            FieldSize::Md => 4.,
                            FieldSize::Lg => 6.,
                        };
                        inline_row(s, is_rtl())
                            .items_center()
                            .gap(px(8.))
                            .min_h(effective_size.get().height())
                            .px(px(8.))
                            .py(px(v_pad))
                    }
                })
                .hover(move |s| {
                    s.inset_ring(move || {
                        if focused.get() || (!disabled() && !drag_over.get()) {
                            px(2.)
                        } else {
                            px(0.)
                        }
                    })
                    .inset_ring_color(move || {
                        if focused.get() {
                            accent_muted()
                        } else {
                            theme::accent().opacity(0.2)
                        }
                    })
                })
                .focus_within(move |s| {
                    s.z_index(2)
                        .border_color(move || {
                            if field.status.get().is_some() {
                                field.status_color()
                            } else {
                                theme::accent()
                            }
                        })
                        .inset_ring(px(2.))
                        .inset_ring_color(accent_muted)
                })
                .opacity(move || {
                    if props.is_disabled.get() {
                        0.5_f32
                    } else {
                        1.0
                    }
                })
                .tooltip(tip(move || {
                    if props.is_disabled.get() {
                        props.disabled_message.get().unwrap_or_default()
                    } else {
                        SharedString::default()
                    }
                }))
                .on_file_drag_enter(move |_: &FileDragEvent| {
                    if is_dropzone() && !disabled() {
                        drag_depth.set(drag_depth.get_untracked().saturating_add(1));
                        drag_over.set(true);
                    }
                })
                .on_file_drag_leave(move || {
                    let next = drag_depth.get_untracked().saturating_sub(1);
                    drag_depth.set(next);
                    if next == 0 {
                        drag_over.set(false);
                    }
                })
                .on_file_drop(move |e: &FileDropEvent| {
                    drag_depth.set(0);
                    drag_over.set(false);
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
                .child(trigger_content)
                .child(when(
                    move || !is_dropzone() && busy(),
                    || super::button::spinner_sized(px(14.), theme::secondary_foreground),
                ))
                .child(when(
                    move || !is_dropzone(),
                    move || field.indicator(),
                ))
                .child(when(
                    move || !is_dropzone() && has_files() && !disabled(),
                    move || {
                        input_clear_button(
                            move || format!("{} {}", local("Clear", "清除"), props.label.get()),
                            move || {
                                error.set(None);
                                send(FileInputValue::Empty, true);
                                trigger.focus();
                            },
                        )
                    },
                ))
                .child(when(
                    move || {
                        is_dropzone()
                            && ((has_files() && !disabled())
                                || (field.placement.get() == FieldStatusPlacement::Tooltip
                                    && field.status.get().is_some()))
                    },
                    move || {
                        view()
                            .absolute()
                            .top(px(8.))
                            .style_with(move |s| {
                                if is_rtl() {
                                    s.left(px(8.))
                                } else {
                                    s.right(px(8.))
                                }
                            })
                            .pointer_events(PointerEvents::BoxNone)
                            .flex_row()
                            .items_center()
                            .gap(px(4.))
                            .child(field.indicator())
                            .child(when(
                                move || has_files() && !disabled(),
                                move || {
                                    input_clear_button(
                                        move || {
                                            format!(
                                                "{} {}",
                                                local("Clear", "清除"),
                                                props.label.get()
                                            )
                                        },
                                        move || {
                                            error.set(None);
                                            send(FileInputValue::Empty, true);
                                            trigger.focus();
                                        },
                                    )
                                },
                            ))
                    },
                )),
            disabled,
            move |_| choose(),
        ),
        move || !disabled(),
    );

    field.wrap_sized(
        control_surface_view,
        move || trigger.focus(),
        None,
        FieldLabelIds::default(),
        cx.__host(),
        effective_size,
    )
}
