// Copyright 2014 the V8 project authors. All rights reserved.
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
//       notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
//       copyright notice, this list of conditions and the following
//       disclaimer in the documentation and/or other materials provided
//       with the distribution.
//     * Neither the name of Google Inc. nor the names of its
//       contributors may be used to endorse or promote products derived
//       from this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From test/unittests/logging/trace-extension.cc, test/unittests/logging/trace-extension.h

use crate::include::v8_data::Data;
use crate::include::v8_exception::ExceptionContext;
use crate::include::v8_extension::Extension;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_internal::{SMI_VALUE_SIZE, ValueHelper};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_object::SideEffectType;
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, Signature};
use crate::include::v8_unwinder::{RegisterState, StateTag};
use crate::include::v8_value::Value;
use crate::lib::memory::Delete;
use crate::lib::optional::{NULLOPT, optional};
use crate::src::api::api::validate_callback_info_value;
use crate::src::base::lazy_instance::Construct;
use crate::src::base::logging::{check, check_2, check_4, check_eq_3, cmp_eq_impl_i32, unreachable, v8_fatal};
use crate::src::base::platform::time::TimeDelta;
use crate::src::execution::isolate;
use crate::src::execution::vm_state::{ExternalCallbackScope, VMState};
use crate::src::objects::tagged::TaggedSmi;
use crate::src::profiler::tick_sample::{RecordCEntryFrame, TickSample};
use crate::test_::unittests::api::api_test_utils::compile_run_str;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceExtension {
    pub base: Extension,
}

impl TraceExtension {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const TraceExtensionVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Extension::destroy(this as *mut Extension); }
}

rt::forward!(TraceExtension as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl TraceExtension {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Extension::construct(
            this as *mut Extension,
            c"v8/trace".as_ptr(),
            *TRACE_EXTENSION_SOURCE.p(),
            0,
            std::ptr::null_mut::<*const i8>(),
            -1,
        );
        (*this).base.vptr = rt::table!(TRACE_EXTENSION_VTABLE);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceExtensionVtable {
    pub destroy: unsafe fn(*mut TraceExtension),
    pub delete: unsafe fn(*mut TraceExtension),
    pub get_native_function_template: unsafe fn(*mut TraceExtension, *mut Isolate, usize) -> Local<FunctionTemplate>,
}

pub static TRACE_EXTENSION_VTABLE: rt::Const<(rt::VTable<TraceExtensionVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TraceExtensionVtable {
        destroy: TraceExtension::destroy,
        delete: |p0| unsafe {
            TraceExtension::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_native_function_template: |p0, p1, p2| unsafe {
            TraceExtension::get_native_function_template(p0, p1, rt::same_bytes(p2))
        },
    },
},));

rt::forward!(TraceExtension as Construct: construct(this: *mut Self) = Self::construct);

pub static TRACE_EXTENSION_SOURCE: rt::Global<*const i8> = rt::Global::new(c"native function trace();native function js_trace();native function js_entry_sp();native function js_entry_sp_level2();".as_ptr());

impl TraceExtension {
    pub unsafe fn get_native_function_template(
        this: *mut Self,
        isolate: *mut Isolate,
        name: Local<String>,
    ) -> Local<FunctionTemplate> {
        if Value::strict_equals(
            Local::<String>::arrow(&raw const name) as *const Value,
            Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<6, 6>(
                isolate,
                rt::literal(b"trace\0"),
                NewStringType::Normal,
            )),
        ) {
            return FunctionTemplate::make(
                isolate,
                Some(Self::trace),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            );
        } else if Value::strict_equals(
            Local::<String>::arrow(&raw const name) as *const Value,
            Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<9, 9>(
                isolate,
                rt::literal(b"js_trace\0"),
                NewStringType::Normal,
            )),
        ) {
            return FunctionTemplate::make(
                isolate,
                Some(Self::js_trace),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            );
        } else if Value::strict_equals(
            Local::<String>::arrow(&raw const name) as *const Value,
            Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<12, 12>(
                isolate,
                rt::literal(b"js_entry_sp\0"),
                NewStringType::Normal,
            )),
        ) {
            return FunctionTemplate::make(
                isolate,
                Some(Self::js_entry_sp),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            );
        } else if Value::strict_equals(
            Local::<String>::arrow(&raw const name) as *const Value,
            Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<19, 19>(
                isolate,
                rt::literal(b"js_entry_sp_level2\0"),
                NewStringType::Normal,
            )),
        ) {
            return FunctionTemplate::make(
                isolate,
                Some(Self::js_entry_sp_level2),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            );
        }
        unreachable!()
    }

    pub unsafe fn get_fp(info: *const FunctionCallbackInfo<Value>) -> usize {
        // Convert frame pointer from encoding as smis in the arguments to a pointer.
        // Ignore second argument on 32-bit platform.
        let _cmp = cmp_eq_impl_i32(2, FunctionCallbackInfo::<Value>::length(info));
        rt::check!(_cmp, v8_fatal, c"2 == info.Length()");
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        let smi_value_mask: usize = (1 << (SMI_VALUE_SIZE - 1)) - 1;
        let low_bits =
            TaggedSmi::with_ptr(ValueHelper::value_as_address::<Value>(Local::<Value>::deref(&FunctionCallbackInfo::<
                Value,
            >::index(
                info, 0
            ))))
            .value() as usize
                & smi_value_mask;
        let high_bits =
            TaggedSmi::with_ptr(ValueHelper::value_as_address::<Value>(Local::<Value>::deref(&FunctionCallbackInfo::<
                Value,
            >::index(
                info, 1
            ))))
            .value() as usize
                & smi_value_mask;
        let fp = (high_bits << (SMI_VALUE_SIZE - 1)) | low_bits;
        rt::printf(c"Trace: %p\n".as_ptr(), rt::va!(fp as *mut rt::c_void));
        fp
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Struct {
    pub sample: *mut TickSample,
}

pub static TRACE_ENV: rt::Global<Struct> = rt::Global::zeroed();

impl TraceExtension {
    pub unsafe fn init_trace_env(sample: *mut TickSample) { (*TRACE_ENV.p()).sample = sample; }

    pub unsafe fn do_trace(fp: usize) {
        rt::object!(regs = RegisterState::construct());
        (*regs).fp = fp as *mut rt::c_void;
        // sp is only used to define stack high bound
        (*regs).sp = (TRACE_ENV.sample as usize).wrapping_sub(10240) as *mut rt::c_void;
        TickSample::init(
            TRACE_ENV.sample,
            isolate::Isolate::Current(),
            regs,
            RecordCEntryFrame::SkipCEntryFrame,
            true,
            true,
            TimeDelta::new(),
            optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT),
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    pub unsafe fn trace(info: *const FunctionCallbackInfo<Value>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info) as *mut isolate::Isolate;
        let _state = rt::scoped(VMState::<{ StateTag::EXTERNAL as u16 }>::new(isolate));
        let address: usize = rt::fn_address(Self::trace as unsafe fn(*const FunctionCallbackInfo<Value>));
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                address,
                ExceptionContext::Unknown,
                std::ptr::null::<rt::c_void>()
            )
        );
        Self::do_trace(Self::get_fp(info));
    }
}

/// Hide c_entry_fp to emulate situation when sampling is done while
/// pure JS code is being executed
pub unsafe fn do_trace_hide_c_entry_fp_address(isolate: *mut isolate::Isolate, fp: usize) {
    let saved_c_frame_fp = *isolate::Isolate::c_entry_fp_address(isolate);
    check_4!(saved_c_frame_fp, c"saved_c_frame_fp");
    *isolate::Isolate::c_entry_fp_address(isolate) = 0;
    TraceExtension::do_trace(fp);
    *isolate::Isolate::c_entry_fp_address(isolate) = saved_c_frame_fp;
}

impl TraceExtension {
    pub unsafe fn js_trace(info: *const FunctionCallbackInfo<Value>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info) as *mut isolate::Isolate;
        let _state = rt::scoped(VMState::<{ StateTag::EXTERNAL as u16 }>::new(isolate));
        let address: usize = rt::fn_address(Self::js_trace as unsafe fn(*const FunctionCallbackInfo<Value>));
        rt::object!(
            call_scope = ExternalCallbackScope::construct(
                isolate,
                address,
                ExceptionContext::Unknown,
                std::ptr::null::<rt::c_void>()
            )
        );
        do_trace_hide_c_entry_fp_address(isolate, Self::get_fp(info));
    }

    pub unsafe fn get_js_entry_sp() -> usize {
        check_2!(
            isolate::Isolate::thread_local_top_mut(isolate::Isolate::Current()),
            c"i::Isolate::Current()->thread_local_top()"
        );
        isolate::Isolate::js_entry_sp(isolate::Isolate::Current())
    }

    pub unsafe fn js_entry_sp(info: *const FunctionCallbackInfo<Value>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        check_4!(Self::get_js_entry_sp(), c"GetJsEntrySp()");
    }

    pub unsafe fn js_entry_sp_level2(info: *const FunctionCallbackInfo<Value>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        let _scope = rt::scoped(HandleScope::new(FunctionCallbackInfo::<Value>::get_isolate(info)));
        let js_entry_sp = Self::get_js_entry_sp();
        check_4!(js_entry_sp, c"js_entry_sp");
        compile_run_str(c"js_entry_sp();".as_ptr());
        check_eq_3!(js_entry_sp, Self::get_js_entry_sp(), c"js_entry_sp == GetJsEntrySp()");
    }
}
