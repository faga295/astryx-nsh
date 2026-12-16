use crate::{CodeBlockLength, theme};
use nsh_core::{
    element::{
        Animation, JsHost, JsIn, JsOwned, JsValue, PropError, Timing, TsTypes, reduce_motion,
    },
    prelude::*,
};

#[derive(Default, Debug, Clone, Copy, PartialEq)]
pub enum SkeletonRadius {
    None,
    Zero,
    Inner,
    Element,
    #[default]
    Container,
    Four,
    Rounded,
}

impl JsValue for SkeletonRadius {
    fn ts_type(types: &mut TsTypes) -> String {
        types.declare("SkeletonRadius", |_| {
            "export type SkeletonRadius = 'none' | 0 | 1 | 2 | 3 | 4 | 'rounded';".into()
        })
    }
    fn from_js(v: JsIn<'_>) -> Result<Self, PropError> {
        if let Some(n) = v.as_number() {
            return match n {
                0.0 => Ok(Self::Zero),
                1.0 => Ok(Self::Inner),
                2.0 => Ok(Self::Element),
                3.0 => Ok(Self::Container),
                4.0 => Ok(Self::Four),
                _ => Err(v.expected("a skeleton radius from 0 to 4")),
            };
        }
        match SharedString::from_js(v)?.as_ref() {
            "none" => Ok(Self::None),
            "rounded" => Ok(Self::Rounded),
            _ => Err(v.expected("none or rounded")),
        }
    }
    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        let step: u32 = match self {
            Self::None => return SharedString::new_static("none").to_js(host),
            Self::Rounded => return SharedString::new_static("rounded").to_js(host),
            Self::Zero => 0,
            Self::Inner => 1,
            Self::Element => 2,
            Self::Container => 3,
            Self::Four => 4,
        };
        step.to_js(host)
    }
}

#[derive(Clone, Debug, PartialEq, Props)]
pub struct SkeletonProps {
    pub width: Prop<Option<CodeBlockLength>>,
    pub height: Prop<Option<CodeBlockLength>>,
    #[prop(default)]
    pub radius: Prop<SkeletonRadius>,
    /// Each successive index delays the shimmer by another 100 milliseconds.
    #[prop(default)]
    pub index: Prop<u32>,
}

#[component]
pub fn Skeleton(props: SkeletonProps) -> impl IntoElement {
    let opacity = animated_value(0.25);
    effect(move || {
        opacity.set(0.25);
        if !reduce_motion() {
            let timing = Timing::new(
                theme::DURATION_MEDIUM_MAX,
                Easing::Steps(10, StepPosition::JumpNone),
            );
            let fade = Animation::sequence([
                Animation::timing(&opacity, 0.925, timing),
                Animation::timing(&opacity, 0.25, timing),
            ])
            .looped(None);
            let shimmer = Animation::sequence([
                Animation::delay(1000. + 100. * props.index.get() as f32),
                fade,
            ]);
            shimmer.start();
            cleanup(move || shimmer.stop());
        }
    });
    view()
        .accessibility_elements_hidden(true)
        .w(move || {
            props
                .width
                .get()
                .and_then(|v| v.length())
                .unwrap_or(relative(1.).into())
        })
        .h(move || {
            props
                .height
                .get()
                .and_then(|v| v.length())
                .unwrap_or(relative(1.).into())
        })
        .rounded(move || match props.radius.get() {
            SkeletonRadius::None => px(0.),
            SkeletonRadius::Zero => theme::radius_none(),
            SkeletonRadius::Inner => theme::radius_inner(),
            SkeletonRadius::Element => theme::radius_element(),
            SkeletonRadius::Container | SkeletonRadius::Four => theme::radius_container(),
            SkeletonRadius::Rounded => theme::radius_full(),
        })
        .bg(|| theme::adaptive("astryx-skeleton", theme::border_emphasized()))
        .bind_opacity(&opacity)
}
