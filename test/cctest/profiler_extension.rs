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

use crate::include::v8_data::Data;
use crate::include::v8_extension::Extension;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::SideEffectType;
use crate::include::v8_primitive::String;
use crate::include::v8_profiler::{CpuProfile, CpuProfiler};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, Signature};
use crate::include::v8_value::Value;
use crate::lib::memory::Delete;
use crate::lib::optional::{NULLOPT, optional};
use crate::src::api::api::validate_callback_info_value;
use crate::src::base::lazy_instance::Construct;
use crate::src::base::logging::{check, unreachable};
use crate::src::profiler::cpu_profiler;
use crate::test_::cctest::cctest::v8_str_isolate;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilerExtension {
    pub base: Extension,
}

impl ProfilerExtension {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ProfilerExtensionVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Extension::destroy(this as *mut Extension); }
}

rt::forward!(ProfilerExtension as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ProfilerExtension {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Extension::construct(
            this as *mut Extension,
            c"v8/profiler".as_ptr(),
            *PROFILER_EXTENSION_SOURCE.p(),
            0,
            std::ptr::null_mut::<*const i8>(),
            -1,
        );
        (*this).base.vptr = rt::table!(PROFILER_EXTENSION_VTABLE);
    }

    #[inline]
    pub unsafe fn set_profiler(profiler: *mut CpuProfiler) { *PROFILER_EXTENSION_PROFILER.p() = profiler; }

    #[inline]
    pub unsafe fn set_profiler_2(profiler: *mut cpu_profiler::CpuProfiler) {
        *PROFILER_EXTENSION_PROFILER.p() = profiler as *mut CpuProfiler;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilerExtensionVtable {
    pub destroy: unsafe fn(*mut ProfilerExtension),
    pub delete: unsafe fn(*mut ProfilerExtension),
    pub get_native_function_template: unsafe fn(*mut ProfilerExtension, *mut Isolate, usize) -> Local<FunctionTemplate>,
}

pub static PROFILER_EXTENSION_VTABLE: rt::Const<(rt::VTable<ProfilerExtensionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProfilerExtensionVtable {
            destroy: ProfilerExtension::destroy,
            delete: |p0| unsafe {
                ProfilerExtension::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_native_function_template: |p0, p1, p2| unsafe {
                ProfilerExtension::get_native_function_template(p0, p1, rt::same_bytes(p2))
            },
        },
    },));

rt::forward!(ProfilerExtension as Construct: construct(this: *mut Self) = Self::construct);

pub static PROFILER_EXTENSION_PROFILER: rt::Global<*mut CpuProfiler> =
    rt::Global::new(std::ptr::null_mut::<CpuProfiler>());

pub static LAST_PROFILE: rt::Global<*mut CpuProfile> = rt::Global::new(std::ptr::null_mut::<CpuProfile>());

pub static PROFILER_EXTENSION_SOURCE: rt::Global<*const i8> = rt::Global::new(
    c"native function startProfiling();native function stopProfiling();native function collectSample();".as_ptr(),
);

impl ProfilerExtension {
    pub unsafe fn get_native_function_template(
        this: *mut Self,
        isolate: *mut Isolate,
        name: Local<String>,
    ) -> Local<FunctionTemplate> {
        if Value::strict_equals(
            Local::<String>::arrow(&raw const name) as *const Value,
            Local::<Value>::from_local(v8_str_isolate(isolate, c"startProfiling".as_ptr())),
        ) {
            return FunctionTemplate::make(
                isolate,
                Some(Self::start_profiling),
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
        if Value::strict_equals(
            Local::<String>::arrow(&raw const name) as *const Value,
            Local::<Value>::from_local(v8_str_isolate(isolate, c"stopProfiling".as_ptr())),
        ) {
            return FunctionTemplate::make(
                isolate,
                Some(Self::stop_profiling),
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
        if Value::strict_equals(
            Local::<String>::arrow(&raw const name) as *const Value,
            Local::<Value>::from_local(v8_str_isolate(isolate, c"collectSample".as_ptr())),
        ) {
            return FunctionTemplate::make(
                isolate,
                Some(Self::collect_sample),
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

    pub unsafe fn start_profiling(info: *const FunctionCallbackInfo<Value>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        *LAST_PROFILE.p() = std::ptr::null_mut::<CpuProfile>();
        CpuProfiler::start_profiling(
            *PROFILER_EXTENSION_PROFILER.p(),
            if FunctionCallbackInfo::<Value>::length(info) > 0 {
                FunctionCallbackInfo::<Value>::index(info, 0).as_string()
            } else {
                String::empty(FunctionCallbackInfo::<Value>::get_isolate(info))
            },
            false,
        );
    }

    pub unsafe fn stop_profiling(info: *const FunctionCallbackInfo<Value>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        *LAST_PROFILE.p() = CpuProfiler::stop_profiling(
            *PROFILER_EXTENSION_PROFILER.p(),
            if FunctionCallbackInfo::<Value>::length(info) > 0 {
                FunctionCallbackInfo::<Value>::index(info, 0).as_string()
            } else {
                String::empty(FunctionCallbackInfo::<Value>::get_isolate(info))
            },
        );
    }

    pub unsafe fn collect_sample(info: *const FunctionCallbackInfo<Value>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        CpuProfiler::collect_sample(
            FunctionCallbackInfo::<Value>::get_isolate(info),
            optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT),
        );
    }
}
