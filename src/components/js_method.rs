//! Call a JavaScript method with its original receiver on both NSH hosts.
use nsh_core::element::{JsIn, JsOwned, PropError};

pub(super) fn invoke<'a>(
    receiver: JsIn<'a>,
    name: &str,
    args: Vec<JsOwned<'a>>,
) -> Result<JsOwned<'a>, PropError> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let host = receiver.host();
        let raw = args.iter().map(|arg| arg.get().raw()).collect::<Vec<_>>();
        host.invoke(receiver.raw(), name, &raw)
            .map(|v| JsOwned::new(host, v))
    }

    #[cfg(target_arch = "wasm32")]
    {
        use nsh_core::element::JsRaw;
        // The pinned NSH browser host already uses this ABI to call functions
        // with a receiver (browser/values.js). Its Rust JsHost lacks invoke.
        #[link(wasm_import_module = "nsh_browser")]
        unsafe extern "C" {
            fn value(op: u32, a: u32, b: u32, c: u32, number: f64) -> f64;
        }
        const APPLY: u32 = 26;
        const TAKE_ERROR_MESSAGE: u32 = 38;
        let host = receiver.host();
        let method = receiver.field(name)?;
        let args = JsOwned::new(
            host,
            host.new_array(args.into_iter().map(JsOwned::into_raw).collect())?,
        );
        let slot = |v: JsIn<'_>| v.raw().0[0] as u32;
        // SAFETY: NSH owns all three live slots for this synchronous call.
        // The result is a newly owned slot or the host's exception sentinel.
        let result = unsafe {
            value(
                APPLY,
                slot(method.get()),
                slot(receiver),
                slot(args.get()),
                0.,
            )
        } as u32;
        if result == u32::MAX {
            // SAFETY: this zero-argument operation consumes the pending exception.
            let message = unsafe { value(TAKE_ERROR_MESSAGE, 0, 0, 0, 0.) } as u32;
            let error = JsOwned::new(host, JsRaw([message.into(), 0]));
            return Err(PropError(
                error
                    .get()
                    .as_string()
                    .unwrap_or_else(|| format!("Cannot call {name}")),
            ));
        }
        Ok(JsOwned::new(host, JsRaw([result.into(), 0])))
    }
}

/// Keep a native method callable when an application destructures the result.
pub(super) fn bind_method<'a>(receiver: JsOwned<'a>, name: &str) -> Result<JsOwned<'a>, PropError> {
    let method = receiver.get().field(name)?;
    invoke(method.get(), "bind", vec![receiver])
}

/// Look up an own symbol by description. Use Object's built-ins even if a
/// caller's record defines a field named constructor.
pub(super) fn symbol_field<'a>(
    value: JsIn<'a>,
    name: &str,
) -> Result<Option<JsOwned<'a>>, PropError> {
    let host = value.host();
    let object = JsOwned::new(host, host.new_object()?);
    let constructor = object.get().field("constructor")?;
    let source = super::node_content::retain_js_value(value)?;
    let symbols = invoke(
        constructor.get(),
        "getOwnPropertySymbols",
        vec![source.to_js(host)?],
    )?;
    for index in 0..symbols.get().array_len()?.unwrap_or(0) {
        let symbol = symbols.get().index(index)?;
        if symbol
            .get()
            .field("description")?
            .get()
            .as_string()
            .as_deref()
            == Some(name)
        {
            let descriptor = invoke(
                constructor.get(),
                "getOwnPropertyDescriptor",
                vec![source.to_js(host)?, symbol],
            )?;
            return descriptor.get().field("value").map(Some);
        }
    }
    Ok(None)
}
