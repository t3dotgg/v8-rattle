// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-regex.cc, src/inspector/v8-regex.h

use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::AllowJavascriptExecutionScope;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_microtask_queue::{MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_regexp::RegExp;
use crate::include::v8_value::Value;
use crate::src::base::macros::arraysize_2;
use crate::src::debug::debug_interface::PostponeInterruptsScope;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::{to_protocol_string, to_v8_string, to_v8_string_internalized_str};
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Regex {
    pub m_inspector: Ptr<V8InspectorImpl>,
    pub m_regex: Global<RegExp>,
    pub m_error_message: String16,
}

impl V8Regex {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m_error_message.destroy();
        self.m_regex.destroy();
    }

    #[inline]
    pub unsafe fn is_valid(&self) -> bool { !self.m_regex.is_empty() }

    #[inline]
    pub unsafe fn error_message(&self) -> Ptr<String16> { self.m_error_message.p() }

    pub unsafe fn construct(
        &self,
        inspector: Ptr<V8InspectorImpl>,
        pattern: Ptr<String16>,
        case_sensitive: bool,
        multiline: bool,
    ) {
        self.m().m_inspector = inspector;
        self.m().m_regex = Global::<RegExp>::new();
        self.m().m_error_message = String16::new();
        let isolate = self.m_inspector.isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut context = Local::<Context>::new();
        if !self.m_inspector.regex_context().to_local(context.p()) {
            rt::dcheck!(isolate.is_execution_terminating());
            {
                rt::object!(t = String16::construct_from_str(c"terminated".p()));
                self.m_error_message.assign_move(t);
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
        rt::object!(no_interrupts = PostponeInterruptsScope::construct(self.m_inspector.isolate()));
        rt::object!(allow_js = AllowJavascriptExecutionScope::construct(self.m_inspector.isolate()));
        if RegExp::make(context, to_v8_string(isolate, pattern), flags).to_local(regex.p()) {
            self.m_regex.reset_with_isolate(isolate, regex.p());
        } else if try_catch.has_caught() {
            rt::object!(String16, t = to_protocol_string(isolate, try_catch.message().get()));
            self.m_error_message.assign_move(t);
        } else {
            rt::object!(t = String16::construct_from_str(c"Internal error".p()));
            self.m_error_message.assign_move(t);
        }
    }

    pub unsafe fn match_(&self, string: Ptr<String16>, start_from: i32, match_length: Ptr<i32>) -> i32 {
        if !match_length.is_null() {
            *match_length.m() = 0;
        }
        if self.m_regex.is_empty() || string.is_empty() {
            return -1;
        }
        // v8 strings are limited to int.
        if string.length() > 2147483647 {
            return -1;
        }
        let isolate = self.m_inspector.isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut context = Local::<Context>::new();
        if !self.m_inspector.regex_context().to_local(context.p()) {
            rt::dcheck!(isolate.is_execution_terminating());
            return -1;
        }
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(microtasks = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
        // Protect against reentrant debugger calls via interrupts.
        rt::object!(no_interrupts = PostponeInterruptsScope::construct(self.m_inspector.isolate()));
        rt::object!(allow_js = AllowJavascriptExecutionScope::construct(self.m_inspector.isolate()));
        rt::object!(try_catch = TryCatch::construct(isolate));
        let regex = self.m_regex.get(isolate);
        let mut exec_ = Local::<Value>::new();
        if !regex
            .get(context, Local::from_local(to_v8_string_internalized_str(isolate, c"exec".p())))
            .to_local(exec_.p())
        {
            return -1;
        }
        let mut argv: [Local<Value>; 1] = {
            rt::object!(String16, t = string.substring(start_from as usize, (2147483647u32 * 2 + 1) as usize));
            [Local::<Value>::from_local(to_v8_string(isolate, t))]
        };
        let mut return_value = Local::<Value>::new();
        if !exec_
            .as_function()
            .call(context, Local::from_local_regexp(regex), arraysize_2!(argv), argv.p().cast())
            .to_local(return_value.p())
        {
            return -1;
        }
        // RegExp#exec returns null if there's no match, otherwise it returns an
        // Array of strings with the first being the whole match string and others
        // being subgroups. The Array also has some random properties tacked on like
        // "index" which is the offset of the match.
        //
        // https://developer.mozilla.org/en-US/docs/JavaScript/Reference/Global_Objects/RegExp/exec

        rt::dcheck!(!return_value.base.base.is_empty());
        if !return_value.is_array() {
            return -1;
        }
        let result = return_value.as_array_();
        let mut match_offset = Local::<Value>::new();
        if !result
            .get(context, Local::from_local(to_v8_string_internalized_str(isolate, c"index".p())))
            .to_local(match_offset.p())
        {
            return -1;
        }
        if !match_length.is_null() {
            let mut match_ = Local::<Value>::new();
            if !result.get_u32(context, 0).to_local(match_.p()) {
                return -1;
            }
            *match_length.m() = match_.as_string().length();
        }
        match_offset.as_int32().value().wrapping_add(start_from)
    }
}
