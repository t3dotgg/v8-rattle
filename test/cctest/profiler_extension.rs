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

use std::ptr;
use crate::include::v8_extension::Extension;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::SideEffectType;
use crate::include::v8_primitive::String;
use crate::include::v8_profiler::{CpuProfile, CpuProfiler};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate};
use crate::include::v8_value::Value;
use crate::lib::optional::{NULLOPT, optional_2};
use crate::src::api::api::validate_callback_info_value;
use crate::src::base::logging::{check, unreachable};
use crate::src::profiler::cpu_profiler;
use crate::test_::cctest::cctest::v8_str_isolate;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilerExtension {
    pub base: Extension,
}

rt::derives!(ProfilerExtension, base: Extension);

impl ProfilerExtension {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ProfilerExtensionVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Extension::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        Extension::construct(self, c"v8/profiler".p(), *PROFILER_EXTENSION_SOURCE.p(), 0, Ptr::null(), -1);
        self.m().vptr = Ptr::new(rt::table!(PROFILER_EXTENSION_VTABLE));
    }

    #[inline]
    pub unsafe fn set_profiler(profiler: Ptr<CpuProfiler>) { *PROFILER_EXTENSION_PROFILER.p().m() = profiler; }

    #[inline]
    pub unsafe fn set_profiler_2(profiler: Ptr<cpu_profiler::CpuProfiler>) {
        *PROFILER_EXTENSION_PROFILER.p().m() = profiler.cast();
    }

    pub unsafe fn start_profiling_plain(p0: *const FunctionCallbackInfo<Value>) { Self::start_profiling(Ptr::new(p0)) }

    pub unsafe fn stop_profiling_plain(p0: *const FunctionCallbackInfo<Value>) { Self::stop_profiling(Ptr::new(p0)) }

    pub unsafe fn collect_sample_plain(p0: *const FunctionCallbackInfo<Value>) { Self::collect_sample(Ptr::new(p0)) }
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
        type_info: ptr::null(),
        slots: ProfilerExtensionVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_native_function_template: |p0, p1, p2| unsafe {
                (*p0).get_native_function_template(Ptr::new(p1), rt::same_bytes(p2))
            },
        },
    },));

pub static PROFILER_EXTENSION_PROFILER: rt::Global<Ptr<CpuProfiler>> = rt::Global::new(Ptr::null());

pub static LAST_PROFILE: rt::Global<Ptr<CpuProfile>> = rt::Global::new(Ptr::null());

pub static PROFILER_EXTENSION_SOURCE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(
    c"native function startProfiling();native function stopProfiling();native function collectSample();".as_ptr(),
));

impl ProfilerExtension {
    pub unsafe fn get_native_function_template(
        &self,
        isolate: Ptr<Isolate>,
        name: Local<String>,
    ) -> Local<FunctionTemplate> {
        if name.strict_equals(Local::from_local(v8_str_isolate(isolate, c"startProfiling".p()))) {
            return FunctionTemplate::make(
                isolate,
                Some(Self::start_profiling_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            );
        }
        if name.strict_equals(Local::from_local(v8_str_isolate(isolate, c"stopProfiling".p()))) {
            return FunctionTemplate::make(
                isolate,
                Some(Self::stop_profiling_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            );
        }
        if name.strict_equals(Local::from_local(v8_str_isolate(isolate, c"collectSample".p()))) {
            return FunctionTemplate::make(
                isolate,
                Some(Self::collect_sample_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            );
        }
        unreachable!()
    }

    pub unsafe fn start_profiling(info: Ptr<FunctionCallbackInfo<Value>>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        *LAST_PROFILE.p().m() = Ptr::null();
        (*PROFILER_EXTENSION_PROFILER.p()).start_profiling(
            if info.length() > 0 { info.index(0).as_string() } else { String::empty(info.get_isolate()) },
            false,
        );
    }

    pub unsafe fn stop_profiling(info: Ptr<FunctionCallbackInfo<Value>>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        *LAST_PROFILE.p().m() = (*PROFILER_EXTENSION_PROFILER.p()).stop_profiling(if info.length() > 0 {
            info.index(0).as_string()
        } else {
            String::empty(info.get_isolate())
        });
    }

    pub unsafe fn collect_sample(info: Ptr<FunctionCallbackInfo<Value>>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        CpuProfiler::collect_sample(info.get_isolate(), optional_2::from_nullopt_t(NULLOPT));
    }
}
