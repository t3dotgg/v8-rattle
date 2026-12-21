// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/compiler-unittest.cc

use std::ptr;
use crate::include::{v8_context, v8_object, v8_primitive, v8_script};
use crate::include::v8_context::{ContextScope, ExtensionConfiguration};
use crate::include::v8_debug::StackTrace;
use crate::include::v8_exception::{Exception, TryCatch};
use crate::include::v8_extension::Extension;
use crate::include::v8_function::Function;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::just;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_primitive::{Integer, Number};
use crate::include::v8_profiler::{CpuProfiler, CpuProfilingLoggingMode, CpuProfilingNamingMode};
use crate::include::v8_script::{
    CompilationDetails, ExternalSourceStream, ExternalSourceStreamBase, NoCacheReason, ScriptCompiler,
    ScriptCompilerSource, ScriptStreamingTask, ScriptType, StreamedSource, StreamedSourceEncoding,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_statistics::HeapStatistics;
use crate::include::v8_value::Value;
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrBackgroundMergeTestGCDuringMergeTest, UniquePtrBackgroundMergeTestMergeWithEvalTest,
    UniquePtrCompilerTestAbsTest, UniquePtrCompilerTestAddTest, UniquePtrCompilerTestCompileFunctionArgsTest,
    UniquePtrCompilerTestCompileFunctionCommentsTest, UniquePtrCompilerTestCompileFunctionComplexTest,
    UniquePtrCompilerTestCompileFunctionFunctionToStringTest,
    UniquePtrCompilerTestCompileFunctionNonIdentifierArgsTest, UniquePtrCompilerTestCompileFunctionQuirksTest,
    UniquePtrCompilerTestCompileFunctionRenderCallSiteTest, UniquePtrCompilerTestCompileFunctionScriptOriginTest,
    UniquePtrCompilerTestCompileFunctionTest, UniquePtrCompilerTestDeepEagerCompilationPeakMemoryTest,
    UniquePtrCompilerTestDeepEagerCompilationTest, UniquePtrCompilerTestFailedConcurrentCompileReleasesZonesTest,
    UniquePtrCompilerTestFeedbackVectorPreservedAcrossRecompilesTest,
    UniquePtrCompilerTestFeedbackVectorUnaffectedByScopeChangesTest, UniquePtrCompilerTestGetScriptLineNumberTest,
    UniquePtrCompilerTestIncTest, UniquePtrCompilerTestInvocationCountTest,
    UniquePtrCompilerTestOptimizedCodeSharing1Test, UniquePtrCompilerTestProfilerEnabledDuringBackgroundCompileTest,
    UniquePtrCompilerTestRegression236Test, UniquePtrCompilerTestShallowEagerCompilationTest,
    UniquePtrCompilerTestStuffTest, UniquePtrCompilerTestSumTest, UniquePtrCompilerTestUncaughtThrowTest,
    UniquePtrCompilerTestWithPrintExtensionC2JSFramesTest, UniquePtrCompilerTestWithPrintExtensionPrintTest, allocator,
    default_delete, make_unique, unique_ptr,
};
use crate::lib::ostream::print_str;
use crate::lib::span::span;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::api::api::{Utils, register_extension};
use crate::src::base::logging::{check, check_eq, v8_fatal};
use crate::src::base::macros::arraysize;
use crate::src::base::strings::snprintf;
use crate::src::base::vector::{Vector, vector_of_2};
use crate::src::codegen::background_merge_task::BackgroundMergeTask;
use crate::src::codegen::compiler::{Compiler, ScriptStreamingData};
use crate::src::codegen::script_details::ScriptDetails;
use crate::src::common::assert_scope::DisallowCompilation;
use crate::src::common::globals::{
    AllocationType, ConcurrencyMode, NativesFlag, RELAXED_LOAD, ScriptEventType, ShouldThrow, StoreOrigin,
};
use crate::src::copies::base::logging::{cmp_eq_impl_lhs_heap_object, cmp_eq_impl_lhs_shared_function_info};
use crate::src::copies::lib::memory::make_unique_background_compile_task;
use crate::src::execution::isolate;
use crate::src::execution::execution::Execution;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles;
use crate::src::handles::handles::{DirectHandle, DirectHandleString, Handle, Handle_2, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::{Factory, JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
use crate::src::objects::casting::{cast, is_union_tagged_2};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::contexts::Context;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::heap_object::{
    HeapObject, is_js_function, is_js_function_heap_object, is_shared_function_info_heap_object,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{CastTraitsUndefined, Undefined};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, make_weak};
use crate::src::objects::union::MaybeObject;
use crate::src::runtime::runtime::Runtime;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::memcopy::mem_copy;
use crate::src::utils::utils::FeedbackSlot;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::lib::memory::make_unique_print_extension;
use crate::test_::unittests::copies::src::base::logging::cmp_ne_impl_shared_function_info;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_compiler_test_with_print_extension, get_type_id_test_with_context, get_type_id_test_with_native_context,
};
use crate::test_::unittests::heap::heap_utils::ManualGCScope;
use crate::test_::unittests::test_utils::{
    PRINT_EXTENSION_NAME, StreamerThread, TestWithContext, TestWithIsolate, TestWithNativeContext,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_true, expect_eq, expect_eq_2, expect_false, expect_gt,
    expect_le, expect_le_2, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn get_global_property(name: Ptr<i8>) -> DirectHandle<Object, Handle<Object>> {
    let isolate = Isolate::get_current().cast::<isolate::Isolate>();
    DirectHandle::from_handle(
        JSReceiver::get_property_str(
            isolate,
            DirectHandle::from_handle_js_global_object(isolate.global_object()),
            name,
        )
        .to_handle_checked_2(),
    )
}

pub unsafe fn set_global_property(name: Ptr<i8>, value: TaggedObject) {
    let isolate = Isolate::get_current().cast::<isolate::Isolate>();
    let object = DirectHandle::<Object, Handle<Object>>::with_object_object(value, isolate);
    let internalized_name =
        <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::from_value(name)));
    let global = <DirectHandle<JSObject>>::with_object(
        <Tagged<JSObject>>::from_tagged(isolate.context().global_object()),
        isolate,
    );
    Runtime::set_object_property(
        isolate,
        DirectHandle::from_direct_handle_js_object(global),
        DirectHandle::from_direct_handle(internalized_name),
        object,
        StoreOrigin::MaybeKeyed,
        just(ShouldThrow::DontThrow),
    )
    .check();
}

pub unsafe fn compile(source: Ptr<i8>) -> DirectHandle<JSFunction> {
    let isolate = Isolate::get_current().cast::<isolate::Isolate>();
    let source_code = isolate
        .factory()
        .new_string_from_utf8(string_view::from_value(source), AllocationType::Young)
        .to_handle_checked();
    let mut compilation_details = CompilationDetails::new();
    let shared = Compiler::get_shared_function_info_for_script(
        isolate,
        source_code,
        Ptr::to(&mut ScriptDetails::new()),
        ScriptCompiler::NO_COMPILE_OPTIONS,
        NoCacheReason::NoCacheNoReason,
        NativesFlag::NOT_NATIVES_CODE,
        compilation_details.p(),
    )
    .to_handle_checked();
    rt::local!(
        t = JSFunctionBuilder::construct(
            isolate,
            shared,
            <DirectHandle<Context>>::from_handle_native_context(isolate.native_context())
        )
    );
    DirectHandle::from_handle(t.build())
}

pub unsafe fn inc(isolate: Ptr<isolate::Isolate>, x: i32) -> f64 {
    let source = c"result = %d + 1;".p();
    rt::local!(buffer, array<i8, 512>);
    snprintf(span::from_array_mut(buffer), source, rt::va!(x));
    let fun = compile(buffer.data_mut());
    if fun.is_null() {
        return -1.0;
    }
    let global = <DirectHandle<JSObject>>::with_object(
        <Tagged<JSObject>>::from_tagged(isolate.context().global_object()),
        isolate,
    );
    Execution::call_script(
        isolate,
        fun,
        DirectHandle::from_direct_handle_js_object(global),
        DirectHandle::from_handle_fixed_array(isolate.factory().empty_fixed_array()),
    )
    .check();
    Object::number_value_object(get_global_property(c"result".p()).deref_object())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestIncTest {
    pub base: TestWithContext,
}

rt::derives!(CompilerTestIncTest, base: TestWithContext);

impl CompilerTestIncTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        expect_eq_2!(
            Ptr::to(&mut 4.0),
            Ptr::to(&mut inc(TestWithIsolate::i_isolate(self), 3)),
            f64,
            f64,
            c"4.0",
            c"Inc(i_isolate(), 3)",
            c"../../test/unittests/compiler/compiler-unittest.cc",
            92
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CompilerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Inc".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/compiler-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    90,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".p(),
                90,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".p(),
                90,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCompilerTestIncTest>(
                    TestFactoryImpl::<CompilerTestIncTest>::new_compiler_test_inc_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CompilerTestIncTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(COMPILER_TEST_INC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestIncTestVtable {
    pub destroy: unsafe fn(*mut CompilerTestIncTest),
    pub delete: unsafe fn(*mut CompilerTestIncTest),
    pub set_up: unsafe fn(*mut CompilerTestIncTest),
    pub tear_down: unsafe fn(*mut CompilerTestIncTest),
    pub test_body: unsafe fn(*mut CompilerTestIncTest),
    pub setup: unsafe fn(*mut CompilerTestIncTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILER_TEST_INC_TEST_VTABLE: rt::Const<(rt::VTable<CompilerTestIncTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CompilerTestIncTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

pub unsafe fn add(isolate: Ptr<isolate::Isolate>, x: i32, y: i32) -> f64 {
    let fun = compile(c"result = x + y;".p());
    if fun.is_null() {
        return -1.0;
    }
    set_global_property(c"x".p(), TaggedObject::from_tagged_impl(Smi::from_int(x).base));
    set_global_property(c"y".p(), TaggedObject::from_tagged_impl(Smi::from_int(y).base));
    let global = <DirectHandle<JSObject>>::with_object(
        <Tagged<JSObject>>::from_tagged(isolate.context().global_object()),
        isolate,
    );
    Execution::call_script(
        isolate,
        fun,
        DirectHandle::from_direct_handle_js_object(global),
        DirectHandle::from_handle_fixed_array(isolate.factory().empty_fixed_array()),
    )
    .check();
    Object::number_value_object(get_global_property(c"result".p()).deref_object())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestAddTest {
    pub base: TestWithContext,
}

rt::derives!(CompilerTestAddTest, base: TestWithContext);

impl CompilerTestAddTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        expect_eq_2!(
            Ptr::to(&mut 5.0),
            Ptr::to(&mut add(TestWithIsolate::i_isolate(self), 2, 3)),
            f64,
            f64,
            c"5.0",
            c"Add(i_isolate(), 2, 3)",
            c"../../test/unittests/compiler/compiler-unittest.cc",
            110
        );
    }
}

pub static COMPILER_TEST_ADD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_add_test_test_info() {
    *COMPILER_TEST_ADD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CompilerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Add".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/compiler-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    108,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".p(),
                108,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".p(),
                108,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCompilerTestAddTest>(
                    TestFactoryImpl::<CompilerTestAddTest>::new_compiler_test_add_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CompilerTestAddTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(COMPILER_TEST_ADD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestAddTestVtable {
    pub destroy: unsafe fn(*mut CompilerTestAddTest),
    pub delete: unsafe fn(*mut CompilerTestAddTest),
    pub set_up: unsafe fn(*mut CompilerTestAddTest),
    pub tear_down: unsafe fn(*mut CompilerTestAddTest),
    pub test_body: unsafe fn(*mut CompilerTestAddTest),
    pub setup: unsafe fn(*mut CompilerTestAddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILER_TEST_ADD_TEST_VTABLE: rt::Const<(rt::VTable<CompilerTestAddTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CompilerTestAddTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

pub unsafe fn abs(isolate: Ptr<isolate::Isolate>, x: i32) -> f64 {
    let fun = compile(c"if (x < 0) result = -x; else result = x;".p());
    if fun.is_null() {
        return -1.0;
    }
    set_global_property(c"x".p(), TaggedObject::from_tagged_impl(Smi::from_int(x).base));
    let global = <DirectHandle<JSObject>>::with_object(
        <Tagged<JSObject>>::from_tagged(isolate.context().global_object()),
        isolate,
    );
    Execution::call_script(
        isolate,
        fun,
        DirectHandle::from_direct_handle_js_object(global),
        DirectHandle::from_handle_fixed_array(isolate.factory().empty_fixed_array()),
    )
    .check();
    Object::number_value_object(get_global_property(c"result".p()).deref_object())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestAbsTest {
    pub base: TestWithContext,
}

rt::derives!(CompilerTestAbsTest, base: TestWithContext);

impl CompilerTestAbsTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        expect_eq_2!(
            Ptr::to(&mut 3.0),
            Ptr::to(&mut abs(TestWithIsolate::i_isolate(self), -3)),
            f64,
            f64,
            c"3.0",
            c"Abs(i_isolate(), -3)",
            c"../../test/unittests/compiler/compiler-unittest.cc",
            128
        );
    }
}

pub static COMPILER_TEST_ABS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_abs_test_test_info() {
    *COMPILER_TEST_ABS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CompilerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Abs".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/compiler-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    126,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".p(),
                126,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".p(),
                126,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCompilerTestAbsTest>(
                    TestFactoryImpl::<CompilerTestAbsTest>::new_compiler_test_abs_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CompilerTestAbsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(COMPILER_TEST_ABS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestAbsTestVtable {
    pub destroy: unsafe fn(*mut CompilerTestAbsTest),
    pub delete: unsafe fn(*mut CompilerTestAbsTest),
    pub set_up: unsafe fn(*mut CompilerTestAbsTest),
    pub tear_down: unsafe fn(*mut CompilerTestAbsTest),
    pub test_body: unsafe fn(*mut CompilerTestAbsTest),
    pub setup: unsafe fn(*mut CompilerTestAbsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILER_TEST_ABS_TEST_VTABLE: rt::Const<(rt::VTable<CompilerTestAbsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CompilerTestAbsTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

pub unsafe fn sum(isolate: Ptr<isolate::Isolate>, n: i32) -> f64 {
    let fun = compile(c"s = 0; while (n > 0) { s += n; n -= 1; }; result = s;".p());
    if fun.is_null() {
        return -1.0;
    }
    set_global_property(c"n".p(), TaggedObject::from_tagged_impl(Smi::from_int(n).base));
    let global = <DirectHandle<JSObject>>::with_object(
        <Tagged<JSObject>>::from_tagged(isolate.context().global_object()),
        isolate,
    );
    Execution::call_script(
        isolate,
        fun,
        DirectHandle::from_direct_handle_js_object(global),
        DirectHandle::from_handle_fixed_array(isolate.factory().empty_fixed_array()),
    )
    .check();
    Object::number_value_object(get_global_property(c"result".p()).deref_object())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestSumTest {
    pub base: TestWithContext,
}

rt::derives!(CompilerTestSumTest, base: TestWithContext);

impl CompilerTestSumTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        expect_eq_2!(
            Ptr::to(&mut 5050.0),
            Ptr::to(&mut sum(TestWithIsolate::i_isolate(self), 100)),
            f64,
            f64,
            c"5050.0",
            c"Sum(i_isolate(), 100)",
            c"../../test/unittests/compiler/compiler-unittest.cc",
            146
        );
    }
}

pub static COMPILER_TEST_SUM_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_sum_test_test_info() {
    *COMPILER_TEST_SUM_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CompilerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Sum".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/compiler-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    144,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".p(),
                144,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".p(),
                144,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCompilerTestSumTest>(
                    TestFactoryImpl::<CompilerTestSumTest>::new_compiler_test_sum_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CompilerTestSumTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(COMPILER_TEST_SUM_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestSumTestVtable {
    pub destroy: unsafe fn(*mut CompilerTestSumTest),
    pub delete: unsafe fn(*mut CompilerTestSumTest),
    pub set_up: unsafe fn(*mut CompilerTestSumTest),
    pub tear_down: unsafe fn(*mut CompilerTestSumTest),
    pub test_body: unsafe fn(*mut CompilerTestSumTest),
    pub setup: unsafe fn(*mut CompilerTestSumTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILER_TEST_SUM_TEST_VTABLE: rt::Const<(rt::VTable<CompilerTestSumTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CompilerTestSumTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestWithPrintExtension {
    pub base: TestWithIsolate,
}

rt::derives!(CompilerTestWithPrintExtension, base: TestWithIsolate);

impl CompilerTestWithPrintExtension {
    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(COMPILER_TEST_WITH_PRINT_EXTENSION_VTABLE));
        register_extension(unique_ptr::<Extension, default_delete<Extension>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_print_extension()).0,
        )));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestWithPrintExtensionVtable {
    pub destroy: unsafe fn(*mut CompilerTestWithPrintExtension),
    pub delete: unsafe fn(*mut CompilerTestWithPrintExtension),
    pub set_up: unsafe fn(*mut CompilerTestWithPrintExtension),
    pub tear_down: unsafe fn(*mut CompilerTestWithPrintExtension),
    pub test_body: unsafe fn(*mut CompilerTestWithPrintExtension),
    pub setup: unsafe fn(*mut CompilerTestWithPrintExtension) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILER_TEST_WITH_PRINT_EXTENSION_VTABLE: rt::Const<(rt::VTable<CompilerTestWithPrintExtensionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CompilerTestWithPrintExtensionVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestWithPrintExtensionPrintTest {
    pub base: CompilerTestWithPrintExtension,
}

rt::derives!(CompilerTestWithPrintExtensionPrintTest, base: CompilerTestWithPrintExtension);

impl CompilerTestWithPrintExtensionPrintTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let mut extension_names: [Ptr<i8>; 1] = [*PRINT_EXTENSION_NAME.p()];
        let mut config = ExtensionConfiguration::with_name_count(1, extension_names.p().cast());
        let context = v8_context::Context::make(
            self.isolate(),
            config.p(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let source = c"for (n = 0; n < 100; ++n) print(n, 1, 2);".p();
        let fun = compile(source);
        if fun.is_null() {
            return;
        }
        let global = <DirectHandle<JSObject>>::with_object(
            <Tagged<JSObject>>::from_tagged(self.i_isolate().context().global_object()),
            self.i_isolate(),
        );
        Execution::call_script(
            self.i_isolate(),
            fun,
            DirectHandle::from_direct_handle_js_object(global),
            DirectHandle::from_handle_fixed_array(self.i_isolate().factory().empty_fixed_array()),
        )
        .check();
    }
}

pub static COMPILER_TEST_WITH_PRINT_EXTENSION_PRINT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_with_print_extension_print_test_test_info() {
    *COMPILER_TEST_WITH_PRINT_EXTENSION_PRINT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompilerTestWithPrintExtension".p(), rt::zeroed!(allocator<i8>))).0), c"Print".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/compiler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 156)).0), get_type_id_compiler_test_with_print_extension(), SuiteApiResolver::<CompilerTestWithPrintExtension>::get_set_up_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 156), SuiteApiResolver::<CompilerTestWithPrintExtension>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 156), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompilerTestWithPrintExtensionPrintTest>(TestFactoryImpl::<CompilerTestWithPrintExtensionPrintTest>::new_compiler_test_with_print_extension_print_test())).0).release().cast())
    };
}

impl CompilerTestWithPrintExtensionPrintTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CompilerTestWithPrintExtension::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPILER_TEST_WITH_PRINT_EXTENSION_PRINT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CompilerTestWithPrintExtension::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestWithPrintExtensionPrintTestVtable {
    pub destroy: unsafe fn(*mut CompilerTestWithPrintExtensionPrintTest),
    pub delete: unsafe fn(*mut CompilerTestWithPrintExtensionPrintTest),
    pub set_up: unsafe fn(*mut CompilerTestWithPrintExtensionPrintTest),
    pub tear_down: unsafe fn(*mut CompilerTestWithPrintExtensionPrintTest),
    pub test_body: unsafe fn(*mut CompilerTestWithPrintExtensionPrintTest),
    pub setup: unsafe fn(*mut CompilerTestWithPrintExtensionPrintTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILER_TEST_WITH_PRINT_EXTENSION_PRINT_TEST_VTABLE: rt::Const<(
    rt::VTable<CompilerTestWithPrintExtensionPrintTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompilerTestWithPrintExtensionPrintTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// The following test method stems from my coding efforts today. It
/// tests all the functionality I have added to the compiler today
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestStuffTest {
    pub base: TestWithContext,
}

rt::derives!(CompilerTestStuffTest, base: TestWithContext);

impl CompilerTestStuffTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        // 1
        // 2
        // 4
        // 8
        // 16
        // 32
        // 64
        // 128
        let source = c"r = 0;\na = new Object;\nif (a == a) r+=1;\nif (a != new Object()) r+=2;\na.x = 42;\nif (a.x == 42) r+=4;\nfunction foo() { var x = 87; return x; }\nif (foo() == 87) r+=8;\nfunction bar() { var x; x = 99; return x; }\nif (bar() == 99) r+=16;\nfunction baz() { var x = 1, y, z = 2; y = 3; return x + y + z; }\nif (baz() == 6) r+=32;\nfunction Cons0() { this.x = 42; this.y = 87; }\nif (new Cons0().x == 42) r+=64;\nif (new Cons0().y == 87) r+=128;\nfunction Cons2(x, y) { this.sum = x + y; }\nif (new Cons2(3,4).sum == 7) r+=256;".p(); // 256
        let fun = compile(source);
        expect_true!(!fun.is_null(), c"../../test/unittests/compiler/compiler-unittest.cc", c"!fun.is_null()", 196);
        let global = <DirectHandle<JSObject>>::with_object(
            <Tagged<JSObject>>::from_tagged(TestWithIsolate::i_isolate(self).context().global_object()),
            TestWithIsolate::i_isolate(self),
        );
        Execution::call_script(
            TestWithIsolate::i_isolate(self),
            fun,
            DirectHandle::from_direct_handle_js_object(global),
            DirectHandle::from_handle_fixed_array(TestWithIsolate::i_isolate(self).factory().empty_fixed_array()),
        )
        .check();
        expect_eq_2!(
            Ptr::to(&mut 511.0),
            Ptr::to(&mut Object::number_value_object(get_global_property(c"r".p()).deref_object())),
            f64,
            f64,
            c"511.0",
            c"Object::NumberValue(*GetGlobalProperty(\"r\"))",
            c"../../test/unittests/compiler/compiler-unittest.cc",
            202
        );
    }
}

pub static COMPILER_TEST_STUFF_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_stuff_test_test_info() {
    *COMPILER_TEST_STUFF_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CompilerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Stuff".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/compiler-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    174,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".p(),
                174,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".p(),
                174,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCompilerTestStuffTest>(TestFactoryImpl::<
                    CompilerTestStuffTest,
                >::new_compiler_test_stuff_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CompilerTestStuffTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(COMPILER_TEST_STUFF_TEST_VTABLE));
        // The following test method stems from my coding efforts today. It
        // tests all the functionality I have added to the compiler today
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestStuffTestVtable {
    pub destroy: unsafe fn(*mut CompilerTestStuffTest),
    pub delete: unsafe fn(*mut CompilerTestStuffTest),
    pub set_up: unsafe fn(*mut CompilerTestStuffTest),
    pub tear_down: unsafe fn(*mut CompilerTestStuffTest),
    pub test_body: unsafe fn(*mut CompilerTestStuffTest),
    pub setup: unsafe fn(*mut CompilerTestStuffTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILER_TEST_STUFF_TEST_VTABLE: rt::Const<(rt::VTable<CompilerTestStuffTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CompilerTestStuffTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestUncaughtThrowTest {
    pub base: TestWithContext,
}

rt::derives!(CompilerTestUncaughtThrowTest, base: TestWithContext);

impl CompilerTestUncaughtThrowTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let source = c"throw 42;".p();
        let fun = compile(source);
        expect_true!(!fun.is_null(), c"../../test/unittests/compiler/compiler-unittest.cc", c"!fun.is_null()", 210);
        let isolate = TestWithIsolate::i_isolate(self);
        let global = <DirectHandle<JSObject>>::with_object(
            <Tagged<JSObject>>::from_tagged(isolate.context().global_object()),
            isolate,
        );
        expect_true!(
            Execution::call_script(
                isolate,
                fun,
                DirectHandle::from_direct_handle_js_object(global),
                DirectHandle::from_handle_fixed_array(isolate.factory().empty_fixed_array())
            )
            .is_null(),
            c"../../test/unittests/compiler/compiler-unittest.cc",
            c"Execution::CallScript(isolate, fun, global, isolate->factory()->empty_fixed_array()) .is_null()",
            215
        );
        expect_eq_2!(
            Ptr::to(&mut 42.0),
            Ptr::to(&mut Object::number_value_object(isolate.exception())),
            f64,
            f64,
            c"42.0",
            c"Object::NumberValue(isolate->exception())",
            c"../../test/unittests/compiler/compiler-unittest.cc",
            216
        );
    }
}

pub static COMPILER_TEST_UNCAUGHT_THROW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_uncaught_throw_test_test_info() {
    *COMPILER_TEST_UNCAUGHT_THROW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CompilerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"UncaughtThrow".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/compiler-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    205,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".p(),
                205,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".p(),
                205,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCompilerTestUncaughtThrowTest>(
                    TestFactoryImpl::<CompilerTestUncaughtThrowTest>::new_compiler_test_uncaught_throw_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CompilerTestUncaughtThrowTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(COMPILER_TEST_UNCAUGHT_THROW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestUncaughtThrowTestVtable {
    pub destroy: unsafe fn(*mut CompilerTestUncaughtThrowTest),
    pub delete: unsafe fn(*mut CompilerTestUncaughtThrowTest),
    pub set_up: unsafe fn(*mut CompilerTestUncaughtThrowTest),
    pub tear_down: unsafe fn(*mut CompilerTestUncaughtThrowTest),
    pub test_body: unsafe fn(*mut CompilerTestUncaughtThrowTest),
    pub setup: unsafe fn(*mut CompilerTestUncaughtThrowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILER_TEST_UNCAUGHT_THROW_TEST_VTABLE: rt::Const<(rt::VTable<CompilerTestUncaughtThrowTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CompilerTestUncaughtThrowTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

/// Tests calling a builtin function from C/C++ code, and the builtin function
/// performs GC. It creates a stack frame looks like following:
///   | C (PerformGC) |
///   |   JS-to-C     |
///   |      JS       |
///   |   C-to-JS     |
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestWithPrintExtensionC2JSFramesTest {
    pub base: CompilerTestWithPrintExtension,
}

rt::derives!(CompilerTestWithPrintExtensionC2JSFramesTest, base: CompilerTestWithPrintExtension);

impl CompilerTestWithPrintExtensionC2JSFramesTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.expose_gc.set(true);
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let mut extension_names: [Ptr<i8>; 2] = [c"v8/gc".p(), *PRINT_EXTENSION_NAME.p()];
        let mut config = ExtensionConfiguration::with_name_count(2, extension_names.p().cast());
        let context = v8_context::Context::make(
            self.isolate(),
            config.p(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let source = c"function foo(a) { gc(), print(a); }".p();
        let fun0 = compile(source);
        expect_true!(!fun0.is_null(), c"../../test/unittests/compiler/compiler-unittest.cc", c"!fun0.is_null()", 236);
        let isolate = self.i_isolate();
        // Run the generated code to populate the global object with 'foo'.
        let global = <DirectHandle<JSObject>>::with_object(
            <Tagged<JSObject>>::from_tagged(isolate.context().global_object()),
            isolate,
        );
        Execution::call_script(
            isolate,
            fun0,
            DirectHandle::from_direct_handle_js_object(global),
            DirectHandle::from_handle_fixed_array(isolate.factory().empty_fixed_array()),
        )
        .check();
        let fun1 = DirectHandle::<Object, Handle<Object>>::from_handle(
            JSReceiver::get_property_str(
                isolate,
                DirectHandle::from_handle_js_global_object(isolate.global_object()),
                c"foo".p(),
            )
            .to_handle_checked_2(),
        );
        expect_true!(
            is_js_function(fun1.deref_object()),
            c"../../test/unittests/compiler/compiler-unittest.cc",
            c"IsJSFunction(*fun1)",
            248
        );
        let mut args: [DirectHandle<Object, Handle<Object>>; 1] =
            [DirectHandle::<Object, Handle<Object>>::from_handle_internalized_string(
                FactoryBase::<Factory>::internalize_string(&*isolate.factory(), string_view::of(c"hello")),
            )];
        Execution::call(
            isolate,
            DirectHandle::from_direct_handle_js_function(cast::<JSFunction, Object, _, _>(fun1)),
            DirectHandle::from_direct_handle_js_object(global),
            vector_of_2(args.p()).to_vector(),
        )
        .check();
    }
}

pub static COMPILER_TEST_WITH_PRINT_EXTENSION_C2_JS_FRAMES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_with_print_extension_c2_js_frames_test_test_info() {
    *COMPILER_TEST_WITH_PRINT_EXTENSION_C2_JS_FRAMES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompilerTestWithPrintExtension".p(), rt::zeroed!(allocator<i8>))).0), c"C2JSFrames".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/compiler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 225)).0), get_type_id_compiler_test_with_print_extension(), SuiteApiResolver::<CompilerTestWithPrintExtension>::get_set_up_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 225), SuiteApiResolver::<CompilerTestWithPrintExtension>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 225), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompilerTestWithPrintExtensionC2JSFramesTest>(TestFactoryImpl::<CompilerTestWithPrintExtensionC2JSFramesTest>::new_compiler_test_with_print_extension_c2_js_frames_test())).0).release().cast())
    };
}

impl CompilerTestWithPrintExtensionC2JSFramesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CompilerTestWithPrintExtension::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPILER_TEST_WITH_PRINT_EXTENSION_C2_JS_FRAMES_TEST_VTABLE));
        // Tests calling a builtin function from C/C++ code, and the builtin function
        // performs GC. It creates a stack frame looks like following:
        //   | C (PerformGC) |
        //   |   JS-to-C     |
        //   |      JS       |
        //   |   C-to-JS     |
    }

    #[inline]
    pub unsafe fn destroy(&self) { CompilerTestWithPrintExtension::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestWithPrintExtensionC2JSFramesTestVtable {
    pub destroy: unsafe fn(*mut CompilerTestWithPrintExtensionC2JSFramesTest),
    pub delete: unsafe fn(*mut CompilerTestWithPrintExtensionC2JSFramesTest),
    pub set_up: unsafe fn(*mut CompilerTestWithPrintExtensionC2JSFramesTest),
    pub tear_down: unsafe fn(*mut CompilerTestWithPrintExtensionC2JSFramesTest),
    pub test_body: unsafe fn(*mut CompilerTestWithPrintExtensionC2JSFramesTest),
    pub setup: unsafe fn(*mut CompilerTestWithPrintExtensionC2JSFramesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILER_TEST_WITH_PRINT_EXTENSION_C2_JS_FRAMES_TEST_VTABLE: rt::Const<(
    rt::VTable<CompilerTestWithPrintExtensionC2JSFramesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompilerTestWithPrintExtensionC2JSFramesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// Regression 236. Calling init_line_ends on a Script with undefined
/// source resulted in crash.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestRegression236Test {
    pub base: TestWithContext,
}

rt::derives!(CompilerTestRegression236Test, base: TestWithContext);

impl CompilerTestRegression236Test {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let script =
            <DirectHandle<Script>>::from_handle(factory.new_script(
                DirectHandleString::from_handle_undefined(factory.undefined_value()),
                ScriptEventType::Create,
            ));
        expect_eq!(
            Ptr::to(&mut -1),
            Ptr::to(&mut Script::get_line_number_script(script, 0)),
            i32,
            i32,
            c"-1",
            c"Script::GetLineNumber(script, 0)",
            c"../../test/unittests/compiler/compiler-unittest.cc",
            263
        );
        expect_eq!(
            Ptr::to(&mut -1),
            Ptr::to(&mut Script::get_line_number_script(script, 100)),
            i32,
            i32,
            c"-1",
            c"Script::GetLineNumber(script, 100)",
            c"../../test/unittests/compiler/compiler-unittest.cc",
            264
        );
        expect_eq_2!(
            Ptr::to(&mut -1),
            Ptr::to(&mut Script::get_line_number_script(script, -1)),
            i32,
            i32,
            c"-1",
            c"Script::GetLineNumber(script, -1)",
            c"../../test/unittests/compiler/compiler-unittest.cc",
            265
        );
    }
}

pub static COMPILER_TEST_REGRESSION236_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_regression236_test_test_info() {
    *COMPILER_TEST_REGRESSION236_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CompilerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Regression236".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/compiler-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    258,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".p(),
                258,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".p(),
                258,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCompilerTestRegression236Test>(
                    TestFactoryImpl::<CompilerTestRegression236Test>::new_compiler_test_regression236_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CompilerTestRegression236Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(COMPILER_TEST_REGRESSION236_TEST_VTABLE));
        // Regression 236. Calling init_line_ends on a Script with undefined
        // source resulted in crash.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestRegression236TestVtable {
    pub destroy: unsafe fn(*mut CompilerTestRegression236Test),
    pub delete: unsafe fn(*mut CompilerTestRegression236Test),
    pub set_up: unsafe fn(*mut CompilerTestRegression236Test),
    pub tear_down: unsafe fn(*mut CompilerTestRegression236Test),
    pub test_body: unsafe fn(*mut CompilerTestRegression236Test),
    pub setup: unsafe fn(*mut CompilerTestRegression236Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILER_TEST_REGRESSION236_TEST_VTABLE: rt::Const<(rt::VTable<CompilerTestRegression236TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CompilerTestRegression236TestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestGetScriptLineNumberTest {
    pub base: TestWithContext,
}

rt::derives!(CompilerTestGetScriptLineNumberTest, base: TestWithContext);

impl CompilerTestGetScriptLineNumberTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let mut origin = rt::room!(ScriptOrigin);
        origin.construct(
            Local::from_local(TestWithIsolate::new_string(self, c"test".p())),
            0,
            0,
            false,
            -1,
            Local::new(),
            false,
            false,
            false,
            Local::new(),
        );
        let max_rows: i32 = 1000;
        let buffer_size = max_rows.wrapping_add(rt::len(FUNCTION_F.p()) as i32);
        rt::local!(buffer, array<i8, 1016>);
        rt::memset_inline(buffer.data_mut().cast::<rt::c_void>(), b'\n' as i32, (buffer_size - 1) as usize);
        *buffer.index_mut((buffer_size - 1) as usize).m() = 0;
        let mut i: i32 = 0;
        while i < max_rows {
            {
                if i > 0 {
                    *buffer.index_mut(i.wrapping_sub(1) as usize).m() = b'\n' as i8;
                }
                mem_copy(buffer.index_mut(i as usize).cast(), FUNCTION_F.p().cast(), rt::len(FUNCTION_F.p()) - 1);
                let script_body = TestWithIsolate::new_string(self, buffer.data_mut());
                Ptr::to(
                    &mut Ptr::to(&mut v8_script::Script::compile(self.context(), script_body, origin.p()))
                        .to_local_checked()
                        .run(self.context()),
                )
                .to_local_checked();
                let f = Local::<Function>::cast(
                    Ptr::to(
                        &mut self
                            .context()
                            .global()
                            .get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"f".p()))),
                    )
                    .to_local_checked(),
                );
                expect_eq_2!(
                    i.p(),
                    Ptr::to(&mut f.get_script_line_number()),
                    i32,
                    i32,
                    c"i",
                    c"f->GetScriptLineNumber()",
                    c"../../test/unittests/compiler/compiler-unittest.cc",
                    288
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static COMPILER_TEST_GET_SCRIPT_LINE_NUMBER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_get_script_line_number_test_test_info() {
    *COMPILER_TEST_GET_SCRIPT_LINE_NUMBER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompilerTest".p(), rt::zeroed!(allocator<i8>))).0), c"GetScriptLineNumber".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/compiler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 268)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 268), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 268), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompilerTestGetScriptLineNumberTest>(TestFactoryImpl::<CompilerTestGetScriptLineNumberTest>::new_compiler_test_get_script_line_number_test())).0).release().cast())
    };
}

pub static FUNCTION_F: rt::Const<[i8; 16]> = rt::Const::new(rt::chars(b"function f() {}"));

impl CompilerTestGetScriptLineNumberTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(COMPILER_TEST_GET_SCRIPT_LINE_NUMBER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestGetScriptLineNumberTestVtable {
    pub destroy: unsafe fn(*mut CompilerTestGetScriptLineNumberTest),
    pub delete: unsafe fn(*mut CompilerTestGetScriptLineNumberTest),
    pub set_up: unsafe fn(*mut CompilerTestGetScriptLineNumberTest),
    pub tear_down: unsafe fn(*mut CompilerTestGetScriptLineNumberTest),
    pub test_body: unsafe fn(*mut CompilerTestGetScriptLineNumberTest),
    pub setup: unsafe fn(*mut CompilerTestGetScriptLineNumberTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILER_TEST_GET_SCRIPT_LINE_NUMBER_TEST_VTABLE: rt::Const<(
    rt::VTable<CompilerTestGetScriptLineNumberTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompilerTestGetScriptLineNumberTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestFeedbackVectorPreservedAcrossRecompilesTest {
    pub base: TestWithContext,
}

rt::derives!(CompilerTestFeedbackVectorPreservedAcrossRecompilesTest, base: TestWithContext);

impl CompilerTestFeedbackVectorPreservedAcrossRecompilesTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.turbofan.to_value() {
            return;
        }
        V8_FLAGS.allow_natives_syntax.set(true);
        if !TestWithIsolate::i_isolate(self).use_optimizer() {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        // Make sure function f has a call that uses a type feedback slot.
        TestWithIsolate::run_js(
            self,
            c"function fun() {};fun1 = fun;%PrepareFunctionForOptimization(f);function f(a) { a(); } f(fun1);".p(),
        );
        let f = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(Utils::open_direct_handle_function(
            Local::<Function>::cast(
                Ptr::to(
                    &mut self
                        .context()
                        .global()
                        .get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"f".p()))),
                )
                .to_local_checked(),
            )
            .deref(),
        ));
        // Verify that we gathered feedback.
        let feedback_vector =
            <DirectHandle<FeedbackVector>>::with_object(f.feedback_vector(), TestWithIsolate::i_isolate(self));
        expect_true!(
            !feedback_vector.is_empty(),
            c"../../test/unittests/compiler/compiler-unittest.cc",
            c"!feedback_vector->is_empty()",
            312
        );
        let slot_for_a = FeedbackSlot::with_id(0);
        let mut object = feedback_vector.get(slot_for_a);
        {
            let mut heap_object = TaggedHeapObject::new();
            expect_true!(
                object.get_heap_object_if_weak_weak(heap_object.p()),
                c"../../test/unittests/compiler/compiler-unittest.cc",
                c"object.GetHeapObjectIfWeak(&heap_object)",
                317
            );
            expect_true_2!(
                is_js_function_heap_object(heap_object),
                c"../../test/unittests/compiler/compiler-unittest.cc",
                c"IsJSFunction(heap_object)",
                318
            );
        }
        TestWithIsolate::run_js(self, c"%OptimizeFunctionOnNextCall(f); f(fun1);".p());
        // Verify that the feedback is still "gathered" despite a recompilation
        // of the full code.
        expect_true!(
            f.has_attached_optimized_code(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self))),
            c"../../test/unittests/compiler/compiler-unittest.cc",
            c"f->HasAttachedOptimizedCode(i_isolate())",
            325
        );
        object = f.feedback_vector().get(slot_for_a);
        let mut heap_object = TaggedHeapObject::new();
        expect_true!(
            object.get_heap_object_if_weak_weak(heap_object.p()),
            c"../../test/unittests/compiler/compiler-unittest.cc",
            c"object.GetHeapObjectIfWeak(&heap_object)",
            329
        );
        expect_true_2!(
            is_js_function_heap_object(heap_object),
            c"../../test/unittests/compiler/compiler-unittest.cc",
            c"IsJSFunction(heap_object)",
            330
        );
    }
}

pub static COMPILER_TEST_FEEDBACK_VECTOR_PRESERVED_ACROSS_RECOMPILES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_compiler_test_feedback_vector_preserved_across_recompiles_test_test_info() {
    *COMPILER_TEST_FEEDBACK_VECTOR_PRESERVED_ACROSS_RECOMPILES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompilerTest".p(), rt::zeroed!(allocator<i8>))).0), c"FeedbackVectorPreservedAcrossRecompiles".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/compiler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 292)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 292), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 292), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompilerTestFeedbackVectorPreservedAcrossRecompilesTest>(TestFactoryImpl::<CompilerTestFeedbackVectorPreservedAcrossRecompilesTest>::new_compiler_test_feedback_vector_preserved_across_recompiles_test())).0).release().cast())
    };
}

impl CompilerTestFeedbackVectorPreservedAcrossRecompilesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPILER_TEST_FEEDBACK_VECTOR_PRESERVED_ACROSS_RECOMPILES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestFeedbackVectorPreservedAcrossRecompilesTestVtable {
    pub destroy: unsafe fn(*mut CompilerTestFeedbackVectorPreservedAcrossRecompilesTest),
    pub delete: unsafe fn(*mut CompilerTestFeedbackVectorPreservedAcrossRecompilesTest),
    pub set_up: unsafe fn(*mut CompilerTestFeedbackVectorPreservedAcrossRecompilesTest),
    pub tear_down: unsafe fn(*mut CompilerTestFeedbackVectorPreservedAcrossRecompilesTest),
    pub test_body: unsafe fn(*mut CompilerTestFeedbackVectorPreservedAcrossRecompilesTest),
    pub setup:
        unsafe fn(*mut CompilerTestFeedbackVectorPreservedAcrossRecompilesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILER_TEST_FEEDBACK_VECTOR_PRESERVED_ACROSS_RECOMPILES_TEST_VTABLE: rt::Const<(
    rt::VTable<CompilerTestFeedbackVectorPreservedAcrossRecompilesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompilerTestFeedbackVectorPreservedAcrossRecompilesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestFeedbackVectorUnaffectedByScopeChangesTest {
    pub base: TestWithContext,
}

rt::derives!(CompilerTestFeedbackVectorUnaffectedByScopeChangesTest, base: TestWithContext);

impl CompilerTestFeedbackVectorUnaffectedByScopeChangesTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.lazy.to_value() || V8_FLAGS.lite_mode.to_value() {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        TestWithIsolate::run_js(self, c"function builder() {  call_target = function() { return 3; };  return (function() {    eval('');    return function() {      'use strict';      call_target();    }  })();}morphing_call = builder();".p());
        let f =
            cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(Utils::open_direct_handle_function(
                Local::<Function>::cast(
                    Ptr::to(&mut self.context().global().get(
                        self.context(),
                        Local::from_local(TestWithIsolate::new_string(self, c"morphing_call".p())),
                    ))
                    .to_local_checked(),
                )
                .deref(),
            ));
        // If we are compiling lazily then it should not be compiled, and so no
        // feedback vector allocated yet.
        expect_true!(
            !f.shared().is_compiled(),
            c"../../test/unittests/compiler/compiler-unittest.cc",
            c"!f->shared()->is_compiled()",
            362
        );
        TestWithIsolate::run_js(self, c"morphing_call();".p());
        // Now a feedback vector / closure feedback cell array is allocated.
        expect_true!(
            f.shared().is_compiled(),
            c"../../test/unittests/compiler/compiler-unittest.cc",
            c"f->shared()->is_compiled()",
            367
        );
        expect_true_2!(
            f.has_feedback_vector() || f.has_closure_feedback_cell_array(),
            c"../../test/unittests/compiler/compiler-unittest.cc",
            c"f->has_feedback_vector() || f->has_closure_feedback_cell_array()",
            368
        );
    }
}

pub static COMPILER_TEST_FEEDBACK_VECTOR_UNAFFECTED_BY_SCOPE_CHANGES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_compiler_test_feedback_vector_unaffected_by_scope_changes_test_test_info() {
    *COMPILER_TEST_FEEDBACK_VECTOR_UNAFFECTED_BY_SCOPE_CHANGES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompilerTest".p(), rt::zeroed!(allocator<i8>))).0), c"FeedbackVectorUnaffectedByScopeChanges".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/compiler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 334)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 334), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 334), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompilerTestFeedbackVectorUnaffectedByScopeChangesTest>(TestFactoryImpl::<CompilerTestFeedbackVectorUnaffectedByScopeChangesTest>::new_compiler_test_feedback_vector_unaffected_by_scope_changes_test())).0).release().cast())
    };
}

impl CompilerTestFeedbackVectorUnaffectedByScopeChangesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPILER_TEST_FEEDBACK_VECTOR_UNAFFECTED_BY_SCOPE_CHANGES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestFeedbackVectorUnaffectedByScopeChangesTestVtable {
    pub destroy: unsafe fn(*mut CompilerTestFeedbackVectorUnaffectedByScopeChangesTest),
    pub delete: unsafe fn(*mut CompilerTestFeedbackVectorUnaffectedByScopeChangesTest),
    pub set_up: unsafe fn(*mut CompilerTestFeedbackVectorUnaffectedByScopeChangesTest),
    pub tear_down: unsafe fn(*mut CompilerTestFeedbackVectorUnaffectedByScopeChangesTest),
    pub test_body: unsafe fn(*mut CompilerTestFeedbackVectorUnaffectedByScopeChangesTest),
    pub setup:
        unsafe fn(*mut CompilerTestFeedbackVectorUnaffectedByScopeChangesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILER_TEST_FEEDBACK_VECTOR_UNAFFECTED_BY_SCOPE_CHANGES_TEST_VTABLE: rt::Const<(
    rt::VTable<CompilerTestFeedbackVectorUnaffectedByScopeChangesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompilerTestFeedbackVectorUnaffectedByScopeChangesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// Test that optimized code for different closures is actually shared.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestOptimizedCodeSharing1Test {
    pub base: TestWithContext,
}

rt::derives!(CompilerTestOptimizedCodeSharing1Test, base: TestWithContext);

impl CompilerTestOptimizedCodeSharing1Test {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.stress_compaction.set(false);
        V8_FLAGS.allow_natives_syntax.set(true);
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        for i in 0..3i32 {
            Ptr::to(&mut self.context().global().set(
                self.context(),
                Local::from_local(TestWithIsolate::new_string(self, c"x".p())),
                Local::from_local_integer(Integer::make(TestWithIsolate::isolate(self), i)),
            ))
            .from_just_move();
            // We only share optimized code
            // if there are at least two closures.
            TestWithIsolate::run_js(self, c"function MakeClosure() {  return function() { return x; };}var closure0 = MakeClosure();var closure1 = MakeClosure();%PrepareFunctionForOptimization(closure0);%DebugPrint(closure0());%OptimizeFunctionOnNextCall(closure0);%DebugPrint(closure0());closure1();var closure2 = MakeClosure(); closure2();".p());
            let fun1 =
                cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(Utils::open_direct_handle_function(
                    Local::<Function>::cast(
                        Ptr::to(&mut self.context().global().get(
                            self.context(),
                            Local::from_local(TestWithIsolate::new_string(self, c"closure1".p())),
                        ))
                        .to_local_checked(),
                    )
                    .deref(),
                ));
            let fun2 =
                cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(Utils::open_direct_handle_function(
                    Local::<Function>::cast(
                        Ptr::to(&mut self.context().global().get(
                            self.context(),
                            Local::from_local(TestWithIsolate::new_string(self, c"closure2".p())),
                        ))
                        .to_local_checked(),
                    )
                    .deref(),
                ));
            expect_true!(
                fun1.has_attached_optimized_code(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self)))
                    || !TestWithIsolate::i_isolate(self).use_optimizer(),
                c"../../test/unittests/compiler/compiler-unittest.cc",
                c"fun1->HasAttachedOptimizedCode(i_isolate()) || !i_isolate()->use_optimizer()",
                407
            );
            expect_true!(
                fun2.has_attached_optimized_code(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self)))
                    || !TestWithIsolate::i_isolate(self).use_optimizer(),
                c"../../test/unittests/compiler/compiler-unittest.cc",
                c"fun2->HasAttachedOptimizedCode(i_isolate()) || !i_isolate()->use_optimizer()",
                409
            );
            expect_eq_2!(
                Ptr::to(&mut fun1.code(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self)))),
                Ptr::to(&mut fun2.code(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self)))),
                Tagged<Code>,
                Tagged<Code>,
                c"fun1->code(i_isolate())",
                c"fun2->code(i_isolate())",
                c"../../test/unittests/compiler/compiler-unittest.cc",
                410
            );
        }
    }
}

pub static COMPILER_TEST_OPTIMIZED_CODE_SHARING1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_optimized_code_sharing1_test_test_info() {
    *COMPILER_TEST_OPTIMIZED_CODE_SHARING1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompilerTest".p(), rt::zeroed!(allocator<i8>))).0), c"OptimizedCodeSharing1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/compiler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 372)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 372), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 372), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompilerTestOptimizedCodeSharing1Test>(TestFactoryImpl::<CompilerTestOptimizedCodeSharing1Test>::new_compiler_test_optimized_code_sharing1_test())).0).release().cast())
    };
}

impl CompilerTestOptimizedCodeSharing1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPILER_TEST_OPTIMIZED_CODE_SHARING1_TEST_VTABLE));
        // Test that optimized code for different closures is actually shared.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestOptimizedCodeSharing1TestVtable {
    pub destroy: unsafe fn(*mut CompilerTestOptimizedCodeSharing1Test),
    pub delete: unsafe fn(*mut CompilerTestOptimizedCodeSharing1Test),
    pub set_up: unsafe fn(*mut CompilerTestOptimizedCodeSharing1Test),
    pub tear_down: unsafe fn(*mut CompilerTestOptimizedCodeSharing1Test),
    pub test_body: unsafe fn(*mut CompilerTestOptimizedCodeSharing1Test),
    pub setup: unsafe fn(*mut CompilerTestOptimizedCodeSharing1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILER_TEST_OPTIMIZED_CODE_SHARING1_TEST_VTABLE: rt::Const<(
    rt::VTable<CompilerTestOptimizedCodeSharing1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompilerTestOptimizedCodeSharing1TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestCompileFunctionTest {
    pub base: TestWithContext,
}

rt::derives!(CompilerTestCompileFunctionTest, base: TestWithContext);

impl CompilerTestCompileFunctionTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        TestWithIsolate::run_js(self, c"var r = 10;".p());
        let mut math = Local::<v8_object::Object>::cast(
            Ptr::to(
                &mut self
                    .context()
                    .global()
                    .get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"Math".p()))),
            )
            .to_local_checked(),
        );
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::new(
                TestWithIsolate::new_string(self, c"a = PI * r * r;x = r * cos(PI);y = r * sin(PI / 2);".p()),
                Ptr::null(),
                Ptr::null()
            )
        );
        let fun = Ptr::to(&mut ScriptCompiler::compile_function(
            self.context(),
            script_source.p(),
            0,
            Ptr::null(),
            1,
            math.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        expect_true!(
            !fun.base.is_empty(),
            c"../../test/unittests/compiler/compiler-unittest.cc",
            c"!fun.IsEmpty()",
            427
        );
        rt::object!(no_compile = DisallowCompilation::construct_with_isolate(TestWithIsolate::i_isolate(self)));
        Ptr::to(&mut fun.call(self.context(), Local::from_local_object(self.context().global()), 0, Ptr::null()))
            .to_local_checked();
        expect_true!(
            Ptr::to(
                &mut self
                    .context()
                    .global()
                    .has(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"a".p())))
            )
            .from_just_move(),
            c"../../test/unittests/compiler/compiler-unittest.cc",
            c"context()->Global()->Has(context(), NewString(\"a\")).FromJust()",
            431
        );
        let a = Ptr::to(
            &mut self
                .context()
                .global()
                .get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"a".p()))),
        )
        .to_local_checked();
        expect_true!(a.is_number(), c"../../test/unittests/compiler/compiler-unittest.cc", c"a->IsNumber()", 434);
        expect_true!(
            Ptr::to(
                &mut self
                    .context()
                    .global()
                    .has(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"x".p())))
            )
            .from_just_move(),
            c"../../test/unittests/compiler/compiler-unittest.cc",
            c"context()->Global()->Has(context(), NewString(\"x\")).FromJust()",
            435
        );
        let x = Ptr::to(
            &mut self
                .context()
                .global()
                .get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"x".p()))),
        )
        .to_local_checked();
        expect_true!(x.is_number(), c"../../test/unittests/compiler/compiler-unittest.cc", c"x->IsNumber()", 438);
        expect_true!(
            Ptr::to(
                &mut self
                    .context()
                    .global()
                    .has(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"y".p())))
            )
            .from_just_move(),
            c"../../test/unittests/compiler/compiler-unittest.cc",
            c"context()->Global()->Has(context(), NewString(\"y\")).FromJust()",
            439
        );
        let y = Ptr::to(
            &mut self
                .context()
                .global()
                .get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"y".p()))),
        )
        .to_local_checked();
        expect_true!(y.is_number(), c"../../test/unittests/compiler/compiler-unittest.cc", c"y->IsNumber()", 442);
        expect_eq!(
            Ptr::to(&mut 314.1592653589793),
            Ptr::to(&mut Ptr::to(&mut a.number_value(self.context())).from_just_move()),
            f64,
            f64,
            c"314.1592653589793",
            c"a->NumberValue(context()).FromJust()",
            c"../../test/unittests/compiler/compiler-unittest.cc",
            443
        );
        expect_eq!(
            Ptr::to(&mut -10.0),
            Ptr::to(&mut Ptr::to(&mut x.number_value(self.context())).from_just_move()),
            f64,
            f64,
            c"-10.0",
            c"x->NumberValue(context()).FromJust()",
            c"../../test/unittests/compiler/compiler-unittest.cc",
            444
        );
        expect_eq_2!(
            Ptr::to(&mut 10.0),
            Ptr::to(&mut Ptr::to(&mut y.number_value(self.context())).from_just_move()),
            f64,
            f64,
            c"10.0",
            c"y->NumberValue(context()).FromJust()",
            c"../../test/unittests/compiler/compiler-unittest.cc",
            445
        );
    }
}

pub static COMPILER_TEST_COMPILE_FUNCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_compile_function_test_test_info() {
    *COMPILER_TEST_COMPILE_FUNCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CompilerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CompileFunction".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/compiler-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    414,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".p(),
                414,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".p(),
                414,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCompilerTestCompileFunctionTest>(
                    TestFactoryImpl::<CompilerTestCompileFunctionTest>::new_compiler_test_compile_function_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CompilerTestCompileFunctionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(COMPILER_TEST_COMPILE_FUNCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestCompileFunctionTestVtable {
    pub destroy: unsafe fn(*mut CompilerTestCompileFunctionTest),
    pub delete: unsafe fn(*mut CompilerTestCompileFunctionTest),
    pub set_up: unsafe fn(*mut CompilerTestCompileFunctionTest),
    pub tear_down: unsafe fn(*mut CompilerTestCompileFunctionTest),
    pub test_body: unsafe fn(*mut CompilerTestCompileFunctionTest),
    pub setup: unsafe fn(*mut CompilerTestCompileFunctionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILER_TEST_COMPILE_FUNCTION_TEST_VTABLE: rt::Const<(rt::VTable<CompilerTestCompileFunctionTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CompilerTestCompileFunctionTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestCompileFunctionComplexTest {
    pub base: TestWithContext,
}

rt::derives!(CompilerTestCompileFunctionComplexTest, base: TestWithContext);

impl CompilerTestCompileFunctionComplexTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        TestWithIsolate::run_js(self, c"var x = 1;var y = 2;var z = 4;var a = {x: 8, y: 16};var b = {x: 32};".p());
        let mut ext = rt::room!([Local<v8_object::Object>; 2]);
        rt::construct_array(ext.p().cast::<Local<v8_object::Object>>(), rt::len(ext.p()), |e_1| {
            *e_1.m() = Local::<v8_object::Object>::new()
        });
        ext[0] = Local::<v8_object::Object>::cast(
            Ptr::to(
                &mut self
                    .context()
                    .global()
                    .get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"a".p()))),
            )
            .to_local_checked(),
        );
        ext[1] = Local::<v8_object::Object>::cast(
            Ptr::to(
                &mut self
                    .context()
                    .global()
                    .get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"b".p()))),
            )
            .to_local_checked(),
        );
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::new(
                TestWithIsolate::new_string(self, c"result = x + y + z".p()),
                Ptr::null(),
                Ptr::null()
            )
        );
        let fun = Ptr::to(&mut ScriptCompiler::compile_function(
            self.context(),
            script_source.p(),
            0,
            Ptr::null(),
            2,
            ext.p().cast(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        expect_true!(
            !fun.base.is_empty(),
            c"../../test/unittests/compiler/compiler-unittest.cc",
            c"!fun.IsEmpty()",
            466
        );
        Ptr::to(&mut fun.call(self.context(), Local::from_local_object(self.context().global()), 0, Ptr::null()))
            .to_local_checked();
        expect_true!(
            Ptr::to(
                &mut self
                    .context()
                    .global()
                    .has(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"result".p())))
            )
            .from_just_move(),
            c"../../test/unittests/compiler/compiler-unittest.cc",
            c"context()->Global()->Has(context(), NewString(\"result\")).FromJust()",
            469
        );
        let result = Ptr::to(
            &mut self
                .context()
                .global()
                .get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"result".p()))),
        )
        .to_local_checked();
        expect_true!(
            result.is_number(),
            c"../../test/unittests/compiler/compiler-unittest.cc",
            c"result->IsNumber()",
            472
        );
        expect_eq_2!(
            Ptr::to(&mut 52.0),
            Ptr::to(&mut Ptr::to(&mut result.number_value(self.context())).from_just_move()),
            f64,
            f64,
            c"52.0",
            c"result->NumberValue(context()).FromJust()",
            c"../../test/unittests/compiler/compiler-unittest.cc",
            473
        );
    }
}

pub static COMPILER_TEST_COMPILE_FUNCTION_COMPLEX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_compile_function_complex_test_test_info() {
    *COMPILER_TEST_COMPILE_FUNCTION_COMPLEX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompilerTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompileFunctionComplex".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/compiler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 448)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 448), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 448), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompilerTestCompileFunctionComplexTest>(TestFactoryImpl::<CompilerTestCompileFunctionComplexTest>::new_compiler_test_compile_function_complex_test())).0).release().cast())
    };
}

impl CompilerTestCompileFunctionComplexTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPILER_TEST_COMPILE_FUNCTION_COMPLEX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestCompileFunctionComplexTestVtable {
    pub destroy: unsafe fn(*mut CompilerTestCompileFunctionComplexTest),
    pub delete: unsafe fn(*mut CompilerTestCompileFunctionComplexTest),
    pub set_up: unsafe fn(*mut CompilerTestCompileFunctionComplexTest),
    pub tear_down: unsafe fn(*mut CompilerTestCompileFunctionComplexTest),
    pub test_body: unsafe fn(*mut CompilerTestCompileFunctionComplexTest),
    pub setup: unsafe fn(*mut CompilerTestCompileFunctionComplexTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILER_TEST_COMPILE_FUNCTION_COMPLEX_TEST_VTABLE: rt::Const<(
    rt::VTable<CompilerTestCompileFunctionComplexTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompilerTestCompileFunctionComplexTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestCompileFunctionArgsTest {
    pub base: TestWithContext,
}

rt::derives!(CompilerTestCompileFunctionArgsTest, base: TestWithContext);

impl CompilerTestCompileFunctionArgsTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        TestWithIsolate::run_js(self, c"var a = {x: 23};".p());
        let mut ext = rt::room!([Local<v8_object::Object>; 1]);
        rt::construct_array(ext.p().cast::<Local<v8_object::Object>>(), rt::len(ext.p()), |e_1| {
            *e_1.m() = Local::<v8_object::Object>::new()
        });
        ext[0] = Local::<v8_object::Object>::cast(
            Ptr::to(
                &mut self
                    .context()
                    .global()
                    .get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"a".p()))),
            )
            .to_local_checked(),
        );
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::new(
                TestWithIsolate::new_string(self, c"result = x + abc".p()),
                Ptr::null(),
                Ptr::null()
            )
        );
        let mut arg = TestWithIsolate::new_string(self, c"abc".p());
        let fun = Ptr::to(&mut ScriptCompiler::compile_function(
            self.context(),
            script_source.p(),
            1,
            arg.p(),
            1,
            ext.p().cast(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        expect_eq!(Ptr::to(&mut 1), Ptr::to(&mut Ptr::to(&mut Ptr::to(&mut fun.get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"length".p())))).to_local_checked().to_int32(self.context())).to_local_checked().value()), i32, i32, c"1", c"fun->Get(context(), NewString(\"length\")) .ToLocalChecked() ->ToInt32(context()) .ToLocalChecked() ->Value()", c"../../test/unittests/compiler/compiler-unittest.cc", 491);
        let mut arg_value = Local::<Value>::from_local_number(Number::make_f64(TestWithIsolate::isolate(self), 42.0));
        Ptr::to(&mut fun.call(self.context(), Local::from_local_object(self.context().global()), 1, arg_value.p()))
            .to_local_checked();
        expect_true!(
            Ptr::to(
                &mut self
                    .context()
                    .global()
                    .has(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"result".p())))
            )
            .from_just_move(),
            c"../../test/unittests/compiler/compiler-unittest.cc",
            c"context()->Global()->Has(context(), NewString(\"result\")).FromJust()",
            495
        );
        let result = Ptr::to(
            &mut self
                .context()
                .global()
                .get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"result".p()))),
        )
        .to_local_checked();
        expect_true!(
            result.is_number(),
            c"../../test/unittests/compiler/compiler-unittest.cc",
            c"result->IsNumber()",
            498
        );
        expect_eq_2!(
            Ptr::to(&mut 65.0),
            Ptr::to(&mut Ptr::to(&mut result.number_value(self.context())).from_just_move()),
            f64,
            f64,
            c"65.0",
            c"result->NumberValue(context()).FromJust()",
            c"../../test/unittests/compiler/compiler-unittest.cc",
            499
        );
    }
}

pub static COMPILER_TEST_COMPILE_FUNCTION_ARGS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_compile_function_args_test_test_info() {
    *COMPILER_TEST_COMPILE_FUNCTION_ARGS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompilerTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompileFunctionArgs".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/compiler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 476)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 476), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 476), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompilerTestCompileFunctionArgsTest>(TestFactoryImpl::<CompilerTestCompileFunctionArgsTest>::new_compiler_test_compile_function_args_test())).0).release().cast())
    };
}

impl CompilerTestCompileFunctionArgsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(COMPILER_TEST_COMPILE_FUNCTION_ARGS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestCompileFunctionArgsTestVtable {
    pub destroy: unsafe fn(*mut CompilerTestCompileFunctionArgsTest),
    pub delete: unsafe fn(*mut CompilerTestCompileFunctionArgsTest),
    pub set_up: unsafe fn(*mut CompilerTestCompileFunctionArgsTest),
    pub tear_down: unsafe fn(*mut CompilerTestCompileFunctionArgsTest),
    pub test_body: unsafe fn(*mut CompilerTestCompileFunctionArgsTest),
    pub setup: unsafe fn(*mut CompilerTestCompileFunctionArgsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILER_TEST_COMPILE_FUNCTION_ARGS_TEST_VTABLE: rt::Const<(
    rt::VTable<CompilerTestCompileFunctionArgsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompilerTestCompileFunctionArgsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestCompileFunctionCommentsTest {
    pub base: TestWithContext,
}

rt::derives!(CompilerTestCompileFunctionCommentsTest, base: TestWithContext);

impl CompilerTestCompileFunctionCommentsTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        TestWithIsolate::run_js(self, c"var a = {x: 23, y: 1, z: 2};".p());
        let mut ext = rt::room!([Local<v8_object::Object>; 1]);
        rt::construct_array(ext.p().cast::<Local<v8_object::Object>>(), rt::len(ext.p()), |e_1| {
            *e_1.m() = Local::<v8_object::Object>::new()
        });
        ext[0] = Local::<v8_object::Object>::cast(
            Ptr::to(
                &mut self
                    .context()
                    .global()
                    .get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"a".p()))),
            )
            .to_local_checked(),
        );
        let source = TestWithIsolate::run_js(self, c"'result = /* y + */ x + a\\u4e00 // + z'".p()).as_string();
        rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::new(source, Ptr::null(), Ptr::null()));
        let mut arg = TestWithIsolate::run_js(self, c"'a\\u4e00'".p()).as_string();
        let fun = Ptr::to(&mut ScriptCompiler::compile_function(
            self.context(),
            script_source.p(),
            1,
            arg.p(),
            1,
            ext.p().cast(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        expect_true!(
            !fun.base.is_empty(),
            c"../../test/unittests/compiler/compiler-unittest.cc",
            c"!fun.IsEmpty()",
            515
        );
        let mut arg_value = Local::<Value>::from_local_number(Number::make_f64(TestWithIsolate::isolate(self), 42.0));
        Ptr::to(&mut fun.call(self.context(), Local::from_local_object(self.context().global()), 1, arg_value.p()))
            .to_local_checked();
        expect_true!(
            Ptr::to(
                &mut self
                    .context()
                    .global()
                    .has(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"result".p())))
            )
            .from_just_move(),
            c"../../test/unittests/compiler/compiler-unittest.cc",
            c"context()->Global()->Has(context(), NewString(\"result\")).FromJust()",
            519
        );
        let result = Ptr::to(
            &mut self
                .context()
                .global()
                .get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"result".p()))),
        )
        .to_local_checked();
        expect_true!(
            result.is_number(),
            c"../../test/unittests/compiler/compiler-unittest.cc",
            c"result->IsNumber()",
            522
        );
        expect_eq_2!(
            Ptr::to(&mut 65.0),
            Ptr::to(&mut Ptr::to(&mut result.number_value(self.context())).from_just_move()),
            f64,
            f64,
            c"65.0",
            c"result->NumberValue(context()).FromJust()",
            c"../../test/unittests/compiler/compiler-unittest.cc",
            523
        );
    }
}

pub static COMPILER_TEST_COMPILE_FUNCTION_COMMENTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_compile_function_comments_test_test_info() {
    *COMPILER_TEST_COMPILE_FUNCTION_COMMENTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompilerTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompileFunctionComments".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/compiler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 502)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 502), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 502), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompilerTestCompileFunctionCommentsTest>(TestFactoryImpl::<CompilerTestCompileFunctionCommentsTest>::new_compiler_test_compile_function_comments_test())).0).release().cast())
    };
}

impl CompilerTestCompileFunctionCommentsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPILER_TEST_COMPILE_FUNCTION_COMMENTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestCompileFunctionCommentsTestVtable {
    pub destroy: unsafe fn(*mut CompilerTestCompileFunctionCommentsTest),
    pub delete: unsafe fn(*mut CompilerTestCompileFunctionCommentsTest),
    pub set_up: unsafe fn(*mut CompilerTestCompileFunctionCommentsTest),
    pub tear_down: unsafe fn(*mut CompilerTestCompileFunctionCommentsTest),
    pub test_body: unsafe fn(*mut CompilerTestCompileFunctionCommentsTest),
    pub setup: unsafe fn(*mut CompilerTestCompileFunctionCommentsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILER_TEST_COMPILE_FUNCTION_COMMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<CompilerTestCompileFunctionCommentsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompilerTestCompileFunctionCommentsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestCompileFunctionNonIdentifierArgsTest {
    pub base: TestWithContext,
}

rt::derives!(CompilerTestCompileFunctionNonIdentifierArgsTest, base: TestWithContext);

impl CompilerTestCompileFunctionNonIdentifierArgsTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::new(
                TestWithIsolate::new_string(self, c"result = 1".p()),
                Ptr::null(),
                Ptr::null()
            )
        );
        let mut arg = TestWithIsolate::new_string(self, c"b }".p());
        expect_true_2!(
            ScriptCompiler::compile_function(
                self.context(),
                script_source.p(),
                1,
                arg.p(),
                0,
                Ptr::null(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason
            )
            .is_empty(),
            c"../../test/unittests/compiler/compiler-unittest.cc",
            c"v8::ScriptCompiler::CompileFunction(context(), &script_source, 1, &arg) .IsEmpty()",
            532
        );
    }
}

pub static COMPILER_TEST_COMPILE_FUNCTION_NON_IDENTIFIER_ARGS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_compiler_test_compile_function_non_identifier_args_test_test_info() {
    *COMPILER_TEST_COMPILE_FUNCTION_NON_IDENTIFIER_ARGS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompilerTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompileFunctionNonIdentifierArgs".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/compiler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 526)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 526), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 526), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompilerTestCompileFunctionNonIdentifierArgsTest>(TestFactoryImpl::<CompilerTestCompileFunctionNonIdentifierArgsTest>::new_compiler_test_compile_function_non_identifier_args_test())).0).release().cast())
    };
}

impl CompilerTestCompileFunctionNonIdentifierArgsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPILER_TEST_COMPILE_FUNCTION_NON_IDENTIFIER_ARGS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestCompileFunctionNonIdentifierArgsTestVtable {
    pub destroy: unsafe fn(*mut CompilerTestCompileFunctionNonIdentifierArgsTest),
    pub delete: unsafe fn(*mut CompilerTestCompileFunctionNonIdentifierArgsTest),
    pub set_up: unsafe fn(*mut CompilerTestCompileFunctionNonIdentifierArgsTest),
    pub tear_down: unsafe fn(*mut CompilerTestCompileFunctionNonIdentifierArgsTest),
    pub test_body: unsafe fn(*mut CompilerTestCompileFunctionNonIdentifierArgsTest),
    pub setup: unsafe fn(*mut CompilerTestCompileFunctionNonIdentifierArgsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILER_TEST_COMPILE_FUNCTION_NON_IDENTIFIER_ARGS_TEST_VTABLE: rt::Const<(
    rt::VTable<CompilerTestCompileFunctionNonIdentifierArgsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompilerTestCompileFunctionNonIdentifierArgsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestCompileFunctionRenderCallSiteTest {
    pub base: TestWithContext,
}

rt::derives!(CompilerTestCompileFunctionRenderCallSiteTest, base: TestWithContext);

impl CompilerTestCompileFunctionRenderCallSiteTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        {
            rt::scoped!(
                ScriptCompilerSource,
                script_source = ScriptCompilerSource::new(
                    TestWithIsolate::new_string(self, *TEST_BODY_SOURCE1.p()),
                    Ptr::null(),
                    Ptr::null()
                )
            );
            let fun = Ptr::to(&mut ScriptCompiler::compile_function(
                self.context(),
                script_source.p(),
                0,
                Ptr::null(),
                0,
                Ptr::null(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            expect_true!(
                !fun.base.is_empty(),
                c"../../test/unittests/compiler/compiler-unittest.cc",
                c"!fun.IsEmpty()",
                560
            );
            let result = Ptr::to(&mut fun.call(
                self.context(),
                Local::from_local_object(self.context().global()),
                0,
                Ptr::null(),
            ))
            .to_local_checked();
            expect_true!(
                result.is_string(),
                c"../../test/unittests/compiler/compiler-unittest.cc",
                c"result->IsString()",
                563
            );
            expect_true_2!(
                Ptr::to(&mut Local::<v8_primitive::String>::cast(result).equals(
                    self.context(),
                    Local::from_local(TestWithIsolate::new_string(self, *TEST_BODY_EXPECT1.p()))
                ))
                .from_just_move(),
                c"../../test/unittests/compiler/compiler-unittest.cc",
                c"v8::Local<v8::String>::Cast(result) ->Equals(context(), NewString(expect1)) .FromJust()",
                566
            );
        }
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::new(
                TestWithIsolate::new_string(self, *TEST_BODY_SOURCE2.p()),
                Ptr::null(),
                Ptr::null()
            )
        );
        let fun = Ptr::to(&mut ScriptCompiler::compile_function(
            self.context(),
            script_source.p(),
            0,
            Ptr::null(),
            0,
            Ptr::null(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        let result =
            Ptr::to(&mut fun.call(self.context(), Local::from_local_object(self.context().global()), 0, Ptr::null()))
                .to_local_checked();
        expect_true!(
            result.is_string(),
            c"../../test/unittests/compiler/compiler-unittest.cc",
            c"result->IsString()",
            575
        );
        expect_true_2!(
            Ptr::to(
                &mut Local::<v8_primitive::String>::cast(result).equals(
                    self.context(),
                    Local::from_local(TestWithIsolate::new_string(self, *TEST_BODY_EXPECT2.p()))
                )
            )
            .from_just_move(),
            c"../../test/unittests/compiler/compiler-unittest.cc",
            c"v8::Local<v8::String>::Cast(result) ->Equals(context(), NewString(expect2)) .FromJust()",
            578
        );
    }
}

pub static COMPILER_TEST_COMPILE_FUNCTION_RENDER_CALL_SITE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_compile_function_render_call_site_test_test_info() {
    *COMPILER_TEST_COMPILE_FUNCTION_RENDER_CALL_SITE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompilerTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompileFunctionRenderCallSite".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/compiler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 535)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 535), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 535), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompilerTestCompileFunctionRenderCallSiteTest>(TestFactoryImpl::<CompilerTestCompileFunctionRenderCallSiteTest>::new_compiler_test_compile_function_render_call_site_test())).0).release().cast())
    };
}

pub static TEST_BODY_SOURCE1: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"try {  var a = [];  a[0]();} catch (e) {  return e.toString();}".as_ptr()));

pub static TEST_BODY_EXPECT1: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"TypeError: a[0] is not a function".as_ptr()));

pub static TEST_BODY_SOURCE2: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(
    c"try {  (function() {    var a = [];    a[0]();  })()} catch (e) {  return e.toString();}".as_ptr(),
));

pub static TEST_BODY_EXPECT2: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"TypeError: a[0] is not a function".as_ptr()));

impl CompilerTestCompileFunctionRenderCallSiteTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPILER_TEST_COMPILE_FUNCTION_RENDER_CALL_SITE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestCompileFunctionRenderCallSiteTestVtable {
    pub destroy: unsafe fn(*mut CompilerTestCompileFunctionRenderCallSiteTest),
    pub delete: unsafe fn(*mut CompilerTestCompileFunctionRenderCallSiteTest),
    pub set_up: unsafe fn(*mut CompilerTestCompileFunctionRenderCallSiteTest),
    pub tear_down: unsafe fn(*mut CompilerTestCompileFunctionRenderCallSiteTest),
    pub test_body: unsafe fn(*mut CompilerTestCompileFunctionRenderCallSiteTest),
    pub setup: unsafe fn(*mut CompilerTestCompileFunctionRenderCallSiteTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILER_TEST_COMPILE_FUNCTION_RENDER_CALL_SITE_TEST_VTABLE: rt::Const<(
    rt::VTable<CompilerTestCompileFunctionRenderCallSiteTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompilerTestCompileFunctionRenderCallSiteTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestCompileFunctionQuirksTest {
    pub base: TestWithContext,
}

rt::derives!(CompilerTestCompileFunctionQuirksTest, base: TestWithContext);

impl CompilerTestCompileFunctionQuirksTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        {
            rt::scoped!(
                ScriptCompilerSource,
                script_source = ScriptCompilerSource::new(
                    TestWithIsolate::new_string(self, *TEST_BODY_SOURCE.p()),
                    Ptr::null(),
                    Ptr::null()
                )
            );
            let fun = Ptr::to(&mut ScriptCompiler::compile_function(
                self.context(),
                script_source.p(),
                0,
                Ptr::null(),
                0,
                Ptr::null(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            let result = Ptr::to(&mut fun.call(
                self.context(),
                Local::from_local_object(self.context().global()),
                0,
                Ptr::null(),
            ))
            .to_local_checked();
            expect_true!(
                result.is_string(),
                c"../../test/unittests/compiler/compiler-unittest.cc",
                c"result->IsString()",
                595
            );
            expect_true_2!(
                Ptr::to(&mut Local::<v8_primitive::String>::cast(result).equals(
                    self.context(),
                    Local::from_local(TestWithIsolate::new_string(self, *TEST_BODY_EXPECT.p()))
                ))
                .from_just_move(),
                c"../../test/unittests/compiler/compiler-unittest.cc",
                c"v8::Local<v8::String>::Cast(result) ->Equals(context(), NewString(expect)) .FromJust()",
                598
            );
        }
        {
            rt::scoped!(
                ScriptCompilerSource,
                script_source = ScriptCompilerSource::new(
                    TestWithIsolate::new_string(self, *COMPILER_TEST_COMPILE_FUNCTION_QUIRKS_TEST_TEST_BODY_SOURCE.p()),
                    Ptr::null(),
                    Ptr::null()
                )
            );
            rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
            expect_true!(
                ScriptCompiler::compile_function(
                    self.context(),
                    script_source.p(),
                    0,
                    Ptr::null(),
                    0,
                    Ptr::null(),
                    ScriptCompiler::NO_COMPILE_OPTIONS,
                    NoCacheReason::NoCacheNoReason
                )
                .is_empty(),
                c"../../test/unittests/compiler/compiler-unittest.cc",
                c"v8::ScriptCompiler::CompileFunction(context(), &script_source) .IsEmpty()",
                605
            );
            expect_true_2!(
                try_catch.has_caught(),
                c"../../test/unittests/compiler/compiler-unittest.cc",
                c"try_catch.HasCaught()",
                606
            );
        }
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::new(
                TestWithIsolate::new_string(self, *COMPILER_TEST_COMPILE_FUNCTION_QUIRKS_TEST_TEST_BODY_SOURCE_2.p()),
                Ptr::null(),
                Ptr::null()
            )
        );
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        expect_true!(
            ScriptCompiler::compile_function(
                self.context(),
                script_source.p(),
                0,
                Ptr::null(),
                0,
                Ptr::null(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason
            )
            .is_empty(),
            c"../../test/unittests/compiler/compiler-unittest.cc",
            c"v8::ScriptCompiler::CompileFunction(context(), &script_source) .IsEmpty()",
            613
        );
        expect_true_2!(
            try_catch.has_caught(),
            c"../../test/unittests/compiler/compiler-unittest.cc",
            c"try_catch.HasCaught()",
            614
        );
    }
}

pub static COMPILER_TEST_COMPILE_FUNCTION_QUIRKS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_compile_function_quirks_test_test_info() {
    *COMPILER_TEST_COMPILE_FUNCTION_QUIRKS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompilerTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompileFunctionQuirks".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/compiler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 582)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 582), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 582), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompilerTestCompileFunctionQuirksTest>(TestFactoryImpl::<CompilerTestCompileFunctionQuirksTest>::new_compiler_test_compile_function_quirks_test())).0).release().cast())
    };
}

pub static TEST_BODY_SOURCE: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"[x, y] = ['ab', 'cd'];return x + y".as_ptr()));

pub static TEST_BODY_EXPECT: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"abcd".as_ptr()));

pub static COMPILER_TEST_COMPILE_FUNCTION_QUIRKS_TEST_TEST_BODY_SOURCE: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"'use strict'; var a = 077".as_ptr()));

pub static COMPILER_TEST_COMPILE_FUNCTION_QUIRKS_TEST_TEST_BODY_SOURCE_2: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"{ let x; { var x } }".as_ptr()));

impl CompilerTestCompileFunctionQuirksTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPILER_TEST_COMPILE_FUNCTION_QUIRKS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestCompileFunctionQuirksTestVtable {
    pub destroy: unsafe fn(*mut CompilerTestCompileFunctionQuirksTest),
    pub delete: unsafe fn(*mut CompilerTestCompileFunctionQuirksTest),
    pub set_up: unsafe fn(*mut CompilerTestCompileFunctionQuirksTest),
    pub tear_down: unsafe fn(*mut CompilerTestCompileFunctionQuirksTest),
    pub test_body: unsafe fn(*mut CompilerTestCompileFunctionQuirksTest),
    pub setup: unsafe fn(*mut CompilerTestCompileFunctionQuirksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILER_TEST_COMPILE_FUNCTION_QUIRKS_TEST_VTABLE: rt::Const<(
    rt::VTable<CompilerTestCompileFunctionQuirksTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompilerTestCompileFunctionQuirksTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestCompileFunctionScriptOriginTest {
    pub base: TestWithContext,
}

rt::derives!(CompilerTestCompileFunctionScriptOriginTest, base: TestWithContext);

impl CompilerTestCompileFunctionScriptOriginTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(TestWithIsolate::new_string(self, c"test".p())),
                22,
                41,
                false,
                -1,
                Local::new(),
                false,
                false,
                false,
                Local::new()
            )
        );
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::with_origin(
                TestWithIsolate::new_string(self, c"throw new Error()".p()),
                origin,
                Ptr::null(),
                Ptr::null()
            )
        );
        let fun = Ptr::to(&mut ScriptCompiler::compile_function(
            self.context(),
            script_source.p(),
            0,
            Ptr::null(),
            0,
            Ptr::null(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        expect_true!(
            !fun.base.is_empty(),
            c"../../test/unittests/compiler/compiler-unittest.cc",
            c"!fun.IsEmpty()",
            626
        );
        let fun_i = cast::<JSFunction, JSReceiver, _, Handle_2<JSFunction>>(Utils::open_handle_function(fun.deref()));
        expect_true!(
            is_shared_function_info_heap_object(fun_i.shared().base),
            c"../../test/unittests/compiler/compiler-unittest.cc",
            c"IsSharedFunctionInfo(fun_i->shared())",
            628
        );
        expect_true!(Utils::to_local_object(direct_handle_tagged(cast::<Script, HeapObject, _, Tagged<Script>>(fun_i.shared().script()).name(), TestWithIsolate::i_isolate(self))).strict_equals(Local::from_local(TestWithIsolate::new_string(self, c"test".p()))), c"../../test/unittests/compiler/compiler-unittest.cc", c"Utils::ToLocal(i::direct_handle( i::Cast<i::Script>(fun_i->shared()->script())->name(), i_isolate())) ->StrictEquals(NewString(\"test\"))", 633);
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        TestWithIsolate::isolate(self).set_capture_stack_trace_for_uncaught_exceptions(true, 10, StackTrace::OVERVIEW);
        expect_true!(
            fun.call(self.context(), Local::from_local_object(self.context().global()), 0, Ptr::null()).is_empty(),
            c"../../test/unittests/compiler/compiler-unittest.cc",
            c"fun->Call(context(), context()->Global(), 0, nullptr).IsEmpty()",
            636
        );
        expect_true!(
            try_catch.has_caught(),
            c"../../test/unittests/compiler/compiler-unittest.cc",
            c"try_catch.HasCaught()",
            637
        );
        expect_true!(
            !try_catch.exception().base.is_empty(),
            c"../../test/unittests/compiler/compiler-unittest.cc",
            c"!try_catch.Exception().IsEmpty()",
            638
        );
        let stack = Exception::get_stack_trace(try_catch.exception());
        expect_true!(
            !stack.base.is_empty(),
            c"../../test/unittests/compiler/compiler-unittest.cc",
            c"!stack.IsEmpty()",
            641
        );
        expect_gt!(
            Ptr::to(&mut stack.get_frame_count()),
            Ptr::to(&mut 0),
            c"stack->GetFrameCount()",
            c"0",
            c"../../test/unittests/compiler/compiler-unittest.cc",
            642
        );
        let frame = stack.get_frame(TestWithIsolate::isolate(self), 0);
        expect_eq!(
            Ptr::to(&mut 23),
            Ptr::to(&mut frame.get_line_number()),
            i32,
            i32,
            c"23",
            c"frame->GetLineNumber()",
            c"../../test/unittests/compiler/compiler-unittest.cc",
            644
        );
        expect_eq_2!(
            Ptr::to(&mut 42usize.wrapping_add(6)),
            Ptr::to(&mut (frame.get_column() as u32)),
            usize,
            u32,
            c"42 + strlen(\"throw \")",
            c"static_cast<unsigned>(frame->GetColumn())",
            c"../../test/unittests/compiler/compiler-unittest.cc",
            645
        );
    }
}

pub static COMPILER_TEST_COMPILE_FUNCTION_SCRIPT_ORIGIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_compile_function_script_origin_test_test_info() {
    *COMPILER_TEST_COMPILE_FUNCTION_SCRIPT_ORIGIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompilerTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompileFunctionScriptOrigin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/compiler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 618)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 618), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 618), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompilerTestCompileFunctionScriptOriginTest>(TestFactoryImpl::<CompilerTestCompileFunctionScriptOriginTest>::new_compiler_test_compile_function_script_origin_test())).0).release().cast())
    };
}

impl CompilerTestCompileFunctionScriptOriginTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPILER_TEST_COMPILE_FUNCTION_SCRIPT_ORIGIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestCompileFunctionScriptOriginTestVtable {
    pub destroy: unsafe fn(*mut CompilerTestCompileFunctionScriptOriginTest),
    pub delete: unsafe fn(*mut CompilerTestCompileFunctionScriptOriginTest),
    pub set_up: unsafe fn(*mut CompilerTestCompileFunctionScriptOriginTest),
    pub tear_down: unsafe fn(*mut CompilerTestCompileFunctionScriptOriginTest),
    pub test_body: unsafe fn(*mut CompilerTestCompileFunctionScriptOriginTest),
    pub setup: unsafe fn(*mut CompilerTestCompileFunctionScriptOriginTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILER_TEST_COMPILE_FUNCTION_SCRIPT_ORIGIN_TEST_VTABLE: rt::Const<(
    rt::VTable<CompilerTestCompileFunctionScriptOriginTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompilerTestCompileFunctionScriptOriginTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestCompileFunctionFunctionToStringTest {
    pub base: TestWithContext,
}

rt::derives!(CompilerTestCompileFunctionFunctionToStringTest, base: TestWithContext);

impl CompilerTestCompileFunctionFunctionToStringTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        // Regression test for v8:6190
        {
            rt::local!(
                origin = ScriptOrigin::construct(
                    Local::from_local(TestWithIsolate::new_string(self, c"test".p())),
                    22,
                    41,
                    false,
                    -1,
                    Local::new(),
                    false,
                    false,
                    false,
                    Local::new()
                )
            );
            rt::scoped!(
                ScriptCompilerSource,
                script_source = ScriptCompilerSource::with_origin(
                    TestWithIsolate::new_string(self, c"return event".p()),
                    origin,
                    Ptr::null(),
                    Ptr::null()
                )
            );
            let mut params: [Local<v8_primitive::String>; 1] = [TestWithIsolate::new_string(self, c"event".p())];
            rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
            let maybe_fun = ScriptCompiler::compile_function(
                self.context(),
                script_source.p(),
                arraysize!(params),
                params.p().cast(),
                0,
                Ptr::null(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            );
            check_not_caught!(self, self.context(), try_catch);
            let fun = maybe_fun.to_local_checked();
            expect_true!(
                !fun.base.is_empty(),
                c"../../test/unittests/compiler/compiler-unittest.cc",
                c"!fun.IsEmpty()",
                679
            );
            expect_true!(
                !try_catch.has_caught(),
                c"../../test/unittests/compiler/compiler-unittest.cc",
                c"!try_catch.HasCaught()",
                680
            );
            let result = Ptr::to(&mut fun.to_string(self.context())).to_local_checked();
            let expected = TestWithIsolate::new_string(self, c"function (event) {\nreturn event\n}".p());
            expect_true_2!(
                Ptr::to(&mut expected.equals(self.context(), Local::from_local(result))).from_just_move(),
                c"../../test/unittests/compiler/compiler-unittest.cc",
                c"expected->Equals(context(), result).FromJust()",
                686
            );
        }
        // With no parameters:
        {
            rt::local!(
                origin = ScriptOrigin::construct(
                    Local::from_local(TestWithIsolate::new_string(self, c"test".p())),
                    17,
                    31,
                    false,
                    -1,
                    Local::new(),
                    false,
                    false,
                    false,
                    Local::new()
                )
            );
            rt::scoped!(
                ScriptCompilerSource,
                script_source = ScriptCompilerSource::with_origin(
                    TestWithIsolate::new_string(self, c"return 0".p()),
                    origin,
                    Ptr::null(),
                    Ptr::null()
                )
            );
            rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
            let maybe_fun = ScriptCompiler::compile_function(
                self.context(),
                script_source.p(),
                0,
                Ptr::null(),
                0,
                Ptr::null(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            );
            check_not_caught!(self, self.context(), try_catch);
            let fun = maybe_fun.to_local_checked();
            expect_true!(
                !fun.base.is_empty(),
                c"../../test/unittests/compiler/compiler-unittest.cc",
                c"!fun.IsEmpty()",
                702
            );
            expect_true!(
                !try_catch.has_caught(),
                c"../../test/unittests/compiler/compiler-unittest.cc",
                c"!try_catch.HasCaught()",
                703
            );
            let result = Ptr::to(&mut fun.to_string(self.context())).to_local_checked();
            let expected = TestWithIsolate::new_string(self, c"function () {\nreturn 0\n}".p());
            expect_true_2!(
                Ptr::to(&mut expected.equals(self.context(), Local::from_local(result))).from_just_move(),
                c"../../test/unittests/compiler/compiler-unittest.cc",
                c"expected->Equals(context(), result).FromJust()",
                709
            );
        }
        // With a name:
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(TestWithIsolate::new_string(self, c"test".p())),
                17,
                31,
                false,
                -1,
                Local::new(),
                false,
                false,
                false,
                Local::new()
            )
        );
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::with_origin(
                TestWithIsolate::new_string(self, c"return 0".p()),
                origin,
                Ptr::null(),
                Ptr::null()
            )
        );
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        let maybe_fun = ScriptCompiler::compile_function(
            self.context(),
            script_source.p(),
            0,
            Ptr::null(),
            0,
            Ptr::null(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        );
        check_not_caught!(self, self.context(), try_catch);
        let fun = maybe_fun.to_local_checked();
        expect_true!(
            !fun.base.is_empty(),
            c"../../test/unittests/compiler/compiler-unittest.cc",
            c"!fun.IsEmpty()",
            725
        );
        expect_true!(
            !try_catch.has_caught(),
            c"../../test/unittests/compiler/compiler-unittest.cc",
            c"!try_catch.HasCaught()",
            726
        );
        fun.set_name(TestWithIsolate::new_string(self, c"onclick".p()));
        let result = Ptr::to(&mut fun.to_string(self.context())).to_local_checked();
        let expected = TestWithIsolate::new_string(self, c"function onclick() {\nreturn 0\n}".p());
        expect_true_2!(
            Ptr::to(&mut expected.equals(self.context(), Local::from_local(result))).from_just_move(),
            c"../../test/unittests/compiler/compiler-unittest.cc",
            c"expected->Equals(context(), result).FromJust()",
            735
        );
    }
}

pub static COMPILER_TEST_COMPILE_FUNCTION_FUNCTION_TO_STRING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_compiler_test_compile_function_function_to_string_test_test_info() {
    *COMPILER_TEST_COMPILE_FUNCTION_FUNCTION_TO_STRING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompilerTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompileFunctionFunctionToString".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/compiler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 648)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 648), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 648), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompilerTestCompileFunctionFunctionToStringTest>(TestFactoryImpl::<CompilerTestCompileFunctionFunctionToStringTest>::new_compiler_test_compile_function_function_to_string_test())).0).release().cast())
    };
}

impl CompilerTestCompileFunctionFunctionToStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPILER_TEST_COMPILE_FUNCTION_FUNCTION_TO_STRING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestCompileFunctionFunctionToStringTestVtable {
    pub destroy: unsafe fn(*mut CompilerTestCompileFunctionFunctionToStringTest),
    pub delete: unsafe fn(*mut CompilerTestCompileFunctionFunctionToStringTest),
    pub set_up: unsafe fn(*mut CompilerTestCompileFunctionFunctionToStringTest),
    pub tear_down: unsafe fn(*mut CompilerTestCompileFunctionFunctionToStringTest),
    pub test_body: unsafe fn(*mut CompilerTestCompileFunctionFunctionToStringTest),
    pub setup: unsafe fn(*mut CompilerTestCompileFunctionFunctionToStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILER_TEST_COMPILE_FUNCTION_FUNCTION_TO_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<CompilerTestCompileFunctionFunctionToStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompilerTestCompileFunctionFunctionToStringTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

macro_rules! check_not_caught {
    ($this:expr, $__local_context:expr, $try_catch:expr) => {
        let op = c"v8::ScriptCompiler::CompileFunction".p();
        if $try_catch.has_caught() {
            rt::object!(
                crate::include::v8_primitive::Utf8Value,
                error = crate::include::v8_primitive::Utf8Value::construct(
                    crate::test_::unittests::test_utils::TestWithIsolate::isolate($this),
                    crate::include::v8_local_handle::Local::from_local(
                        Ptr::to(&mut $try_catch.exception().to_string($__local_context)).to_local_checked()
                    )
                )
            );
            crate::src::base::logging::v8_fatal(
                c"Unexpected exception thrown during %s:\n\t%s\n".p(),
                rt::va!(op, (*error).deref_mut()),
            );
        }
    };
}
pub(crate) use check_not_caught;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestInvocationCountTest {
    pub base: TestWithContext,
}

rt::derives!(CompilerTestInvocationCountTest, base: TestWithContext);

impl CompilerTestInvocationCountTest {
    pub unsafe fn test_body(&self) {
        if V8_FLAGS.lite_mode.to_value() {
            return;
        }
        V8_FLAGS.allow_natives_syntax.set(true);
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        TestWithIsolate::run_js(self, c"function bar() {};%EnsureFeedbackVectorForFunction(bar);function foo() { return bar(); };%EnsureFeedbackVectorForFunction(foo);foo();".p());
        let foo = cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(get_global_property(c"foo".p()));
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut foo.feedback_vector().invocation_count()),
            i32,
            i32,
            c"1",
            c"foo->feedback_vector()->invocation_count()",
            c"../../test/unittests/compiler/compiler-unittest.cc",
            753
        );
        TestWithIsolate::run_js(self, c"foo()".p());
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut foo.feedback_vector().invocation_count()),
            i32,
            i32,
            c"2",
            c"foo->feedback_vector()->invocation_count()",
            c"../../test/unittests/compiler/compiler-unittest.cc",
            755
        );
        TestWithIsolate::run_js(self, c"bar()".p());
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut foo.feedback_vector().invocation_count()),
            i32,
            i32,
            c"2",
            c"foo->feedback_vector()->invocation_count()",
            c"../../test/unittests/compiler/compiler-unittest.cc",
            757
        );
        TestWithIsolate::run_js(self, c"foo(); foo()".p());
        expect_eq_2!(
            Ptr::to(&mut 4),
            Ptr::to(&mut foo.feedback_vector().invocation_count()),
            i32,
            i32,
            c"4",
            c"foo->feedback_vector()->invocation_count()",
            c"../../test/unittests/compiler/compiler-unittest.cc",
            759
        );
    }
}

pub static COMPILER_TEST_INVOCATION_COUNT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_invocation_count_test_test_info() {
    *COMPILER_TEST_INVOCATION_COUNT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CompilerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"InvocationCount".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/compiler-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    741,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".p(),
                741,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".p(),
                741,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCompilerTestInvocationCountTest>(
                    TestFactoryImpl::<CompilerTestInvocationCountTest>::new_compiler_test_invocation_count_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CompilerTestInvocationCountTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(COMPILER_TEST_INVOCATION_COUNT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestInvocationCountTestVtable {
    pub destroy: unsafe fn(*mut CompilerTestInvocationCountTest),
    pub delete: unsafe fn(*mut CompilerTestInvocationCountTest),
    pub set_up: unsafe fn(*mut CompilerTestInvocationCountTest),
    pub tear_down: unsafe fn(*mut CompilerTestInvocationCountTest),
    pub test_body: unsafe fn(*mut CompilerTestInvocationCountTest),
    pub setup: unsafe fn(*mut CompilerTestInvocationCountTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILER_TEST_INVOCATION_COUNT_TEST_VTABLE: rt::Const<(rt::VTable<CompilerTestInvocationCountTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CompilerTestInvocationCountTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestShallowEagerCompilationTest {
    pub base: TestWithContext,
}

rt::derives!(CompilerTestShallowEagerCompilationTest, base: TestWithContext);

impl CompilerTestShallowEagerCompilationTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let source = TestWithIsolate::new_string(self, c"function f(x) {  return x + x;}f(2)".p());
        rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::new(source, Ptr::null(), Ptr::null()));
        let script = Ptr::to(&mut ScriptCompiler::compile(
            self.context(),
            script_source.p(),
            ScriptCompiler::EAGER_COMPILE,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        rt::object!(
            no_compile_expected = DisallowCompilation::construct_with_isolate(TestWithIsolate::i_isolate(self))
        );
        let result = Ptr::to(&mut script.run(self.context())).to_local_checked();
        expect_eq_2!(
            Ptr::to(&mut 4),
            Ptr::to(&mut Ptr::to(&mut result.int32_value(self.context())).from_just_move()),
            i32,
            i32,
            c"4",
            c"result->Int32Value(context()).FromJust()",
            c"../../test/unittests/compiler/compiler-unittest.cc",
            777
        );
    }
}

pub static COMPILER_TEST_SHALLOW_EAGER_COMPILATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_shallow_eager_compilation_test_test_info() {
    *COMPILER_TEST_SHALLOW_EAGER_COMPILATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompilerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ShallowEagerCompilation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/compiler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 762)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 762), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 762), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompilerTestShallowEagerCompilationTest>(TestFactoryImpl::<CompilerTestShallowEagerCompilationTest>::new_compiler_test_shallow_eager_compilation_test())).0).release().cast())
    };
}

impl CompilerTestShallowEagerCompilationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPILER_TEST_SHALLOW_EAGER_COMPILATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestShallowEagerCompilationTestVtable {
    pub destroy: unsafe fn(*mut CompilerTestShallowEagerCompilationTest),
    pub delete: unsafe fn(*mut CompilerTestShallowEagerCompilationTest),
    pub set_up: unsafe fn(*mut CompilerTestShallowEagerCompilationTest),
    pub tear_down: unsafe fn(*mut CompilerTestShallowEagerCompilationTest),
    pub test_body: unsafe fn(*mut CompilerTestShallowEagerCompilationTest),
    pub setup: unsafe fn(*mut CompilerTestShallowEagerCompilationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILER_TEST_SHALLOW_EAGER_COMPILATION_TEST_VTABLE: rt::Const<(
    rt::VTable<CompilerTestShallowEagerCompilationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompilerTestShallowEagerCompilationTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestDeepEagerCompilationTest {
    pub base: TestWithContext,
}

rt::derives!(CompilerTestDeepEagerCompilationTest, base: TestWithContext);

impl CompilerTestDeepEagerCompilationTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let source = TestWithIsolate::new_string(self, c"function f(x) {  function g(x) {    function h(x) {      return x ** x;    }    return h(x) * h(x);  }  return g(x) + g(x);}f(2)".p());
        rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::new(source, Ptr::null(), Ptr::null()));
        let script = Ptr::to(&mut ScriptCompiler::compile(
            self.context(),
            script_source.p(),
            ScriptCompiler::EAGER_COMPILE,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        rt::object!(
            no_compile_expected = DisallowCompilation::construct_with_isolate(TestWithIsolate::i_isolate(self))
        );
        let result = Ptr::to(&mut script.run(self.context())).to_local_checked();
        expect_eq_2!(
            Ptr::to(&mut 32),
            Ptr::to(&mut Ptr::to(&mut result.int32_value(self.context())).from_just_move()),
            i32,
            i32,
            c"32",
            c"result->Int32Value(context()).FromJust()",
            c"../../test/unittests/compiler/compiler-unittest.cc",
            802
        );
    }
}

pub static COMPILER_TEST_DEEP_EAGER_COMPILATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_deep_eager_compilation_test_test_info() {
    *COMPILER_TEST_DEEP_EAGER_COMPILATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompilerTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeepEagerCompilation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/compiler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 781)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 781), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 781), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompilerTestDeepEagerCompilationTest>(TestFactoryImpl::<CompilerTestDeepEagerCompilationTest>::new_compiler_test_deep_eager_compilation_test())).0).release().cast())
    };
}

impl CompilerTestDeepEagerCompilationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(COMPILER_TEST_DEEP_EAGER_COMPILATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestDeepEagerCompilationTestVtable {
    pub destroy: unsafe fn(*mut CompilerTestDeepEagerCompilationTest),
    pub delete: unsafe fn(*mut CompilerTestDeepEagerCompilationTest),
    pub set_up: unsafe fn(*mut CompilerTestDeepEagerCompilationTest),
    pub tear_down: unsafe fn(*mut CompilerTestDeepEagerCompilationTest),
    pub test_body: unsafe fn(*mut CompilerTestDeepEagerCompilationTest),
    pub setup: unsafe fn(*mut CompilerTestDeepEagerCompilationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILER_TEST_DEEP_EAGER_COMPILATION_TEST_VTABLE: rt::Const<(
    rt::VTable<CompilerTestDeepEagerCompilationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompilerTestDeepEagerCompilationTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestDeepEagerCompilationPeakMemoryTest {
    pub base: TestWithContext,
}

rt::derives!(CompilerTestDeepEagerCompilationPeakMemoryTest, base: TestWithContext);

impl CompilerTestDeepEagerCompilationPeakMemoryTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let source = TestWithIsolate::new_string(self, c"function f() {  function g1() {    function h1() {      function i1() {}      function i2() {}    }    function h2() {      function i1() {}      function i2() {}    }  }  function g2() {    function h1() {      function i1() {}      function i2() {}    }    function h2() {      function i1() {}      function i2() {}    }  }}".p());
        rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::new(source, Ptr::null(), Ptr::null()));
        TestWithIsolate::i_isolate(self).compilation_cache().disable_script_and_eval();
        rt::local!(heap_statistics = HeapStatistics::construct());
        TestWithIsolate::isolate(self).get_heap_statistics(heap_statistics);
        let peak_mem_after_init = heap_statistics.peak_malloced_memory();
        rt::printf(c"peak memory after init:          %8zu\n".p(), rt::va!(peak_mem_after_init));
        // Peak memory during lazy compilation should converge to the same value
        // (usually after 1-2 iterations).
        rt::scoped!(vector<usize, allocator<usize>>, peak_mem_after_lazy_compile = vector::<usize, allocator<usize>>::new());
        let num_lazy_compiles: i32 = 5;
        for _ in 0..num_lazy_compiles {
            Ptr::to(&mut ScriptCompiler::compile(
                self.context(),
                script_source.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            TestWithIsolate::isolate(self).get_heap_statistics(heap_statistics);
            let peak_mem = heap_statistics.peak_malloced_memory();
            rt::printf(c"peak memory after lazy compile:  %8zu\n".p(), rt::va!(peak_mem));
            peak_mem_after_lazy_compile.push_back_copy_usize_2(peak_mem);
        }
        let peak_mem_after_first_lazy_compile = *peak_mem_after_lazy_compile.index_mut(0);
        let peak_mem_after_second_to_last_lazy_compile =
            *peak_mem_after_lazy_compile.index_mut((num_lazy_compiles - 2) as usize);
        let peak_mem_after_last_lazy_compile = *peak_mem_after_lazy_compile.index_mut((num_lazy_compiles - 1) as usize);
        Ptr::to(&mut ScriptCompiler::compile(
            self.context(),
            script_source.p(),
            ScriptCompiler::EAGER_COMPILE,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        TestWithIsolate::isolate(self).get_heap_statistics(heap_statistics);
        let peak_mem_after_eager_compile = heap_statistics.peak_malloced_memory();
        rt::printf(c"peak memory after eager compile: %8zu\n".p(), rt::va!(peak_mem_after_eager_compile));
        expect_le!(
            peak_mem_after_init.p(),
            peak_mem_after_first_lazy_compile.p(),
            c"peak_mem_after_init",
            c"peak_mem_after_first_lazy_compile",
            c"../../test/unittests/compiler/compiler-unittest.cc",
            868
        );
        expect_eq!(
            peak_mem_after_second_to_last_lazy_compile.p(),
            peak_mem_after_last_lazy_compile.p(),
            usize,
            usize,
            c"peak_mem_after_second_to_last_lazy_compile",
            c"peak_mem_after_last_lazy_compile",
            c"../../test/unittests/compiler/compiler-unittest.cc",
            870
        );
        expect_le!(
            peak_mem_after_last_lazy_compile.p(),
            peak_mem_after_eager_compile.p(),
            c"peak_mem_after_last_lazy_compile",
            c"peak_mem_after_eager_compile",
            c"../../test/unittests/compiler/compiler-unittest.cc",
            871
        );
        // Check that eager compilation does not cause significantly higher (+100%)
        // peak memory than lazy compilation.
        expect_le_2!(
            Ptr::to(&mut peak_mem_after_eager_compile.wrapping_sub(peak_mem_after_last_lazy_compile)),
            peak_mem_after_last_lazy_compile.p(),
            c"peak_mem_after_eager_compile - peak_mem_after_last_lazy_compile",
            c"peak_mem_after_last_lazy_compile",
            c"../../test/unittests/compiler/compiler-unittest.cc",
            875
        );
    }
}

pub static COMPILER_TEST_DEEP_EAGER_COMPILATION_PEAK_MEMORY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_compiler_test_deep_eager_compilation_peak_memory_test_test_info() {
    *COMPILER_TEST_DEEP_EAGER_COMPILATION_PEAK_MEMORY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompilerTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeepEagerCompilationPeakMemory".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/compiler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 806)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 806), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 806), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompilerTestDeepEagerCompilationPeakMemoryTest>(TestFactoryImpl::<CompilerTestDeepEagerCompilationPeakMemoryTest>::new_compiler_test_deep_eager_compilation_peak_memory_test())).0).release().cast())
    };
}

impl CompilerTestDeepEagerCompilationPeakMemoryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPILER_TEST_DEEP_EAGER_COMPILATION_PEAK_MEMORY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestDeepEagerCompilationPeakMemoryTestVtable {
    pub destroy: unsafe fn(*mut CompilerTestDeepEagerCompilationPeakMemoryTest),
    pub delete: unsafe fn(*mut CompilerTestDeepEagerCompilationPeakMemoryTest),
    pub set_up: unsafe fn(*mut CompilerTestDeepEagerCompilationPeakMemoryTest),
    pub tear_down: unsafe fn(*mut CompilerTestDeepEagerCompilationPeakMemoryTest),
    pub test_body: unsafe fn(*mut CompilerTestDeepEagerCompilationPeakMemoryTest),
    pub setup: unsafe fn(*mut CompilerTestDeepEagerCompilationPeakMemoryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILER_TEST_DEEP_EAGER_COMPILATION_PEAK_MEMORY_TEST_VTABLE: rt::Const<(
    rt::VTable<CompilerTestDeepEagerCompilationPeakMemoryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompilerTestDeepEagerCompilationPeakMemoryTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestFailedConcurrentCompileReleasesZonesTest {
    pub base: TestWithContext,
}

rt::derives!(CompilerTestFailedConcurrentCompileReleasesZonesTest, base: TestWithContext);

impl CompilerTestFailedConcurrentCompileReleasesZonesTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.turbofan.to_value() || !TestWithIsolate::i_isolate(self).concurrent_recompilation_enabled() {
            return;
        }
        V8_FLAGS.allow_natives_syntax.set(true);
        V8_FLAGS.compilation_cache.set(false);
        V8_FLAGS.use_osr.set(false);
        V8_FLAGS.parallel_compile_tasks_for_eager_toplevel.set(false);
        V8_FLAGS.parallel_compile_tasks_for_lazy.set(false);
        V8_FLAGS.turbo_filter.set(c"wide_target".p());
        V8_FLAGS.maglev_filter.set(c"wide_target".p());
        V8_FLAGS.baseline_batch_compilation.set(false);
        // Keeping 1100 distinct values live across an earlier non-inlined call `cb()`
        // forces > 1024 spill slots (> 4KB on both 32-bit and 64-bit targets, even
        // with --turbo-instruction-scheduling), causing register allocation to bail
        // out while keeping bytecode small enough to enter concurrent compilation.
        // Build the source in C++ so no JS helper callbacks tier up concurrently.
        rt::object!(js_stream = ostringstream::construct());
        print_str(js_stream.cast(), c"{\n  function cb() { return arguments.length; }\n  %NeverOptimizeFunction(cb);\n  function wide_target(x, p) {\n    let result = 0;\n    for (let i = 0; i < 10; ++i) {\n      if (x < 0) {\n".p());
        for k in 0..1100i32 {
            print_str(
                print_str(print_str(js_stream.cast(), c"        const v".p()).shl_i32(k), c" = p ^ ".p())
                    .shl_i32(k + 1),
                c";\n".p(),
            );
        }
        print_str(js_stream.cast(), c"        cb();\n        return cb(".p());
        for k in 0..1100i32 {
            if k > 0 {
                print_str(js_stream.cast(), c",".p());
            }
            print_str(js_stream.cast(), c"v".p()).shl_i32(k);
        }
        print_str(js_stream.cast(), c");\n      }\n      result = (x + i) | 0;\n    }\n    return result;\n  }\n  %PrepareFunctionForOptimization(wide_target);\n  wide_target(-1, 1);\n  wide_target(1, 1);\n  globalThis.wide_target = wide_target;\n}\n".p());
        rt::object!(string, mut js_source = js_stream.str());
        let js_source = js_source.p();
        let prepare_wide_target = move || -> DirectHandle<JSFunction> {
            rt::object!(no_turbo = FlagScope::<Ptr<i8>>::construct(V8_FLAGS.p().turbo_filter.p(), c"~".p()));
            rt::object!(no_maglev = FlagScope::<Ptr<i8>>::construct(V8_FLAGS.p().maglev_filter.p(), c"~".p()));
            TestWithIsolate::run_js(self, js_source.c_str());
            TestWithIsolate::i_isolate(self).wait_for_concurrent_optimization_jobs();
            cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(get_global_property(c"wide_target".p()))
        };
        {
            rt::object!(maglev = FlagScope::<bool>::construct(V8_FLAGS.p().maglev.p(), false));
            let mut t = rt::room!([bool; 2]);
            *t.p().cast::<bool>().m() = false;
            *t.p().cast::<bool>().add(1).m() = true;
            let range = initializer_list::<bool>::of(t.p().raw());
            for turbolev in rt::values(range.begin(), range.end()) {
                rt::object!(turbolev_scope = FlagScope::<bool>::construct(V8_FLAGS.p().turbolev.p(), turbolev));
                let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
                let wide: DirectHandle<JSFunction> = prepare_wide_target();
                TestWithIsolate::i_isolate(self).optimizing_compile_dispatcher().set_finalize(false);
                Compiler::compile_optimized(
                    TestWithIsolate::i_isolate(self),
                    wide,
                    ConcurrencyMode::Concurrent,
                    CodeKind::TURBOFAN_JS,
                );
                TestWithIsolate::i_isolate(self).optimizing_compile_dispatcher().wait_until_compilation_jobs_done();
                // The failed job is now sitting in OptimizingCompileDispatcher's output
                // queue waiting for main-thread finalization. Trigger a GC to verify
                // CanonicalHandlesMap unregistered its GCRootsProvider before zone
                // teardown, and check that no compiler zones are retained while queued.
                assert_true!(
                    TestWithIsolate::i_isolate(self).optimizing_compile_dispatcher().has_jobs(),
                    c"../../test/unittests/compiler/compiler-unittest.cc",
                    c"i_isolate()->optimizing_compile_dispatcher()->HasJobs()",
                    961
                );
                TestWithIsolate::invoke_major_gc(self, Ptr::null());
                let queued_zone_bytes = TestWithIsolate::i_isolate(self).allocator().get_current_memory_usage();
                TestWithIsolate::i_isolate(self).optimizing_compile_dispatcher().install_optimized_functions();
                TestWithIsolate::i_isolate(self).optimizing_compile_dispatcher().set_finalize(true);
                let finalized_zone_bytes = TestWithIsolate::i_isolate(self).allocator().get_current_memory_usage();
                expect_eq_2!(
                    queued_zone_bytes.p(),
                    finalized_zone_bytes.p(),
                    usize,
                    usize,
                    c"queued_zone_bytes",
                    c"finalized_zone_bytes",
                    c"../../test/unittests/compiler/compiler-unittest.cc",
                    969
                );
            }
        }
        if TestWithIsolate::i_isolate(self).maglev_concurrent_dispatcher().is_enabled() {
            rt::object!(maglev = FlagScope::<bool>::construct(V8_FLAGS.p().maglev.p(), true));
            rt::object!(
                destroy_sync = FlagScope::<bool>::construct(V8_FLAGS.p().maglev_destroy_on_background.p(), false)
            );
            let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
            let wide: DirectHandle<JSFunction> = prepare_wide_target();
            Compiler::compile_optimized(
                TestWithIsolate::i_isolate(self),
                wide,
                ConcurrencyMode::Concurrent,
                CodeKind::MAGLEV,
            );
            TestWithIsolate::i_isolate(self).maglev_concurrent_dispatcher().await_compile_jobs();
            assert_true!(
                wide.tiering_in_progress(),
                c"../../test/unittests/compiler/compiler-unittest.cc",
                c"wide->tiering_in_progress()",
                984
            );
            TestWithIsolate::invoke_major_gc(self, Ptr::null());
            let queued_zone_bytes = TestWithIsolate::i_isolate(self).allocator().get_current_memory_usage();
            TestWithIsolate::i_isolate(self).maglev_concurrent_dispatcher().finalize_finished_jobs();
            TestWithIsolate::i_isolate(self).stack_guard().clear_install_maglev_code();
            expect_false!(
                wide.tiering_in_progress(),
                c"../../test/unittests/compiler/compiler-unittest.cc",
                c"wide->tiering_in_progress()",
                990
            );
            let finalized_zone_bytes = TestWithIsolate::i_isolate(self).allocator().get_current_memory_usage();
            expect_eq_2!(
                queued_zone_bytes.p(),
                finalized_zone_bytes.p(),
                usize,
                usize,
                c"queued_zone_bytes",
                c"finalized_zone_bytes",
                c"../../test/unittests/compiler/compiler-unittest.cc",
                993
            );
        }
    }
}

pub static COMPILER_TEST_FAILED_CONCURRENT_COMPILE_RELEASES_ZONES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_compiler_test_failed_concurrent_compile_releases_zones_test_test_info() {
    *COMPILER_TEST_FAILED_CONCURRENT_COMPILE_RELEASES_ZONES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompilerTest".p(), rt::zeroed!(allocator<i8>))).0), c"FailedConcurrentCompileReleasesZones".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/compiler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 878)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 878), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 878), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompilerTestFailedConcurrentCompileReleasesZonesTest>(TestFactoryImpl::<CompilerTestFailedConcurrentCompileReleasesZonesTest>::new_compiler_test_failed_concurrent_compile_releases_zones_test())).0).release().cast())
    };
}

impl CompilerTestFailedConcurrentCompileReleasesZonesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPILER_TEST_FAILED_CONCURRENT_COMPILE_RELEASES_ZONES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestFailedConcurrentCompileReleasesZonesTestVtable {
    pub destroy: unsafe fn(*mut CompilerTestFailedConcurrentCompileReleasesZonesTest),
    pub delete: unsafe fn(*mut CompilerTestFailedConcurrentCompileReleasesZonesTest),
    pub set_up: unsafe fn(*mut CompilerTestFailedConcurrentCompileReleasesZonesTest),
    pub tear_down: unsafe fn(*mut CompilerTestFailedConcurrentCompileReleasesZonesTest),
    pub test_body: unsafe fn(*mut CompilerTestFailedConcurrentCompileReleasesZonesTest),
    pub setup:
        unsafe fn(*mut CompilerTestFailedConcurrentCompileReleasesZonesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILER_TEST_FAILED_CONCURRENT_COMPILE_RELEASES_ZONES_TEST_VTABLE: rt::Const<(
    rt::VTable<CompilerTestFailedConcurrentCompileReleasesZonesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompilerTestFailedConcurrentCompileReleasesZonesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// Dummy external source stream which returns the whole source in one go.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummySourceStream {
    pub base: ExternalSourceStream,
    pub source_length: i32,
    pub source_buffer: Ptr<i8>,
    pub done: bool,
}

rt::derives!(DummySourceStream, base: ExternalSourceStream);

impl DummySourceStream {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DummySourceStreamVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { ExternalSourceStream::destroy(self); }

    #[inline]
    pub unsafe fn new(source: Ptr<i8>) -> Self {
        let mut this =
            Self { base: ExternalSourceStream::new(), source_length: 0, source_buffer: Ptr::null(), done: false };
        this.vptr = Ptr::new(rt::table!(DUMMY_SOURCE_STREAM_VTABLE));
        this.source_length = rt::strlen(source) as i32;
        this.source_buffer = source;
        this
    }

    #[inline]
    pub unsafe fn get_more_data(&self, dest: Ptr<Ptr<u8>>) -> usize {
        if self.done {
            return 0;
        }
        let buf =
            rt::operator_new_array(rt::array_size::<u8>(self.source_length.wrapping_add(1) as usize, 0)).cast::<u8>();
        rt::memcpy(
            buf.cast::<rt::c_void>(),
            self.source_buffer.cast::<rt::c_void>(),
            self.source_length.wrapping_add(1) as usize,
        );
        *dest.m() = buf;
        self.m().done = true;
        self.source_length as usize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummySourceStreamVtable {
    pub destroy: unsafe fn(*mut DummySourceStream),
    pub delete: unsafe fn(*mut DummySourceStream),
    pub get_more_data: unsafe fn(*mut DummySourceStream, *mut Ptr<u8>) -> usize,
}

pub static DUMMY_SOURCE_STREAM_VTABLE: rt::Const<(rt::VTable<DummySourceStreamVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DummySourceStreamVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_more_data: |p0, p1| unsafe { (*p0).get_more_data(Ptr::new(p1)) },
        },
    },));

/// Tests that doing something that causes source positions to need to be
/// collected after a background compilation task has started does result in
/// source positions being collected.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestProfilerEnabledDuringBackgroundCompileTest {
    pub base: TestWithContext,
}

rt::derives!(CompilerTestProfilerEnabledDuringBackgroundCompileTest, base: TestWithContext);

impl CompilerTestProfilerEnabledDuringBackgroundCompileTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let source = c"var a = 0;".p();
        rt::object!(
            streamed_source = StreamedSource::construct_external_source_stream(
                unique_ptr::<ExternalSourceStream, default_delete<ExternalSourceStream>>::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(
                        make_unique::<_, unique_ptr<DummySourceStream, default_delete<DummySourceStream>>>(
                            DummySourceStream::new(source)
                        )
                    )
                    .0
                )),
                StreamedSourceEncoding::UTF8
            )
        );
        rt::scoped!(unique_ptr<ScriptStreamingTask, default_delete<ScriptStreamingTask>>, task = unique_ptr::<ScriptStreamingTask, default_delete<ScriptStreamingTask>>::with_ptr(ScriptCompiler::start_streaming(TestWithIsolate::isolate(self), streamed_source, ScriptType::Classic, ScriptCompiler::NO_COMPILE_OPTIONS, None, Ptr::null())));
        // Run the background compilation task. DummySourceStream::get_more_data won't
        // block, so it's OK to just join the background task.
        StreamerThread::start_thread_for_task_and_join(task.get());
        // Enable the CPU profiler.
        let cpu_profiler = CpuProfiler::make(
            TestWithIsolate::isolate(self),
            CpuProfilingNamingMode::StandardNaming,
            CpuProfilingLoggingMode::LazyLogging,
        );
        let profile = TestWithIsolate::new_string(self, c"profile".p());
        cpu_profiler.start_profiling(profile, false);
        // Finalize the background compilation task ensuring it completed
        // successfully.
        let script: Local<v8_script::Script> = {
            let mut t = rt::room!(ScriptOrigin);
            Ptr::to(&mut ScriptCompiler::compile_streamed_source(
                TestWithIsolate::isolate(self).get_current_context(),
                streamed_source,
                TestWithIsolate::new_string(self, source),
                {
                    t.construct(
                        Local::from_local(TestWithIsolate::new_string(self, c"foo".p())),
                        0,
                        0,
                        false,
                        -1,
                        Local::new(),
                        false,
                        false,
                        false,
                        Local::new(),
                    );
                    t.p()
                },
            ))
            .to_local_checked()
        };
        let obj = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_function(
            Utils::open_direct_handle_script(script.deref()),
        );
        expect_true!(
            cast::<JSFunction, Object, _, Tagged<JSFunction>>(obj.deref_object())
                .shared()
                .are_source_positions_available(TestWithIsolate::i_isolate(self)),
            c"../../test/unittests/compiler/compiler-unittest.cc",
            c"i::Cast<i::JSFunction>(*obj)->shared()->AreSourcePositionsAvailable( i_isolate())",
            1060
        );
        cpu_profiler.stop_profiling(profile);
    }
}

pub static COMPILER_TEST_PROFILER_ENABLED_DURING_BACKGROUND_COMPILE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_compiler_test_profiler_enabled_during_background_compile_test_test_info() {
    *COMPILER_TEST_PROFILER_ENABLED_DURING_BACKGROUND_COMPILE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompilerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ProfilerEnabledDuringBackgroundCompile".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/compiler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1030)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 1030), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 1030), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompilerTestProfilerEnabledDuringBackgroundCompileTest>(TestFactoryImpl::<CompilerTestProfilerEnabledDuringBackgroundCompileTest>::new_compiler_test_profiler_enabled_during_background_compile_test())).0).release().cast())
    };
}

impl CompilerTestProfilerEnabledDuringBackgroundCompileTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPILER_TEST_PROFILER_ENABLED_DURING_BACKGROUND_COMPILE_TEST_VTABLE));
        // Tests that doing something that causes source positions to need to be
        // collected after a background compilation task has started does result in
        // source positions being collected.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestProfilerEnabledDuringBackgroundCompileTestVtable {
    pub destroy: unsafe fn(*mut CompilerTestProfilerEnabledDuringBackgroundCompileTest),
    pub delete: unsafe fn(*mut CompilerTestProfilerEnabledDuringBackgroundCompileTest),
    pub set_up: unsafe fn(*mut CompilerTestProfilerEnabledDuringBackgroundCompileTest),
    pub tear_down: unsafe fn(*mut CompilerTestProfilerEnabledDuringBackgroundCompileTest),
    pub test_body: unsafe fn(*mut CompilerTestProfilerEnabledDuringBackgroundCompileTest),
    pub setup:
        unsafe fn(*mut CompilerTestProfilerEnabledDuringBackgroundCompileTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILER_TEST_PROFILER_ENABLED_DURING_BACKGROUND_COMPILE_TEST_VTABLE: rt::Const<(
    rt::VTable<CompilerTestProfilerEnabledDuringBackgroundCompileTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompilerTestProfilerEnabledDuringBackgroundCompileTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// Tests that a GC during merge doesn't break the merge.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundMergeTestGCDuringMergeTest {
    pub base: TestWithNativeContext,
}

rt::derives!(BackgroundMergeTestGCDuringMergeTest, base: TestWithNativeContext);

impl BackgroundMergeTestGCDuringMergeTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.verify_code_merge.set(true);
        let _handle_scope = rt::scoped(handles::HandleScope::new(self.isolate()));
        // f is compiled eagerly thanks to the IIFE hack.
        // f is compiled eagerly, so g's SFI exists. But, it is not compiled.
        // g isn't compiled, so h's SFI does not exist.
        let source = c"f = (function f(x) {  let b = x;  return function g() {    return function h() {      return b;    }  }})".p();
        let mut source_string = self
            .isolate()
            .factory()
            .new_string_from_utf8(string_view::from_value(source), AllocationType::Young)
            .to_handle_checked();
        let top_level_id: i32 = 0;
        let f_id: i32 = 1;
        let g_id: i32 = 2;
        let h_id: i32 = 3;
        // Compile the script once to warm up the compilation cache.
        let mut old_g = Handle_2::<JSFunction>::new();
        BackgroundMergeTestGCDuringMergeTestTestBodyClosure {
            this_: self.p(),
            source_string: source_string.p(),
            old_g: old_g.p(),
        }
        .call();
        let old_script = Handle_2::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(old_g.shared().script()),
            self.isolate(),
        );
        // Make sure bytecode is cleared...
        for _ in 0..3i32 {
            // We need to invoke GC without stack, otherwise some objects may not be
            // reclaimed because of conservative stack scanning.
            rt::object!(
                no_stack_scanning =
                    DisableConservativeStackScanningScopeForTesting::construct(self.isolate().heap_mut())
            );
            TestWithIsolate::invoke_major_gc(self, Ptr::null());
        }
        check!(!old_g.is_compiled(IsolateForSandbox::from_isolate(self.isolate())), c"!old_g->is_compiled(isolate())");
        // The top-level script should now be dead.
        check!(
            old_script.infos().get(top_level_id as u32).is_cleared_weak(),
            c"old_script->infos()->get(kTopLevelId).IsCleared()"
        );
        // f should still be alive by global reference.
        check!(!old_script.infos().get(f_id as u32).is_cleared_weak(), c"!old_script->infos()->get(kFId).IsCleared()");
        // g should be kept alive by our old_g handle.
        check!(!old_script.infos().get(g_id as u32).is_cleared_weak(), c"!old_script->infos()->get(kGId).IsCleared()");
        // h should be dead since g's bytecode was flushed.
        check!(old_script.infos().get(h_id as u32).is_cleared_weak(), c"old_script->infos()->get(kHId).IsCleared()");
        // Copy the old_script_infos WeakFixedArray, so that we can inspect it after
        // the merge mutated the original.
        let unmutated_old_script_list =
            self.isolate().factory().copy_weak_fixed_array(direct_handle_tagged(old_script.infos(), self.isolate()));
        let _scope = rt::scoped(handles::HandleScope::new(self.isolate()));
        rt::object!(streamed_source = ScriptStreamingData::construct(unique_ptr::<ExternalSourceStreamBase, default_delete<ExternalSourceStreamBase>>::from_unique_ptr_dummy_source_stream(Ptr::to(&mut rt::scoped(make_unique::<_, unique_ptr<DummySourceStream, default_delete<DummySourceStream>>>(DummySourceStream::new(source))).0)), StreamedSourceEncoding::UTF8));
        let mut details = CompilationDetails::new();
        streamed_source.task.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(make_unique_background_compile_task(
                streamed_source,
                self.isolate(),
                ScriptType::Classic,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                details.p(),
                None,
                Ptr::null(),
            ))
            .0,
        ));
        streamed_source.task.run_on_main_thread(self.isolate());
        let top_level_sfi: DirectHandle<SharedFunctionInfo>;
        {
            // Use a manual GC scope, because we want to test a GC in a very precise
            // spot in the merge.
            rt::object!(manual_gc = ManualGCScope::construct(self.isolate()));
            // There's one more reference to the old_g -- clear it so that nothing is
            // keeping it alive
            check!(
                !old_script.infos().get(g_id as u32).is_cleared_weak(),
                c"!old_script->infos()->get(kGId).IsCleared()"
            );
            check!(
                !unmutated_old_script_list.get(g_id as u32).is_cleared_weak(),
                c"!unmutated_old_script_list->get(kGId).IsCleared()"
            );
            old_g.patch_value(<Tagged<JSFunction>>::new());
            check!(
                !old_script.infos().get(f_id as u32).is_cleared_weak(),
                c"!old_script->infos()->get(kFId).IsCleared()"
            );
            BackgroundMergeTask::force_gc_during_next_merge_for_testing();
            top_level_sfi = <DirectHandle<SharedFunctionInfo>>::from_handle(
                streamed_source
                    .task
                    .finalize_script(
                        self.isolate(),
                        DirectHandle::from_handle(source_string),
                        Ptr::to(&mut ScriptDetails::new()),
                        MaybeDirectHandle::from_handle::<Script, _>(old_script),
                    )
                    .to_handle_checked(),
            );
            check!(
                !old_script.infos().get(f_id as u32).is_cleared_weak(),
                c"!old_script->infos()->get(kFId).IsCleared()"
            );
        }
        let _cmp = cmp_eq_impl_lhs_heap_object(top_level_sfi.script(), old_script.deref());
        rt::check!(_cmp, v8_fatal, c"top_level_sfi->script() == *old_script");
        let top_level: DirectHandle<JSFunction> = {
            rt::local!(
                t = JSFunctionBuilder::construct(
                    self.isolate(),
                    top_level_sfi,
                    <DirectHandle<Context>>::from_handle_native_context(self.isolate().native_context())
                )
            );
            <DirectHandle<JSFunction>>::from_handle(t.build())
        };
        let global = <DirectHandle<JSObject>>::with_object(
            <Tagged<JSObject>>::from_tagged(self.isolate().context().global_object()),
            self.isolate(),
        );
        let f = <DirectHandle<JSFunction>>::from_handle(cast::<JSFunction, Object, _, Handle_2<JSFunction>>(
            JSReceiver::get_property_str(self.isolate(), DirectHandle::from_direct_handle_js_object(global), c"f".p())
                .to_handle_checked_2(),
        ));
        // f should normally be compiled (with the old shared function info but the
        // new bytecode). However, the extra GCs in finalization might cause it to
        // be flushed, so we can't guarantee this check.
        // CHECK(f->is_compiled(isolate()));

        // Execute f to get g's SFI (no g bytecode yet)
        let g = <DirectHandle<JSFunction>>::from_handle(cast::<JSFunction, Object, _, Handle_2<JSFunction>>(
            Execution::call(
                self.isolate(),
                DirectHandle::from_direct_handle_js_function(f),
                DirectHandle::from_direct_handle_js_object(global),
                Vector::new(),
            )
            .to_handle_checked_2(),
        ));
        check!(!g.is_compiled(IsolateForSandbox::from_isolate(self.isolate())), c"!g->is_compiled(isolate())");
        // Execute g's SFI to initialize g's bytecode, and to get h.
        let h = <DirectHandle<JSFunction>>::from_handle(cast::<JSFunction, Object, _, Handle_2<JSFunction>>(
            Execution::call(
                self.isolate(),
                DirectHandle::from_direct_handle_js_function(g),
                DirectHandle::from_direct_handle_js_object(global),
                Vector::new(),
            )
            .to_handle_checked_2(),
        ));
        check!(g.is_compiled(IsolateForSandbox::from_isolate(self.isolate())), c"g->is_compiled(isolate())");
        check!(!h.is_compiled(IsolateForSandbox::from_isolate(self.isolate())), c"!h->is_compiled(isolate())");
        check_eq!(
            top_level.shared().function_literal_id(RELAXED_LOAD),
            top_level_id,
            c"top_level->shared()->function_literal_id(kRelaxedLoad) == kTopLevelId"
        );
        check_eq!(
            f.shared().function_literal_id(RELAXED_LOAD),
            f_id,
            c"f->shared()->function_literal_id(kRelaxedLoad) == kFId"
        );
        check_eq!(
            g.shared().function_literal_id(RELAXED_LOAD),
            g_id,
            c"g->shared()->function_literal_id(kRelaxedLoad) == kGId"
        );
        check_eq!(
            h.shared().function_literal_id(RELAXED_LOAD),
            h_id,
            c"h->shared()->function_literal_id(kRelaxedLoad) == kHId"
        );
        let _cmp = cmp_eq_impl_lhs_heap_object(top_level.shared().script(), old_script.deref());
        rt::check!(_cmp, v8_fatal, c"top_level->shared()->script() == *old_script");
        let _cmp = cmp_eq_impl_lhs_heap_object(f.shared().script(), old_script.deref());
        rt::check!(_cmp, v8_fatal, c"f->shared()->script() == *old_script");
        let _cmp = cmp_eq_impl_lhs_heap_object(g.shared().script(), old_script.deref());
        rt::check!(_cmp, v8_fatal, c"g->shared()->script() == *old_script");
        let _cmp = cmp_eq_impl_lhs_heap_object(h.shared().script(), old_script.deref());
        rt::check!(_cmp, v8_fatal, c"h->shared()->script() == *old_script");
        let _cmp = cmp_eq_impl_lhs_shared_function_info(
            make_weak(top_level.shared()),
            old_script.infos().get(top_level_id as u32),
        );
        rt::check!(_cmp, v8_fatal, c"MakeWeak(top_level->shared()) == old_script->infos()->get(kTopLevelId)");
        let _cmp = cmp_eq_impl_lhs_shared_function_info(make_weak(f.shared()), old_script.infos().get(f_id as u32));
        rt::check!(_cmp, v8_fatal, c"MakeWeak(f->shared()) == old_script->infos()->get(kFId)");
        let _cmp = cmp_eq_impl_lhs_shared_function_info(make_weak(g.shared()), old_script.infos().get(g_id as u32));
        rt::check!(_cmp, v8_fatal, c"MakeWeak(g->shared()) == old_script->infos()->get(kGId)");
        let _cmp = cmp_eq_impl_lhs_shared_function_info(make_weak(h.shared()), old_script.infos().get(h_id as u32));
        rt::check!(_cmp, v8_fatal, c"MakeWeak(h->shared()) == old_script->infos()->get(kHId)");
        // The old top-level died, so we have a new one.
        let _cmp = cmp_ne_impl_shared_function_info(
            make_weak(top_level.shared()),
            unmutated_old_script_list.get(top_level_id as u32),
        );
        rt::check!(_cmp, v8_fatal, c"MakeWeak(top_level->shared()) != unmutated_old_script_list->get(kTopLevelId)");
        // The old f was still alive, so it's the same.
        let _cmp =
            cmp_eq_impl_lhs_shared_function_info(make_weak(f.shared()), unmutated_old_script_list.get(f_id as u32));
        rt::check!(_cmp, v8_fatal, c"MakeWeak(f->shared()) == unmutated_old_script_list->get(kFId)");
        // The old g was still alive, so it's the same.
        let _cmp =
            cmp_eq_impl_lhs_shared_function_info(make_weak(g.shared()), unmutated_old_script_list.get(g_id as u32));
        rt::check!(_cmp, v8_fatal, c"MakeWeak(g->shared()) == unmutated_old_script_list->get(kGId)");
        // The old h died, so it's different.
        let _cmp = cmp_ne_impl_shared_function_info(make_weak(h.shared()), unmutated_old_script_list.get(h_id as u32));
        rt::check!(_cmp, v8_fatal, c"MakeWeak(h->shared()) != unmutated_old_script_list->get(kHId)");
    }
}

pub static BACKGROUND_MERGE_TEST_GC_DURING_MERGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_background_merge_test_gc_during_merge_test_test_info() {
    *BACKGROUND_MERGE_TEST_GC_DURING_MERGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BackgroundMergeTest".p(), rt::zeroed!(allocator<i8>))).0), c"GCDuringMerge".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/compiler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1068)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 1068), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 1068), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBackgroundMergeTestGCDuringMergeTest>(TestFactoryImpl::<BackgroundMergeTestGCDuringMergeTest>::new_background_merge_test_gc_during_merge_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundMergeTestGCDuringMergeTestTestBodyClosure {
    pub this_: Ptr<BackgroundMergeTestGCDuringMergeTest>,
    pub source_string: Ptr<Handle_2<String>>,
    pub old_g: Ptr<Handle_2<JSFunction>>,
}

impl BackgroundMergeTestGCDuringMergeTestTestBodyClosure {
    #[inline(never)]
    pub unsafe fn call(&self) {
        // Compile in a new handle scope inside a non-inlined function, so that the
        // script can die while select inner functions stay alive.
        rt::scoped!(handles::HandleScope, scope = handles::HandleScope::new(self.this_.isolate()));
        let mut compilation_details = CompilationDetails::new();
        let top_level_sfi = Compiler::get_shared_function_info_for_script(
            self.this_.isolate(),
            *self.source_string,
            Ptr::to(&mut ScriptDetails::new()),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
            NativesFlag::NOT_NATIVES_CODE,
            compilation_details.p(),
        )
        .to_handle_checked();
        let script = cast::<Script, HeapObject, _, Tagged<Script>>(top_level_sfi.script());
        check!(!script.infos().get(0).is_cleared_weak(), c"!script->infos()->get(kTopLevelId).IsCleared()");
        check!(!script.infos().get(1).is_cleared_weak(), c"!script->infos()->get(kFId).IsCleared()");
        check!(!script.infos().get(2).is_cleared_weak(), c"!script->infos()->get(kGId).IsCleared()");
        // h in the script infos list was never initialized by the compilation, so
        // it's the default value for a WeakFixedArray, which is `undefined`.
        check!(
            is_union_tagged_2::<Undefined, MaybeObject, CastTraitsUndefined, TaggedObject, _>(script.infos().get(3)),
            c"Is<Undefined>(script->infos()->get(kHId))"
        );
        let top_level: DirectHandle<JSFunction> = {
            rt::local!(
                t = JSFunctionBuilder::construct(
                    self.this_.isolate(),
                    top_level_sfi,
                    <DirectHandle<Context>>::from_handle_native_context(self.this_.isolate().native_context())
                )
            );
            <DirectHandle<JSFunction>>::from_handle(t.build())
        };
        let global = <DirectHandle<JSObject>>::with_object(
            <Tagged<JSObject>>::from_tagged(self.this_.isolate().context().global_object()),
            self.this_.isolate(),
        );
        Execution::call_script(
            self.this_.isolate(),
            top_level,
            DirectHandle::from_direct_handle_js_object(global),
            DirectHandle::from_handle_fixed_array(self.this_.isolate().factory().empty_fixed_array()),
        )
        .check();
        let f = <DirectHandle<JSFunction>>::from_handle(cast::<JSFunction, Object, _, Handle_2<JSFunction>>(
            JSReceiver::get_property_str(
                self.this_.isolate(),
                DirectHandle::from_direct_handle_js_object(global),
                c"f".p(),
            )
            .to_handle_checked_2(),
        ));
        check!(f.is_compiled(IsolateForSandbox::from_isolate(self.this_.isolate())), c"f->is_compiled(isolate())");
        // Execute f to get g's SFI (no g bytecode yet)
        let g = cast::<JSFunction, Object, _, Handle_2<JSFunction>>(
            Execution::call(
                self.this_.isolate(),
                DirectHandle::from_direct_handle_js_function(f),
                DirectHandle::from_direct_handle_js_object(global),
                Vector::new(),
            )
            .to_handle_checked_2(),
        );
        check!(!g.is_compiled(IsolateForSandbox::from_isolate(self.this_.isolate())), c"!g->is_compiled(isolate())");
        // Execute g's SFI to initialize g's bytecode, and to get h.
        let h = <DirectHandle<JSFunction>>::from_handle(cast::<JSFunction, Object, _, Handle_2<JSFunction>>(
            Execution::call(
                self.this_.isolate(),
                DirectHandle::from_handle_js_function(g),
                DirectHandle::from_direct_handle_js_object(global),
                Vector::new(),
            )
            .to_handle_checked_2(),
        ));
        check!(g.is_compiled(IsolateForSandbox::from_isolate(self.this_.isolate())), c"g->is_compiled(isolate())");
        check!(!h.is_compiled(IsolateForSandbox::from_isolate(self.this_.isolate())), c"!h->is_compiled(isolate())");
        let _cmp = top_level.shared().function_literal_id(RELAXED_LOAD) == 0;
        rt::check!(_cmp, v8_fatal, c"top_level->shared()->function_literal_id(kRelaxedLoad) == kTopLevelId");
        let _cmp = f.shared().function_literal_id(RELAXED_LOAD) == 1;
        rt::check!(_cmp, v8_fatal, c"f->shared()->function_literal_id(kRelaxedLoad) == kFId");
        let _cmp = g.shared().function_literal_id(RELAXED_LOAD) == 2;
        rt::check!(_cmp, v8_fatal, c"g->shared()->function_literal_id(kRelaxedLoad) == kGId");
        let _cmp = h.shared().function_literal_id(RELAXED_LOAD) == 3;
        rt::check!(_cmp, v8_fatal, c"h->shared()->function_literal_id(kRelaxedLoad) == kHId");
        // Age everything so that subsequent GCs can pick it up if possible.
        SharedFunctionInfo::ensure_old_for_testing(top_level.shared());
        SharedFunctionInfo::ensure_old_for_testing(f.shared());
        SharedFunctionInfo::ensure_old_for_testing(g.shared());
        SharedFunctionInfo::ensure_old_for_testing(h.shared());
        *self.old_g.m() = scope.close_and_escape(g);
    }
}

impl BackgroundMergeTestGCDuringMergeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BACKGROUND_MERGE_TEST_GC_DURING_MERGE_TEST_VTABLE));
        // Tests that a GC during merge doesn't break the merge.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundMergeTestGCDuringMergeTestVtable {
    pub destroy: unsafe fn(*mut BackgroundMergeTestGCDuringMergeTest),
    pub delete: unsafe fn(*mut BackgroundMergeTestGCDuringMergeTest),
    pub set_up: unsafe fn(*mut BackgroundMergeTestGCDuringMergeTest),
    pub tear_down: unsafe fn(*mut BackgroundMergeTestGCDuringMergeTest),
    pub test_body: unsafe fn(*mut BackgroundMergeTestGCDuringMergeTest),
    pub setup: unsafe fn(*mut BackgroundMergeTestGCDuringMergeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BACKGROUND_MERGE_TEST_GC_DURING_MERGE_TEST_VTABLE: rt::Const<(
    rt::VTable<BackgroundMergeTestGCDuringMergeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BackgroundMergeTestGCDuringMergeTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundMergeTestMergeWithEvalTest {
    pub base: TestWithNativeContext,
}

rt::derives!(BackgroundMergeTestMergeWithEvalTest, base: TestWithNativeContext);

impl BackgroundMergeTestMergeWithEvalTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.verify_code_merge.set(true);
        let _handle_scope = rt::scoped(handles::HandleScope::new(self.isolate()));
        let source = c"var f = () => {  'use strict';  return eval('1');};".p();
        let source_string = self
            .isolate()
            .factory()
            .new_string_from_utf8(string_view::from_value(source), AllocationType::Young)
            .to_handle_checked();
        let mut compilation_details = CompilationDetails::new();
        let top_level_sfi = Compiler::get_shared_function_info_for_script(
            self.isolate(),
            source_string,
            Ptr::to(&mut ScriptDetails::new()),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
            NativesFlag::NOT_NATIVES_CODE,
            compilation_details.p(),
        )
        .to_handle_checked();
        let old_script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(top_level_sfi.script()),
            self.isolate(),
        );
        let top_level: DirectHandle<JSFunction> = {
            rt::local!(
                t = JSFunctionBuilder::construct(
                    self.isolate(),
                    top_level_sfi,
                    <DirectHandle<Context>>::from_handle_native_context(self.isolate().native_context())
                )
            );
            <DirectHandle<JSFunction>>::from_handle(t.build())
        };
        let global = <DirectHandle<JSObject>>::with_object(
            <Tagged<JSObject>>::from_tagged(self.isolate().context().global_object()),
            self.isolate(),
        );
        Execution::call_script(
            self.isolate(),
            top_level,
            DirectHandle::from_direct_handle_js_object(global),
            DirectHandle::from_handle_fixed_array(self.isolate().factory().empty_fixed_array()),
        )
        .check();
        let f = <DirectHandle<JSFunction>>::from_handle(cast::<JSFunction, Object, _, Handle_2<JSFunction>>(
            JSReceiver::get_property_str(self.isolate(), DirectHandle::from_direct_handle_js_object(global), c"f".p())
                .to_handle_checked_2(),
        ));
        Execution::call(
            self.isolate(),
            DirectHandle::from_direct_handle_js_function(f),
            DirectHandle::from_direct_handle_js_object(global),
            Vector::new(),
        )
        .check();
        rt::object!(streamed_source = ScriptStreamingData::construct(unique_ptr::<ExternalSourceStreamBase, default_delete<ExternalSourceStreamBase>>::from_unique_ptr_dummy_source_stream(Ptr::to(&mut rt::scoped(make_unique::<_, unique_ptr<DummySourceStream, default_delete<DummySourceStream>>>(DummySourceStream::new(source))).0)), StreamedSourceEncoding::UTF8));
        let mut details = CompilationDetails::new();
        streamed_source.task.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(make_unique_background_compile_task(
                streamed_source,
                self.isolate(),
                ScriptType::Classic,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                details.p(),
                None,
                Ptr::null(),
            ))
            .0,
        ));
        streamed_source.task.run_on_main_thread(self.isolate());
        streamed_source.task.finalize_script(
            self.isolate(),
            DirectHandle::from_handle(source_string),
            Ptr::to(&mut ScriptDetails::new()),
            MaybeDirectHandle::from_direct_handle(old_script),
        );
    }
}

pub static BACKGROUND_MERGE_TEST_MERGE_WITH_EVAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_background_merge_test_merge_with_eval_test_test_info() {
    *BACKGROUND_MERGE_TEST_MERGE_WITH_EVAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BackgroundMergeTest".p(), rt::zeroed!(allocator<i8>))).0), c"MergeWithEval".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/compiler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1278)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 1278), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/compiler-unittest.cc".p(), 1278), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBackgroundMergeTestMergeWithEvalTest>(TestFactoryImpl::<BackgroundMergeTestMergeWithEvalTest>::new_background_merge_test_merge_with_eval_test())).0).release().cast())
    };
}

impl BackgroundMergeTestMergeWithEvalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BACKGROUND_MERGE_TEST_MERGE_WITH_EVAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundMergeTestMergeWithEvalTestVtable {
    pub destroy: unsafe fn(*mut BackgroundMergeTestMergeWithEvalTest),
    pub delete: unsafe fn(*mut BackgroundMergeTestMergeWithEvalTest),
    pub set_up: unsafe fn(*mut BackgroundMergeTestMergeWithEvalTest),
    pub tear_down: unsafe fn(*mut BackgroundMergeTestMergeWithEvalTest),
    pub test_body: unsafe fn(*mut BackgroundMergeTestMergeWithEvalTest),
    pub setup: unsafe fn(*mut BackgroundMergeTestMergeWithEvalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BACKGROUND_MERGE_TEST_MERGE_WITH_EVAL_TEST_VTABLE: rt::Const<(
    rt::VTable<BackgroundMergeTestMergeWithEvalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BackgroundMergeTestMergeWithEvalTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
