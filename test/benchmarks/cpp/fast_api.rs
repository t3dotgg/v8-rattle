// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/benchmarks/cpp/fast-api.cc

use std::ptr;
use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::{CFunction, FastApiCallbackOptions, FastOneByteString, Int64Representation};
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{EscapableHandleScope, HandleScope, Local, MaybeLocal};
use crate::include::v8_object::{NONE, SideEffectType};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_primitive::{NewStringType, String, ValueView};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate};
use crate::include::v8_value::Value;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::string::string;
use crate::test_::benchmarks::cpp::benchmark_utils::BenchmarkWithIsolate;
use crate::test_::benchmarks::cpp::copies::lib::memory::{
    make_unique_fast_api_benchmark_fast_call_to_empty_callback_benchmark,
    make_unique_fast_api_benchmark_fast_one_byte_string_benchmark,
    make_unique_fast_api_benchmark_fast_string_value_view_benchmark,
    make_unique_fast_api_benchmark_regular_call_to_empty_callback_benchmark,
    make_unique_fast_api_benchmark_regular_string_benchmark,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::{Benchmark, Fixture};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::State;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::utils::do_not_optimize;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_register::register_benchmark_internal;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn v8_str(x: Ptr<i8>) -> Local<String> {
    Ptr::to(&mut String::new_from_utf8(Isolate::get_current(), x, NewStringType::Normal, -1)).to_local_checked()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiBenchmark {
    pub base: BenchmarkWithIsolate,
    pub context: Global<Context>,
}

rt::derives!(FastApiBenchmark, base: BenchmarkWithIsolate);

impl FastApiBenchmark {
    #[inline]
    pub unsafe fn construct(&self) {
        BenchmarkWithIsolate::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(FAST_API_BENCHMARK_VTABLE));
        self.m().context = Global::<Context>::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(FAST_API_BENCHMARK_VTABLE));
        self.context.destroy();
        BenchmarkWithIsolate::destroy(self);
    }

    #[inline]
    pub unsafe fn regular_callback(info: Ptr<FunctionCallbackInfo<Value>>) {}

    pub unsafe fn regular_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::regular_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn fast_callback(receiver: Local<Value>, options: Ptr<FastApiCallbackOptions>) {}

    pub unsafe fn fast_callback_plain(p0: usize, p1: *mut FastApiCallbackOptions) {
        Self::fast_callback(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn fast_string_value_view(
        receiver: Local<Value>,
        value: Local<Value>,
        options: FastApiCallbackOptions,
    ) -> u32 {
        let str_ = value.as_string();
        rt::object!(view = ValueView::construct(options.isolate, str_));
        view.length()
    }

    pub unsafe fn fast_string_value_view_plain(p0: usize, p1: usize, p2: *mut FastApiCallbackOptions) -> u32 {
        Self::fast_string_value_view(rt::same_bytes(p0), rt::same_bytes(p1), *p2)
    }

    #[inline]
    pub unsafe fn fast_one_byte_string(
        receiver: Local<Value>,
        str_: FastOneByteString,
        options: Ptr<FastApiCallbackOptions>,
    ) -> u32 {
        str_.length
    }

    pub unsafe fn fast_one_byte_string_plain(
        p0: usize,
        p1: *const FastOneByteString,
        p2: *mut FastApiCallbackOptions,
    ) -> u32 {
        Self::fast_one_byte_string(rt::same_bytes(p0), *p1, Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn regular_string(info: Ptr<FunctionCallbackInfo<Value>>) {
        let str_ = info.index(0).as_string();
        rt::object!(view = ValueView::construct(info.get_isolate(), str_));
        Ptr::to(&mut info.get_return_value()).set_u32(view.length());
    }

    pub unsafe fn regular_string_plain(p0: *const FunctionCallbackInfo<Value>) { Self::regular_string(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn set_up(&self, state: Ptr<State>) {
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let proxy_template_function = FunctionTemplate::make(
            isolate,
            None,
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
        let object_template = proxy_template_function.instance_template();
        if FAST_CALLBACK_GUARD.begin() {
            *FAST_CALLBACK.p().m() = CFunction::make::<
                unsafe fn(usize, *mut FastApiCallbackOptions),
                (),
                Value,
                Ptr<FastApiCallbackOptions>,
            >(Some(Self::fast_callback_plain), Int64Representation::Number);
            FAST_CALLBACK_GUARD.end();
        }
        object_template.set_isolate(
            isolate,
            c"fastApiCall".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::regular_callback_plain),
                Local::<Data>::from_local_value(Local::new()),
                Local::new(),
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
        object_template.set_isolate(
            isolate,
            c"regularApiCall".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::regular_callback_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        if SET_UP_FAST_CALLBACK_GUARD.begin() {
            *SET_UP_FAST_CALLBACK.p().m() =
                CFunction::make::<
                    unsafe fn(usize, *const FastOneByteString, *mut FastApiCallbackOptions) -> u32,
                    u32,
                    Value,
                    Ptr<FastOneByteString>,
                >(Some(Self::fast_one_byte_string_plain), Int64Representation::Number);
            SET_UP_FAST_CALLBACK_GUARD.end();
        }
        object_template.set_isolate(
            isolate,
            c"fastOneByteString".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::regular_string_plain),
                Local::<Data>::from_local_value(Local::new()),
                Local::new(),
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
            *FAST_API_BENCHMARK_SET_UP_FAST_CALLBACK.p().m() = CFunction::make::<
                unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> u32,
                u32,
                Value,
                Local<Value>,
            >(
                Some(Self::fast_string_value_view_plain),
                Int64Representation::Number,
            );
            FAST_API_BENCHMARK_SET_UP_FAST_CALLBACK_GUARD.end();
        }
        object_template.set_isolate(
            isolate,
            c"fastStringValueView".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::regular_string_plain),
                Local::<Data>::from_local_value(Local::new()),
                Local::new(),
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
        object_template.set_isolate(
            isolate,
            c"regularString".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(Self::regular_string_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::from_local(object_template),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        self.context.reset_with_isolate(isolate, context.p());
        context.enter();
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
    pub unsafe fn tear_down(&self, state: Ptr<State>) {
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = self.context.get(isolate);
        context.exit();
        self.context.reset();
    }

    #[inline]
    pub unsafe fn compile_benchmark_script(&self, source: Ptr<i8>) -> Local<Script> {
        rt::object!(handle_scope = EscapableHandleScope::construct(self.v8_isolate()));
        let context = self.v8_context();
        let v8_source = v8_str(source);
        let script = Ptr::to(&mut Script::compile(context, v8_source, Ptr::null())).to_local_checked();
        handle_scope.escape(script)
    }

    #[inline]
    pub unsafe fn v8_context(&self) -> Local<Context> { self.context.get(self.v8_isolate()) }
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
    type_info: ptr::null(),
    slots: FastApiBenchmarkVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).run(Ptr::new(p1)) },
        set_up: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).set_up(Ptr::new(p1)) },
        tear_down: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).tear_down(Ptr::new(p1)) },
        set_up_2: |p0, p1| unsafe { (*p0).set_up(Ptr::new(p1)) },
        tear_down_2: |p0, p1| unsafe { (*p0).tear_down(Ptr::new(p1)) },
        benchmark_case: |p0, p1| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiBenchmarkFastCallToEmptyCallbackBenchmark {
    pub base: FastApiBenchmark,
}

rt::derives!(FastApiBenchmarkFastCallToEmptyCallbackBenchmark, base: FastApiBenchmark);

impl FastApiBenchmarkFastCallToEmptyCallbackBenchmark {
    pub unsafe fn benchmark_case(&self, st: Ptr<State>) {
        let script = c"function invoke() { globalThis.fastApiCall(); }%PrepareFunctionForOptimization(invoke);invoke();%OptimizeFunctionOnNextCall(invoke);for (var i =0; i < 1_000_000; i++) invoke();".p();
        let _handle_scope = rt::scoped(HandleScope::new(self.v8_isolate()));
        let context = self.v8_context();
        let script_2 = self.compile_benchmark_script(script);
        let _benchmark_handle_scope = rt::scoped(HandleScope::new(self.v8_isolate()));
        let begin = st.begin();
        let end = st.end();
        while begin.ne(end.p()) {
            let mut result = Ptr::to(&mut script_2.run(context)).to_local_checked();
            do_not_optimize(result.p());
            begin.inc();
        }
    }

    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<FastApiBenchmarkFastCallToEmptyCallbackBenchmarkVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { FastApiBenchmark::destroy(self); }
}

pub static BENCHMARK_UNIQ_2_FAST_API_BENCHMARK_FAST_CALL_TO_EMPTY_CALLBACK_BENCHMARK: rt::Late<Ptr<Benchmark>> =
    rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_2_fast_api_benchmark_fast_call_to_empty_callback_benchmark() {
    *BENCHMARK_UNIQ_2_FAST_API_BENCHMARK_FAST_CALL_TO_EMPTY_CALLBACK_BENCHMARK.start().m() = {
        register_benchmark_internal(unique_ptr::<Benchmark, default_delete<Benchmark>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_fast_api_benchmark_fast_call_to_empty_callback_benchmark()).0,
        )))
    };
}

impl FastApiBenchmarkFastCallToEmptyCallbackBenchmark {
    #[inline]
    pub unsafe fn construct(&self) {
        FastApiBenchmark::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FAST_API_BENCHMARK_FAST_CALL_TO_EMPTY_CALLBACK_BENCHMARK_VTABLE));
        self.set_name(Ptr::to(
            &mut rt::scoped(string::with_value(
                c"FastApiBenchmark/FastCallToEmptyCallback".p(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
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
    type_info: ptr::null(),
    slots: FastApiBenchmarkFastCallToEmptyCallbackBenchmarkVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).run(Ptr::new(p1)) },
        set_up: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).set_up(Ptr::new(p1)) },
        tear_down: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).tear_down(Ptr::new(p1)) },
        set_up_2: |p0, p1| unsafe { Ptr::new(p0 as *mut FastApiBenchmark).set_up(Ptr::new(p1)) },
        tear_down_2: |p0, p1| unsafe { Ptr::new(p0 as *mut FastApiBenchmark).tear_down(Ptr::new(p1)) },
        benchmark_case: |p0, p1| unsafe { (*p0).benchmark_case(Ptr::new(p1)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiBenchmarkRegularCallToEmptyCallbackBenchmark {
    pub base: FastApiBenchmark,
}

rt::derives!(FastApiBenchmarkRegularCallToEmptyCallbackBenchmark, base: FastApiBenchmark);

impl FastApiBenchmarkRegularCallToEmptyCallbackBenchmark {
    pub unsafe fn benchmark_case(&self, st: Ptr<State>) {
        let script = c"function invoke() { globalThis.regularApiCall(); }%PrepareFunctionForOptimization(invoke);invoke();%OptimizeFunctionOnNextCall(invoke);for (var i =0; i < 1_000_000; i++) invoke();".p();
        let _handle_scope = rt::scoped(HandleScope::new(self.v8_isolate()));
        let context = self.v8_context();
        let script_2 = self.compile_benchmark_script(script);
        let _benchmark_handle_scope = rt::scoped(HandleScope::new(self.v8_isolate()));
        let begin = st.begin();
        let end = st.end();
        while begin.ne(end.p()) {
            let mut result = Ptr::to(&mut script_2.run(context)).to_local_checked();
            do_not_optimize(result.p());
            begin.inc();
        }
    }

    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<FastApiBenchmarkRegularCallToEmptyCallbackBenchmarkVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { FastApiBenchmark::destroy(self); }
}

pub static BENCHMARK_UNIQ_3_FAST_API_BENCHMARK_REGULAR_CALL_TO_EMPTY_CALLBACK_BENCHMARK: rt::Late<Ptr<Benchmark>> =
    rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_3_fast_api_benchmark_regular_call_to_empty_callback_benchmark() {
    *BENCHMARK_UNIQ_3_FAST_API_BENCHMARK_REGULAR_CALL_TO_EMPTY_CALLBACK_BENCHMARK.start().m() = {
        register_benchmark_internal(unique_ptr::<Benchmark, default_delete<Benchmark>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_fast_api_benchmark_regular_call_to_empty_callback_benchmark()).0,
        )))
    };
}

impl FastApiBenchmarkRegularCallToEmptyCallbackBenchmark {
    #[inline]
    pub unsafe fn construct(&self) {
        FastApiBenchmark::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FAST_API_BENCHMARK_REGULAR_CALL_TO_EMPTY_CALLBACK_BENCHMARK_VTABLE));
        self.set_name(Ptr::to(
            &mut rt::scoped(string::with_value(
                c"FastApiBenchmark/RegularCallToEmptyCallback".p(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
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
    type_info: ptr::null(),
    slots: FastApiBenchmarkRegularCallToEmptyCallbackBenchmarkVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).run(Ptr::new(p1)) },
        set_up: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).set_up(Ptr::new(p1)) },
        tear_down: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).tear_down(Ptr::new(p1)) },
        set_up_2: |p0, p1| unsafe { Ptr::new(p0 as *mut FastApiBenchmark).set_up(Ptr::new(p1)) },
        tear_down_2: |p0, p1| unsafe { Ptr::new(p0 as *mut FastApiBenchmark).tear_down(Ptr::new(p1)) },
        benchmark_case: |p0, p1| unsafe { (*p0).benchmark_case(Ptr::new(p1)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiBenchmarkFastOneByteStringBenchmark {
    pub base: FastApiBenchmark,
}

rt::derives!(FastApiBenchmarkFastOneByteStringBenchmark, base: FastApiBenchmark);

impl FastApiBenchmarkFastOneByteStringBenchmark {
    pub unsafe fn benchmark_case(&self, st: Ptr<State>) {
        let script = c"function invoke() { globalThis.fastOneByteString('Hello World'); }%PrepareFunctionForOptimization(invoke);invoke();%OptimizeFunctionOnNextCall(invoke);for (var i =0; i < 1_000_000; i++) invoke();".p();
        let _handle_scope = rt::scoped(HandleScope::new(self.v8_isolate()));
        let context = self.v8_context();
        let script_2 = self.compile_benchmark_script(script);
        let _benchmark_handle_scope = rt::scoped(HandleScope::new(self.v8_isolate()));
        let begin = st.begin();
        let end = st.end();
        while begin.ne(end.p()) {
            let mut result = Ptr::to(&mut script_2.run(context)).to_local_checked();
            do_not_optimize(result.p());
            begin.inc();
        }
    }

    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<FastApiBenchmarkFastOneByteStringBenchmarkVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { FastApiBenchmark::destroy(self); }
}

pub static BENCHMARK_UNIQ_4_FAST_API_BENCHMARK_FAST_ONE_BYTE_STRING_BENCHMARK: rt::Late<Ptr<Benchmark>> =
    rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_4_fast_api_benchmark_fast_one_byte_string_benchmark() {
    *BENCHMARK_UNIQ_4_FAST_API_BENCHMARK_FAST_ONE_BYTE_STRING_BENCHMARK.start().m() = {
        register_benchmark_internal(unique_ptr::<Benchmark, default_delete<Benchmark>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_fast_api_benchmark_fast_one_byte_string_benchmark()).0,
        )))
    };
}

impl FastApiBenchmarkFastOneByteStringBenchmark {
    #[inline]
    pub unsafe fn construct(&self) {
        FastApiBenchmark::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FAST_API_BENCHMARK_FAST_ONE_BYTE_STRING_BENCHMARK_VTABLE));
        self.set_name(Ptr::to(
            &mut rt::scoped(string::with_value(c"FastApiBenchmark/FastOneByteString".p(), rt::zeroed!(allocator<i8>)))
                .0,
        ));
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
    type_info: ptr::null(),
    slots: FastApiBenchmarkFastOneByteStringBenchmarkVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).run(Ptr::new(p1)) },
        set_up: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).set_up(Ptr::new(p1)) },
        tear_down: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).tear_down(Ptr::new(p1)) },
        set_up_2: |p0, p1| unsafe { Ptr::new(p0 as *mut FastApiBenchmark).set_up(Ptr::new(p1)) },
        tear_down_2: |p0, p1| unsafe { Ptr::new(p0 as *mut FastApiBenchmark).tear_down(Ptr::new(p1)) },
        benchmark_case: |p0, p1| unsafe { (*p0).benchmark_case(Ptr::new(p1)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiBenchmarkFastStringValueViewBenchmark {
    pub base: FastApiBenchmark,
}

rt::derives!(FastApiBenchmarkFastStringValueViewBenchmark, base: FastApiBenchmark);

impl FastApiBenchmarkFastStringValueViewBenchmark {
    pub unsafe fn benchmark_case(&self, st: Ptr<State>) {
        let script = c"function invoke() { globalThis.fastStringValueView('Hello World'); }%PrepareFunctionForOptimization(invoke);invoke();%OptimizeFunctionOnNextCall(invoke);for (var i =0; i < 1_000_000; i++) invoke();".p();
        let _handle_scope = rt::scoped(HandleScope::new(self.v8_isolate()));
        let context = self.v8_context();
        let script_2 = self.compile_benchmark_script(script);
        let _benchmark_handle_scope = rt::scoped(HandleScope::new(self.v8_isolate()));
        let begin = st.begin();
        let end = st.end();
        while begin.ne(end.p()) {
            let mut result = Ptr::to(&mut script_2.run(context)).to_local_checked();
            do_not_optimize(result.p());
            begin.inc();
        }
    }

    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<FastApiBenchmarkFastStringValueViewBenchmarkVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { FastApiBenchmark::destroy(self); }
}

pub static BENCHMARK_UNIQ_5_FAST_API_BENCHMARK_FAST_STRING_VALUE_VIEW_BENCHMARK: rt::Late<Ptr<Benchmark>> =
    rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_5_fast_api_benchmark_fast_string_value_view_benchmark() {
    *BENCHMARK_UNIQ_5_FAST_API_BENCHMARK_FAST_STRING_VALUE_VIEW_BENCHMARK.start().m() = {
        register_benchmark_internal(unique_ptr::<Benchmark, default_delete<Benchmark>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_fast_api_benchmark_fast_string_value_view_benchmark()).0,
        )))
    };
}

impl FastApiBenchmarkFastStringValueViewBenchmark {
    #[inline]
    pub unsafe fn construct(&self) {
        FastApiBenchmark::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FAST_API_BENCHMARK_FAST_STRING_VALUE_VIEW_BENCHMARK_VTABLE));
        self.set_name(Ptr::to(
            &mut rt::scoped(string::with_value(
                c"FastApiBenchmark/FastStringValueView".p(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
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
    type_info: ptr::null(),
    slots: FastApiBenchmarkFastStringValueViewBenchmarkVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).run(Ptr::new(p1)) },
        set_up: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).set_up(Ptr::new(p1)) },
        tear_down: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).tear_down(Ptr::new(p1)) },
        set_up_2: |p0, p1| unsafe { Ptr::new(p0 as *mut FastApiBenchmark).set_up(Ptr::new(p1)) },
        tear_down_2: |p0, p1| unsafe { Ptr::new(p0 as *mut FastApiBenchmark).tear_down(Ptr::new(p1)) },
        benchmark_case: |p0, p1| unsafe { (*p0).benchmark_case(Ptr::new(p1)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiBenchmarkRegularStringBenchmark {
    pub base: FastApiBenchmark,
}

rt::derives!(FastApiBenchmarkRegularStringBenchmark, base: FastApiBenchmark);

impl FastApiBenchmarkRegularStringBenchmark {
    pub unsafe fn benchmark_case(&self, st: Ptr<State>) {
        let script = c"function invoke() { globalThis.regularString('Hello World'); }%PrepareFunctionForOptimization(invoke);invoke();%OptimizeFunctionOnNextCall(invoke);for (var i =0; i < 1_000_000; i++) invoke();".p();
        let _handle_scope = rt::scoped(HandleScope::new(self.v8_isolate()));
        let context = self.v8_context();
        let script_2 = self.compile_benchmark_script(script);
        let _benchmark_handle_scope = rt::scoped(HandleScope::new(self.v8_isolate()));
        let begin = st.begin();
        let end = st.end();
        while begin.ne(end.p()) {
            let mut result = Ptr::to(&mut script_2.run(context)).to_local_checked();
            do_not_optimize(result.p());
            begin.inc();
        }
    }

    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<FastApiBenchmarkRegularStringBenchmarkVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { FastApiBenchmark::destroy(self); }
}

pub static BENCHMARK_UNIQ_6_FAST_API_BENCHMARK_REGULAR_STRING_BENCHMARK: rt::Late<Ptr<Benchmark>> = rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_6_fast_api_benchmark_regular_string_benchmark() {
    *BENCHMARK_UNIQ_6_FAST_API_BENCHMARK_REGULAR_STRING_BENCHMARK.start().m() = {
        register_benchmark_internal(unique_ptr::<Benchmark, default_delete<Benchmark>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_fast_api_benchmark_regular_string_benchmark()).0,
        )))
    };
}

impl FastApiBenchmarkRegularStringBenchmark {
    #[inline]
    pub unsafe fn construct(&self) {
        FastApiBenchmark::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FAST_API_BENCHMARK_REGULAR_STRING_BENCHMARK_VTABLE));
        self.set_name(Ptr::to(
            &mut rt::scoped(string::with_value(c"FastApiBenchmark/RegularString".p(), rt::zeroed!(allocator<i8>))).0,
        ));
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
    type_info: ptr::null(),
    slots: FastApiBenchmarkRegularStringBenchmarkVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).run(Ptr::new(p1)) },
        set_up: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).set_up(Ptr::new(p1)) },
        tear_down: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).tear_down(Ptr::new(p1)) },
        set_up_2: |p0, p1| unsafe { Ptr::new(p0 as *mut FastApiBenchmark).set_up(Ptr::new(p1)) },
        tear_down_2: |p0, p1| unsafe { Ptr::new(p0 as *mut FastApiBenchmark).tear_down(Ptr::new(p1)) },
        benchmark_case: |p0, p1| unsafe { (*p0).benchmark_case(Ptr::new(p1)) },
    },
},));
