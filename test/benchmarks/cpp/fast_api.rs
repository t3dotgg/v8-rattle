// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/benchmarks/cpp/fast-api.cc

use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::{
    CFunction, CFunctionBuilderWithFunctionFastApiCallbackOptionsFastOneByteString,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsValueU32,
    CFunctionBuilderWithFunctionVoidFastApiCallbackOptionsValue, FastApiCallbackOptions, FastOneByteString,
    Int64Representation,
};
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{EscapableHandleScope, HandleScope, Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{NONE, SideEffectType};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{NewStringType, String, ValueView};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate, Signature, Template};
use crate::include::v8_value::Value;
use crate::lib::memory::{Delete, allocator, default_delete, make_unique_2, unique_ptr};
use crate::lib::string::string;
use crate::src::base::lazy_instance::Construct;
use crate::test_::benchmarks::cpp::benchmark_utils::BenchmarkWithIsolate;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::{Benchmark, Fixture};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::{State, StateIterator};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::utils::do_not_optimize;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_register::register_benchmark_internal;

pub unsafe fn v8_str(x: *const i8) -> Local<String> {
    MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
        Isolate::get_current(),
        x,
        NewStringType::Normal,
        -1,
    ))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiBenchmark {
    pub base: BenchmarkWithIsolate,
    pub context: Global<Context>,
}

impl FastApiBenchmark {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BenchmarkWithIsolate::construct(this as *mut BenchmarkWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(FAST_API_BENCHMARK_VTABLE);
        (*this).context = Global::<Context>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(FAST_API_BENCHMARK_VTABLE);
        Global::<Context>::destroy(&raw mut (*this).context);
        BenchmarkWithIsolate::destroy(this as *mut BenchmarkWithIsolate);
    }

    #[inline]
    pub unsafe fn regular_callback(info: *const FunctionCallbackInfo<Value>) {}

    #[inline]
    pub unsafe fn fast_callback(receiver: Local<Value>, options: *mut FastApiCallbackOptions) {}

    pub unsafe fn fast_callback_plain(p0: usize, p1: *mut FastApiCallbackOptions) {
        Self::fast_callback(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn fast_string_value_view(
        receiver: Local<Value>,
        value: Local<Value>,
        options: FastApiCallbackOptions,
    ) -> u32 {
        let str_ = value.as_string();
        rt::object!(view = ValueView::construct(options.isolate, str_));
        ValueView::length(view)
    }

    pub unsafe fn fast_string_value_view_plain(p0: usize, p1: usize, p2: *mut FastApiCallbackOptions) -> u32 {
        Self::fast_string_value_view(rt::same_bytes(p0), rt::same_bytes(p1), *p2)
    }

    #[inline]
    pub unsafe fn fast_one_byte_string(
        receiver: Local<Value>,
        str_: FastOneByteString,
        options: *mut FastApiCallbackOptions,
    ) -> u32 {
        str_.length
    }

    pub unsafe fn fast_one_byte_string_plain(
        p0: usize,
        p1: *const FastOneByteString,
        p2: *mut FastApiCallbackOptions,
    ) -> u32 {
        Self::fast_one_byte_string(rt::same_bytes(p0), *p1, p2)
    }

    #[inline]
    pub unsafe fn regular_string(info: *const FunctionCallbackInfo<Value>) {
        let str_ = FunctionCallbackInfo::<Value>::index(info, 0).as_string();
        rt::object!(view = ValueView::construct(FunctionCallbackInfo::<Value>::get_isolate(info), str_));
        ReturnValue::<Value>::set_u32(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            ValueView::length(view),
        );
    }

    #[inline]
    pub unsafe fn set_up(this: *mut Self, state: *mut State) {
        let isolate = BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let proxy_template_function = FunctionTemplate::make(
            isolate,
            None,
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
        let object_template =
            FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const proxy_template_function));
        if FAST_CALLBACK_GUARD.begin() {
            *FAST_CALLBACK.p() = CFunction::make::<
                unsafe fn(usize, *mut FastApiCallbackOptions),
                CFunctionBuilderWithFunctionVoidFastApiCallbackOptionsValue,
            >(Some(Self::fast_callback_plain), Int64Representation::Number);
            FAST_CALLBACK_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
            isolate,
            c"fastApiCall".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::regular_callback),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                Local::<Signature>::new(),
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                FAST_CALLBACK.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
            isolate,
            c"regularApiCall".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::regular_callback),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        if SET_UP_FAST_CALLBACK_GUARD.begin() {
            *SET_UP_FAST_CALLBACK.p() =
                CFunction::make::<
                    unsafe fn(usize, *const FastOneByteString, *mut FastApiCallbackOptions) -> u32,
                    CFunctionBuilderWithFunctionFastApiCallbackOptionsFastOneByteString,
                >(Some(Self::fast_one_byte_string_plain), Int64Representation::Number);
            SET_UP_FAST_CALLBACK_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
            isolate,
            c"fastOneByteString".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::regular_string),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                Local::<Signature>::new(),
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                SET_UP_FAST_CALLBACK.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        if FAST_API_BENCHMARK_SET_UP_FAST_CALLBACK_GUARD.begin() {
            *FAST_API_BENCHMARK_SET_UP_FAST_CALLBACK.p() =
                CFunction::make::<
                    unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> u32,
                    CFunctionBuilderWithFunctionFastApiCallbackOptionsValueU32,
                >(Some(Self::fast_string_value_view_plain), Int64Representation::Number);
            FAST_API_BENCHMARK_SET_UP_FAST_CALLBACK_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
            isolate,
            c"fastStringValueView".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::regular_string),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                Local::<Signature>::new(),
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                FAST_API_BENCHMARK_SET_UP_FAST_CALLBACK.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
            isolate,
            c"regularString".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::regular_string),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(object_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        PersistentBase::<Context>::reset_with_isolate(&raw mut (*this).context.base, isolate, &raw const context);
        Context::enter(Local::<Context>::arrow(&raw const context));
    }
}

pub static FAST_CALLBACK: rt::Global<CFunction> = rt::Global::zeroed();

pub static FAST_CALLBACK_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static SET_UP_FAST_CALLBACK: rt::Global<CFunction> = rt::Global::zeroed();

pub static SET_UP_FAST_CALLBACK_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static FAST_API_BENCHMARK_SET_UP_FAST_CALLBACK: rt::Global<CFunction> = rt::Global::zeroed();

pub static FAST_API_BENCHMARK_SET_UP_FAST_CALLBACK_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl FastApiBenchmark {
    #[inline]
    pub unsafe fn tear_down(this: *mut Self, state: *mut State) {
        let isolate = BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = PersistentBase::<Context>::get(&raw const (*this).context.base, isolate);
        Context::exit(Local::<Context>::arrow(&raw const context));
        PersistentBase::<Context>::reset(&raw mut (*this).context.base);
    }

    #[inline]
    pub unsafe fn compile_benchmark_script(this: *mut Self, source: *const i8) -> Local<Script> {
        rt::object!(
            handle_scope =
                EscapableHandleScope::construct(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate))
        );
        let context = Self::v8_context(this);
        let v8_source = v8_str(source);
        let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
            context,
            v8_source,
            std::ptr::null_mut::<ScriptOrigin>(),
        ));
        EscapableHandleScope::escape::<Script>(handle_scope, script)
    }

    #[inline]
    pub unsafe fn v8_context(this: *mut Self) -> Local<Context> {
        PersistentBase::<Context>::get(
            &raw const (*this).context.base,
            BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiBenchmarkVtable {
    pub destroy: unsafe fn(*mut FastApiBenchmark),
    pub delete: unsafe fn(*mut FastApiBenchmark),
    pub run: unsafe fn(*mut FastApiBenchmark, *mut State),
    pub set_up: unsafe fn(*mut FastApiBenchmark, *const State),
    pub tear_down: unsafe fn(*mut FastApiBenchmark, *const State),
    pub set_up_2: unsafe fn(*mut FastApiBenchmark, *mut State),
    pub tear_down_2: unsafe fn(*mut FastApiBenchmark, *mut State),
    pub benchmark_case: unsafe fn(*mut FastApiBenchmark, *mut State),
}

pub static FAST_API_BENCHMARK_VTABLE: rt::Const<(rt::VTable<FastApiBenchmarkVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FastApiBenchmarkVtable {
        destroy: FastApiBenchmark::destroy,
        delete: |p0| unsafe {
            FastApiBenchmark::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: |p0, p1| unsafe { Fixture::run(p0 as *mut Fixture, p1) },
        set_up: |p0, p1| unsafe { Fixture::set_up(p0 as *mut Fixture, p1) },
        tear_down: |p0, p1| unsafe { Fixture::tear_down(p0 as *mut Fixture, p1) },
        set_up_2: FastApiBenchmark::set_up,
        tear_down_2: FastApiBenchmark::tear_down,
        benchmark_case: |p0, p1| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiBenchmarkFastCallToEmptyCallbackBenchmark {
    pub base: FastApiBenchmark,
}

impl FastApiBenchmarkFastCallToEmptyCallbackBenchmark {
    pub unsafe fn benchmark_case(this: *mut Self, st: *mut State) {
        let script: *const i8 = c"function invoke() { globalThis.fastApiCall(); }%PrepareFunctionForOptimization(invoke);invoke();%OptimizeFunctionOnNextCall(invoke);for (var i =0; i < 1_000_000; i++) invoke();".as_ptr();
        let _handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let context = FastApiBenchmark::v8_context(this as *mut FastApiBenchmark);
        let script_2 = FastApiBenchmark::compile_benchmark_script(this as *mut FastApiBenchmark, script);
        let _benchmark_handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let mut begin = State::begin(st);
        let end = State::end(st);
        while begin.ne(&raw const end) {
            let mut result = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&raw const script_2),
                context,
            ));
            do_not_optimize::<Local<Value>>(&raw mut result);
            StateIterator::inc(&raw mut begin);
        }
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const FastApiBenchmarkFastCallToEmptyCallbackBenchmarkVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FastApiBenchmark::destroy(this as *mut FastApiBenchmark); }
}

pub static BENCHMARK_UNIQ_2_FAST_API_BENCHMARK_FAST_CALL_TO_EMPTY_CALLBACK_BENCHMARK: rt::Late<*const Benchmark> =
    rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_2_fast_api_benchmark_fast_call_to_empty_callback_benchmark() {
    *BENCHMARK_UNIQ_2_FAST_API_BENCHMARK_FAST_CALL_TO_EMPTY_CALLBACK_BENCHMARK.start() = {
        register_benchmark_internal(unique_ptr::<Benchmark, default_delete<Benchmark>>::from_unique_ptr::<
            unique_ptr<
                FastApiBenchmarkFastCallToEmptyCallbackBenchmark,
                default_delete<FastApiBenchmarkFastCallToEmptyCallbackBenchmark>,
            >,
            FastApiBenchmarkFastCallToEmptyCallbackBenchmark,
        >(
            &mut rt::scoped(make_unique_2::<FastApiBenchmarkFastCallToEmptyCallbackBenchmark>()).0,
        ))
    };
}

rt::forward!(FastApiBenchmarkFastCallToEmptyCallbackBenchmark as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(FastApiBenchmarkFastCallToEmptyCallbackBenchmark as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl FastApiBenchmarkFastCallToEmptyCallbackBenchmark {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FastApiBenchmark::construct(this as *mut FastApiBenchmark);
        *(this as *mut *const rt::Table) = rt::table!(FAST_API_BENCHMARK_FAST_CALL_TO_EMPTY_CALLBACK_BENCHMARK_VTABLE);
        Benchmark::set_name(
            this as *mut Benchmark,
            &rt::scoped(string::with_s(
                c"FastApiBenchmark/FastCallToEmptyCallback".as_ptr(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiBenchmarkFastCallToEmptyCallbackBenchmarkVtable {
    pub destroy: unsafe fn(*mut FastApiBenchmarkFastCallToEmptyCallbackBenchmark),
    pub delete: unsafe fn(*mut FastApiBenchmarkFastCallToEmptyCallbackBenchmark),
    pub run: unsafe fn(*mut FastApiBenchmarkFastCallToEmptyCallbackBenchmark, *mut State),
    pub set_up: unsafe fn(*mut FastApiBenchmarkFastCallToEmptyCallbackBenchmark, *const State),
    pub tear_down: unsafe fn(*mut FastApiBenchmarkFastCallToEmptyCallbackBenchmark, *const State),
    pub set_up_2: unsafe fn(*mut FastApiBenchmarkFastCallToEmptyCallbackBenchmark, *mut State),
    pub tear_down_2: unsafe fn(*mut FastApiBenchmarkFastCallToEmptyCallbackBenchmark, *mut State),
    pub benchmark_case: unsafe fn(*mut FastApiBenchmarkFastCallToEmptyCallbackBenchmark, *mut State),
}

pub static FAST_API_BENCHMARK_FAST_CALL_TO_EMPTY_CALLBACK_BENCHMARK_VTABLE: rt::Const<(
    rt::VTable<FastApiBenchmarkFastCallToEmptyCallbackBenchmarkVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FastApiBenchmarkFastCallToEmptyCallbackBenchmarkVtable {
        destroy: FastApiBenchmarkFastCallToEmptyCallbackBenchmark::destroy,
        delete: |p0| unsafe {
            FastApiBenchmarkFastCallToEmptyCallbackBenchmark::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: |p0, p1| unsafe { Fixture::run(p0 as *mut Fixture, p1) },
        set_up: |p0, p1| unsafe { Fixture::set_up(p0 as *mut Fixture, p1) },
        tear_down: |p0, p1| unsafe { Fixture::tear_down(p0 as *mut Fixture, p1) },
        set_up_2: |p0, p1| unsafe { FastApiBenchmark::set_up(p0 as *mut FastApiBenchmark, p1) },
        tear_down_2: |p0, p1| unsafe { FastApiBenchmark::tear_down(p0 as *mut FastApiBenchmark, p1) },
        benchmark_case: FastApiBenchmarkFastCallToEmptyCallbackBenchmark::benchmark_case,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiBenchmarkRegularCallToEmptyCallbackBenchmark {
    pub base: FastApiBenchmark,
}

impl FastApiBenchmarkRegularCallToEmptyCallbackBenchmark {
    pub unsafe fn benchmark_case(this: *mut Self, st: *mut State) {
        let script: *const i8 = c"function invoke() { globalThis.regularApiCall(); }%PrepareFunctionForOptimization(invoke);invoke();%OptimizeFunctionOnNextCall(invoke);for (var i =0; i < 1_000_000; i++) invoke();".as_ptr();
        let _handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let context = FastApiBenchmark::v8_context(this as *mut FastApiBenchmark);
        let script_2 = FastApiBenchmark::compile_benchmark_script(this as *mut FastApiBenchmark, script);
        let _benchmark_handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let mut begin = State::begin(st);
        let end = State::end(st);
        while begin.ne(&raw const end) {
            let mut result = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&raw const script_2),
                context,
            ));
            do_not_optimize::<Local<Value>>(&raw mut result);
            StateIterator::inc(&raw mut begin);
        }
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const FastApiBenchmarkRegularCallToEmptyCallbackBenchmarkVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FastApiBenchmark::destroy(this as *mut FastApiBenchmark); }
}

pub static BENCHMARK_UNIQ_3_FAST_API_BENCHMARK_REGULAR_CALL_TO_EMPTY_CALLBACK_BENCHMARK: rt::Late<*const Benchmark> =
    rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_3_fast_api_benchmark_regular_call_to_empty_callback_benchmark() {
    *BENCHMARK_UNIQ_3_FAST_API_BENCHMARK_REGULAR_CALL_TO_EMPTY_CALLBACK_BENCHMARK.start() = {
        register_benchmark_internal(unique_ptr::<Benchmark, default_delete<Benchmark>>::from_unique_ptr::<
            unique_ptr<
                FastApiBenchmarkRegularCallToEmptyCallbackBenchmark,
                default_delete<FastApiBenchmarkRegularCallToEmptyCallbackBenchmark>,
            >,
            FastApiBenchmarkRegularCallToEmptyCallbackBenchmark,
        >(
            &mut rt::scoped(make_unique_2::<FastApiBenchmarkRegularCallToEmptyCallbackBenchmark>()).0,
        ))
    };
}

rt::forward!(FastApiBenchmarkRegularCallToEmptyCallbackBenchmark as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(FastApiBenchmarkRegularCallToEmptyCallbackBenchmark as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl FastApiBenchmarkRegularCallToEmptyCallbackBenchmark {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FastApiBenchmark::construct(this as *mut FastApiBenchmark);
        *(this as *mut *const rt::Table) =
            rt::table!(FAST_API_BENCHMARK_REGULAR_CALL_TO_EMPTY_CALLBACK_BENCHMARK_VTABLE);
        Benchmark::set_name(
            this as *mut Benchmark,
            &rt::scoped(string::with_s(
                c"FastApiBenchmark/RegularCallToEmptyCallback".as_ptr(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiBenchmarkRegularCallToEmptyCallbackBenchmarkVtable {
    pub destroy: unsafe fn(*mut FastApiBenchmarkRegularCallToEmptyCallbackBenchmark),
    pub delete: unsafe fn(*mut FastApiBenchmarkRegularCallToEmptyCallbackBenchmark),
    pub run: unsafe fn(*mut FastApiBenchmarkRegularCallToEmptyCallbackBenchmark, *mut State),
    pub set_up: unsafe fn(*mut FastApiBenchmarkRegularCallToEmptyCallbackBenchmark, *const State),
    pub tear_down: unsafe fn(*mut FastApiBenchmarkRegularCallToEmptyCallbackBenchmark, *const State),
    pub set_up_2: unsafe fn(*mut FastApiBenchmarkRegularCallToEmptyCallbackBenchmark, *mut State),
    pub tear_down_2: unsafe fn(*mut FastApiBenchmarkRegularCallToEmptyCallbackBenchmark, *mut State),
    pub benchmark_case: unsafe fn(*mut FastApiBenchmarkRegularCallToEmptyCallbackBenchmark, *mut State),
}

pub static FAST_API_BENCHMARK_REGULAR_CALL_TO_EMPTY_CALLBACK_BENCHMARK_VTABLE: rt::Const<(
    rt::VTable<FastApiBenchmarkRegularCallToEmptyCallbackBenchmarkVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FastApiBenchmarkRegularCallToEmptyCallbackBenchmarkVtable {
        destroy: FastApiBenchmarkRegularCallToEmptyCallbackBenchmark::destroy,
        delete: |p0| unsafe {
            FastApiBenchmarkRegularCallToEmptyCallbackBenchmark::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: |p0, p1| unsafe { Fixture::run(p0 as *mut Fixture, p1) },
        set_up: |p0, p1| unsafe { Fixture::set_up(p0 as *mut Fixture, p1) },
        tear_down: |p0, p1| unsafe { Fixture::tear_down(p0 as *mut Fixture, p1) },
        set_up_2: |p0, p1| unsafe { FastApiBenchmark::set_up(p0 as *mut FastApiBenchmark, p1) },
        tear_down_2: |p0, p1| unsafe { FastApiBenchmark::tear_down(p0 as *mut FastApiBenchmark, p1) },
        benchmark_case: FastApiBenchmarkRegularCallToEmptyCallbackBenchmark::benchmark_case,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiBenchmarkFastOneByteStringBenchmark {
    pub base: FastApiBenchmark,
}

impl FastApiBenchmarkFastOneByteStringBenchmark {
    pub unsafe fn benchmark_case(this: *mut Self, st: *mut State) {
        let script: *const i8 = c"function invoke() { globalThis.fastOneByteString('Hello World'); }%PrepareFunctionForOptimization(invoke);invoke();%OptimizeFunctionOnNextCall(invoke);for (var i =0; i < 1_000_000; i++) invoke();".as_ptr();
        let _handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let context = FastApiBenchmark::v8_context(this as *mut FastApiBenchmark);
        let script_2 = FastApiBenchmark::compile_benchmark_script(this as *mut FastApiBenchmark, script);
        let _benchmark_handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let mut begin = State::begin(st);
        let end = State::end(st);
        while begin.ne(&raw const end) {
            let mut result = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&raw const script_2),
                context,
            ));
            do_not_optimize::<Local<Value>>(&raw mut result);
            StateIterator::inc(&raw mut begin);
        }
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const FastApiBenchmarkFastOneByteStringBenchmarkVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FastApiBenchmark::destroy(this as *mut FastApiBenchmark); }
}

pub static BENCHMARK_UNIQ_4_FAST_API_BENCHMARK_FAST_ONE_BYTE_STRING_BENCHMARK: rt::Late<*const Benchmark> =
    rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_4_fast_api_benchmark_fast_one_byte_string_benchmark() {
    *BENCHMARK_UNIQ_4_FAST_API_BENCHMARK_FAST_ONE_BYTE_STRING_BENCHMARK.start() = {
        register_benchmark_internal(unique_ptr::<Benchmark, default_delete<Benchmark>>::from_unique_ptr::<
            unique_ptr<
                FastApiBenchmarkFastOneByteStringBenchmark,
                default_delete<FastApiBenchmarkFastOneByteStringBenchmark>,
            >,
            FastApiBenchmarkFastOneByteStringBenchmark,
        >(
            &mut rt::scoped(make_unique_2::<FastApiBenchmarkFastOneByteStringBenchmark>()).0
        ))
    };
}

rt::forward!(FastApiBenchmarkFastOneByteStringBenchmark as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(FastApiBenchmarkFastOneByteStringBenchmark as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl FastApiBenchmarkFastOneByteStringBenchmark {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FastApiBenchmark::construct(this as *mut FastApiBenchmark);
        *(this as *mut *const rt::Table) = rt::table!(FAST_API_BENCHMARK_FAST_ONE_BYTE_STRING_BENCHMARK_VTABLE);
        Benchmark::set_name(
            this as *mut Benchmark,
            &rt::scoped(string::with_s(c"FastApiBenchmark/FastOneByteString".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiBenchmarkFastOneByteStringBenchmarkVtable {
    pub destroy: unsafe fn(*mut FastApiBenchmarkFastOneByteStringBenchmark),
    pub delete: unsafe fn(*mut FastApiBenchmarkFastOneByteStringBenchmark),
    pub run: unsafe fn(*mut FastApiBenchmarkFastOneByteStringBenchmark, *mut State),
    pub set_up: unsafe fn(*mut FastApiBenchmarkFastOneByteStringBenchmark, *const State),
    pub tear_down: unsafe fn(*mut FastApiBenchmarkFastOneByteStringBenchmark, *const State),
    pub set_up_2: unsafe fn(*mut FastApiBenchmarkFastOneByteStringBenchmark, *mut State),
    pub tear_down_2: unsafe fn(*mut FastApiBenchmarkFastOneByteStringBenchmark, *mut State),
    pub benchmark_case: unsafe fn(*mut FastApiBenchmarkFastOneByteStringBenchmark, *mut State),
}

pub static FAST_API_BENCHMARK_FAST_ONE_BYTE_STRING_BENCHMARK_VTABLE: rt::Const<(
    rt::VTable<FastApiBenchmarkFastOneByteStringBenchmarkVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FastApiBenchmarkFastOneByteStringBenchmarkVtable {
        destroy: FastApiBenchmarkFastOneByteStringBenchmark::destroy,
        delete: |p0| unsafe {
            FastApiBenchmarkFastOneByteStringBenchmark::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: |p0, p1| unsafe { Fixture::run(p0 as *mut Fixture, p1) },
        set_up: |p0, p1| unsafe { Fixture::set_up(p0 as *mut Fixture, p1) },
        tear_down: |p0, p1| unsafe { Fixture::tear_down(p0 as *mut Fixture, p1) },
        set_up_2: |p0, p1| unsafe { FastApiBenchmark::set_up(p0 as *mut FastApiBenchmark, p1) },
        tear_down_2: |p0, p1| unsafe { FastApiBenchmark::tear_down(p0 as *mut FastApiBenchmark, p1) },
        benchmark_case: FastApiBenchmarkFastOneByteStringBenchmark::benchmark_case,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiBenchmarkFastStringValueViewBenchmark {
    pub base: FastApiBenchmark,
}

impl FastApiBenchmarkFastStringValueViewBenchmark {
    pub unsafe fn benchmark_case(this: *mut Self, st: *mut State) {
        let script: *const i8 = c"function invoke() { globalThis.fastStringValueView('Hello World'); }%PrepareFunctionForOptimization(invoke);invoke();%OptimizeFunctionOnNextCall(invoke);for (var i =0; i < 1_000_000; i++) invoke();".as_ptr();
        let _handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let context = FastApiBenchmark::v8_context(this as *mut FastApiBenchmark);
        let script_2 = FastApiBenchmark::compile_benchmark_script(this as *mut FastApiBenchmark, script);
        let _benchmark_handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let mut begin = State::begin(st);
        let end = State::end(st);
        while begin.ne(&raw const end) {
            let mut result = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&raw const script_2),
                context,
            ));
            do_not_optimize::<Local<Value>>(&raw mut result);
            StateIterator::inc(&raw mut begin);
        }
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const FastApiBenchmarkFastStringValueViewBenchmarkVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FastApiBenchmark::destroy(this as *mut FastApiBenchmark); }
}

pub static BENCHMARK_UNIQ_5_FAST_API_BENCHMARK_FAST_STRING_VALUE_VIEW_BENCHMARK: rt::Late<*const Benchmark> =
    rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_5_fast_api_benchmark_fast_string_value_view_benchmark() {
    *BENCHMARK_UNIQ_5_FAST_API_BENCHMARK_FAST_STRING_VALUE_VIEW_BENCHMARK.start() = {
        register_benchmark_internal(unique_ptr::<Benchmark, default_delete<Benchmark>>::from_unique_ptr::<
            unique_ptr<
                FastApiBenchmarkFastStringValueViewBenchmark,
                default_delete<FastApiBenchmarkFastStringValueViewBenchmark>,
            >,
            FastApiBenchmarkFastStringValueViewBenchmark,
        >(
            &mut rt::scoped(make_unique_2::<FastApiBenchmarkFastStringValueViewBenchmark>()).0,
        ))
    };
}

rt::forward!(FastApiBenchmarkFastStringValueViewBenchmark as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(FastApiBenchmarkFastStringValueViewBenchmark as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl FastApiBenchmarkFastStringValueViewBenchmark {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FastApiBenchmark::construct(this as *mut FastApiBenchmark);
        *(this as *mut *const rt::Table) = rt::table!(FAST_API_BENCHMARK_FAST_STRING_VALUE_VIEW_BENCHMARK_VTABLE);
        Benchmark::set_name(
            this as *mut Benchmark,
            &rt::scoped(string::with_s(c"FastApiBenchmark/FastStringValueView".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiBenchmarkFastStringValueViewBenchmarkVtable {
    pub destroy: unsafe fn(*mut FastApiBenchmarkFastStringValueViewBenchmark),
    pub delete: unsafe fn(*mut FastApiBenchmarkFastStringValueViewBenchmark),
    pub run: unsafe fn(*mut FastApiBenchmarkFastStringValueViewBenchmark, *mut State),
    pub set_up: unsafe fn(*mut FastApiBenchmarkFastStringValueViewBenchmark, *const State),
    pub tear_down: unsafe fn(*mut FastApiBenchmarkFastStringValueViewBenchmark, *const State),
    pub set_up_2: unsafe fn(*mut FastApiBenchmarkFastStringValueViewBenchmark, *mut State),
    pub tear_down_2: unsafe fn(*mut FastApiBenchmarkFastStringValueViewBenchmark, *mut State),
    pub benchmark_case: unsafe fn(*mut FastApiBenchmarkFastStringValueViewBenchmark, *mut State),
}

pub static FAST_API_BENCHMARK_FAST_STRING_VALUE_VIEW_BENCHMARK_VTABLE: rt::Const<(
    rt::VTable<FastApiBenchmarkFastStringValueViewBenchmarkVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FastApiBenchmarkFastStringValueViewBenchmarkVtable {
        destroy: FastApiBenchmarkFastStringValueViewBenchmark::destroy,
        delete: |p0| unsafe {
            FastApiBenchmarkFastStringValueViewBenchmark::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: |p0, p1| unsafe { Fixture::run(p0 as *mut Fixture, p1) },
        set_up: |p0, p1| unsafe { Fixture::set_up(p0 as *mut Fixture, p1) },
        tear_down: |p0, p1| unsafe { Fixture::tear_down(p0 as *mut Fixture, p1) },
        set_up_2: |p0, p1| unsafe { FastApiBenchmark::set_up(p0 as *mut FastApiBenchmark, p1) },
        tear_down_2: |p0, p1| unsafe { FastApiBenchmark::tear_down(p0 as *mut FastApiBenchmark, p1) },
        benchmark_case: FastApiBenchmarkFastStringValueViewBenchmark::benchmark_case,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiBenchmarkRegularStringBenchmark {
    pub base: FastApiBenchmark,
}

impl FastApiBenchmarkRegularStringBenchmark {
    pub unsafe fn benchmark_case(this: *mut Self, st: *mut State) {
        let script: *const i8 = c"function invoke() { globalThis.regularString('Hello World'); }%PrepareFunctionForOptimization(invoke);invoke();%OptimizeFunctionOnNextCall(invoke);for (var i =0; i < 1_000_000; i++) invoke();".as_ptr();
        let _handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let context = FastApiBenchmark::v8_context(this as *mut FastApiBenchmark);
        let script_2 = FastApiBenchmark::compile_benchmark_script(this as *mut FastApiBenchmark, script);
        let _benchmark_handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let mut begin = State::begin(st);
        let end = State::end(st);
        while begin.ne(&raw const end) {
            let mut result = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&raw const script_2),
                context,
            ));
            do_not_optimize::<Local<Value>>(&raw mut result);
            StateIterator::inc(&raw mut begin);
        }
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const FastApiBenchmarkRegularStringBenchmarkVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FastApiBenchmark::destroy(this as *mut FastApiBenchmark); }
}

pub static BENCHMARK_UNIQ_6_FAST_API_BENCHMARK_REGULAR_STRING_BENCHMARK: rt::Late<*const Benchmark> =
    rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_6_fast_api_benchmark_regular_string_benchmark() {
    *BENCHMARK_UNIQ_6_FAST_API_BENCHMARK_REGULAR_STRING_BENCHMARK.start() = {
        register_benchmark_internal(unique_ptr::<Benchmark, default_delete<Benchmark>>::from_unique_ptr::<
            unique_ptr<FastApiBenchmarkRegularStringBenchmark, default_delete<FastApiBenchmarkRegularStringBenchmark>>,
            FastApiBenchmarkRegularStringBenchmark,
        >(
            &mut rt::scoped(make_unique_2::<FastApiBenchmarkRegularStringBenchmark>()).0
        ))
    };
}

rt::forward!(FastApiBenchmarkRegularStringBenchmark as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(FastApiBenchmarkRegularStringBenchmark as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl FastApiBenchmarkRegularStringBenchmark {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FastApiBenchmark::construct(this as *mut FastApiBenchmark);
        *(this as *mut *const rt::Table) = rt::table!(FAST_API_BENCHMARK_REGULAR_STRING_BENCHMARK_VTABLE);
        Benchmark::set_name(
            this as *mut Benchmark,
            &rt::scoped(string::with_s(c"FastApiBenchmark/RegularString".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiBenchmarkRegularStringBenchmarkVtable {
    pub destroy: unsafe fn(*mut FastApiBenchmarkRegularStringBenchmark),
    pub delete: unsafe fn(*mut FastApiBenchmarkRegularStringBenchmark),
    pub run: unsafe fn(*mut FastApiBenchmarkRegularStringBenchmark, *mut State),
    pub set_up: unsafe fn(*mut FastApiBenchmarkRegularStringBenchmark, *const State),
    pub tear_down: unsafe fn(*mut FastApiBenchmarkRegularStringBenchmark, *const State),
    pub set_up_2: unsafe fn(*mut FastApiBenchmarkRegularStringBenchmark, *mut State),
    pub tear_down_2: unsafe fn(*mut FastApiBenchmarkRegularStringBenchmark, *mut State),
    pub benchmark_case: unsafe fn(*mut FastApiBenchmarkRegularStringBenchmark, *mut State),
}

pub static FAST_API_BENCHMARK_REGULAR_STRING_BENCHMARK_VTABLE: rt::Const<(
    rt::VTable<FastApiBenchmarkRegularStringBenchmarkVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FastApiBenchmarkRegularStringBenchmarkVtable {
        destroy: FastApiBenchmarkRegularStringBenchmark::destroy,
        delete: |p0| unsafe {
            FastApiBenchmarkRegularStringBenchmark::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: |p0, p1| unsafe { Fixture::run(p0 as *mut Fixture, p1) },
        set_up: |p0, p1| unsafe { Fixture::set_up(p0 as *mut Fixture, p1) },
        tear_down: |p0, p1| unsafe { Fixture::tear_down(p0 as *mut Fixture, p1) },
        set_up_2: |p0, p1| unsafe { FastApiBenchmark::set_up(p0 as *mut FastApiBenchmark, p1) },
        tear_down_2: |p0, p1| unsafe { FastApiBenchmark::tear_down(p0 as *mut FastApiBenchmark, p1) },
        benchmark_case: FastApiBenchmarkRegularStringBenchmark::benchmark_case,
    },
},));
