// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-regex.cc, src/inspector/v8-regex.h

use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, Context_Scope};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function::Function;
use crate::include::v8_isolate::Isolate_AllowJavascriptExecutionScope;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_message::Message;
use crate::include::v8_microtask_queue::MicrotasksScope;
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{Int32, String_};
use crate::include::v8_regexp::RegExp;
use crate::include::v8_value::Value;
use crate::src::debug::debug_interface::PostponeInterruptsScope;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::{toProtocolString, toV8String, toV8StringInternalized};
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;

impl V8Regex {
    pub unsafe fn ctor(
        this: *mut Self,
        inspector: *mut V8InspectorImpl,
        pattern: *const String16,
        caseSensitive: bool,
        multiline: bool,
    ) {
        (*this).m_inspector = inspector;
        (*this).m_regex = Global::<RegExp>::new();
        String16::ctor(&raw mut (*this).m_errorMessage);
        let isolate = V8InspectorImpl::isolate((*this).m_inspector);
        let _handleScope = rt::scoped(HandleScope::new(isolate));
        let mut context = Local::<Context>::new();
        if !MaybeLocal::<Context>::v8_ToLocal_T_const_756_2b9e9(
            &V8InspectorImpl::regexContext((*this).m_inspector),
            &raw mut context,
        ) {
            {
                rt::temp!(t_1, String16);
                String16::ctor_i8_ptr(t_1.p(), c"terminated".as_ptr());
                String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut (*this).m_errorMessage, t_1.live());
            }
            return;
        }
        rt::local!(contextScope, Context_Scope);
        Context_Scope::ctor(contextScope, context);
        let _contextScope = rt::guard(contextScope);
        rt::local!(tryCatch, TryCatch);
        TryCatch::ctor(tryCatch, isolate);
        let _tryCatch = rt::guard(tryCatch);
        let mut flags = RegExp::kNone;
        if !caseSensitive {
            flags |= RegExp::kIgnoreCase;
        }
        if multiline {
            flags |= RegExp::kMultiline;
        }
        let mut regex = Local::<RegExp>::new();
        // Protect against reentrant debugger calls via interrupts.
        rt::local!(no_interrupts, PostponeInterruptsScope);
        PostponeInterruptsScope::ctor(no_interrupts, V8InspectorImpl::isolate((*this).m_inspector));
        let _no_interrupts = rt::guard(no_interrupts);
        rt::local!(allow_js, Isolate_AllowJavascriptExecutionScope);
        Isolate_AllowJavascriptExecutionScope::ctor(allow_js, V8InspectorImpl::isolate((*this).m_inspector));
        let _allow_js = rt::guard(allow_js);
        if MaybeLocal::<RegExp>::v8_ToLocal_T_const_756_2b9e9(
            &RegExp::New(context, toV8String(isolate, pattern), flags),
            &raw mut regex,
        ) {
            PersistentBase::<RegExp>::v8_Reset_Isolate_ptr_T_465_379b9(
                &raw mut (*this).m_regex.base,
                isolate,
                &raw const regex,
            );
        } else if TryCatch::HasCaught(tryCatch) {
            {
                let mut t_3 = rt::room!(Local<Message>);
                rt::temp!(t_2, String16);
                toProtocolString(
                    t_2.p(),
                    isolate,
                    Message::Get(Local::<Message>::op_arrow({
                        t_3 = TryCatch::Message(tryCatch);
                        &raw const t_3
                    })),
                );
                String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut (*this).m_errorMessage, t_2.live());
            }
        } else {
            {
                rt::temp!(t_4, String16);
                String16::ctor_i8_ptr(t_4.p(), c"Internal error".as_ptr());
                String16::v8_inspector_op_assign_String16_ref_3cee2(&raw mut (*this).m_errorMessage, t_4.live());
            }
        }
    }

    pub unsafe fn match_(this: *const Self, string: *const String16, startFrom: i32, matchLength: *mut i32) -> i32 {
        if !matchLength.is_null() {
            *matchLength = 0;
        }
        if (*this).m_regex.base.base.IsEmpty() || String16::isEmpty(string) {
            return -1;
        }
        // v8 strings are limited to int.
        if String16::length(string) > 2147483647 {
            return -1;
        }
        let isolate = V8InspectorImpl::isolate((*this).m_inspector);
        let _handleScope = rt::scoped(HandleScope::new(isolate));
        let mut context = Local::<Context>::new();
        if !MaybeLocal::<Context>::v8_ToLocal_T_const_756_2b9e9(
            &V8InspectorImpl::regexContext((*this).m_inspector),
            &raw mut context,
        ) {
            return -1;
        }
        rt::local!(contextScope, Context_Scope);
        Context_Scope::ctor(contextScope, context);
        let _contextScope = rt::guard(contextScope);
        rt::local!(microtasks, MicrotasksScope);
        MicrotasksScope::ctor(microtasks, context, MicrotasksScope::kDoNotRunMicrotasks);
        let _microtasks = rt::guard(microtasks);
        // Protect against reentrant debugger calls via interrupts.
        rt::local!(no_interrupts, PostponeInterruptsScope);
        PostponeInterruptsScope::ctor(no_interrupts, V8InspectorImpl::isolate((*this).m_inspector));
        let _no_interrupts = rt::guard(no_interrupts);
        rt::local!(allow_js, Isolate_AllowJavascriptExecutionScope);
        Isolate_AllowJavascriptExecutionScope::ctor(allow_js, V8InspectorImpl::isolate((*this).m_inspector));
        let _allow_js = rt::guard(allow_js);
        rt::local!(tryCatch, TryCatch);
        TryCatch::ctor(tryCatch, isolate);
        let _tryCatch = rt::guard(tryCatch);
        let regex = PersistentBase::<RegExp>::Get(&raw const (*this).m_regex.base, isolate);
        let mut exec_ = Local::<Value>::new();
        if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::Get_Local_Context_Local_Value(
                Local::<RegExp>::op_arrow(&raw const regex) as *mut Object,
                context,
                Local::<Value>::new_T_373::<String_>(toV8StringInternalized(isolate, c"exec".as_ptr())),
            ),
            &raw mut exec_,
        ) {
            return -1;
        }
        let mut argv: [Local<Value>; 1] = {
            rt::temp!(t_1, String16);
            String16::substring(t_1.p(), string, startFrom as usize, (2147483647u32 * 2 + 1) as usize);
            [Local::<Value>::new_T_373::<String_>(toV8String(isolate, t_1.live()))]
        };
        let mut returnValue = Local::<Value>::new();
        if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Function::Call(
                Local::<Function>::op_arrow(&exec_.v8_As_const_432_fa655::<Function>()),
                context,
                Local::<Value>::new_T_373::<RegExp>(regex),
                rt::len(&raw const argv) as i32,
                &raw mut argv as *mut Local<Value>,
            ),
            &raw mut returnValue,
        ) {
            return -1;
        }
        // RegExp#exec returns null if there's no match, otherwise it returns an
        // Array of strings with the first being the whole match string and others
        // being subgroups. The Array also has some random properties tacked on like
        // "index" which is the offset of the match.
        //
        // https://developer.mozilla.org/en-US/docs/JavaScript/Reference/Global_Objects/RegExp/exec

        if !Value::IsArray(Local::<Value>::op_arrow(&raw const returnValue)) {
            return -1;
        }
        let result = returnValue.v8_As_const_432_fa655::<Array>();
        let mut matchOffset = Local::<Value>::new();
        if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::Get_Local_Context_Local_Value(
                Local::<Array>::op_arrow(&raw const result) as *mut Object,
                context,
                Local::<Value>::new_T_373::<String_>(toV8StringInternalized(isolate, c"index".as_ptr())),
            ),
            &raw mut matchOffset,
        ) {
            return -1;
        }
        if !matchLength.is_null() {
            let mut match_ = Local::<Value>::new();
            if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                &Object::Get(Local::<Array>::op_arrow(&raw const result) as *mut Object, context, 0),
                &raw mut match_,
            ) {
                return -1;
            }
            *matchLength = String_::Length(Local::<String_>::op_arrow(&match_.v8_As_const_432_fa655::<String_>()));
        }
        Int32::Value(Local::<Int32>::op_arrow(&matchOffset.v8_As_const_432_fa655::<Int32>())).wrapping_add(startFrom)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Regex {
    pub m_inspector: *mut V8InspectorImpl,
    pub m_regex: Global<RegExp>,
    pub m_errorMessage: String16,
}

impl V8Regex {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        String16::dtor(&raw mut (*this).m_errorMessage);
        Global::<RegExp>::dtor(&raw mut (*this).m_regex);
    }

    #[inline]
    pub unsafe fn isValid(this: *const Self) -> bool { !(*this).m_regex.base.base.IsEmpty() }

    #[inline]
    pub unsafe fn errorMessage(this: *const Self) -> *const String16 { &raw const (*this).m_errorMessage }
}
