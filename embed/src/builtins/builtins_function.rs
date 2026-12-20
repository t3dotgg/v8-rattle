// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-function.cc
// What libv8.so has in another form than src/builtins/builtins_function.rs, or alone.

use super::*;

/// Returns an embedder-provided source string, if any, or converts {arg} to a
/// string. Throws if the embedder disallows code generation or ToString fails.
/// TODO: Split this into a dedicated GetCodeForEvalCallback to align
/// with HostGetCodeForEval, which only extracts code. CSP and permission
/// validation belong in HostEnsureCanCompileStrings.
pub unsafe fn get_dynamic_function_argument_string(
    isolate: *mut Isolate,
    target: DirectHandle<JSFunction>,
    arg: DirectHandle<Object>,
    is_code_like: bool,
    modify_callback: Option<unsafe extern "C" fn(usize, usize, bool) -> ModifyCodeGenerationFromStringsResult>,
    v8_context: Local<Context>,
) -> MaybeDirectHandle<String> {
    if is_js_receiver(arg.deref_object()) && modify_callback.is_some() {
        let v8_arg = Utils::to_local_object(arg);
        let mut result: ModifyCodeGenerationFromStringsResult =
            rt::known(modify_callback)(rt::same_bytes(v8_context), rt::same_bytes(v8_arg), is_code_like);
        if Isolate::has_exception(isolate) {
            return MaybeDirectHandle::new();
        }
        if !result.codegen_allowed {
            let error_message = contexts::Context::error_message_for_code_generation_from_strings(
                JSFunction::native_context(target.arrow().arrow().arrow()).arrow() as *mut contexts::Context,
            );
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_eval_error_with_args_object(
                        Isolate::factory(isolate),
                        MessageTemplate::CodeGenFromStrings,
                        error_message,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if !result.modified_source.is_empty() {
            return MaybeDirectHandle::from_direct_handle(Utils::open_direct_handle_string(Local::<
                v8_primitive::String,
            >::deref(
                &MaybeLocal::<v8_primitive::String>::to_local_checked(&raw mut result.modified_source),
            )));
        }
    }
    Object::to_string_object_direct_handle(isolate, arg)
}
