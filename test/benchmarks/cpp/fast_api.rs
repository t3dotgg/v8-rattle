// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/benchmarks/cpp/fast-api.cc

use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::{
    CFunction, FastApiCallbackOptions, FastOneByteString, c_function_info_int64_representation,
};
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{EscapableHandleScope, HandleScope, Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{None_, side_effect_type};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{String_, String__ValueView, new_string_type};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Signature, Template, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::unique_ptr_Benchmark;
use crate::lib::string::basic_string;
use crate::test_::benchmarks::cpp::benchmark_utils::BenchmarkWithIsolate;
use crate::test_::benchmarks::cpp::copies::lib::__memory::unique_ptr::{
    make_unique_001e, make_unique_276c, make_unique_49cc, make_unique_4f48, make_unique_5121,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::{Benchmark, Fixture};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::{State, State_StateIterator};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::utils::DoNotOptimize;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_register::RegisterBenchmarkInternal;

pub unsafe fn v8_str(x: *const i8) -> Local<String_> {
    MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
        Isolate::GetCurrent(),
        x,
        new_string_type::kNormal,
        -1,
    ))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiBenchmark {
    pub base: BenchmarkWithIsolate,
    pub context_: Global<Context>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiBenchmark_vtable {
    pub destroy: unsafe fn(*mut FastApiBenchmark),
    pub delete: unsafe fn(*mut FastApiBenchmark),
    pub Run: unsafe fn(*mut FastApiBenchmark, *mut State),
    pub SetUp: unsafe fn(*mut FastApiBenchmark, *const State),
    pub TearDown: unsafe fn(*mut FastApiBenchmark, *const State),
    pub SetUp_2: unsafe fn(*mut FastApiBenchmark, *mut State),
    pub TearDown_2: unsafe fn(*mut FastApiBenchmark, *mut State),
    pub BenchmarkCase: unsafe fn(*mut FastApiBenchmark, *mut State),
}

pub static FastApiBenchmark_VTABLE: rt::Const<(rt::VTable<FastApiBenchmark_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FastApiBenchmark_vtable {
        destroy: FastApiBenchmark::dtor,
        delete: |p0| unsafe {
            FastApiBenchmark::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: |p0, p1| unsafe { Fixture::Run(p0 as *mut Fixture, p1) },
        SetUp: |p0, p1| unsafe { Fixture::benchmark_SetUp_State_ref_f0140(p0 as *mut Fixture, p1) },
        TearDown: |p0, p1| unsafe { Fixture::benchmark_TearDown_State_ref_170b5(p0 as *mut Fixture, p1) },
        SetUp_2: FastApiBenchmark::SetUp,
        TearDown_2: FastApiBenchmark::TearDown,
        BenchmarkCase: |p0, p1| rt::pure_virtual(),
    },
},));

impl FastApiBenchmark {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BenchmarkWithIsolate::ctor(this as *mut BenchmarkWithIsolate);
        *(this as *mut *const rt::Table) = &raw const FastApiBenchmark_VTABLE.0.0.slots as *const rt::Table;
        (*this).context_ = Global::<Context>::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const FastApiBenchmark_VTABLE.0.0.slots as *const rt::Table;
        Global::<Context>::dtor(&raw mut (*this).context_);
        BenchmarkWithIsolate::dtor(this as *mut BenchmarkWithIsolate);
    }

    #[inline]
    pub unsafe fn RegularCallback(info: *const FunctionCallbackInfo<Value>) {}

    #[inline]
    pub unsafe fn FastCallback(receiver: Local<Value>, options: *mut FastApiCallbackOptions) {}

    pub unsafe fn FastCallback_plain(p0: usize, p1: *mut FastApiCallbackOptions) {
        Self::FastCallback(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn FastStringValueView(
        receiver: Local<Value>,
        value: Local<Value>,
        options: FastApiCallbackOptions,
    ) -> u32 {
        let str_ = value.v8_As_const_432_fa655::<String_>();
        rt::local!(view, String__ValueView);
        String__ValueView::ctor(view, options.isolate, str_);
        let _view = rt::guard(view);
        String__ValueView::length(view)
    }

    pub unsafe fn FastStringValueView_plain(p0: usize, p1: usize, p2: *mut FastApiCallbackOptions) -> u32 {
        Self::FastStringValueView(rt::same_bytes(p0), rt::same_bytes(p1), *p2)
    }

    #[inline]
    pub unsafe fn FastOneByteString(
        receiver: Local<Value>,
        str_: FastOneByteString,
        options: *mut FastApiCallbackOptions,
    ) -> u32 {
        str_.length
    }

    pub unsafe fn FastOneByteString_plain(
        p0: usize,
        p1: *const FastOneByteString,
        p2: *mut FastApiCallbackOptions,
    ) -> u32 {
        Self::FastOneByteString(rt::same_bytes(p0), *p1, p2)
    }

    #[inline]
    pub unsafe fn RegularString(info: *const FunctionCallbackInfo<Value>) {
        let str_ = FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0)
        .v8_As_const_432_fa655::<String_>();
        rt::local!(view, String__ValueView);
        String__ValueView::ctor(
            view,
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            str_,
        );
        let _view = rt::guard(view);
        ReturnValue::<Value>::Set_u32(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            String__ValueView::length(view),
        );
    }

    #[inline]
    pub unsafe fn SetUp(this: *mut Self, state: *mut State) {
        let isolate = BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let proxy_template_function = FunctionTemplate::New(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let object_template =
            FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const proxy_template_function));
        if FastApiBenchmark_SetUp_fast_callback_guard_56.begin() {
            *FastApiBenchmark_SetUp_fast_callback_56.p() = CFunction::v8_Make_fn_fn_Int64Representation_405_d2670(
                Some(Self::FastCallback_plain),
                c_function_info_int64_representation::kNumber,
            );
            FastApiBenchmark_SetUp_fast_callback_guard_56.end();
        }
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&raw const object_template) as *mut Template,
            isolate,
            c"fastApiCall".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Self::RegularCallback),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
                Local::<Signature>::new(),
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                FastApiBenchmark_SetUp_fast_callback_56.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&raw const object_template) as *mut Template,
            isolate,
            c"regularApiCall".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Self::RegularCallback),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        if FastApiBenchmark_SetUp_fast_callback_guard_73.begin() {
            *FastApiBenchmark_SetUp_fast_callback_73.p() = CFunction::v8_Make_fn_fn_Int64Representation_405_58435(
                Some(Self::FastOneByteString_plain),
                c_function_info_int64_representation::kNumber,
            );
            FastApiBenchmark_SetUp_fast_callback_guard_73.end();
        }
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&raw const object_template) as *mut Template,
            isolate,
            c"fastOneByteString".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Self::RegularString),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
                Local::<Signature>::new(),
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                FastApiBenchmark_SetUp_fast_callback_73.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        if FastApiBenchmark_SetUp_fast_callback_guard_84.begin() {
            *FastApiBenchmark_SetUp_fast_callback_84.p() = CFunction::v8_Make_fn_fn_Int64Representation_405_7295f(
                Some(Self::FastStringValueView_plain),
                c_function_info_int64_representation::kNumber,
            );
            FastApiBenchmark_SetUp_fast_callback_guard_84.end();
        }
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&raw const object_template) as *mut Template,
            isolate,
            c"fastStringValueView".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Self::RegularString),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
                Local::<Signature>::new(),
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                FastApiBenchmark_SetUp_fast_callback_84.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&raw const object_template) as *mut Template,
            isolate,
            c"regularString".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Self::RegularString),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        let context = Context::New(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(object_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        PersistentBase::<Context>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut (*this).context_.base,
            isolate,
            &raw const context,
        );
        Context::Enter(Local::<Context>::op_arrow(&raw const context));
    }
}

pub static FastApiBenchmark_SetUp_fast_callback_56: rt::Global<CFunction> = rt::Global::zeroed();

pub static FastApiBenchmark_SetUp_fast_callback_guard_56: rt::StaticGuard = rt::StaticGuard::new();

pub static FastApiBenchmark_SetUp_fast_callback_73: rt::Global<CFunction> = rt::Global::zeroed();

pub static FastApiBenchmark_SetUp_fast_callback_guard_73: rt::StaticGuard = rt::StaticGuard::new();

pub static FastApiBenchmark_SetUp_fast_callback_84: rt::Global<CFunction> = rt::Global::zeroed();

pub static FastApiBenchmark_SetUp_fast_callback_guard_84: rt::StaticGuard = rt::StaticGuard::new();

impl FastApiBenchmark {
    #[inline]
    pub unsafe fn TearDown(this: *mut Self, state: *mut State) {
        let isolate = BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = PersistentBase::<Context>::Get(&raw const (*this).context_.base, isolate);
        Context::Exit(Local::<Context>::op_arrow(&raw const context));
        PersistentBase::<Context>::Reset(&raw mut (*this).context_.base);
    }

    #[inline]
    pub unsafe fn CompileBenchmarkScript(this: *mut Self, source: *const i8) -> Local<Script> {
        rt::local!(handle_scope, EscapableHandleScope);
        EscapableHandleScope::ctor(handle_scope, BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate));
        let _handle_scope = rt::guard(handle_scope);
        let context = Self::v8_context(this);
        let v8_source = v8_str(source);
        let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
            context,
            v8_source,
            std::ptr::null_mut::<ScriptOrigin>(),
        ));
        EscapableHandleScope::Escape::<Script>(handle_scope, script)
    }

    #[inline]
    pub unsafe fn v8_context(this: *mut Self) -> Local<Context> {
        PersistentBase::<Context>::Get(
            &raw const (*this).context_.base,
            BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiBenchmark_FastCallToEmptyCallback_Benchmark {
    pub base: FastApiBenchmark,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiBenchmark_FastCallToEmptyCallback_Benchmark_vtable {
    pub destroy: unsafe fn(*mut FastApiBenchmark_FastCallToEmptyCallback_Benchmark),
    pub delete: unsafe fn(*mut FastApiBenchmark_FastCallToEmptyCallback_Benchmark),
    pub Run: unsafe fn(*mut FastApiBenchmark_FastCallToEmptyCallback_Benchmark, *mut State),
    pub SetUp: unsafe fn(*mut FastApiBenchmark_FastCallToEmptyCallback_Benchmark, *const State),
    pub TearDown: unsafe fn(*mut FastApiBenchmark_FastCallToEmptyCallback_Benchmark, *const State),
    pub SetUp_2: unsafe fn(*mut FastApiBenchmark_FastCallToEmptyCallback_Benchmark, *mut State),
    pub TearDown_2: unsafe fn(*mut FastApiBenchmark_FastCallToEmptyCallback_Benchmark, *mut State),
    pub BenchmarkCase: unsafe fn(*mut FastApiBenchmark_FastCallToEmptyCallback_Benchmark, *mut State),
}

pub static FastApiBenchmark_FastCallToEmptyCallback_Benchmark_VTABLE: rt::Const<(
    rt::VTable<FastApiBenchmark_FastCallToEmptyCallback_Benchmark_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FastApiBenchmark_FastCallToEmptyCallback_Benchmark_vtable {
        destroy: FastApiBenchmark_FastCallToEmptyCallback_Benchmark::dtor,
        delete: |p0| unsafe {
            FastApiBenchmark_FastCallToEmptyCallback_Benchmark::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: |p0, p1| unsafe { Fixture::Run(p0 as *mut Fixture, p1) },
        SetUp: |p0, p1| unsafe { Fixture::benchmark_SetUp_State_ref_f0140(p0 as *mut Fixture, p1) },
        TearDown: |p0, p1| unsafe { Fixture::benchmark_TearDown_State_ref_170b5(p0 as *mut Fixture, p1) },
        SetUp_2: |p0, p1| unsafe { FastApiBenchmark::SetUp(p0 as *mut FastApiBenchmark, p1) },
        TearDown_2: |p0, p1| unsafe { FastApiBenchmark::TearDown(p0 as *mut FastApiBenchmark, p1) },
        BenchmarkCase: FastApiBenchmark_FastCallToEmptyCallback_Benchmark::BenchmarkCase,
    },
},));

impl FastApiBenchmark_FastCallToEmptyCallback_Benchmark {
    pub unsafe fn BenchmarkCase(this: *mut Self, st: *mut State) {
        let kScript: *const i8 = c"function invoke() { globalThis.fastApiCall(); }%PrepareFunctionForOptimization(invoke);invoke();%OptimizeFunctionOnNextCall(invoke);for (var i =0; i < 1_000_000; i++) invoke();".as_ptr();
        let _handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let context = FastApiBenchmark::v8_context(this as *mut FastApiBenchmark);
        let script = FastApiBenchmark::CompileBenchmarkScript(this as *mut FastApiBenchmark, kScript);
        let _benchmark_handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let mut begin_1 = State::begin(st);
        let end_1 = State::end(st);
        while begin_1.op_ne(&raw const end_1) {
            let mut result = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&raw const script),
                context,
            ));
            DoNotOptimize::<Local<Value>>(&raw mut result);
            State_StateIterator::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FastApiBenchmark::ctor(this as *mut FastApiBenchmark);
        *(this as *mut *const rt::Table) =
            &raw const FastApiBenchmark_FastCallToEmptyCallback_Benchmark_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                c"FastApiBenchmark/FastCallToEmptyCallback".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            Benchmark::SetName(this as *mut Benchmark, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FastApiBenchmark::dtor(this as *mut FastApiBenchmark); }
}

pub static benchmark_uniq_2FastApiBenchmark_FastCallToEmptyCallback_Benchmark: rt::Late<*const Benchmark> =
    rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_2FastApiBenchmark_FastCallToEmptyCallback_Benchmark() {
    *benchmark_uniq_2FastApiBenchmark_FastCallToEmptyCallback_Benchmark.start() = {
        RegisterBenchmarkInternal(unique_ptr_Benchmark::__Cr_new_T_192_5224d::<
            FastApiBenchmark_FastCallToEmptyCallback_Benchmark,
        >(&mut rt::scoped(make_unique_4f48()).0))
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiBenchmark_RegularCallToEmptyCallback_Benchmark {
    pub base: FastApiBenchmark,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiBenchmark_RegularCallToEmptyCallback_Benchmark_vtable {
    pub destroy: unsafe fn(*mut FastApiBenchmark_RegularCallToEmptyCallback_Benchmark),
    pub delete: unsafe fn(*mut FastApiBenchmark_RegularCallToEmptyCallback_Benchmark),
    pub Run: unsafe fn(*mut FastApiBenchmark_RegularCallToEmptyCallback_Benchmark, *mut State),
    pub SetUp: unsafe fn(*mut FastApiBenchmark_RegularCallToEmptyCallback_Benchmark, *const State),
    pub TearDown: unsafe fn(*mut FastApiBenchmark_RegularCallToEmptyCallback_Benchmark, *const State),
    pub SetUp_2: unsafe fn(*mut FastApiBenchmark_RegularCallToEmptyCallback_Benchmark, *mut State),
    pub TearDown_2: unsafe fn(*mut FastApiBenchmark_RegularCallToEmptyCallback_Benchmark, *mut State),
    pub BenchmarkCase: unsafe fn(*mut FastApiBenchmark_RegularCallToEmptyCallback_Benchmark, *mut State),
}

pub static FastApiBenchmark_RegularCallToEmptyCallback_Benchmark_VTABLE: rt::Const<(
    rt::VTable<FastApiBenchmark_RegularCallToEmptyCallback_Benchmark_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FastApiBenchmark_RegularCallToEmptyCallback_Benchmark_vtable {
        destroy: FastApiBenchmark_RegularCallToEmptyCallback_Benchmark::dtor,
        delete: |p0| unsafe {
            FastApiBenchmark_RegularCallToEmptyCallback_Benchmark::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: |p0, p1| unsafe { Fixture::Run(p0 as *mut Fixture, p1) },
        SetUp: |p0, p1| unsafe { Fixture::benchmark_SetUp_State_ref_f0140(p0 as *mut Fixture, p1) },
        TearDown: |p0, p1| unsafe { Fixture::benchmark_TearDown_State_ref_170b5(p0 as *mut Fixture, p1) },
        SetUp_2: |p0, p1| unsafe { FastApiBenchmark::SetUp(p0 as *mut FastApiBenchmark, p1) },
        TearDown_2: |p0, p1| unsafe { FastApiBenchmark::TearDown(p0 as *mut FastApiBenchmark, p1) },
        BenchmarkCase: FastApiBenchmark_RegularCallToEmptyCallback_Benchmark::BenchmarkCase,
    },
},));

impl FastApiBenchmark_RegularCallToEmptyCallback_Benchmark {
    pub unsafe fn BenchmarkCase(this: *mut Self, st: *mut State) {
        let kScript: *const i8 = c"function invoke() { globalThis.regularApiCall(); }%PrepareFunctionForOptimization(invoke);invoke();%OptimizeFunctionOnNextCall(invoke);for (var i =0; i < 1_000_000; i++) invoke();".as_ptr();
        let _handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let context = FastApiBenchmark::v8_context(this as *mut FastApiBenchmark);
        let script = FastApiBenchmark::CompileBenchmarkScript(this as *mut FastApiBenchmark, kScript);
        let _benchmark_handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let mut begin_1 = State::begin(st);
        let end_1 = State::end(st);
        while begin_1.op_ne(&raw const end_1) {
            let mut result = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&raw const script),
                context,
            ));
            DoNotOptimize::<Local<Value>>(&raw mut result);
            State_StateIterator::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FastApiBenchmark::ctor(this as *mut FastApiBenchmark);
        *(this as *mut *const rt::Table) =
            &raw const FastApiBenchmark_RegularCallToEmptyCallback_Benchmark_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                c"FastApiBenchmark/RegularCallToEmptyCallback".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            Benchmark::SetName(this as *mut Benchmark, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FastApiBenchmark::dtor(this as *mut FastApiBenchmark); }
}

pub static benchmark_uniq_3FastApiBenchmark_RegularCallToEmptyCallback_Benchmark: rt::Late<*const Benchmark> =
    rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_3FastApiBenchmark_RegularCallToEmptyCallback_Benchmark() {
    *benchmark_uniq_3FastApiBenchmark_RegularCallToEmptyCallback_Benchmark.start() = {
        RegisterBenchmarkInternal(unique_ptr_Benchmark::__Cr_new_T_192_5224d::<
            FastApiBenchmark_RegularCallToEmptyCallback_Benchmark,
        >(&mut rt::scoped(make_unique_5121()).0))
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiBenchmark_FastOneByteString_Benchmark {
    pub base: FastApiBenchmark,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiBenchmark_FastOneByteString_Benchmark_vtable {
    pub destroy: unsafe fn(*mut FastApiBenchmark_FastOneByteString_Benchmark),
    pub delete: unsafe fn(*mut FastApiBenchmark_FastOneByteString_Benchmark),
    pub Run: unsafe fn(*mut FastApiBenchmark_FastOneByteString_Benchmark, *mut State),
    pub SetUp: unsafe fn(*mut FastApiBenchmark_FastOneByteString_Benchmark, *const State),
    pub TearDown: unsafe fn(*mut FastApiBenchmark_FastOneByteString_Benchmark, *const State),
    pub SetUp_2: unsafe fn(*mut FastApiBenchmark_FastOneByteString_Benchmark, *mut State),
    pub TearDown_2: unsafe fn(*mut FastApiBenchmark_FastOneByteString_Benchmark, *mut State),
    pub BenchmarkCase: unsafe fn(*mut FastApiBenchmark_FastOneByteString_Benchmark, *mut State),
}

pub static FastApiBenchmark_FastOneByteString_Benchmark_VTABLE: rt::Const<(
    rt::VTable<FastApiBenchmark_FastOneByteString_Benchmark_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FastApiBenchmark_FastOneByteString_Benchmark_vtable {
        destroy: FastApiBenchmark_FastOneByteString_Benchmark::dtor,
        delete: |p0| unsafe {
            FastApiBenchmark_FastOneByteString_Benchmark::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: |p0, p1| unsafe { Fixture::Run(p0 as *mut Fixture, p1) },
        SetUp: |p0, p1| unsafe { Fixture::benchmark_SetUp_State_ref_f0140(p0 as *mut Fixture, p1) },
        TearDown: |p0, p1| unsafe { Fixture::benchmark_TearDown_State_ref_170b5(p0 as *mut Fixture, p1) },
        SetUp_2: |p0, p1| unsafe { FastApiBenchmark::SetUp(p0 as *mut FastApiBenchmark, p1) },
        TearDown_2: |p0, p1| unsafe { FastApiBenchmark::TearDown(p0 as *mut FastApiBenchmark, p1) },
        BenchmarkCase: FastApiBenchmark_FastOneByteString_Benchmark::BenchmarkCase,
    },
},));

impl FastApiBenchmark_FastOneByteString_Benchmark {
    pub unsafe fn BenchmarkCase(this: *mut Self, st: *mut State) {
        let kScript: *const i8 = c"function invoke() { globalThis.fastOneByteString('Hello World'); }%PrepareFunctionForOptimization(invoke);invoke();%OptimizeFunctionOnNextCall(invoke);for (var i =0; i < 1_000_000; i++) invoke();".as_ptr();
        let _handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let context = FastApiBenchmark::v8_context(this as *mut FastApiBenchmark);
        let script = FastApiBenchmark::CompileBenchmarkScript(this as *mut FastApiBenchmark, kScript);
        let _benchmark_handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let mut begin_1 = State::begin(st);
        let end_1 = State::end(st);
        while begin_1.op_ne(&raw const end_1) {
            let mut result = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&raw const script),
                context,
            ));
            DoNotOptimize::<Local<Value>>(&raw mut result);
            State_StateIterator::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FastApiBenchmark::ctor(this as *mut FastApiBenchmark);
        *(this as *mut *const rt::Table) =
            &raw const FastApiBenchmark_FastOneByteString_Benchmark_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                c"FastApiBenchmark/FastOneByteString".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            Benchmark::SetName(this as *mut Benchmark, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FastApiBenchmark::dtor(this as *mut FastApiBenchmark); }
}

pub static benchmark_uniq_4FastApiBenchmark_FastOneByteString_Benchmark: rt::Late<*const Benchmark> =
    rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_4FastApiBenchmark_FastOneByteString_Benchmark() {
    *benchmark_uniq_4FastApiBenchmark_FastOneByteString_Benchmark.start() = {
        RegisterBenchmarkInternal(unique_ptr_Benchmark::__Cr_new_T_192_5224d::<
            FastApiBenchmark_FastOneByteString_Benchmark,
        >(&mut rt::scoped(make_unique_49cc()).0))
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiBenchmark_FastStringValueView_Benchmark {
    pub base: FastApiBenchmark,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiBenchmark_FastStringValueView_Benchmark_vtable {
    pub destroy: unsafe fn(*mut FastApiBenchmark_FastStringValueView_Benchmark),
    pub delete: unsafe fn(*mut FastApiBenchmark_FastStringValueView_Benchmark),
    pub Run: unsafe fn(*mut FastApiBenchmark_FastStringValueView_Benchmark, *mut State),
    pub SetUp: unsafe fn(*mut FastApiBenchmark_FastStringValueView_Benchmark, *const State),
    pub TearDown: unsafe fn(*mut FastApiBenchmark_FastStringValueView_Benchmark, *const State),
    pub SetUp_2: unsafe fn(*mut FastApiBenchmark_FastStringValueView_Benchmark, *mut State),
    pub TearDown_2: unsafe fn(*mut FastApiBenchmark_FastStringValueView_Benchmark, *mut State),
    pub BenchmarkCase: unsafe fn(*mut FastApiBenchmark_FastStringValueView_Benchmark, *mut State),
}

pub static FastApiBenchmark_FastStringValueView_Benchmark_VTABLE: rt::Const<(
    rt::VTable<FastApiBenchmark_FastStringValueView_Benchmark_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FastApiBenchmark_FastStringValueView_Benchmark_vtable {
        destroy: FastApiBenchmark_FastStringValueView_Benchmark::dtor,
        delete: |p0| unsafe {
            FastApiBenchmark_FastStringValueView_Benchmark::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: |p0, p1| unsafe { Fixture::Run(p0 as *mut Fixture, p1) },
        SetUp: |p0, p1| unsafe { Fixture::benchmark_SetUp_State_ref_f0140(p0 as *mut Fixture, p1) },
        TearDown: |p0, p1| unsafe { Fixture::benchmark_TearDown_State_ref_170b5(p0 as *mut Fixture, p1) },
        SetUp_2: |p0, p1| unsafe { FastApiBenchmark::SetUp(p0 as *mut FastApiBenchmark, p1) },
        TearDown_2: |p0, p1| unsafe { FastApiBenchmark::TearDown(p0 as *mut FastApiBenchmark, p1) },
        BenchmarkCase: FastApiBenchmark_FastStringValueView_Benchmark::BenchmarkCase,
    },
},));

impl FastApiBenchmark_FastStringValueView_Benchmark {
    pub unsafe fn BenchmarkCase(this: *mut Self, st: *mut State) {
        let kScript: *const i8 = c"function invoke() { globalThis.fastStringValueView('Hello World'); }%PrepareFunctionForOptimization(invoke);invoke();%OptimizeFunctionOnNextCall(invoke);for (var i =0; i < 1_000_000; i++) invoke();".as_ptr();
        let _handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let context = FastApiBenchmark::v8_context(this as *mut FastApiBenchmark);
        let script = FastApiBenchmark::CompileBenchmarkScript(this as *mut FastApiBenchmark, kScript);
        let _benchmark_handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let mut begin_1 = State::begin(st);
        let end_1 = State::end(st);
        while begin_1.op_ne(&raw const end_1) {
            let mut result = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&raw const script),
                context,
            ));
            DoNotOptimize::<Local<Value>>(&raw mut result);
            State_StateIterator::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FastApiBenchmark::ctor(this as *mut FastApiBenchmark);
        *(this as *mut *const rt::Table) =
            &raw const FastApiBenchmark_FastStringValueView_Benchmark_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                c"FastApiBenchmark/FastStringValueView".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            Benchmark::SetName(this as *mut Benchmark, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FastApiBenchmark::dtor(this as *mut FastApiBenchmark); }
}

pub static benchmark_uniq_5FastApiBenchmark_FastStringValueView_Benchmark: rt::Late<*const Benchmark> =
    rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_5FastApiBenchmark_FastStringValueView_Benchmark() {
    *benchmark_uniq_5FastApiBenchmark_FastStringValueView_Benchmark.start() = {
        RegisterBenchmarkInternal(unique_ptr_Benchmark::__Cr_new_T_192_5224d::<
            FastApiBenchmark_FastStringValueView_Benchmark,
        >(&mut rt::scoped(make_unique_001e()).0))
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiBenchmark_RegularString_Benchmark {
    pub base: FastApiBenchmark,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiBenchmark_RegularString_Benchmark_vtable {
    pub destroy: unsafe fn(*mut FastApiBenchmark_RegularString_Benchmark),
    pub delete: unsafe fn(*mut FastApiBenchmark_RegularString_Benchmark),
    pub Run: unsafe fn(*mut FastApiBenchmark_RegularString_Benchmark, *mut State),
    pub SetUp: unsafe fn(*mut FastApiBenchmark_RegularString_Benchmark, *const State),
    pub TearDown: unsafe fn(*mut FastApiBenchmark_RegularString_Benchmark, *const State),
    pub SetUp_2: unsafe fn(*mut FastApiBenchmark_RegularString_Benchmark, *mut State),
    pub TearDown_2: unsafe fn(*mut FastApiBenchmark_RegularString_Benchmark, *mut State),
    pub BenchmarkCase: unsafe fn(*mut FastApiBenchmark_RegularString_Benchmark, *mut State),
}

pub static FastApiBenchmark_RegularString_Benchmark_VTABLE: rt::Const<(
    rt::VTable<FastApiBenchmark_RegularString_Benchmark_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FastApiBenchmark_RegularString_Benchmark_vtable {
        destroy: FastApiBenchmark_RegularString_Benchmark::dtor,
        delete: |p0| unsafe {
            FastApiBenchmark_RegularString_Benchmark::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: |p0, p1| unsafe { Fixture::Run(p0 as *mut Fixture, p1) },
        SetUp: |p0, p1| unsafe { Fixture::benchmark_SetUp_State_ref_f0140(p0 as *mut Fixture, p1) },
        TearDown: |p0, p1| unsafe { Fixture::benchmark_TearDown_State_ref_170b5(p0 as *mut Fixture, p1) },
        SetUp_2: |p0, p1| unsafe { FastApiBenchmark::SetUp(p0 as *mut FastApiBenchmark, p1) },
        TearDown_2: |p0, p1| unsafe { FastApiBenchmark::TearDown(p0 as *mut FastApiBenchmark, p1) },
        BenchmarkCase: FastApiBenchmark_RegularString_Benchmark::BenchmarkCase,
    },
},));

impl FastApiBenchmark_RegularString_Benchmark {
    pub unsafe fn BenchmarkCase(this: *mut Self, st: *mut State) {
        let kScript: *const i8 = c"function invoke() { globalThis.regularString('Hello World'); }%PrepareFunctionForOptimization(invoke);invoke();%OptimizeFunctionOnNextCall(invoke);for (var i =0; i < 1_000_000; i++) invoke();".as_ptr();
        let _handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let context = FastApiBenchmark::v8_context(this as *mut FastApiBenchmark);
        let script = FastApiBenchmark::CompileBenchmarkScript(this as *mut FastApiBenchmark, kScript);
        let _benchmark_handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let mut begin_1 = State::begin(st);
        let end_1 = State::end(st);
        while begin_1.op_ne(&raw const end_1) {
            let mut result = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&raw const script),
                context,
            ));
            DoNotOptimize::<Local<Value>>(&raw mut result);
            State_StateIterator::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FastApiBenchmark::ctor(this as *mut FastApiBenchmark);
        *(this as *mut *const rt::Table) =
            &raw const FastApiBenchmark_RegularString_Benchmark_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"FastApiBenchmark/RegularString".as_ptr(), rt::zeroed!(allocator<i8>));
            Benchmark::SetName(this as *mut Benchmark, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FastApiBenchmark::dtor(this as *mut FastApiBenchmark); }
}

pub static benchmark_uniq_6FastApiBenchmark_RegularString_Benchmark: rt::Late<*const Benchmark> = rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_6FastApiBenchmark_RegularString_Benchmark() {
    *benchmark_uniq_6FastApiBenchmark_RegularString_Benchmark.start() =
        {
            RegisterBenchmarkInternal(unique_ptr_Benchmark::__Cr_new_T_192_5224d::<
                FastApiBenchmark_RegularString_Benchmark,
            >(&mut rt::scoped(make_unique_276c()).0))
        };
}
