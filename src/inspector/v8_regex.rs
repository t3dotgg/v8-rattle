// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-regex.cc, src/inspector/v8-regex.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function::Function;
use crate::include::v8_isolate::AllowJavascriptExecutionScope;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_message::Message;
use crate::include::v8_microtask_queue::{MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{Int32, String};
use crate::include::v8_regexp::RegExp;
use crate::include::v8_value::Value;
use crate::src::base::macros::arraysize_2;
use crate::src::debug::debug_interface::PostponeInterruptsScope;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::{to_protocol_string, to_v8_string, to_v8_string_internalized_str};
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Regex {
    pub m_inspector: *mut V8InspectorImpl,
    pub m_regex: Global<RegExp>,
    pub m_error_message: String16,
}

impl V8Regex {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        String16::destroy(&raw mut (*this).m_error_message);
        Global::<RegExp>::destroy(&raw mut (*this).m_regex);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for V8Regex {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { V8Regex::destroy(this) }
}

impl V8Regex {
    #[inline]
    pub unsafe fn is_valid(this: *const Self) -> bool { !(*this).m_regex.base.base.is_empty() }

    #[inline]
    pub unsafe fn error_message(this: *const Self) -> *const String16 { &raw const (*this).m_error_message }

    pub unsafe fn construct(
        this: *mut Self,
        inspector: *mut V8InspectorImpl,
        pattern: *const String16,
        case_sensitive: bool,
        multiline: bool,
    ) {
        (*this).m_inspector = inspector;
        (*this).m_regex = Global::<RegExp>::new();
        String16::construct(&raw mut (*this).m_error_message);
        let isolate = V8InspectorImpl::isolate((*this).m_inspector);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut context = Local::<Context>::new();
        if !MaybeLocal::<Context>::to_local(&V8InspectorImpl::regex_context((*this).m_inspector), &raw mut context) {
            {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), c"terminated".as_ptr());
                String16::assign_move(&raw mut (*this).m_error_message, t.live());
            }
            return;
        }
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(try_catch = TryCatch::construct(isolate));
        let mut flags = RegExp::NONE;
        if !case_sensitive {
            flags |= RegExp::IGNORE_CASE;
        }
        if multiline {
            flags |= RegExp::MULTILINE;
        }
        let mut regex = Local::<RegExp>::new();
        // Protect against reentrant debugger calls via interrupts.
        rt::object!(no_interrupts = PostponeInterruptsScope::construct(V8InspectorImpl::isolate((*this).m_inspector)));
        rt::object!(allow_js = AllowJavascriptExecutionScope::construct(V8InspectorImpl::isolate((*this).m_inspector)));
        if MaybeLocal::<RegExp>::to_local(&RegExp::make(context, to_v8_string(isolate, pattern), flags), &raw mut regex)
        {
            PersistentBase::<RegExp>::reset_with_isolate(&raw mut (*this).m_regex.base, isolate, &raw const regex);
        } else if TryCatch::has_caught(try_catch) {
            {
                let mut t = rt::room!(Local<Message>);
                rt::temp!(t_2, String16);
                to_protocol_string(
                    t_2.p(),
                    isolate,
                    Message::get(Local::<Message>::arrow({
                        t = TryCatch::message(try_catch);
                        &raw const t
                    })),
                );
                String16::assign_move(&raw mut (*this).m_error_message, t_2.live());
            }
        } else {
            {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), c"Internal error".as_ptr());
                String16::assign_move(&raw mut (*this).m_error_message, t.live());
            }
        }
    }

    pub unsafe fn match_(this: *const Self, string: *const String16, start_from: i32, match_length: *mut i32) -> i32 {
        if !match_length.is_null() {
            *match_length = 0;
        }
        if (*this).m_regex.base.base.is_empty() || String16::is_empty(string) {
            return -1;
        }
        // v8 strings are limited to int.
        if String16::length(string) > 2147483647 {
            return -1;
        }
        let isolate = V8InspectorImpl::isolate((*this).m_inspector);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut context = Local::<Context>::new();
        if !MaybeLocal::<Context>::to_local(&V8InspectorImpl::regex_context((*this).m_inspector), &raw mut context) {
            return -1;
        }
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(microtasks = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
        // Protect against reentrant debugger calls via interrupts.
        rt::object!(no_interrupts = PostponeInterruptsScope::construct(V8InspectorImpl::isolate((*this).m_inspector)));
        rt::object!(allow_js = AllowJavascriptExecutionScope::construct(V8InspectorImpl::isolate((*this).m_inspector)));
        rt::object!(try_catch = TryCatch::construct(isolate));
        let regex = PersistentBase::<RegExp>::get(&raw const (*this).m_regex.base, isolate);
        let mut exec_ = Local::<Value>::new();
        if !MaybeLocal::<Value>::to_local(
            &Object::get(
                Local::<RegExp>::arrow(&raw const regex) as *mut Object,
                context,
                Local::<Value>::from_local(to_v8_string_internalized_str(isolate, c"exec".as_ptr())),
            ),
            &raw mut exec_,
        ) {
            return -1;
        }
        let mut argv: [Local<Value>; 1] = {
            rt::temp!(t, String16);
            String16::substring(t.p(), string, start_from as usize, (2147483647u32 * 2 + 1) as usize);
            [Local::<Value>::from_local(to_v8_string(isolate, t.live()))]
        };
        let mut return_value = Local::<Value>::new();
        if !MaybeLocal::<Value>::to_local(
            &Function::call(
                Local::<Function>::arrow(&exec_.as_function()),
                context,
                Local::<Value>::from_local_regexp(regex),
                arraysize_2!(argv),
                &raw mut argv as *mut Local<Value>,
            ),
            &raw mut return_value,
        ) {
            return -1;
        }
        // RegExp#exec returns null if there's no match, otherwise it returns an
        // Array of strings with the first being the whole match string and others
        // being subgroups. The Array also has some random properties tacked on like
        // "index" which is the offset of the match.
        //
        // https://developer.mozilla.org/en-US/docs/JavaScript/Reference/Global_Objects/RegExp/exec

        if !Value::is_array(Local::<Value>::arrow(&raw const return_value)) {
            return -1;
        }
        let result = return_value.as_array();
        let mut match_offset = Local::<Value>::new();
        if !MaybeLocal::<Value>::to_local(
            &Object::get(
                Local::<Array>::arrow(&raw const result) as *mut Object,
                context,
                Local::<Value>::from_local(to_v8_string_internalized_str(isolate, c"index".as_ptr())),
            ),
            &raw mut match_offset,
        ) {
            return -1;
        }
        if !match_length.is_null() {
            let mut match_ = Local::<Value>::new();
            if !MaybeLocal::<Value>::to_local(
                &Object::get_u32(Local::<Array>::arrow(&raw const result) as *mut Object, context, 0),
                &raw mut match_,
            ) {
                return -1;
            }
            *match_length = String::length(Local::<String>::arrow(&match_.as_string()));
        }
        Int32::value(Local::<Int32>::arrow(&match_offset.as_int32())).wrapping_add(start_from)
    }
}
