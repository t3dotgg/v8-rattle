// Copyright 2013 the V8 project authors. All rights reserved.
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
// Tests of profiles generator and utilities.
//
// Copyright 2013 the V8 project authors. All rights reserved.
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
// From test/cctest/profiler-extension.cc, test/cctest/profiler-extension.h

use crate::include::v8_extension::Extension;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::FunctionCallbackInfo_Value;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local_Data, Local_FunctionTemplate, Local_Signature, Local_String_, Local_Value};
use crate::include::v8_object::side_effect_type;
use crate::include::v8_primitive::String_;
use crate::include::v8_profiler::{CpuProfile, CpuProfiler};
use crate::include::v8_template::{FunctionTemplate, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_usize;
use crate::src::api::api::ValidateCallbackInfo_Value;
use crate::src::base::logging::V8_Fatal;
use crate::test_::cctest::cctest::v8_str_Isolate_ptr;

pub static ProfilerExtension_profiler_: rt::Global<*mut CpuProfiler> =
    rt::Global::new(std::ptr::null_mut::<CpuProfiler>());

pub static ProfilerExtension_last_profile: rt::Global<*mut CpuProfile> =
    rt::Global::new(std::ptr::null_mut::<CpuProfile>());

pub static ProfilerExtension_kSource: rt::Global<*const i8> = rt::Global::new(
    c"native function startProfiling();native function stopProfiling();native function collectSample();".as_ptr(),
);

impl ProfilerExtension {
    pub unsafe fn GetNativeFunctionTemplate(
        this: *mut Self,
        isolate: *mut Isolate,
        name: Local_String_,
    ) -> Local_FunctionTemplate {
        if Value::StrictEquals(
            Local_String_::op_arrow(&raw const name) as *const Value,
            Local_Value::new_String_(v8_str_Isolate_ptr(isolate, c"startProfiling".as_ptr())),
        ) {
            return FunctionTemplate::New(
                isolate,
                Some(Self::StartProfiling),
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
        if Value::StrictEquals(
            Local_String_::op_arrow(&raw const name) as *const Value,
            Local_Value::new_String_(v8_str_Isolate_ptr(isolate, c"stopProfiling".as_ptr())),
        ) {
            return FunctionTemplate::New(
                isolate,
                Some(Self::StopProfiling),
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
        if Value::StrictEquals(
            Local_String_::op_arrow(&raw const name) as *const Value,
            Local_Value::new_String_(v8_str_Isolate_ptr(isolate, c"collectSample".as_ptr())),
        ) {
            return FunctionTemplate::New(
                isolate,
                Some(Self::CollectSample),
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

    pub unsafe fn StartProfiling(info: *const FunctionCallbackInfo_Value) {
        rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
        *ProfilerExtension_last_profile.p() = std::ptr::null_mut::<CpuProfile>();
        CpuProfiler::StartProfiling(
            *ProfilerExtension_profiler_.p(),
            if FunctionCallbackInfo_Value::Length(info) > 0 {
                FunctionCallbackInfo_Value::op_index(info, 0).As_String_()
            } else {
                String_::Empty(FunctionCallbackInfo_Value::GetIsolate(info))
            },
            false,
        );
    }

    pub unsafe fn StopProfiling(info: *const FunctionCallbackInfo_Value) {
        rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
        *ProfilerExtension_last_profile.p() = CpuProfiler::StopProfiling(
            *ProfilerExtension_profiler_.p(),
            if FunctionCallbackInfo_Value::Length(info) > 0 {
                FunctionCallbackInfo_Value::op_index(info, 0).As_String_()
            } else {
                String_::Empty(FunctionCallbackInfo_Value::GetIsolate(info))
            },
        );
    }

    pub unsafe fn CollectSample(info: *const FunctionCallbackInfo_Value) {
        rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
        CpuProfiler::CollectSample(
            FunctionCallbackInfo_Value::GetIsolate(info),
            optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilerExtension {
    pub base: Extension,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilerExtension_vtable {
    pub destroy: unsafe fn(*mut ProfilerExtension),
    pub delete: unsafe fn(*mut ProfilerExtension),
    pub GetNativeFunctionTemplate: unsafe fn(*mut ProfilerExtension, *mut Isolate, usize) -> Local_FunctionTemplate,
}

pub static ProfilerExtension_VTABLE: rt::Const<(rt::VTable<ProfilerExtension_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProfilerExtension_vtable {
            destroy: ProfilerExtension::dtor,
            delete: |p0| unsafe {
                ProfilerExtension::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetNativeFunctionTemplate: |p0, p1, p2| unsafe {
                ProfilerExtension::GetNativeFunctionTemplate(p0, p1, rt::same_bytes(p2))
            },
        },
    },));

impl ProfilerExtension {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Extension::dtor(this as *mut Extension); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Extension::ctor(
            this as *mut Extension,
            c"v8/profiler".as_ptr(),
            *ProfilerExtension_kSource.p(),
            0,
            std::ptr::null_mut::<*const i8>(),
            -1,
        );
        (*this).base.vptr = &raw const ProfilerExtension_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn internal_set_profiler_CpuProfiler_ptr_ee535(profiler: *mut CpuProfiler) {
        *ProfilerExtension_profiler_.p() = profiler;
    }

    #[inline]
    pub unsafe fn internal_set_profiler_CpuProfiler_ptr_9acef(
        profiler: *mut crate::src::profiler::cpu_profiler::CpuProfiler,
    ) {
        *ProfilerExtension_profiler_.p() = profiler as *mut CpuProfiler;
    }
}
