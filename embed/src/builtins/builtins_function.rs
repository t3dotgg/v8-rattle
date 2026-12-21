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
    isolate: Ptr<Isolate>,
    target: DirectHandle<JSFunction>,
    arg: DirectHandle<Object, Handle<Object>>,
    is_code_like: bool,
    modify_callback: Option<unsafe extern "C" fn(u64, u64, bool) -> rt::Words<u64, u64>>,
    v8_context: Local<Context>,
) -> MaybeDirectHandle<String> {
    if is_js_receiver(arg.deref_object()) && modify_callback.is_some() {
        let v8_arg = Utils::to_local_object(arg);
        let result: ModifyCodeGenerationFromStringsResult = rt::same_bytes(rt::known(modify_callback)(
            rt::same_bytes(v8_context),
            rt::same_bytes(v8_arg),
            is_code_like,
        ));
        if isolate.has_exception() {
            return MaybeDirectHandle::new();
        }
        if !result.codegen_allowed {
            let error_message = target.native_context().error_message_for_code_generation_from_strings();
            throw_new_error!(
                isolate,
                new_eval_error_with_args_object(MessageTemplate::CodeGenFromStrings, error_message)
            );
        }
        if !result.modified_source.is_empty() {
            return MaybeDirectHandle::from_direct_handle(Utils::open_direct_handle_string(
                result.modified_source.to_local_checked().deref(),
            ));
        }
    }
    Object::to_string_object_direct_handle(isolate, arg)
}
