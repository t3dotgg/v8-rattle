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

use crate::include::v8_exception::exception_context;
use crate::include::v8_extension::Extension;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::FunctionCallbackInfo_Value;
use crate::include::v8_internal::{ValueHelper, kSmiValueSize};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    HandleScope, Local_Data, Local_FunctionTemplate, Local_Signature, Local_String_, Local_Value,
};
use crate::include::v8_object::side_effect_type;
use crate::include::v8_primitive::{String_, new_string_type};
use crate::include::v8_template::{FunctionTemplate, constructor_behavior};
use crate::include::v8_unwinder::RegisterState;
use crate::include::v8_value::Value;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_usize;
use crate::src::api::api::ValidateCallbackInfo_Value;
use crate::src::base::logging::{CmpEQImpl_i32_i32, CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::base::platform::time::TimeDelta;
use crate::src::execution::vm_state::{ExternalCallbackScope, VMState_6};
use crate::src::objects::tagged::Tagged_Smi;
use crate::src::profiler::tick_sample::TickSample;
use crate::test_::unittests::api::api_test_utils::CompileRun;

pub static TraceExtension_kSource: rt::Global<*const i8> = rt::Global::new(c"native function trace();native function js_trace();native function js_entry_sp();native function js_entry_sp_level2();".as_ptr());

impl TraceExtension {
    pub unsafe fn GetNativeFunctionTemplate(
        this: *mut Self,
        isolate: *mut Isolate,
        name: Local_String_,
    ) -> Local_FunctionTemplate {
        if Value::StrictEquals(
            Local_String_::op_arrow(&raw const name) as *const Value,
            Local_Value::new_String_(String_::NewFromUtf8Literal_6(
                isolate,
                c"trace".as_ptr() as *const [i8; 6],
                new_string_type::kNormal,
            )),
        ) {
            return FunctionTemplate::New(
                isolate,
                Some(Self::Trace),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            );
        } else if Value::StrictEquals(
            Local_String_::op_arrow(&raw const name) as *const Value,
            Local_Value::new_String_(String_::NewFromUtf8Literal_9(
                isolate,
                c"js_trace".as_ptr() as *const [i8; 9],
                new_string_type::kNormal,
            )),
        ) {
            return FunctionTemplate::New(
                isolate,
                Some(Self::JSTrace),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            );
        } else if Value::StrictEquals(
            Local_String_::op_arrow(&raw const name) as *const Value,
            Local_Value::new_String_(String_::NewFromUtf8Literal_12(
                isolate,
                c"js_entry_sp".as_ptr() as *const [i8; 12],
                new_string_type::kNormal,
            )),
        ) {
            return FunctionTemplate::New(
                isolate,
                Some(Self::JSEntrySP),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            );
        } else if Value::StrictEquals(
            Local_String_::op_arrow(&raw const name) as *const Value,
            Local_Value::new_String_(String_::NewFromUtf8Literal_19(
                isolate,
                c"js_entry_sp_level2".as_ptr() as *const [i8; 19],
                new_string_type::kNormal,
            )),
        ) {
            return FunctionTemplate::New(
                isolate,
                Some(Self::JSEntrySPLevel2),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            );
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn GetFP(info: *const FunctionCallbackInfo_Value) -> usize {
        let _cmp = CmpEQImpl_i32_i32(2, FunctionCallbackInfo_Value::Length(info));
        rt::check!(_cmp, V8_Fatal, c"2 == info.Length()");
        rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
        let kSmiValueMask: usize = (1 << (kSmiValueSize - 1)) - 1;
        let low_bits: usize = Tagged_Smi::new_usize(ValueHelper::ValueAsAddress_Value(Local_Value::op_deref(
            &FunctionCallbackInfo_Value::op_index(info, 0),
        )))
        .value() as usize
            & kSmiValueMask;
        let high_bits: usize = Tagged_Smi::new_usize(ValueHelper::ValueAsAddress_Value(Local_Value::op_deref(
            &FunctionCallbackInfo_Value::op_index(info, 1),
        )))
        .value() as usize
            & kSmiValueMask;
        let fp: usize = high_bits.wrapping_shl((kSmiValueSize - 1) as u32) | low_bits;
        rt::printf(c"Trace: %p\n".as_ptr(), rt::va!(fp as *mut rt::c_void));
        fp
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Struct {
    pub sample: *mut TickSample,
}

pub static trace_env: rt::Global<Struct> = rt::Global::zeroed();

impl TraceExtension {
    pub unsafe fn InitTraceEnv(sample: *mut TickSample) { (*trace_env.p()).sample = sample; }

    pub unsafe fn DoTrace(fp: usize) {
        let mut regs = rt::room!(RegisterState);
        RegisterState::ctor(&raw mut regs);
        let _regs = rt::guard(&raw mut regs);
        regs.fp = fp as *mut rt::c_void;
        // sp is only used to define stack high bound
        regs.sp = ((*trace_env.p()).sample as usize).wrapping_sub(10240) as *mut rt::c_void;
        TickSample::Init(
            (*trace_env.p()).sample,
            crate::src::execution::isolate::Isolate::Current(),
            &raw const regs,
            TickSample::kSkipCEntryFrame,
            true,
            true,
            TimeDelta::new(),
            optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt),
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    pub unsafe fn Trace(info: *const FunctionCallbackInfo_Value) {
        rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info) as *mut crate::src::execution::isolate::Isolate;
        let _state = rt::scoped(VMState_6::new(isolate));
        let address: usize = rt::fn_address(Self::Trace as unsafe fn(*const FunctionCallbackInfo_Value));
        let mut call_scope = rt::room!(ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            &raw mut call_scope,
            isolate,
            address,
            exception_context::kUnknown,
            std::ptr::null::<rt::c_void>(),
        );
        let _call_scope = rt::guard(&raw mut call_scope);
        Self::DoTrace(Self::GetFP(info));
    }
}

// Hide c_entry_fp to emulate situation when sampling is done while
// pure JS code is being executed
pub unsafe fn DoTraceHideCEntryFPAddress(isolate: *mut crate::src::execution::isolate::Isolate, fp: usize) {
    let saved_c_frame_fp = *crate::src::execution::isolate::Isolate::c_entry_fp_address(isolate);
    rt::check!(saved_c_frame_fp != 0, V8_Fatal, c"saved_c_frame_fp");
    *crate::src::execution::isolate::Isolate::c_entry_fp_address(isolate) = 0;
    TraceExtension::DoTrace(fp);
    *crate::src::execution::isolate::Isolate::c_entry_fp_address(isolate) = saved_c_frame_fp;
}

impl TraceExtension {
    pub unsafe fn JSTrace(info: *const FunctionCallbackInfo_Value) {
        rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info) as *mut crate::src::execution::isolate::Isolate;
        let _state = rt::scoped(VMState_6::new(isolate));
        let address: usize = rt::fn_address(Self::JSTrace as unsafe fn(*const FunctionCallbackInfo_Value));
        let mut call_scope = rt::room!(ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            &raw mut call_scope,
            isolate,
            address,
            exception_context::kUnknown,
            std::ptr::null::<rt::c_void>(),
        );
        let _call_scope = rt::guard(&raw mut call_scope);
        DoTraceHideCEntryFPAddress(isolate, Self::GetFP(info));
    }

    pub unsafe fn GetJsEntrySp() -> usize {
        rt::check!(
            !crate::src::execution::isolate::Isolate::thread_local_top(
                crate::src::execution::isolate::Isolate::Current()
            )
            .is_null(),
            V8_Fatal,
            c"i::Isolate::Current()->thread_local_top()"
        );
        crate::src::execution::isolate::Isolate::js_entry_sp(crate::src::execution::isolate::Isolate::Current())
    }

    pub unsafe fn JSEntrySP(info: *const FunctionCallbackInfo_Value) {
        rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
        rt::check!(Self::GetJsEntrySp() != 0, V8_Fatal, c"GetJsEntrySp()");
    }

    pub unsafe fn JSEntrySPLevel2(info: *const FunctionCallbackInfo_Value) {
        rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
        let _scope = rt::scoped(HandleScope::new(FunctionCallbackInfo_Value::GetIsolate(info)));
        let js_entry_sp = Self::GetJsEntrySp();
        rt::check!(js_entry_sp != 0, V8_Fatal, c"js_entry_sp");
        CompileRun(c"js_entry_sp();".as_ptr());
        let _cmp = CmpEQImpl_usize_usize(js_entry_sp, Self::GetJsEntrySp());
        rt::check!(_cmp, V8_Fatal, c"js_entry_sp == GetJsEntrySp()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceExtension {
    pub base: Extension,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceExtension_vtable {
    pub destroy: unsafe fn(*mut TraceExtension),
    pub delete: unsafe fn(*mut TraceExtension),
    pub GetNativeFunctionTemplate: unsafe fn(*mut TraceExtension, *mut Isolate, usize) -> Local_FunctionTemplate,
}

pub static TraceExtension_VTABLE: rt::Const<(rt::VTable<TraceExtension_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TraceExtension_vtable {
        destroy: TraceExtension::dtor,
        delete: |p0| unsafe {
            TraceExtension::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetNativeFunctionTemplate: |p0, p1, p2| unsafe {
            TraceExtension::GetNativeFunctionTemplate(p0, p1, rt::same_bytes(p2))
        },
    },
},));

impl TraceExtension {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Extension::dtor(this as *mut Extension); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Extension::ctor(
            this as *mut Extension,
            c"v8/trace".as_ptr(),
            *TraceExtension_kSource.p(),
            0,
            std::ptr::null_mut::<*const i8>(),
            -1,
        );
        (*this).base.vptr = &raw const TraceExtension_VTABLE.0.0.slots as *const rt::Table;
    }
}
