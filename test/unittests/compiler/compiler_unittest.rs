// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/compiler-unittest.cc

use crate::include::{v8_context, v8_object, v8_primitive, v8_script};
use crate::include::v8_context::{ContextScope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_debug::{StackFrame, StackTrace};
use crate::include::v8_exception::{Exception, TryCatch};
use crate::include::v8_function::Function;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::{Maybe, just_move};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_primitive::{Int32, Integer, Number};
use crate::include::v8_profiler::{CpuProfiler, CpuProfilingLoggingMode, CpuProfilingNamingMode};
use crate::include::v8_script::{
    CachedData, CompilationDetails, ConsumeCodeCacheTask, ExternalSourceStream, NoCacheReason, ScriptCompiler,
    ScriptCompilerSource, ScriptType, StreamedSource, StreamedSourceEncoding,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_statistics::HeapStatistics;
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrBackgroundCompileTask, UniquePtrBackgroundMergeTestGCDuringMergeTest,
    UniquePtrBackgroundMergeTestMergeWithEvalTest, UniquePtrCompilerTestAbsTest, UniquePtrCompilerTestAddTest,
    UniquePtrCompilerTestCompileFunctionArgsTest, UniquePtrCompilerTestCompileFunctionCommentsTest,
    UniquePtrCompilerTestCompileFunctionComplexTest, UniquePtrCompilerTestCompileFunctionFunctionToStringTest,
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
    UniquePtrCompilerTestWithPrintExtensionC2JSFramesTest, UniquePtrCompilerTestWithPrintExtensionPrintTest,
    UniquePtrDummySourceStream_2, UniquePtrExtension, UniquePtrExternalSourceStream, UniquePtrExternalSourceStreamBase,
    UniquePtrPrintExtension, UniquePtrScriptStreamingTask, allocator, make_unique, make_unique_2,
};
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::span::span;
use crate::lib::sstream::basic_ostringstream;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorElementOfImplCorpusTypeAllocator;
use crate::src::api::api::{Utils, register_extension};
use crate::src::base::logging::{check, check_eq, cmp_eq_impl_i32, v8_fatal};
use crate::src::base::macros::arraysize;
use crate::src::base::strings::sn_print_f;
use crate::src::base::vector::{ConstVector, vector_of_array_ref};
use crate::src::codegen::background_merge_task::BackgroundMergeTask;
use crate::src::codegen::compilation_cache::CompilationCache;
use crate::src::codegen::compiler::{BackgroundCompileTask, Compiler, ScriptStreamingData};
use crate::src::codegen::script_details::ScriptDetails;
use crate::src::common::assert_scope::DisallowCompilation;
use crate::src::common::globals::{
    AllocationType, ConcurrencyMode, NativesFlag, RELAXED_LOAD, ScriptEventType, ShouldThrow, StoreOrigin,
};
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileDispatcher;
use crate::src::copies::base::logging::{cmp_eq_impl_heap_object, cmp_eq_impl_shared_function_info};
use crate::src::copies::lib::memory::make_unique_background_compile_task;
use crate::src::execution::isolate;
use crate::src::execution::execution::Execution;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::handles::handles;
use crate::src::handles::handles::{DirectHandle, DirectHandleUndefinedString, Handle, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::{Factory, JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
use crate::src::maglev::maglev_concurrent_dispatcher::MaglevConcurrentDispatcher;
use crate::src::objects::casting::{cast, is_union_tagged_2};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::contexts::Context;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{TaggedArrayBase, WeakFixedArray};
use crate::src::objects::heap_object::{
    HeapObject, is_js_function, is_js_function_heap_object, is_shared_function_info_heap_object,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSObject, JSReceiver};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{CastTraitsUndefined, Undefined};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, make_weak};
use crate::src::objects::union::{UnionHeapNumberBigInt, UnionHeapObject};
use crate::src::runtime::runtime::Runtime;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::memcopy::mem_copy;
use crate::src::utils::utils::FeedbackSlot;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::src::base::logging::cmp_ne_impl_shared_function_info;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_gt_i32, cmp_helper_le_usize,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_compiler_test_with_print_extension, get_type_id_test_with_context, get_type_id_test_with_native_context,
};
use crate::test_::unittests::heap::heap_utils::ManualGCScope;
use crate::test_::unittests::test_utils::{
    PRINT_EXTENSION_NAME, PrintExtension, StreamerThread, WithContextMixinVtable,
    WithInternalIsolateMixinTestWithContext, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, SuiteApiResolverTestWithContext, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

pub unsafe fn get_global_property(name: *const i8) -> DirectHandle<Object> {
    let isolate = Isolate::get_current() as *mut isolate::Isolate;
    DirectHandle::from_handle(
        JSReceiver::get_property_str(
            isolate,
            DirectHandle::<JSReceiver>::from_handle_js_global_object(isolate::Isolate::global_object(isolate)),
            name,
        )
        .to_handle_checked(),
    )
}

pub unsafe fn set_global_property(name: *const i8, value: TaggedObject) {
    let isolate = Isolate::get_current() as *mut isolate::Isolate;
    let object = DirectHandle::<Object>::with_object_object(value, isolate);
    let internalized_name = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
        isolate::Isolate::factory(isolate),
        basic_string_view::<i8, CharTraitsI8>::from_s(name),
    ));
    let global = DirectHandle::<JSObject>::with_object(
        <Tagged<JSObject>>::from_tagged::<JSGlobalObject>(Context::global_object(
            isolate::Isolate::context(isolate).arrow(),
        )),
        isolate,
    );
    Runtime::set_object_property(
        isolate,
        DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(global),
        DirectHandle::<Object>::from_direct_handle(internalized_name),
        object,
        StoreOrigin::MaybeKeyed,
        just_move::<ShouldThrow>(ShouldThrow::DontThrow),
    )
    .check();
}

pub unsafe fn compile(source: *const i8) -> DirectHandle<JSFunction> {
    let isolate = Isolate::get_current() as *mut isolate::Isolate;
    let source_code = Factory::new_string_from_utf8(
        isolate::Isolate::factory(isolate),
        basic_string_view::<i8, CharTraitsI8>::from_s(source),
        AllocationType::Young,
    )
    .to_handle_checked();
    let mut compilation_details = CompilationDetails::new();
    let shared = Compiler::get_shared_function_info_for_script(
        isolate,
        source_code,
        &ScriptDetails::new(),
        ScriptCompiler::NO_COMPILE_OPTIONS,
        NoCacheReason::NoCacheNoReason,
        NativesFlag::NOT_NATIVES_CODE,
        &raw mut compilation_details,
    )
    .to_handle_checked();
    {
        rt::local!(
            t = JSFunctionBuilder::construct(
                isolate,
                shared,
                DirectHandle::<Context>::from_handle_native_context(isolate::Isolate::native_context(isolate))
            )
        );
        DirectHandle::<JSFunction>::from_handle(JSFunctionBuilder::build(t))
    }
}

pub unsafe fn inc(isolate: *mut isolate::Isolate, x: i32) -> f64 {
    let source: *const i8 = c"result = %d + 1;".as_ptr();
    rt::local!(buffer, array<i8, 512>);
    sn_print_f(<span<i8>>::from_array::<array<i8, 512>, 512>(buffer), source, rt::va!(x));
    let fun = compile(array::<i8, 512>::data(buffer));
    if fun.is_null() {
        return -1.0;
    }
    let global = DirectHandle::<JSObject>::with_object(
        <Tagged<JSObject>>::from_tagged::<JSGlobalObject>(Context::global_object(
            isolate::Isolate::context(isolate).arrow(),
        )),
        isolate,
    );
    Execution::call_script(
        isolate,
        fun,
        DirectHandle::<Object>::from_direct_handle_js_object(global),
        DirectHandle::<Object>::from_handle_fixed_array(FactoryBase::<Factory>::empty_fixed_array(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
    )
    .check();
    Object::number_value_object(get_global_property(c"result".as_ptr()).deref_object())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestIncTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CompilerTestIncTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(&raw mut gtest_ar, c"4.0".as_ptr(), c"Inc(i_isolate(), 3)".as_ptr(), &4.0, &inc(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 3));
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        92,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompilerTestIncTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Inc".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    90,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                90,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                90,
            ),
            UniquePtrCompilerTestIncTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompilerTestIncTest>>(TestFactoryImplVtable::<
                    CompilerTestIncTest,
                >::new_compiler_test_inc_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTestIncTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const COMPILER_TEST_INC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
        type_info: std::ptr::null(),
        slots: CompilerTestIncTestVtable {
            destroy: CompilerTestIncTest::destroy,
            delete: |p0| unsafe {
                CompilerTestIncTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: CompilerTestIncTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn add(isolate: *mut isolate::Isolate, x: i32, y: i32) -> f64 {
    let fun = compile(c"result = x + y;".as_ptr());
    if fun.is_null() {
        return -1.0;
    }
    set_global_property(c"x".as_ptr(), TaggedObject::from_tagged_impl(Smi::from_int(x).base));
    set_global_property(c"y".as_ptr(), TaggedObject::from_tagged_impl(Smi::from_int(y).base));
    let global = DirectHandle::<JSObject>::with_object(
        <Tagged<JSObject>>::from_tagged::<JSGlobalObject>(Context::global_object(
            isolate::Isolate::context(isolate).arrow(),
        )),
        isolate,
    );
    Execution::call_script(
        isolate,
        fun,
        DirectHandle::<Object>::from_direct_handle_js_object(global),
        DirectHandle::<Object>::from_handle_fixed_array(FactoryBase::<Factory>::empty_fixed_array(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
    )
    .check();
    Object::number_value_object(get_global_property(c"result".as_ptr()).deref_object())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestAddTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CompilerTestAddTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(&raw mut gtest_ar, c"5.0".as_ptr(), c"Add(i_isolate(), 2, 3)".as_ptr(), &5.0, &add(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 2, 3));
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        110,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMPILER_TEST_ADD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_add_test_test_info() {
    *COMPILER_TEST_ADD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompilerTestAddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Add".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    108,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                108,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                108,
            ),
            UniquePtrCompilerTestAddTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompilerTestAddTest>>(TestFactoryImplVtable::<
                    CompilerTestAddTest,
                >::new_compiler_test_add_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTestAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const COMPILER_TEST_ADD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
        type_info: std::ptr::null(),
        slots: CompilerTestAddTestVtable {
            destroy: CompilerTestAddTest::destroy,
            delete: |p0| unsafe {
                CompilerTestAddTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: CompilerTestAddTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn abs(isolate: *mut isolate::Isolate, x: i32) -> f64 {
    let fun = compile(c"if (x < 0) result = -x; else result = x;".as_ptr());
    if fun.is_null() {
        return -1.0;
    }
    set_global_property(c"x".as_ptr(), TaggedObject::from_tagged_impl(Smi::from_int(x).base));
    let global = DirectHandle::<JSObject>::with_object(
        <Tagged<JSObject>>::from_tagged::<JSGlobalObject>(Context::global_object(
            isolate::Isolate::context(isolate).arrow(),
        )),
        isolate,
    );
    Execution::call_script(
        isolate,
        fun,
        DirectHandle::<Object>::from_direct_handle_js_object(global),
        DirectHandle::<Object>::from_handle_fixed_array(FactoryBase::<Factory>::empty_fixed_array(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
    )
    .check();
    Object::number_value_object(get_global_property(c"result".as_ptr()).deref_object())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestAbsTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CompilerTestAbsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(&raw mut gtest_ar, c"3.0".as_ptr(), c"Abs(i_isolate(), -3)".as_ptr(), &3.0, &abs(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), -3));
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        128,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMPILER_TEST_ABS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_abs_test_test_info() {
    *COMPILER_TEST_ABS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompilerTestAbsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Abs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    126,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                126,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                126,
            ),
            UniquePtrCompilerTestAbsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompilerTestAbsTest>>(TestFactoryImplVtable::<
                    CompilerTestAbsTest,
                >::new_compiler_test_abs_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTestAbsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const COMPILER_TEST_ABS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
        type_info: std::ptr::null(),
        slots: CompilerTestAbsTestVtable {
            destroy: CompilerTestAbsTest::destroy,
            delete: |p0| unsafe {
                CompilerTestAbsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: CompilerTestAbsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn sum(isolate: *mut isolate::Isolate, n: i32) -> f64 {
    let fun = compile(c"s = 0; while (n > 0) { s += n; n -= 1; }; result = s;".as_ptr());
    if fun.is_null() {
        return -1.0;
    }
    set_global_property(c"n".as_ptr(), TaggedObject::from_tagged_impl(Smi::from_int(n).base));
    let global = DirectHandle::<JSObject>::with_object(
        <Tagged<JSObject>>::from_tagged::<JSGlobalObject>(Context::global_object(
            isolate::Isolate::context(isolate).arrow(),
        )),
        isolate,
    );
    Execution::call_script(
        isolate,
        fun,
        DirectHandle::<Object>::from_direct_handle_js_object(global),
        DirectHandle::<Object>::from_handle_fixed_array(FactoryBase::<Factory>::empty_fixed_array(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
    )
    .check();
    Object::number_value_object(get_global_property(c"result".as_ptr()).deref_object())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestSumTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CompilerTestSumTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(&raw mut gtest_ar, c"5050.0".as_ptr(), c"Sum(i_isolate(), 100)".as_ptr(), &5050.0, &sum(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 100));
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMPILER_TEST_SUM_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_sum_test_test_info() {
    *COMPILER_TEST_SUM_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompilerTestSumTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Sum".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    144,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                144,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                144,
            ),
            UniquePtrCompilerTestSumTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompilerTestSumTest>>(TestFactoryImplVtable::<
                    CompilerTestSumTest,
                >::new_compiler_test_sum_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTestSumTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const COMPILER_TEST_SUM_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
        type_info: std::ptr::null(),
        slots: CompilerTestSumTestVtable {
            destroy: CompilerTestSumTest::destroy,
            delete: |p0| unsafe {
                CompilerTestSumTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: CompilerTestSumTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestWithPrintExtension {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl CompilerTestWithPrintExtension {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const COMPILER_TEST_WITH_PRINT_EXTENSION_VTABLE.0.0.slots as *const rt::Table;
        register_extension(UniquePtrExtension::from_unique_ptr::<UniquePtrPrintExtension, PrintExtension>(
            &mut rt::scoped(make_unique_2::<PrintExtension>()).0,
        ));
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
        type_info: std::ptr::null(),
        slots: CompilerTestWithPrintExtensionVtable {
            destroy: CompilerTestWithPrintExtension::destroy,
            delete: |p0| unsafe {
                CompilerTestWithPrintExtension::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestWithPrintExtensionPrintTest {
    pub base: CompilerTestWithPrintExtension,
}

impl CompilerTestWithPrintExtensionPrintTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let mut extension_names: [*const i8; 1] = [*PRINT_EXTENSION_NAME.p()];
        let mut config = ExtensionConfiguration::with_name_count(1, &raw mut extension_names as *mut *const i8);
        let context = v8_context::Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            &raw mut config,
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let source: *const i8 = c"for (n = 0; n < 100; ++n) print(n, 1, 2);".as_ptr();
        let fun = compile(source);
        if fun.is_null() {
            return;
        }
        let global = DirectHandle::<JSObject>::with_object(<Tagged<JSObject>>::from_tagged::<JSGlobalObject>(Context::global_object(isolate::Isolate::context(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>)).arrow())), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        Execution::call_script(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), fun, DirectHandle::<Object>::from_direct_handle_js_object(global), DirectHandle::<Object>::from_handle_fixed_array(FactoryBase::<Factory>::empty_fixed_array(isolate::Isolate::factory(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>)) as *mut FactoryBase<Factory>))).check();
    }
}

pub static COMPILER_TEST_WITH_PRINT_EXTENSION_PRINT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_with_print_extension_print_test_test_info() {
    *COMPILER_TEST_WITH_PRINT_EXTENSION_PRINT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompilerTestWithPrintExtensionPrintTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"CompilerTestWithPrintExtension".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"Print".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    156,
                );
                t_2.live()
            },
            get_type_id_compiler_test_with_print_extension(),
            SuiteApiResolver::<CompilerTestWithPrintExtension>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                156,
            ),
            SuiteApiResolver::<CompilerTestWithPrintExtension>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                156,
            ),
            UniquePtrCompilerTestWithPrintExtensionPrintTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompilerTestWithPrintExtensionPrintTest>>(TestFactoryImplVtable::<CompilerTestWithPrintExtensionPrintTest>::new_compiler_test_with_print_extension_print_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTestWithPrintExtensionPrintTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CompilerTestWithPrintExtension::construct(this as *mut CompilerTestWithPrintExtension);
        *(this as *mut *const rt::Table) =
            &raw const COMPILER_TEST_WITH_PRINT_EXTENSION_PRINT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CompilerTestWithPrintExtension::destroy(this as *mut CompilerTestWithPrintExtension);
    }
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
    type_info: std::ptr::null(),
    slots: CompilerTestWithPrintExtensionPrintTestVtable {
        destroy: CompilerTestWithPrintExtensionPrintTest::destroy,
        delete: |p0| unsafe {
            CompilerTestWithPrintExtensionPrintTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompilerTestWithPrintExtensionPrintTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// The following test method stems from my coding efforts today. It
/// tests all the functionality I have added to the compiler today
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestStuffTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CompilerTestStuffTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        // 1
        // 2
        // 4
        // 8
        // 16
        // 32
        // 64
        // 128
        let source: *const i8 = c"r = 0;\na = new Object;\nif (a == a) r+=1;\nif (a != new Object()) r+=2;\na.x = 42;\nif (a.x == 42) r+=4;\nfunction foo() { var x = 87; return x; }\nif (foo() == 87) r+=8;\nfunction bar() { var x; x = 99; return x; }\nif (bar() == 99) r+=16;\nfunction baz() { var x = 1, y, z = 2; y = 3; return x + y + z; }\nif (baz() == 6) r+=32;\nfunction Cons0() { this.x = 42; this.y = 87; }\nif (new Cons0().x == 42) r+=64;\nif (new Cons0().y == 87) r+=128;\nfunction Cons2(x, y) { this.sum = x + y; }\nif (new Cons2(3,4).sum == 7) r+=256;".as_ptr(); // 256
        let fun = compile(source);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!fun.is_null()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        196,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!fun.is_null()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let global = DirectHandle::<JSObject>::with_object(<Tagged<JSObject>>::from_tagged::<JSGlobalObject>(Context::global_object(isolate::Isolate::context(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>)).arrow())), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        Execution::call_script(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), fun, DirectHandle::<Object>::from_direct_handle_js_object(global), DirectHandle::<Object>::from_handle_fixed_array(FactoryBase::<Factory>::empty_fixed_array(isolate::Isolate::factory(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>)) as *mut FactoryBase<Factory>))).check();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"511.0".as_ptr(),
                c"Object::NumberValue(*GetGlobalProperty(\"r\"))".as_ptr(),
                &511.0,
                &Object::number_value_object(get_global_property(c"r".as_ptr()).deref_object()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        202,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMPILER_TEST_STUFF_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_stuff_test_test_info() {
    *COMPILER_TEST_STUFF_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompilerTestStuffTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Stuff".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    174,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                174,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                174,
            ),
            UniquePtrCompilerTestStuffTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompilerTestStuffTest>>(TestFactoryImplVtable::<
                    CompilerTestStuffTest,
                >::new_compiler_test_stuff_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTestStuffTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const COMPILER_TEST_STUFF_TEST_VTABLE.0.0.slots as *const rt::Table;
        // The following test method stems from my coding efforts today. It
        // tests all the functionality I have added to the compiler today
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
        type_info: std::ptr::null(),
        slots: CompilerTestStuffTestVtable {
            destroy: CompilerTestStuffTest::destroy,
            delete: |p0| unsafe {
                CompilerTestStuffTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: CompilerTestStuffTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestUncaughtThrowTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CompilerTestUncaughtThrowTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let source: *const i8 = c"throw 42;".as_ptr();
        let fun = compile(source);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!fun.is_null()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        210,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!fun.is_null()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let global = DirectHandle::<JSObject>::with_object(
            <Tagged<JSObject>>::from_tagged::<JSGlobalObject>(Context::global_object(
                isolate::Isolate::context(isolate).arrow(),
            )),
            isolate,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        Execution::call_script(
                            isolate,
                            fun,
                            DirectHandle::<Object>::from_direct_handle_js_object(global),
                            DirectHandle::<Object>::from_handle_fixed_array(FactoryBase::<Factory>::empty_fixed_array(
                                isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>
                            ))
                        )
                        .base
                        .is_null()
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        215,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"Execution::CallScript(isolate, fun, global, isolate->factory()->empty_fixed_array()) .is_null()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"42.0".as_ptr(),
                c"Object::NumberValue(isolate->exception())".as_ptr(),
                &42.0,
                &Object::number_value_object(isolate::Isolate::exception(isolate)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        216,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMPILER_TEST_UNCAUGHT_THROW_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_uncaught_throw_test_test_info() {
    *COMPILER_TEST_UNCAUGHT_THROW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompilerTestUncaughtThrowTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UncaughtThrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    205,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                205,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                205,
            ),
            UniquePtrCompilerTestUncaughtThrowTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompilerTestUncaughtThrowTest>>(
                    TestFactoryImplVtable::<CompilerTestUncaughtThrowTest>::new_compiler_test_uncaught_throw_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTestUncaughtThrowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const COMPILER_TEST_UNCAUGHT_THROW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
        type_info: std::ptr::null(),
        slots: CompilerTestUncaughtThrowTestVtable {
            destroy: CompilerTestUncaughtThrowTest::destroy,
            delete: |p0| unsafe {
                CompilerTestUncaughtThrowTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: CompilerTestUncaughtThrowTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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

impl CompilerTestWithPrintExtensionC2JSFramesTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).expose_gc, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let mut extension_names: [*const i8; 2] = [c"v8/gc".as_ptr(), *PRINT_EXTENSION_NAME.p()];
        let mut config = ExtensionConfiguration::with_name_count(2, &raw mut extension_names as *mut *const i8);
        let context = v8_context::Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            &raw mut config,
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let source: *const i8 = c"function foo(a) { gc(), print(a); }".as_ptr();
        let fun0 = compile(source);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!fun0.is_null()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        236,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!fun0.is_null()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        // Run the generated code to populate the global object with 'foo'.
        let global = DirectHandle::<JSObject>::with_object(
            <Tagged<JSObject>>::from_tagged::<JSGlobalObject>(Context::global_object(
                isolate::Isolate::context(isolate).arrow(),
            )),
            isolate,
        );
        Execution::call_script(
            isolate,
            fun0,
            DirectHandle::<Object>::from_direct_handle_js_object(global),
            DirectHandle::<Object>::from_handle_fixed_array(FactoryBase::<Factory>::empty_fixed_array(
                isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
        )
        .check();
        let fun1 = DirectHandle::<Object>::from_handle(
            JSReceiver::get_property_str(
                isolate,
                DirectHandle::<JSReceiver>::from_handle_js_global_object(isolate::Isolate::global_object(isolate)),
                c"foo".as_ptr(),
            )
            .to_handle_checked(),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_js_function(fun1.deref_object())),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        248,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsJSFunction(*fun1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let mut args: [DirectHandle<Object>; 1] =
            [DirectHandle::<Object>::from_handle_internalized_string(FactoryBase::<Factory>::internalize_string(
                isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"hello".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
            ))];
        Execution::call(
            isolate,
            DirectHandle::<Object>::from_direct_handle_js_function(cast::<
                DirectHandle<Object>,
                DirectHandle<JSFunction>,
                JSFunction,
                Object,
            >(fun1)),
            DirectHandle::<Object>::from_direct_handle_js_object(global),
            vector_of_array_ref::<DirectHandle<Object>, 1>(&raw mut args).to_object_direct_handle_vector(),
        )
        .check();
    }
}

pub static COMPILER_TEST_WITH_PRINT_EXTENSION_C2_JS_FRAMES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_with_print_extension_c2_js_frames_test_test_info() {
    *COMPILER_TEST_WITH_PRINT_EXTENSION_C2_JS_FRAMES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompilerTestWithPrintExtensionC2JSFramesTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"CompilerTestWithPrintExtension".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"C2JSFrames".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    225,
                );
                t_2.live()
            },
            get_type_id_compiler_test_with_print_extension(),
            SuiteApiResolver::<CompilerTestWithPrintExtension>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                225,
            ),
            SuiteApiResolver::<CompilerTestWithPrintExtension>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                225,
            ),
            UniquePtrCompilerTestWithPrintExtensionC2JSFramesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompilerTestWithPrintExtensionC2JSFramesTest>>(TestFactoryImplVtable::<CompilerTestWithPrintExtensionC2JSFramesTest>::new_compiler_test_with_print_extension_c2_js_frames_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTestWithPrintExtensionC2JSFramesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CompilerTestWithPrintExtension::construct(this as *mut CompilerTestWithPrintExtension);
        *(this as *mut *const rt::Table) =
            &raw const COMPILER_TEST_WITH_PRINT_EXTENSION_C2_JS_FRAMES_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Tests calling a builtin function from C/C++ code, and the builtin function
        // performs GC. It creates a stack frame looks like following:
        //   | C (PerformGC) |
        //   |   JS-to-C     |
        //   |      JS       |
        //   |   C-to-JS     |
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CompilerTestWithPrintExtension::destroy(this as *mut CompilerTestWithPrintExtension);
    }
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
    type_info: std::ptr::null(),
    slots: CompilerTestWithPrintExtensionC2JSFramesTestVtable {
        destroy: CompilerTestWithPrintExtensionC2JSFramesTest::destroy,
        delete: |p0| unsafe {
            CompilerTestWithPrintExtensionC2JSFramesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompilerTestWithPrintExtensionC2JSFramesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Regression 236. Calling init_line_ends on a Script with undefined
/// source resulted in crash.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestRegression236Test {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CompilerTestRegression236Test {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = isolate::Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let script = DirectHandle::<Script>::from_handle(FactoryBase::<Factory>::new_script(
            factory as *mut FactoryBase<Factory>,
            DirectHandleUndefinedString::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                factory as *mut FactoryBase<Factory>,
            )),
            ScriptEventType::Create,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"-1".as_ptr(),
                c"Script::GetLineNumber(script, 0)".as_ptr(),
                &-1,
                &Script::get_line_number_script(script, 0),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        263,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"-1".as_ptr(),
                c"Script::GetLineNumber(script, 100)".as_ptr(),
                &-1,
                &Script::get_line_number_script(script, 100),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        264,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"-1".as_ptr(),
                c"Script::GetLineNumber(script, -1)".as_ptr(),
                &-1,
                &Script::get_line_number_script(script, -1),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        265,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMPILER_TEST_REGRESSION236_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_regression236_test_test_info() {
    *COMPILER_TEST_REGRESSION236_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompilerTestRegression236Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Regression236".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    258,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                258,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                258,
            ),
            UniquePtrCompilerTestRegression236Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompilerTestRegression236Test>>(
                    TestFactoryImplVtable::<CompilerTestRegression236Test>::new_compiler_test_regression236_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTestRegression236Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const COMPILER_TEST_REGRESSION236_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Regression 236. Calling init_line_ends on a Script with undefined
        // source resulted in crash.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
        type_info: std::ptr::null(),
        slots: CompilerTestRegression236TestVtable {
            destroy: CompilerTestRegression236Test::destroy,
            delete: |p0| unsafe {
                CompilerTestRegression236Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: CompilerTestRegression236Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestGetScriptLineNumberTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CompilerTestGetScriptLineNumberTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let mut origin = rt::room!(ScriptOrigin);
        ScriptOrigin::construct(
            &raw mut origin,
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"test".as_ptr(),
            )),
            0,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            false,
            Local::<Data>::new(),
        );
        let max_rows: i32 = 1000;
        let buffer_size = max_rows.wrapping_add(size_of::<[i8; 16]>() as i32);
        rt::local!(buffer, array<i8, 1016>);
        rt::memset_inline(array::<i8, 1016>::data(buffer) as *mut rt::c_void, b'\n' as i32, (buffer_size - 1) as usize);
        *array::<i8, 1016>::index(buffer, (buffer_size - 1) as usize) = 0;
        let mut i: i32 = 0;
        while i < max_rows {
            if i > 0 {
                *array::<i8, 1016>::index(buffer, i.wrapping_sub(1) as usize) = b'\n' as i8;
            }
            mem_copy(
                array::<i8, 1016>::index(buffer, i as usize) as *mut rt::c_void,
                FUNCTION_F.p() as *const rt::c_void,
                size_of::<[i8; 16]>() - 1,
            );
            let script_body = WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                array::<i8, 1016>::data(buffer),
            );
            MaybeLocal::<Value>::to_local_checked(&mut v8_script::Script::run(
                Local::<v8_script::Script>::arrow(&MaybeLocal::<v8_script::Script>::to_local_checked(
                    &mut v8_script::Script::compile(
                        WithContextMixinVtable::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::context(
                            this as *const WithContextMixinVtable<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >,
                        ),
                        script_body,
                        &raw mut origin,
                    ),
                )),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            ));
            let f = Local::<Function>::cast(MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(
                Local::<v8_object::Object>::arrow(&v8_context::Context::global(Local::<v8_context::Context>::arrow(
                    &WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                ))),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"f".as_ptr(),
                )),
            )));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"i".as_ptr(),
                    c"f->GetScriptLineNumber()".as_ptr(),
                    &raw const i,
                    &Function::get_script_line_number(Local::<Function>::arrow(&raw const f)),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            288,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static COMPILER_TEST_GET_SCRIPT_LINE_NUMBER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_get_script_line_number_test_test_info() {
    *COMPILER_TEST_GET_SCRIPT_LINE_NUMBER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompilerTestGetScriptLineNumberTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetScriptLineNumber".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    268,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                268,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                268,
            ),
            UniquePtrCompilerTestGetScriptLineNumberTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompilerTestGetScriptLineNumberTest>>(TestFactoryImplVtable::<CompilerTestGetScriptLineNumberTest>::new_compiler_test_get_script_line_number_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static FUNCTION_F: rt::Const<[i8; 16]> = rt::Const::new(rt::chars(b"function f() {}"));

impl CompilerTestGetScriptLineNumberTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const COMPILER_TEST_GET_SCRIPT_LINE_NUMBER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: CompilerTestGetScriptLineNumberTestVtable {
        destroy: CompilerTestGetScriptLineNumberTest::destroy,
        delete: |p0| unsafe {
            CompilerTestGetScriptLineNumberTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompilerTestGetScriptLineNumberTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestFeedbackVectorPreservedAcrossRecompilesTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CompilerTestFeedbackVectorPreservedAcrossRecompilesTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !(*V8_FLAGS.p()).turbofan.to_bool() {
            return;
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        if !isolate::Isolate::use_optimizer(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )) {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        // Make sure function f has a call that uses a type feedback slot.
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"function fun() {};fun1 = fun;%PrepareFunctionForOptimization(f);function f(a) { a(); } f(fun1);".as_ptr(),
        );
        let f = cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(
            Utils::open_direct_handle_function(Local::<Function>::deref(&Local::<Function>::cast(
                MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(
                    Local::<v8_object::Object>::arrow(&v8_context::Context::global(
                        Local::<v8_context::Context>::arrow(&WithContextMixinVtable::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::context(
                            this as *const WithContextMixinVtable<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >,
                        )),
                    )),
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                    Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::new_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"f".as_ptr(),
                    )),
                )),
            ))),
        );
        // Verify that we gathered feedback.
        let feedback_vector = DirectHandle::<FeedbackVector>::with_object(JSFunction::feedback_vector(f.arrow().arrow().arrow()), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!FeedbackVector::is_empty(
                        feedback_vector.arrow().arrow().arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        312,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!feedback_vector->is_empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let slot_for_a = FeedbackSlot::with_id(0);
        let mut object = FeedbackVector::get(feedback_vector.arrow().arrow().arrow(), slot_for_a);
        let mut heap_object = TaggedHeapObject::new();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        object.base.get_heap_object_if_weak(&raw mut heap_object)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        317,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"object.GetHeapObjectIfWeak(&heap_object)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_js_function_heap_object(heap_object)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        318,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsJSFunction(heap_object)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"%OptimizeFunctionOnNextCall(f); f(fun1);".as_ptr(),
        );
        // Verify that the feedback is still "gathered" despite a recompilation
        // of the full code.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(JSFunction::has_attached_optimized_code(
                        f.arrow().arrow().arrow(),
                        IsolateForSandbox::new::<isolate::Isolate>(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >
                        ))
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        325,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"f->HasAttachedOptimizedCode(i_isolate())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        object = FeedbackVector::get(JSFunction::feedback_vector(f.arrow().arrow().arrow()).arrow(), slot_for_a);
        let mut heap_object = TaggedHeapObject::new();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        object.base.get_heap_object_if_weak(&raw mut heap_object)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        329,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"object.GetHeapObjectIfWeak(&heap_object)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_js_function_heap_object(heap_object)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        330,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsJSFunction(heap_object)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static COMPILER_TEST_FEEDBACK_VECTOR_PRESERVED_ACROSS_RECOMPILES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_compiler_test_feedback_vector_preserved_across_recompiles_test_test_info() {
    *COMPILER_TEST_FEEDBACK_VECTOR_PRESERVED_ACROSS_RECOMPILES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompilerTestFeedbackVectorPreservedAcrossRecompilesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FeedbackVectorPreservedAcrossRecompiles".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    292,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                292,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                292,
            ),
            UniquePtrCompilerTestFeedbackVectorPreservedAcrossRecompilesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompilerTestFeedbackVectorPreservedAcrossRecompilesTest>>(TestFactoryImplVtable::<CompilerTestFeedbackVectorPreservedAcrossRecompilesTest>::new_compiler_test_feedback_vector_preserved_across_recompiles_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTestFeedbackVectorPreservedAcrossRecompilesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const COMPILER_TEST_FEEDBACK_VECTOR_PRESERVED_ACROSS_RECOMPILES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: CompilerTestFeedbackVectorPreservedAcrossRecompilesTestVtable {
        destroy: CompilerTestFeedbackVectorPreservedAcrossRecompilesTest::destroy,
        delete: |p0| unsafe {
            CompilerTestFeedbackVectorPreservedAcrossRecompilesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompilerTestFeedbackVectorPreservedAcrossRecompilesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestFeedbackVectorUnaffectedByScopeChangesTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CompilerTestFeedbackVectorUnaffectedByScopeChangesTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !(*V8_FLAGS.p()).lazy.to_bool() || (*V8_FLAGS.p()).lite_mode.to_bool() {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"function builder() {  call_target = function() { return 3; };  return (function() {    eval('');    return function() {      'use strict';      call_target();    }  })();}morphing_call = builder();".as_ptr());
        let f = cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(
            Utils::open_direct_handle_function(Local::<Function>::deref(&Local::<Function>::cast(
                MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(
                    Local::<v8_object::Object>::arrow(&v8_context::Context::global(
                        Local::<v8_context::Context>::arrow(&WithContextMixinVtable::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::context(
                            this as *const WithContextMixinVtable<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >,
                        )),
                    )),
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                    Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::new_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"morphing_call".as_ptr(),
                    )),
                )),
            ))),
        );
        // If we are compiling lazily then it should not be compiled, and so no
        // feedback vector allocated yet.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!SharedFunctionInfo::is_compiled(
                        JSFunction::shared(f.arrow().arrow().arrow()).arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        362,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!f->shared()->is_compiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"morphing_call();".as_ptr(),
        );
        // Now a feedback vector / closure feedback cell array is allocated.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        JSFunction::shared(f.arrow().arrow().arrow()).arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        367,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"f->shared()->is_compiled()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        JSFunction::has_feedback_vector(f.arrow().arrow().arrow())
                            || JSFunction::has_closure_feedback_cell_array(f.arrow().arrow().arrow())
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        368,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"f->has_feedback_vector() || f->has_closure_feedback_cell_array()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static COMPILER_TEST_FEEDBACK_VECTOR_UNAFFECTED_BY_SCOPE_CHANGES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_compiler_test_feedback_vector_unaffected_by_scope_changes_test_test_info() {
    *COMPILER_TEST_FEEDBACK_VECTOR_UNAFFECTED_BY_SCOPE_CHANGES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompilerTestFeedbackVectorUnaffectedByScopeChangesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FeedbackVectorUnaffectedByScopeChanges".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    334,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                334,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                334,
            ),
            UniquePtrCompilerTestFeedbackVectorUnaffectedByScopeChangesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompilerTestFeedbackVectorUnaffectedByScopeChangesTest>>(TestFactoryImplVtable::<CompilerTestFeedbackVectorUnaffectedByScopeChangesTest>::new_compiler_test_feedback_vector_unaffected_by_scope_changes_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTestFeedbackVectorUnaffectedByScopeChangesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const COMPILER_TEST_FEEDBACK_VECTOR_UNAFFECTED_BY_SCOPE_CHANGES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: CompilerTestFeedbackVectorUnaffectedByScopeChangesTestVtable {
        destroy: CompilerTestFeedbackVectorUnaffectedByScopeChangesTest::destroy,
        delete: |p0| unsafe {
            CompilerTestFeedbackVectorUnaffectedByScopeChangesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompilerTestFeedbackVectorUnaffectedByScopeChangesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Test that optimized code for different closures is actually shared.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestOptimizedCodeSharing1Test {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CompilerTestOptimizedCodeSharing1Test {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).stress_compaction, false);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        for i in 0..3i32 {
            Maybe::<bool>::from_just_mut(
                &mut v8_object::Object::set(
                    Local::<v8_object::Object>::arrow(&v8_context::Context::global(
                        Local::<v8_context::Context>::arrow(&WithContextMixinVtable::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::context(
                            this as *const WithContextMixinVtable<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >,
                        )),
                    )),
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                    Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::new_string(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        c"x".as_ptr(),
                    )),
                    Local::<Value>::from_local_integer(
                        Integer::make(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            ),
                            i,
                        ),
                    ),
                ),
            );
            // We only share optimized code
            // if there are at least two closures.
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"function MakeClosure() {  return function() { return x; };}var closure0 = MakeClosure();var closure1 = MakeClosure();%PrepareFunctionForOptimization(closure0);%DebugPrint(closure0());%OptimizeFunctionOnNextCall(closure0);%DebugPrint(closure0());closure1();var closure2 = MakeClosure(); closure2();".as_ptr());
            let fun1 = cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(
                Utils::open_direct_handle_function(Local::<Function>::deref(&Local::<Function>::cast(
                    MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(
                        Local::<v8_object::Object>::arrow(&v8_context::Context::global(
                            Local::<v8_context::Context>::arrow(&WithContextMixinVtable::<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >::context(
                                this as *const WithContextMixinVtable<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >,
                            )),
                        )),
                        WithContextMixinVtable::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::context(
                            this as *const WithContextMixinVtable<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >,
                        ),
                        Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::new_string(
                            this as *mut WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                            c"closure1".as_ptr(),
                        )),
                    )),
                ))),
            );
            let fun2 = cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(
                Utils::open_direct_handle_function(Local::<Function>::deref(&Local::<Function>::cast(
                    MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(
                        Local::<v8_object::Object>::arrow(&v8_context::Context::global(
                            Local::<v8_context::Context>::arrow(&WithContextMixinVtable::<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >::context(
                                this as *const WithContextMixinVtable<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >,
                            )),
                        )),
                        WithContextMixinVtable::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::context(
                            this as *const WithContextMixinVtable<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >,
                        ),
                        Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::new_string(
                            this as *mut WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                            c"closure2".as_ptr(),
                        )),
                    )),
                ))),
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            JSFunction::has_attached_optimized_code(
                                fun1.arrow().arrow().arrow(),
                                IsolateForSandbox::new::<isolate::Isolate>(WithIsolateScopeMixinVtable::<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >::i_isolate(
                                    this as *const WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >
                                ))
                            ) || !isolate::Isolate::use_optimizer(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ))
                        ),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                __size: 50,
                                _of: std::marker::PhantomData,
                            },
                            407,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"fun1->HasAttachedOptimizedCode(i_isolate()) || !i_isolate()->use_optimizer()"
                                        .as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            JSFunction::has_attached_optimized_code(
                                fun2.arrow().arrow().arrow(),
                                IsolateForSandbox::new::<isolate::Isolate>(WithIsolateScopeMixinVtable::<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >::i_isolate(
                                    this as *const WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >
                                ))
                            ) || !isolate::Isolate::use_optimizer(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ))
                        ),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                __size: 50,
                                _of: std::marker::PhantomData,
                            },
                            409,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"fun2->HasAttachedOptimizedCode(i_isolate()) || !i_isolate()->use_optimizer()"
                                        .as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<Tagged<Code>, Tagged<Code>>(
                    &raw mut gtest_ar,
                    c"fun1->code(i_isolate())".as_ptr(),
                    c"fun2->code(i_isolate())".as_ptr(),
                    &JSFunction::code(
                        fun1.arrow().arrow().arrow(),
                        IsolateForSandbox::new::<isolate::Isolate>(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        )),
                    ),
                    &JSFunction::code(
                        fun2.arrow().arrow().arrow(),
                        IsolateForSandbox::new::<isolate::Isolate>(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        )),
                    ),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            410,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static COMPILER_TEST_OPTIMIZED_CODE_SHARING1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_optimized_code_sharing1_test_test_info() {
    *COMPILER_TEST_OPTIMIZED_CODE_SHARING1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompilerTestOptimizedCodeSharing1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OptimizedCodeSharing1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    372,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                372,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                372,
            ),
            UniquePtrCompilerTestOptimizedCodeSharing1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompilerTestOptimizedCodeSharing1Test>>(TestFactoryImplVtable::<CompilerTestOptimizedCodeSharing1Test>::new_compiler_test_optimized_code_sharing1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTestOptimizedCodeSharing1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const COMPILER_TEST_OPTIMIZED_CODE_SHARING1_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Test that optimized code for different closures is actually shared.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: CompilerTestOptimizedCodeSharing1TestVtable {
        destroy: CompilerTestOptimizedCodeSharing1Test::destroy,
        delete: |p0| unsafe {
            CompilerTestOptimizedCodeSharing1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompilerTestOptimizedCodeSharing1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestCompileFunctionTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CompilerTestCompileFunctionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"var r = 10;".as_ptr(),
        );
        let mut math =
            Local::<v8_object::Object>::cast(MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(
                Local::<v8_object::Object>::arrow(&v8_context::Context::global(Local::<v8_context::Context>::arrow(
                    &WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                ))),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"Math".as_ptr(),
                )),
            )));
        rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::new(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"a = PI * r * r;x = r * cos(PI);y = r * sin(PI / 2);".as_ptr()), std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
        let fun = MaybeLocal::<Function>::to_local_checked(&mut ScriptCompiler::compile_function(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            &raw mut script_source,
            0,
            std::ptr::null_mut::<Local<v8_primitive::String>>(),
            1,
            &raw mut math,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!fun.base.base.is_empty()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        427,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!fun.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        rt::object!(
            no_compile = DisallowCompilation::construct_with_isolate(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        MaybeLocal::<Value>::to_local_checked(&mut Function::call(
            Local::<Function>::arrow(&raw const fun),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Value>::from_local_object(v8_context::Context::global(Local::<v8_context::Context>::arrow(
                &WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            ))),
            0,
            std::ptr::null_mut::<Local<Value>>(),
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Maybe::<bool>::from_just_mut(
                        &mut v8_object::Object::has(
                            Local::<v8_object::Object>::arrow(&v8_context::Context::global(
                                Local::<v8_context::Context>::arrow(&WithContextMixinVtable::<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >::context(
                                    this as *const WithContextMixinVtable<
                                        WithIsolateScopeMixinVtable<
                                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                        >,
                                    >
                                ))
                            )),
                            WithContextMixinVtable::<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >::context(
                                this as *const WithContextMixinVtable<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >
                            ),
                            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::new_string(
                                this as *mut WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                                c"a".as_ptr()
                            ))
                        )
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        431,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context()->Global()->Has(context(), NewString(\"a\")).FromJust()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let a = MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(
            Local::<v8_object::Object>::arrow(&v8_context::Context::global(Local::<v8_context::Context>::arrow(
                &WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            ))),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"a".as_ptr(),
            )),
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::is_number(Local::<Value>::arrow(&raw const a))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        434,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a->IsNumber()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Maybe::<bool>::from_just_mut(
                        &mut v8_object::Object::has(
                            Local::<v8_object::Object>::arrow(&v8_context::Context::global(
                                Local::<v8_context::Context>::arrow(&WithContextMixinVtable::<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >::context(
                                    this as *const WithContextMixinVtable<
                                        WithIsolateScopeMixinVtable<
                                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                        >,
                                    >
                                ))
                            )),
                            WithContextMixinVtable::<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >::context(
                                this as *const WithContextMixinVtable<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >
                            ),
                            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::new_string(
                                this as *mut WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                                c"x".as_ptr()
                            ))
                        )
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        435,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context()->Global()->Has(context(), NewString(\"x\")).FromJust()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        let x = MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(
            Local::<v8_object::Object>::arrow(&v8_context::Context::global(Local::<v8_context::Context>::arrow(
                &WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            ))),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"x".as_ptr(),
            )),
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::is_number(Local::<Value>::arrow(&raw const x))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        438,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"x->IsNumber()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Maybe::<bool>::from_just_mut(
                        &mut v8_object::Object::has(
                            Local::<v8_object::Object>::arrow(&v8_context::Context::global(
                                Local::<v8_context::Context>::arrow(&WithContextMixinVtable::<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >::context(
                                    this as *const WithContextMixinVtable<
                                        WithIsolateScopeMixinVtable<
                                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                        >,
                                    >
                                ))
                            )),
                            WithContextMixinVtable::<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >::context(
                                this as *const WithContextMixinVtable<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >
                            ),
                            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::new_string(
                                this as *mut WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                                c"y".as_ptr()
                            ))
                        )
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        439,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context()->Global()->Has(context(), NewString(\"y\")).FromJust()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        let y = MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(
            Local::<v8_object::Object>::arrow(&v8_context::Context::global(Local::<v8_context::Context>::arrow(
                &WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            ))),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"y".as_ptr(),
            )),
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::is_number(Local::<Value>::arrow(&raw const y))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        442,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"y->IsNumber()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"314.1592653589793".as_ptr(),
                c"a->NumberValue(context()).FromJust()".as_ptr(),
                &314.1592653589793,
                &Maybe::<f64>::from_just_mut(&mut Value::number_value(
                    Local::<Value>::arrow(&raw const a),
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                )),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        443,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"-10.0".as_ptr(),
                c"x->NumberValue(context()).FromJust()".as_ptr(),
                &-10.0,
                &Maybe::<f64>::from_just_mut(&mut Value::number_value(
                    Local::<Value>::arrow(&raw const x),
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                )),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        444,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"10.0".as_ptr(),
                c"y->NumberValue(context()).FromJust()".as_ptr(),
                &10.0,
                &Maybe::<f64>::from_just_mut(&mut Value::number_value(
                    Local::<Value>::arrow(&raw const y),
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                )),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        445,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
    }
}

pub static COMPILER_TEST_COMPILE_FUNCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_compile_function_test_test_info() {
    *COMPILER_TEST_COMPILE_FUNCTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompilerTestCompileFunctionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompileFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    414,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                414,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                414,
            ),
            UniquePtrCompilerTestCompileFunctionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompilerTestCompileFunctionTest>>(
                    TestFactoryImplVtable::<CompilerTestCompileFunctionTest>::new_compiler_test_compile_function_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTestCompileFunctionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const COMPILER_TEST_COMPILE_FUNCTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
        type_info: std::ptr::null(),
        slots: CompilerTestCompileFunctionTestVtable {
            destroy: CompilerTestCompileFunctionTest::destroy,
            delete: |p0| unsafe {
                CompilerTestCompileFunctionTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: CompilerTestCompileFunctionTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestCompileFunctionComplexTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CompilerTestCompileFunctionComplexTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"var x = 1;var y = 2;var z = 4;var a = {x: 8, y: 16};var b = {x: 32};".as_ptr(),
        );
        let mut ext = rt::room!([Local<v8_object::Object>; 2]);
        rt::construct_array(&raw mut ext as *mut Local<v8_object::Object>, rt::len(&raw const ext), |e_1| {
            *e_1 = Local::<v8_object::Object>::new()
        });
        ext[0] = Local::<v8_object::Object>::cast(MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(
            Local::<v8_object::Object>::arrow(&v8_context::Context::global(Local::<v8_context::Context>::arrow(
                &WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            ))),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"a".as_ptr(),
            )),
        )));
        ext[1] = Local::<v8_object::Object>::cast(MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(
            Local::<v8_object::Object>::arrow(&v8_context::Context::global(Local::<v8_context::Context>::arrow(
                &WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            ))),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"b".as_ptr(),
            )),
        )));
        rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::new(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"result = x + y + z".as_ptr()), std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
        let fun = MaybeLocal::<Function>::to_local_checked(&mut ScriptCompiler::compile_function(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            &raw mut script_source,
            0,
            std::ptr::null_mut::<Local<v8_primitive::String>>(),
            2,
            &raw mut ext as *mut Local<v8_object::Object>,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!fun.base.base.is_empty()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        466,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!fun.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        MaybeLocal::<Value>::to_local_checked(&mut Function::call(
            Local::<Function>::arrow(&raw const fun),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Value>::from_local_object(v8_context::Context::global(Local::<v8_context::Context>::arrow(
                &WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            ))),
            0,
            std::ptr::null_mut::<Local<Value>>(),
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Maybe::<bool>::from_just_mut(
                        &mut v8_object::Object::has(
                            Local::<v8_object::Object>::arrow(&v8_context::Context::global(
                                Local::<v8_context::Context>::arrow(&WithContextMixinVtable::<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >::context(
                                    this as *const WithContextMixinVtable<
                                        WithIsolateScopeMixinVtable<
                                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                        >,
                                    >
                                ))
                            )),
                            WithContextMixinVtable::<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >::context(
                                this as *const WithContextMixinVtable<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >
                            ),
                            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::new_string(
                                this as *mut WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                                c"result".as_ptr()
                            ))
                        )
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        469,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context()->Global()->Has(context(), NewString(\"result\")).FromJust()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let result = MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(
            Local::<v8_object::Object>::arrow(&v8_context::Context::global(Local::<v8_context::Context>::arrow(
                &WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            ))),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"result".as_ptr(),
            )),
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::is_number(Local::<Value>::arrow(
                        &raw const result
                    ))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        472,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result->IsNumber()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"52.0".as_ptr(),
                c"result->NumberValue(context()).FromJust()".as_ptr(),
                &52.0,
                &Maybe::<f64>::from_just_mut(&mut Value::number_value(
                    Local::<Value>::arrow(&raw const result),
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                )),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        473,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMPILER_TEST_COMPILE_FUNCTION_COMPLEX_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_compile_function_complex_test_test_info() {
    *COMPILER_TEST_COMPILE_FUNCTION_COMPLEX_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompilerTestCompileFunctionComplexTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompileFunctionComplex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    448,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                448,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                448,
            ),
            UniquePtrCompilerTestCompileFunctionComplexTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompilerTestCompileFunctionComplexTest>>(TestFactoryImplVtable::<CompilerTestCompileFunctionComplexTest>::new_compiler_test_compile_function_complex_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTestCompileFunctionComplexTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const COMPILER_TEST_COMPILE_FUNCTION_COMPLEX_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: CompilerTestCompileFunctionComplexTestVtable {
        destroy: CompilerTestCompileFunctionComplexTest::destroy,
        delete: |p0| unsafe {
            CompilerTestCompileFunctionComplexTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompilerTestCompileFunctionComplexTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestCompileFunctionArgsTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CompilerTestCompileFunctionArgsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"var a = {x: 23};".as_ptr(),
        );
        let mut ext = rt::room!([Local<v8_object::Object>; 1]);
        rt::construct_array(&raw mut ext as *mut Local<v8_object::Object>, rt::len(&raw const ext), |e_1| {
            *e_1 = Local::<v8_object::Object>::new()
        });
        ext[0] = Local::<v8_object::Object>::cast(MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(
            Local::<v8_object::Object>::arrow(&v8_context::Context::global(Local::<v8_context::Context>::arrow(
                &WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            ))),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"a".as_ptr(),
            )),
        )));
        rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::new(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"result = x + abc".as_ptr()), std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
        let mut arg = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"abc".as_ptr());
        let fun = MaybeLocal::<Function>::to_local_checked(&mut ScriptCompiler::compile_function(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            &raw mut script_source,
            1,
            &raw mut arg,
            1,
            &raw mut ext as *mut Local<v8_object::Object>,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"1".as_ptr(), c"fun->Get(context(), NewString(\"length\")) .ToLocalChecked() ->ToInt32(context()) .ToLocalChecked() ->Value()".as_ptr(), &1, &Int32::value(Local::<Int32>::arrow(&MaybeLocal::<Int32>::to_local_checked(&mut Value::to_int32(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(Local::<Function>::arrow(&raw const fun) as *mut v8_object::Object, WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>::context(this as *const WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>), Local::<Value>::from_local(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"length".as_ptr()))))), WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>::context(this as *const WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>))))));
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        491,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut arg_value = Local::<Value>::from_local_number(Number::make_f64(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            42.0,
        ));
        MaybeLocal::<Value>::to_local_checked(&mut Function::call(
            Local::<Function>::arrow(&raw const fun),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Value>::from_local_object(v8_context::Context::global(Local::<v8_context::Context>::arrow(
                &WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            ))),
            1,
            &raw mut arg_value,
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Maybe::<bool>::from_just_mut(
                        &mut v8_object::Object::has(
                            Local::<v8_object::Object>::arrow(&v8_context::Context::global(
                                Local::<v8_context::Context>::arrow(&WithContextMixinVtable::<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >::context(
                                    this as *const WithContextMixinVtable<
                                        WithIsolateScopeMixinVtable<
                                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                        >,
                                    >
                                ))
                            )),
                            WithContextMixinVtable::<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >::context(
                                this as *const WithContextMixinVtable<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >
                            ),
                            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::new_string(
                                this as *mut WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                                c"result".as_ptr()
                            ))
                        )
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        495,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context()->Global()->Has(context(), NewString(\"result\")).FromJust()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let result = MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(
            Local::<v8_object::Object>::arrow(&v8_context::Context::global(Local::<v8_context::Context>::arrow(
                &WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            ))),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"result".as_ptr(),
            )),
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::is_number(Local::<Value>::arrow(
                        &raw const result
                    ))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        498,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result->IsNumber()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"65.0".as_ptr(),
                c"result->NumberValue(context()).FromJust()".as_ptr(),
                &65.0,
                &Maybe::<f64>::from_just_mut(&mut Value::number_value(
                    Local::<Value>::arrow(&raw const result),
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                )),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        499,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMPILER_TEST_COMPILE_FUNCTION_ARGS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_compile_function_args_test_test_info() {
    *COMPILER_TEST_COMPILE_FUNCTION_ARGS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompilerTestCompileFunctionArgsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompileFunctionArgs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    476,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                476,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                476,
            ),
            UniquePtrCompilerTestCompileFunctionArgsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompilerTestCompileFunctionArgsTest>>(TestFactoryImplVtable::<CompilerTestCompileFunctionArgsTest>::new_compiler_test_compile_function_args_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTestCompileFunctionArgsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const COMPILER_TEST_COMPILE_FUNCTION_ARGS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: CompilerTestCompileFunctionArgsTestVtable {
        destroy: CompilerTestCompileFunctionArgsTest::destroy,
        delete: |p0| unsafe {
            CompilerTestCompileFunctionArgsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompilerTestCompileFunctionArgsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestCompileFunctionCommentsTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CompilerTestCompileFunctionCommentsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"var a = {x: 23, y: 1, z: 2};".as_ptr(),
        );
        let mut ext = rt::room!([Local<v8_object::Object>; 1]);
        rt::construct_array(&raw mut ext as *mut Local<v8_object::Object>, rt::len(&raw const ext), |e_1| {
            *e_1 = Local::<v8_object::Object>::new()
        });
        ext[0] = Local::<v8_object::Object>::cast(MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(
            Local::<v8_object::Object>::arrow(&v8_context::Context::global(Local::<v8_context::Context>::arrow(
                &WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            ))),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"a".as_ptr(),
            )),
        )));
        let source =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"'result = /* y + */ x + a\\u4e00 // + z'".as_ptr(),
            )
            .as_string();
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::new(
                source,
                std::ptr::null_mut::<CachedData>(),
                std::ptr::null_mut::<ConsumeCodeCacheTask>()
            )
        );
        let mut arg =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"'a\\u4e00'".as_ptr(),
            )
            .as_string();
        let fun = MaybeLocal::<Function>::to_local_checked(&mut ScriptCompiler::compile_function(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            &raw mut script_source,
            1,
            &raw mut arg,
            1,
            &raw mut ext as *mut Local<v8_object::Object>,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!fun.base.base.is_empty()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        515,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!fun.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let mut arg_value = Local::<Value>::from_local_number(Number::make_f64(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            42.0,
        ));
        MaybeLocal::<Value>::to_local_checked(&mut Function::call(
            Local::<Function>::arrow(&raw const fun),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Value>::from_local_object(v8_context::Context::global(Local::<v8_context::Context>::arrow(
                &WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            ))),
            1,
            &raw mut arg_value,
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Maybe::<bool>::from_just_mut(
                        &mut v8_object::Object::has(
                            Local::<v8_object::Object>::arrow(&v8_context::Context::global(
                                Local::<v8_context::Context>::arrow(&WithContextMixinVtable::<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >::context(
                                    this as *const WithContextMixinVtable<
                                        WithIsolateScopeMixinVtable<
                                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                        >,
                                    >
                                ))
                            )),
                            WithContextMixinVtable::<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >::context(
                                this as *const WithContextMixinVtable<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >
                            ),
                            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::new_string(
                                this as *mut WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                                c"result".as_ptr()
                            ))
                        )
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        519,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context()->Global()->Has(context(), NewString(\"result\")).FromJust()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let result = MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(
            Local::<v8_object::Object>::arrow(&v8_context::Context::global(Local::<v8_context::Context>::arrow(
                &WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            ))),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"result".as_ptr(),
            )),
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::is_number(Local::<Value>::arrow(
                        &raw const result
                    ))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        522,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result->IsNumber()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"65.0".as_ptr(),
                c"result->NumberValue(context()).FromJust()".as_ptr(),
                &65.0,
                &Maybe::<f64>::from_just_mut(&mut Value::number_value(
                    Local::<Value>::arrow(&raw const result),
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                )),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        523,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMPILER_TEST_COMPILE_FUNCTION_COMMENTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_compile_function_comments_test_test_info() {
    *COMPILER_TEST_COMPILE_FUNCTION_COMMENTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompilerTestCompileFunctionCommentsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompileFunctionComments".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    502,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                502,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                502,
            ),
            UniquePtrCompilerTestCompileFunctionCommentsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompilerTestCompileFunctionCommentsTest>>(TestFactoryImplVtable::<CompilerTestCompileFunctionCommentsTest>::new_compiler_test_compile_function_comments_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTestCompileFunctionCommentsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const COMPILER_TEST_COMPILE_FUNCTION_COMMENTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: CompilerTestCompileFunctionCommentsTestVtable {
        destroy: CompilerTestCompileFunctionCommentsTest::destroy,
        delete: |p0| unsafe {
            CompilerTestCompileFunctionCommentsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompilerTestCompileFunctionCommentsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestCompileFunctionNonIdentifierArgsTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CompilerTestCompileFunctionNonIdentifierArgsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::new(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"result = 1".as_ptr()), std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
        let mut arg = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"b }".as_ptr());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        ScriptCompiler::compile_function(
                            WithContextMixinVtable::<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >::context(
                                this as *const WithContextMixinVtable<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >
                            ),
                            &raw mut script_source,
                            1,
                            &raw mut arg,
                            0,
                            std::ptr::null_mut::<Local<v8_object::Object>>(),
                            ScriptCompiler::NO_COMPILE_OPTIONS,
                            NoCacheReason::NoCacheNoReason
                        )
                        .is_empty()
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        532,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v8::ScriptCompiler::CompileFunction(context(), &script_source, 1, &arg) .IsEmpty()"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static COMPILER_TEST_COMPILE_FUNCTION_NON_IDENTIFIER_ARGS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_compiler_test_compile_function_non_identifier_args_test_test_info() {
    *COMPILER_TEST_COMPILE_FUNCTION_NON_IDENTIFIER_ARGS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompilerTestCompileFunctionNonIdentifierArgsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompileFunctionNonIdentifierArgs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    526,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                526,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                526,
            ),
            UniquePtrCompilerTestCompileFunctionNonIdentifierArgsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompilerTestCompileFunctionNonIdentifierArgsTest>>(TestFactoryImplVtable::<CompilerTestCompileFunctionNonIdentifierArgsTest>::new_compiler_test_compile_function_non_identifier_args_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTestCompileFunctionNonIdentifierArgsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const COMPILER_TEST_COMPILE_FUNCTION_NON_IDENTIFIER_ARGS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: CompilerTestCompileFunctionNonIdentifierArgsTestVtable {
        destroy: CompilerTestCompileFunctionNonIdentifierArgsTest::destroy,
        delete: |p0| unsafe {
            CompilerTestCompileFunctionNonIdentifierArgsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompilerTestCompileFunctionNonIdentifierArgsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestCompileFunctionRenderCallSiteTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CompilerTestCompileFunctionRenderCallSiteTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        {
            rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::new(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, *TEST_BODY_SOURCE1.p()), std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
            let fun = MaybeLocal::<Function>::to_local_checked(&mut ScriptCompiler::compile_function(
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                &raw mut script_source,
                0,
                std::ptr::null_mut::<Local<v8_primitive::String>>(),
                0,
                std::ptr::null_mut::<Local<v8_object::Object>>(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(!fun.base.base.is_empty()),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                __size: 50,
                                _of: std::marker::PhantomData,
                            },
                            560,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"!fun.IsEmpty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            let result = MaybeLocal::<Value>::to_local_checked(&mut Function::call(
                Local::<Function>::arrow(&raw const fun),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                Local::<Value>::from_local_object(v8_context::Context::global(Local::<v8_context::Context>::arrow(
                    &WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                ))),
                0,
                std::ptr::null_mut::<Local<Value>>(),
            ));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Value::is_string(Local::<Value>::arrow(
                            &raw const result
                        ))),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                __size: 50,
                                _of: std::marker::PhantomData,
                            },
                            563,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result->IsString()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Maybe::<bool>::from_just_mut(&mut Value::equals(
                            Local::<v8_primitive::String>::arrow(&Local::<v8_primitive::String>::cast(result))
                                as *const Value,
                            WithContextMixinVtable::<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >::context(
                                this as *const WithContextMixinVtable<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >
                            ),
                            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::new_string(
                                this as *mut WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                                *TEST_BODY_EXPECT1.p()
                            ))
                        ))),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                __size: 50,
                                _of: std::marker::PhantomData,
                            },
                            566,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"v8::Local<v8::String>::Cast(result) ->Equals(context(), NewString(expect1)) .FromJust()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
        {
            rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::new(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, *TEST_BODY_SOURCE2.p()), std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
            let fun = MaybeLocal::<Function>::to_local_checked(&mut ScriptCompiler::compile_function(
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                &raw mut script_source,
                0,
                std::ptr::null_mut::<Local<v8_primitive::String>>(),
                0,
                std::ptr::null_mut::<Local<v8_object::Object>>(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            let result = MaybeLocal::<Value>::to_local_checked(&mut Function::call(
                Local::<Function>::arrow(&raw const fun),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                Local::<Value>::from_local_object(v8_context::Context::global(Local::<v8_context::Context>::arrow(
                    &WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                ))),
                0,
                std::ptr::null_mut::<Local<Value>>(),
            ));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Value::is_string(Local::<Value>::arrow(
                            &raw const result
                        ))),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                __size: 50,
                                _of: std::marker::PhantomData,
                            },
                            575,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result->IsString()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Maybe::<bool>::from_just_mut(&mut Value::equals(
                            Local::<v8_primitive::String>::arrow(&Local::<v8_primitive::String>::cast(result))
                                as *const Value,
                            WithContextMixinVtable::<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >::context(
                                this as *const WithContextMixinVtable<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >
                            ),
                            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::new_string(
                                this as *mut WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                                *TEST_BODY_EXPECT2.p()
                            ))
                        ))),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                __size: 50,
                                _of: std::marker::PhantomData,
                            },
                            578,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"v8::Local<v8::String>::Cast(result) ->Equals(context(), NewString(expect2)) .FromJust()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
    }
}

pub static COMPILER_TEST_COMPILE_FUNCTION_RENDER_CALL_SITE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_compile_function_render_call_site_test_test_info() {
    *COMPILER_TEST_COMPILE_FUNCTION_RENDER_CALL_SITE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompilerTestCompileFunctionRenderCallSiteTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompileFunctionRenderCallSite".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    535,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                535,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                535,
            ),
            UniquePtrCompilerTestCompileFunctionRenderCallSiteTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompilerTestCompileFunctionRenderCallSiteTest>>(TestFactoryImplVtable::<CompilerTestCompileFunctionRenderCallSiteTest>::new_compiler_test_compile_function_render_call_site_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_SOURCE1: rt::Global<*const i8> =
    rt::Global::new(c"try {  var a = [];  a[0]();} catch (e) {  return e.toString();}".as_ptr());

pub static TEST_BODY_EXPECT1: rt::Global<*const i8> = rt::Global::new(c"TypeError: a[0] is not a function".as_ptr());

pub static TEST_BODY_SOURCE2: rt::Global<*const i8> = rt::Global::new(
    c"try {  (function() {    var a = [];    a[0]();  })()} catch (e) {  return e.toString();}".as_ptr(),
);

pub static TEST_BODY_EXPECT2: rt::Global<*const i8> = rt::Global::new(c"TypeError: a[0] is not a function".as_ptr());

impl CompilerTestCompileFunctionRenderCallSiteTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const COMPILER_TEST_COMPILE_FUNCTION_RENDER_CALL_SITE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: CompilerTestCompileFunctionRenderCallSiteTestVtable {
        destroy: CompilerTestCompileFunctionRenderCallSiteTest::destroy,
        delete: |p0| unsafe {
            CompilerTestCompileFunctionRenderCallSiteTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompilerTestCompileFunctionRenderCallSiteTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestCompileFunctionQuirksTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CompilerTestCompileFunctionQuirksTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        {
            rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::new(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, *TEST_BODY_SOURCE.p()), std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
            let fun = MaybeLocal::<Function>::to_local_checked(&mut ScriptCompiler::compile_function(
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                &raw mut script_source,
                0,
                std::ptr::null_mut::<Local<v8_primitive::String>>(),
                0,
                std::ptr::null_mut::<Local<v8_object::Object>>(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            let result = MaybeLocal::<Value>::to_local_checked(&mut Function::call(
                Local::<Function>::arrow(&raw const fun),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                Local::<Value>::from_local_object(v8_context::Context::global(Local::<v8_context::Context>::arrow(
                    &WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                ))),
                0,
                std::ptr::null_mut::<Local<Value>>(),
            ));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Value::is_string(Local::<Value>::arrow(
                            &raw const result
                        ))),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                __size: 50,
                                _of: std::marker::PhantomData,
                            },
                            595,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result->IsString()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Maybe::<bool>::from_just_mut(&mut Value::equals(
                            Local::<v8_primitive::String>::arrow(&Local::<v8_primitive::String>::cast(result))
                                as *const Value,
                            WithContextMixinVtable::<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >::context(
                                this as *const WithContextMixinVtable<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >
                            ),
                            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::new_string(
                                this as *mut WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                                *TEST_BODY_EXPECT.p()
                            ))
                        ))),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                __size: 50,
                                _of: std::marker::PhantomData,
                            },
                            598,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"v8::Local<v8::String>::Cast(result) ->Equals(context(), NewString(expect)) .FromJust()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
        {
            rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::new(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, *COMPILER_TEST_COMPILE_FUNCTION_QUIRKS_TEST_TEST_BODY_SOURCE.p()), std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
            rt::object!(
                try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            ScriptCompiler::compile_function(
                                WithContextMixinVtable::<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >::context(
                                    this as *const WithContextMixinVtable<
                                        WithIsolateScopeMixinVtable<
                                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                        >,
                                    >
                                ),
                                &raw mut script_source,
                                0,
                                std::ptr::null_mut::<Local<v8_primitive::String>>(),
                                0,
                                std::ptr::null_mut::<Local<v8_object::Object>>(),
                                ScriptCompiler::NO_COMPILE_OPTIONS,
                                NoCacheReason::NoCacheNoReason
                            )
                            .is_empty()
                        ),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                __size: 50,
                                _of: std::marker::PhantomData,
                            },
                            605,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"v8::ScriptCompiler::CompileFunction(context(), &script_source) .IsEmpty()"
                                        .as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(TryCatch::has_caught(try_catch)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                __size: 50,
                                _of: std::marker::PhantomData,
                            },
                            606,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"try_catch.HasCaught()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
        {
            rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::new(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, *COMPILER_TEST_COMPILE_FUNCTION_QUIRKS_TEST_TEST_BODY_SOURCE_2.p()), std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
            rt::object!(
                try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            ScriptCompiler::compile_function(
                                WithContextMixinVtable::<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >::context(
                                    this as *const WithContextMixinVtable<
                                        WithIsolateScopeMixinVtable<
                                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                        >,
                                    >
                                ),
                                &raw mut script_source,
                                0,
                                std::ptr::null_mut::<Local<v8_primitive::String>>(),
                                0,
                                std::ptr::null_mut::<Local<v8_object::Object>>(),
                                ScriptCompiler::NO_COMPILE_OPTIONS,
                                NoCacheReason::NoCacheNoReason
                            )
                            .is_empty()
                        ),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                __size: 50,
                                _of: std::marker::PhantomData,
                            },
                            613,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"v8::ScriptCompiler::CompileFunction(context(), &script_source) .IsEmpty()"
                                        .as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(TryCatch::has_caught(try_catch)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                __size: 50,
                                _of: std::marker::PhantomData,
                            },
                            614,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"try_catch.HasCaught()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
    }
}

pub static COMPILER_TEST_COMPILE_FUNCTION_QUIRKS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_compile_function_quirks_test_test_info() {
    *COMPILER_TEST_COMPILE_FUNCTION_QUIRKS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompilerTestCompileFunctionQuirksTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompileFunctionQuirks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    582,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                582,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                582,
            ),
            UniquePtrCompilerTestCompileFunctionQuirksTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompilerTestCompileFunctionQuirksTest>>(TestFactoryImplVtable::<CompilerTestCompileFunctionQuirksTest>::new_compiler_test_compile_function_quirks_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_SOURCE: rt::Global<*const i8> = rt::Global::new(c"[x, y] = ['ab', 'cd'];return x + y".as_ptr());

pub static TEST_BODY_EXPECT: rt::Global<*const i8> = rt::Global::new(c"abcd".as_ptr());

pub static COMPILER_TEST_COMPILE_FUNCTION_QUIRKS_TEST_TEST_BODY_SOURCE: rt::Global<*const i8> =
    rt::Global::new(c"'use strict'; var a = 077".as_ptr());

pub static COMPILER_TEST_COMPILE_FUNCTION_QUIRKS_TEST_TEST_BODY_SOURCE_2: rt::Global<*const i8> =
    rt::Global::new(c"{ let x; { var x } }".as_ptr());

impl CompilerTestCompileFunctionQuirksTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const COMPILER_TEST_COMPILE_FUNCTION_QUIRKS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: CompilerTestCompileFunctionQuirksTestVtable {
        destroy: CompilerTestCompileFunctionQuirksTest::destroy,
        delete: |p0| unsafe {
            CompilerTestCompileFunctionQuirksTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompilerTestCompileFunctionQuirksTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestCompileFunctionScriptOriginTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CompilerTestCompileFunctionScriptOriginTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"test".as_ptr()
                )),
                22,
                41,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new()
            )
        );
        rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::with_origin(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"throw new Error()".as_ptr()), origin, std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
        let fun = MaybeLocal::<Function>::to_local_checked(&mut ScriptCompiler::compile_function(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            &raw mut script_source,
            0,
            std::ptr::null_mut::<Local<v8_primitive::String>>(),
            0,
            std::ptr::null_mut::<Local<v8_object::Object>>(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!fun.base.base.is_empty()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        626,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!fun.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let fun_i = cast::<Handle<JSReceiver>, Handle<JSFunction>, JSFunction, JSReceiver>(
            Utils::open_handle_function(Local::<Function>::deref(&raw const fun)),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_shared_function_info_heap_object(
                        JSFunction::shared(fun_i.arrow().arrow()).base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        628,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSharedFunctionInfo(fun_i->shared())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::strict_equals(
                        Local::<Value>::arrow(&Utils::to_local_object(direct_handle_tagged::<TaggedObject, Object>(
                            Script::name(
                                cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(
                                    SharedFunctionInfo::script(JSFunction::shared(fun_i.arrow().arrow()).arrow())
                                )
                                .arrow()
                            ),
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            )
                        ))),
                        Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::new_string(
                            this as *mut WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                            c"test".as_ptr()
                        ))
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        633,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"Utils::ToLocal(i::direct_handle( i::Cast<i::Script>(fun_i->shared()->script())->name(), i_isolate())) ->StrictEquals(NewString(\"test\"))".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        rt::object!(
            try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        Isolate::set_capture_stack_trace_for_uncaught_exceptions(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            true,
            10,
            StackTrace::OVERVIEW,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        Function::call(
                            Local::<Function>::arrow(&raw const fun),
                            WithContextMixinVtable::<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >::context(
                                this as *const WithContextMixinVtable<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >
                            ),
                            Local::<Value>::from_local_object(v8_context::Context::global(
                                Local::<v8_context::Context>::arrow(&WithContextMixinVtable::<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >::context(
                                    this as *const WithContextMixinVtable<
                                        WithIsolateScopeMixinVtable<
                                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                        >,
                                    >
                                ))
                            )),
                            0,
                            std::ptr::null_mut::<Local<Value>>()
                        )
                        .is_empty()
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        636,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"fun->Call(context(), context()->Global(), 0, nullptr).IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(TryCatch::has_caught(try_catch)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        637,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_catch.HasCaught()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!TryCatch::exception(try_catch).base.base.is_empty()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        638,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!try_catch.Exception().IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let stack = Exception::get_stack_trace(TryCatch::exception(try_catch));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!stack.base.base.is_empty()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        641,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!stack.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_gt_i32(
                &raw mut gtest_ar,
                c"stack->GetFrameCount()".as_ptr(),
                c"0".as_ptr(),
                &StackTrace::get_frame_count(Local::<StackTrace>::arrow(&raw const stack)),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        642,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let frame = StackTrace::get_frame(
            Local::<StackTrace>::arrow(&raw const stack),
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"23".as_ptr(),
                c"frame->GetLineNumber()".as_ptr(),
                &23,
                &StackFrame::get_line_number(Local::<StackFrame>::arrow(&raw const frame)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        644,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"42 + strlen(\"throw \")".as_ptr(),
                c"static_cast<unsigned>(frame->GetColumn())".as_ptr(),
                &42usize.wrapping_add(6),
                &(StackFrame::get_column(Local::<StackFrame>::arrow(&raw const frame)) as u32),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        645,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMPILER_TEST_COMPILE_FUNCTION_SCRIPT_ORIGIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_compile_function_script_origin_test_test_info() {
    *COMPILER_TEST_COMPILE_FUNCTION_SCRIPT_ORIGIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompilerTestCompileFunctionScriptOriginTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompileFunctionScriptOrigin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    618,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                618,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                618,
            ),
            UniquePtrCompilerTestCompileFunctionScriptOriginTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompilerTestCompileFunctionScriptOriginTest>>(TestFactoryImplVtable::<CompilerTestCompileFunctionScriptOriginTest>::new_compiler_test_compile_function_script_origin_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTestCompileFunctionScriptOriginTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const COMPILER_TEST_COMPILE_FUNCTION_SCRIPT_ORIGIN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: CompilerTestCompileFunctionScriptOriginTestVtable {
        destroy: CompilerTestCompileFunctionScriptOriginTest::destroy,
        delete: |p0| unsafe {
            CompilerTestCompileFunctionScriptOriginTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompilerTestCompileFunctionScriptOriginTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestCompileFunctionFunctionToStringTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CompilerTestCompileFunctionFunctionToStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )));
            // Regression test for v8:6190
            {
                rt::local!(
                    origin = ScriptOrigin::construct(
                        Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::new_string(
                            this as *mut WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                            c"test".as_ptr()
                        )),
                        22,
                        41,
                        false,
                        -1,
                        Local::<Value>::new(),
                        false,
                        false,
                        false,
                        Local::<Data>::new()
                    )
                );
                rt::scoped!(
                    ScriptCompilerSource,
                    script_source =
                        ScriptCompilerSource::with_origin(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::new_string(
                                this as *mut WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                                c"return event".as_ptr()
                            ),
                            origin,
                            std::ptr::null_mut::<CachedData>(),
                            std::ptr::null_mut::<ConsumeCodeCacheTask>()
                        )
                );
                let mut params: [Local<v8_primitive::String>; 1] = [WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"event".as_ptr(),
                )];
                rt::object!(
                    try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >
                    ))
                );
                let mut maybe_fun = ScriptCompiler::compile_function(
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                    &raw mut script_source,
                    arraysize!(params),
                    &raw mut params as *mut Local<v8_primitive::String>,
                    0,
                    std::ptr::null_mut::<Local<v8_object::Object>>(),
                    ScriptCompiler::NO_COMPILE_OPTIONS,
                    NoCacheReason::NoCacheNoReason,
                );
                check_not_caught!(
                    this,
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >
                    ),
                    try_catch
                );
                let fun = MaybeLocal::<Function>::to_local_checked(&raw mut maybe_fun);
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(!fun.base.base.is_empty()),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                    __size: 50,
                                    _of: std::marker::PhantomData,
                                },
                                679,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!fun.IsEmpty()".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(!TryCatch::has_caught(try_catch)),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                    __size: 50,
                                    _of: std::marker::PhantomData,
                                },
                                680,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!try_catch.HasCaught()".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                let result = MaybeLocal::<v8_primitive::String>::to_local_checked(&mut Value::to_string(
                    Local::<Function>::arrow(&raw const fun) as *const Value,
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                ));
                let expected = WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"function (event) {\nreturn event\n}".as_ptr(),
                );
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(Maybe::<bool>::from_just_mut(
                                &mut Value::equals(
                                    Local::<v8_primitive::String>::arrow(&raw const expected) as *const Value,
                                    WithContextMixinVtable::<
                                        WithIsolateScopeMixinVtable<
                                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                        >,
                                    >::context(
                                        this as *const WithContextMixinVtable<
                                            WithIsolateScopeMixinVtable<
                                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                            >,
                                        >
                                    ),
                                    Local::<Value>::from_local(result)
                                )
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                    __size: 50,
                                    _of: std::marker::PhantomData,
                                },
                                686,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"expected->Equals(context(), result).FromJust()".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
            }
            // With no parameters:
            {
                rt::local!(
                    origin = ScriptOrigin::construct(
                        Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::new_string(
                            this as *mut WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                            c"test".as_ptr()
                        )),
                        17,
                        31,
                        false,
                        -1,
                        Local::<Value>::new(),
                        false,
                        false,
                        false,
                        Local::<Data>::new()
                    )
                );
                rt::scoped!(
                    ScriptCompilerSource,
                    script_source =
                        ScriptCompilerSource::with_origin(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::new_string(
                                this as *mut WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                                c"return 0".as_ptr()
                            ),
                            origin,
                            std::ptr::null_mut::<CachedData>(),
                            std::ptr::null_mut::<ConsumeCodeCacheTask>()
                        )
                );
                rt::object!(
                    try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >
                    ))
                );
                let mut maybe_fun = ScriptCompiler::compile_function(
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                    &raw mut script_source,
                    0,
                    std::ptr::null_mut::<Local<v8_primitive::String>>(),
                    0,
                    std::ptr::null_mut::<Local<v8_object::Object>>(),
                    ScriptCompiler::NO_COMPILE_OPTIONS,
                    NoCacheReason::NoCacheNoReason,
                );
                check_not_caught!(
                    this,
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >
                    ),
                    try_catch
                );
                let fun = MaybeLocal::<Function>::to_local_checked(&raw mut maybe_fun);
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(!fun.base.base.is_empty()),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                    __size: 50,
                                    _of: std::marker::PhantomData,
                                },
                                702,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!fun.IsEmpty()".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(!TryCatch::has_caught(try_catch)),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                    __size: 50,
                                    _of: std::marker::PhantomData,
                                },
                                703,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!try_catch.HasCaught()".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                let result = MaybeLocal::<v8_primitive::String>::to_local_checked(&mut Value::to_string(
                    Local::<Function>::arrow(&raw const fun) as *const Value,
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                ));
                let expected = WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"function () {\nreturn 0\n}".as_ptr(),
                );
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(Maybe::<bool>::from_just_mut(
                                &mut Value::equals(
                                    Local::<v8_primitive::String>::arrow(&raw const expected) as *const Value,
                                    WithContextMixinVtable::<
                                        WithIsolateScopeMixinVtable<
                                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                        >,
                                    >::context(
                                        this as *const WithContextMixinVtable<
                                            WithIsolateScopeMixinVtable<
                                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                            >,
                                        >
                                    ),
                                    Local::<Value>::from_local(result)
                                )
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                    __size: 50,
                                    _of: std::marker::PhantomData,
                                },
                                709,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"expected->Equals(context(), result).FromJust()".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
            }
            // With a name:
            {
                rt::local!(
                    origin = ScriptOrigin::construct(
                        Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::new_string(
                            this as *mut WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                            c"test".as_ptr()
                        )),
                        17,
                        31,
                        false,
                        -1,
                        Local::<Value>::new(),
                        false,
                        false,
                        false,
                        Local::<Data>::new()
                    )
                );
                rt::scoped!(
                    ScriptCompilerSource,
                    script_source =
                        ScriptCompilerSource::with_origin(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::new_string(
                                this as *mut WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                                c"return 0".as_ptr()
                            ),
                            origin,
                            std::ptr::null_mut::<CachedData>(),
                            std::ptr::null_mut::<ConsumeCodeCacheTask>()
                        )
                );
                rt::object!(
                    try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >
                    ))
                );
                let mut maybe_fun = ScriptCompiler::compile_function(
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                    &raw mut script_source,
                    0,
                    std::ptr::null_mut::<Local<v8_primitive::String>>(),
                    0,
                    std::ptr::null_mut::<Local<v8_object::Object>>(),
                    ScriptCompiler::NO_COMPILE_OPTIONS,
                    NoCacheReason::NoCacheNoReason,
                );
                check_not_caught!(
                    this,
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >
                    ),
                    try_catch
                );
                let fun = MaybeLocal::<Function>::to_local_checked(&raw mut maybe_fun);
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(!fun.base.base.is_empty()),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                    __size: 50,
                                    _of: std::marker::PhantomData,
                                },
                                725,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!fun.IsEmpty()".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(!TryCatch::has_caught(try_catch)),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                    __size: 50,
                                    _of: std::marker::PhantomData,
                                },
                                726,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!try_catch.HasCaught()".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                Function::set_name(Local::<Function>::arrow(&raw const fun), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"onclick".as_ptr()));
                let result = MaybeLocal::<v8_primitive::String>::to_local_checked(&mut Value::to_string(
                    Local::<Function>::arrow(&raw const fun) as *const Value,
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                ));
                let expected = WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"function onclick() {\nreturn 0\n}".as_ptr(),
                );
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(Maybe::<bool>::from_just_mut(
                                &mut Value::equals(
                                    Local::<v8_primitive::String>::arrow(&raw const expected) as *const Value,
                                    WithContextMixinVtable::<
                                        WithIsolateScopeMixinVtable<
                                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                        >,
                                    >::context(
                                        this as *const WithContextMixinVtable<
                                            WithIsolateScopeMixinVtable<
                                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                            >,
                                        >
                                    ),
                                    Local::<Value>::from_local(result)
                                )
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                    __size: 50,
                                    _of: std::marker::PhantomData,
                                },
                                735,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"expected->Equals(context(), result).FromJust()".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
            }
        }
    }
}

pub static COMPILER_TEST_COMPILE_FUNCTION_FUNCTION_TO_STRING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_compiler_test_compile_function_function_to_string_test_test_info() {
    *COMPILER_TEST_COMPILE_FUNCTION_FUNCTION_TO_STRING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompilerTestCompileFunctionFunctionToStringTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompileFunctionFunctionToString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    648,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                648,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                648,
            ),
            UniquePtrCompilerTestCompileFunctionFunctionToStringTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompilerTestCompileFunctionFunctionToStringTest>>(TestFactoryImplVtable::<CompilerTestCompileFunctionFunctionToStringTest>::new_compiler_test_compile_function_function_to_string_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTestCompileFunctionFunctionToStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const COMPILER_TEST_COMPILE_FUNCTION_FUNCTION_TO_STRING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: CompilerTestCompileFunctionFunctionToStringTestVtable {
        destroy: CompilerTestCompileFunctionFunctionToStringTest::destroy,
        delete: |p0| unsafe {
            CompilerTestCompileFunctionFunctionToStringTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompilerTestCompileFunctionFunctionToStringTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

macro_rules! check_not_caught {
    ($this:expr, $__local_context:expr, $try_catch:expr) => {
        let op: *const i8 = c"v8::ScriptCompiler::CompileFunction".as_ptr();
        if crate::include::v8_exception::TryCatch::has_caught($try_catch) {
            rt::object!(crate::include::v8_primitive::Utf8Value, error = crate::include::v8_primitive::Utf8Value::construct(crate::test_::unittests::test_utils::WithIsolateScopeMixinVtable::<crate::test_::unittests::test_utils::WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate($this as *const crate::test_::unittests::test_utils::WithIsolateScopeMixinVtable<crate::test_::unittests::test_utils::WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), crate::include::v8_local_handle::Local::<crate::include::v8_value::Value>::from_local(crate::include::v8_local_handle::MaybeLocal::<crate::include::v8_primitive::String>::to_local_checked(&mut crate::include::v8_value::Value::to_string(crate::include::v8_local_handle::Local::<crate::include::v8_value::Value>::arrow(&crate::include::v8_exception::TryCatch::exception($try_catch)), $__local_context)))));
            crate::src::base::logging::v8_fatal(c"Unexpected exception thrown during %s:\n\t%s\n".as_ptr(), rt::va!(op, crate::include::v8_primitive::Utf8Value::deref(error)));
        }
    };
}
pub(crate) use check_not_caught;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestInvocationCountTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CompilerTestInvocationCountTest {
    pub unsafe fn test_body(this: *mut Self) {
        if (*V8_FLAGS.p()).lite_mode.to_bool() {
            return;
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"function bar() {};%EnsureFeedbackVectorForFunction(bar);function foo() { return bar(); };%EnsureFeedbackVectorForFunction(foo);foo();".as_ptr());
        let foo = cast::<DirectHandle<Object>, DirectHandle<JSFunction>, JSFunction, Object>(get_global_property(
            c"foo".as_ptr(),
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"foo->feedback_vector()->invocation_count()".as_ptr(),
                &1,
                &FeedbackVector::invocation_count(JSFunction::feedback_vector(foo.arrow().arrow().arrow()).arrow()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        753,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"foo()".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"foo->feedback_vector()->invocation_count()".as_ptr(),
                &2,
                &FeedbackVector::invocation_count(JSFunction::feedback_vector(foo.arrow().arrow().arrow()).arrow()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        755,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"bar()".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"foo->feedback_vector()->invocation_count()".as_ptr(),
                &2,
                &FeedbackVector::invocation_count(JSFunction::feedback_vector(foo.arrow().arrow().arrow()).arrow()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        757,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"foo(); foo()".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"4".as_ptr(),
                c"foo->feedback_vector()->invocation_count()".as_ptr(),
                &4,
                &FeedbackVector::invocation_count(JSFunction::feedback_vector(foo.arrow().arrow().arrow()).arrow()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        759,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMPILER_TEST_INVOCATION_COUNT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_invocation_count_test_test_info() {
    *COMPILER_TEST_INVOCATION_COUNT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompilerTestInvocationCountTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InvocationCount".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    741,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                741,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                741,
            ),
            UniquePtrCompilerTestInvocationCountTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompilerTestInvocationCountTest>>(
                    TestFactoryImplVtable::<CompilerTestInvocationCountTest>::new_compiler_test_invocation_count_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTestInvocationCountTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const COMPILER_TEST_INVOCATION_COUNT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
        type_info: std::ptr::null(),
        slots: CompilerTestInvocationCountTestVtable {
            destroy: CompilerTestInvocationCountTest::destroy,
            delete: |p0| unsafe {
                CompilerTestInvocationCountTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: CompilerTestInvocationCountTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestShallowEagerCompilationTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CompilerTestShallowEagerCompilationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let source = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"function f(x) {  return x + x;}f(2)".as_ptr());
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::new(
                source,
                std::ptr::null_mut::<CachedData>(),
                std::ptr::null_mut::<ConsumeCodeCacheTask>()
            )
        );
        let script = MaybeLocal::<v8_script::Script>::to_local_checked(&mut ScriptCompiler::compile(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            &raw mut script_source,
            ScriptCompiler::EAGER_COMPILE,
            NoCacheReason::NoCacheNoReason,
        ));
        {
            rt::object!(
                no_compile_expected = DisallowCompilation::construct_with_isolate(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            let result = MaybeLocal::<Value>::to_local_checked(&mut v8_script::Script::run(
                Local::<v8_script::Script>::arrow(&raw const script),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            ));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"4".as_ptr(),
                    c"result->Int32Value(context()).FromJust()".as_ptr(),
                    &4,
                    &Maybe::<i32>::from_just_mut(&mut Value::int32_value(
                        Local::<Value>::arrow(&raw const result),
                        WithContextMixinVtable::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::context(
                            this as *const WithContextMixinVtable<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >,
                        ),
                    )),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            777,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static COMPILER_TEST_SHALLOW_EAGER_COMPILATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_shallow_eager_compilation_test_test_info() {
    *COMPILER_TEST_SHALLOW_EAGER_COMPILATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompilerTestShallowEagerCompilationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ShallowEagerCompilation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    762,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                762,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                762,
            ),
            UniquePtrCompilerTestShallowEagerCompilationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompilerTestShallowEagerCompilationTest>>(TestFactoryImplVtable::<CompilerTestShallowEagerCompilationTest>::new_compiler_test_shallow_eager_compilation_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTestShallowEagerCompilationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const COMPILER_TEST_SHALLOW_EAGER_COMPILATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: CompilerTestShallowEagerCompilationTestVtable {
        destroy: CompilerTestShallowEagerCompilationTest::destroy,
        delete: |p0| unsafe {
            CompilerTestShallowEagerCompilationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompilerTestShallowEagerCompilationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestDeepEagerCompilationTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CompilerTestDeepEagerCompilationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let source = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"function f(x) {  function g(x) {    function h(x) {      return x ** x;    }    return h(x) * h(x);  }  return g(x) + g(x);}f(2)".as_ptr());
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::new(
                source,
                std::ptr::null_mut::<CachedData>(),
                std::ptr::null_mut::<ConsumeCodeCacheTask>()
            )
        );
        let script = MaybeLocal::<v8_script::Script>::to_local_checked(&mut ScriptCompiler::compile(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            &raw mut script_source,
            ScriptCompiler::EAGER_COMPILE,
            NoCacheReason::NoCacheNoReason,
        ));
        {
            rt::object!(
                no_compile_expected = DisallowCompilation::construct_with_isolate(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            let result = MaybeLocal::<Value>::to_local_checked(&mut v8_script::Script::run(
                Local::<v8_script::Script>::arrow(&raw const script),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            ));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"32".as_ptr(),
                    c"result->Int32Value(context()).FromJust()".as_ptr(),
                    &32,
                    &Maybe::<i32>::from_just_mut(&mut Value::int32_value(
                        Local::<Value>::arrow(&raw const result),
                        WithContextMixinVtable::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::context(
                            this as *const WithContextMixinVtable<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >,
                        ),
                    )),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            802,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static COMPILER_TEST_DEEP_EAGER_COMPILATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_compiler_test_deep_eager_compilation_test_test_info() {
    *COMPILER_TEST_DEEP_EAGER_COMPILATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompilerTestDeepEagerCompilationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DeepEagerCompilation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    781,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                781,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                781,
            ),
            UniquePtrCompilerTestDeepEagerCompilationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompilerTestDeepEagerCompilationTest>>(TestFactoryImplVtable::<CompilerTestDeepEagerCompilationTest>::new_compiler_test_deep_eager_compilation_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTestDeepEagerCompilationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const COMPILER_TEST_DEEP_EAGER_COMPILATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: CompilerTestDeepEagerCompilationTestVtable {
        destroy: CompilerTestDeepEagerCompilationTest::destroy,
        delete: |p0| unsafe {
            CompilerTestDeepEagerCompilationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompilerTestDeepEagerCompilationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestDeepEagerCompilationPeakMemoryTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CompilerTestDeepEagerCompilationPeakMemoryTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let source = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"function f() {  function g1() {    function h1() {      function i1() {}      function i2() {}    }    function h2() {      function i1() {}      function i2() {}    }  }  function g2() {    function h1() {      function i1() {}      function i2() {}    }    function h2() {      function i1() {}      function i2() {}    }  }}".as_ptr());
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::new(
                source,
                std::ptr::null_mut::<CachedData>(),
                std::ptr::null_mut::<ConsumeCodeCacheTask>()
            )
        );
        CompilationCache::disable_script_and_eval(isolate::Isolate::compilation_cache(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::local!(heap_statistics = HeapStatistics::construct());
        Isolate::get_heap_statistics(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            heap_statistics,
        );
        let peak_mem_after_init = HeapStatistics::peak_malloced_memory(heap_statistics);
        rt::printf(c"peak memory after init:          %8zu\n".as_ptr(), rt::va!(peak_mem_after_init));
        // Peak memory during lazy compilation should converge to the same value
        // (usually after 1-2 iterations).
        rt::scoped!(
            VectorElementOfImplCorpusTypeAllocator,
            peak_mem_after_lazy_compile = VectorElementOfImplCorpusTypeAllocator::new()
        );
        let num_lazy_compiles: i32 = 5;
        for _ in 0..num_lazy_compiles {
            MaybeLocal::<v8_script::Script>::to_local_checked(&mut ScriptCompiler::compile(
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                &raw mut script_source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            Isolate::get_heap_statistics(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), heap_statistics);
            let peak_mem = HeapStatistics::peak_malloced_memory(heap_statistics);
            rt::printf(c"peak memory after lazy compile:  %8zu\n".as_ptr(), rt::va!(peak_mem));
            VectorElementOfImplCorpusTypeAllocator::push_back_usize_2(&raw mut peak_mem_after_lazy_compile, peak_mem);
        }
        let peak_mem_after_first_lazy_compile =
            *VectorElementOfImplCorpusTypeAllocator::index(&raw mut peak_mem_after_lazy_compile, 0);
        let peak_mem_after_second_to_last_lazy_compile = *VectorElementOfImplCorpusTypeAllocator::index(
            &raw mut peak_mem_after_lazy_compile,
            (num_lazy_compiles - 2) as usize,
        );
        let peak_mem_after_last_lazy_compile = *VectorElementOfImplCorpusTypeAllocator::index(
            &raw mut peak_mem_after_lazy_compile,
            (num_lazy_compiles - 1) as usize,
        );
        MaybeLocal::<v8_script::Script>::to_local_checked(&mut ScriptCompiler::compile(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            &raw mut script_source,
            ScriptCompiler::EAGER_COMPILE,
            NoCacheReason::NoCacheNoReason,
        ));
        Isolate::get_heap_statistics(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            heap_statistics,
        );
        let peak_mem_after_eager_compile = HeapStatistics::peak_malloced_memory(heap_statistics);
        rt::printf(c"peak memory after eager compile: %8zu\n".as_ptr(), rt::va!(peak_mem_after_eager_compile));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_usize(
                &raw mut gtest_ar,
                c"peak_mem_after_init".as_ptr(),
                c"peak_mem_after_first_lazy_compile".as_ptr(),
                &raw const peak_mem_after_init,
                &raw const peak_mem_after_first_lazy_compile,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        868,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"peak_mem_after_second_to_last_lazy_compile".as_ptr(),
                c"peak_mem_after_last_lazy_compile".as_ptr(),
                &raw const peak_mem_after_second_to_last_lazy_compile,
                &raw const peak_mem_after_last_lazy_compile,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        870,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_usize(
                &raw mut gtest_ar,
                c"peak_mem_after_last_lazy_compile".as_ptr(),
                c"peak_mem_after_eager_compile".as_ptr(),
                &raw const peak_mem_after_last_lazy_compile,
                &raw const peak_mem_after_eager_compile,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        871,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Check that eager compilation does not cause significantly higher (+100%)
        // peak memory than lazy compilation.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_usize(
                &raw mut gtest_ar,
                c"peak_mem_after_eager_compile - peak_mem_after_last_lazy_compile".as_ptr(),
                c"peak_mem_after_last_lazy_compile".as_ptr(),
                &peak_mem_after_eager_compile.wrapping_sub(peak_mem_after_last_lazy_compile),
                &raw const peak_mem_after_last_lazy_compile,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                        875,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static COMPILER_TEST_DEEP_EAGER_COMPILATION_PEAK_MEMORY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_compiler_test_deep_eager_compilation_peak_memory_test_test_info() {
    *COMPILER_TEST_DEEP_EAGER_COMPILATION_PEAK_MEMORY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompilerTestDeepEagerCompilationPeakMemoryTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DeepEagerCompilationPeakMemory".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    806,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                806,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                806,
            ),
            UniquePtrCompilerTestDeepEagerCompilationPeakMemoryTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompilerTestDeepEagerCompilationPeakMemoryTest>>(TestFactoryImplVtable::<CompilerTestDeepEagerCompilationPeakMemoryTest>::new_compiler_test_deep_eager_compilation_peak_memory_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTestDeepEagerCompilationPeakMemoryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const COMPILER_TEST_DEEP_EAGER_COMPILATION_PEAK_MEMORY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: CompilerTestDeepEagerCompilationPeakMemoryTestVtable {
        destroy: CompilerTestDeepEagerCompilationPeakMemoryTest::destroy,
        delete: |p0| unsafe {
            CompilerTestDeepEagerCompilationPeakMemoryTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompilerTestDeepEagerCompilationPeakMemoryTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestFailedConcurrentCompileReleasesZonesTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CompilerTestFailedConcurrentCompileReleasesZonesTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !(*V8_FLAGS.p()).turbofan.to_bool()
            || !isolate::Isolate::concurrent_recompilation_enabled(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ))
        {
            return;
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).compilation_cache, false);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).use_osr, false);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).parallel_compile_tasks_for_eager_toplevel, false);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).parallel_compile_tasks_for_lazy, false);
        FlagValue::<*const i8>::set(&raw mut (*V8_FLAGS.p()).turbo_filter, c"wide_target".as_ptr());
        FlagValue::<*const i8>::set(&raw mut (*V8_FLAGS.p()).maglev_filter, c"wide_target".as_ptr());
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).baseline_batch_compilation, false);
        // Keeping 1100 distinct values live across an earlier non-inlined call `cb()`
        // forces > 1024 spill slots (> 4KB on both 32-bit and 64-bit targets, even
        // with --turbo-instruction-scheduling), causing register allocation to bail
        // out while keeping bytecode small enough to enter concurrent compilation.
        // Build the source in C++ so no JS helper callbacks tier up concurrently.
        rt::object!(js_stream = basic_ostringstream::construct());
        print_str(js_stream as *mut basic_ostream, c"{\n  function cb() { return arguments.length; }\n  %NeverOptimizeFunction(cb);\n  function wide_target(x, p) {\n    let result = 0;\n    for (let i = 0; i < 10; ++i) {\n      if (x < 0) {\n".as_ptr());
        for k in 0..1100i32 {
            print_str(
                basic_ostream::shl_i32(
                    print_str(
                        basic_ostream::shl_i32(
                            print_str(js_stream as *mut basic_ostream, c"        const v".as_ptr()),
                            k,
                        ),
                        c" = p ^ ".as_ptr(),
                    ),
                    k + 1,
                ),
                c";\n".as_ptr(),
            );
        }
        print_str(js_stream as *mut basic_ostream, c"        cb();\n        return cb(".as_ptr());
        for k in 0..1100i32 {
            if k > 0 {
                print_str(js_stream as *mut basic_ostream, c",".as_ptr());
            }
            basic_ostream::shl_i32(print_str(js_stream as *mut basic_ostream, c"v".as_ptr()), k);
        }
        print_str(js_stream as *mut basic_ostream, c");\n      }\n      result = (x + i) | 0;\n    }\n    return result;\n  }\n  %PrepareFunctionForOptimization(wide_target);\n  wide_target(-1, 1);\n  wide_target(1, 1);\n  globalThis.wide_target = wide_target;\n}\n".as_ptr());
        let mut js_source = rt::room!(basic_string<i8>);
        basic_ostringstream::str(&raw mut js_source, js_stream);
        let _js_source = rt::guard(&raw mut js_source);
        let prepare_wide_target = CompilerTestFailedConcurrentCompileReleasesZonesTestTestBodyClosure {
            this_: this,
            js_source: &raw const js_source,
        };
        {
            rt::object!(maglev = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).maglev, false));
            {
                let mut t = rt::room!([bool; 2]);
                *(&raw mut t as *mut bool) = false;
                *(&raw mut t as *mut bool).add(1) = true;
                let range = initializer_list::<bool> { __begin: &raw mut t as *const bool, __size: 2 };
                for turbolev in rt::values(range.begin(), range.end()) {
                    rt::object!(
                        turbolev_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).turbolev, turbolev)
                    );
                    let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                    )));
                    let wide = CompilerTestFailedConcurrentCompileReleasesZonesTestTestBodyClosure::call(
                        &raw const prepare_wide_target,
                    );
                    OptimizingCompileDispatcher::set_finalize(
                        isolate::Isolate::optimizing_compile_dispatcher(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        )),
                        false,
                    );
                    Compiler::compile_optimized(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), wide, ConcurrencyMode::Concurrent, CodeKind::TURBOFAN_JS);
                    OptimizingCompileDispatcher::wait_until_compilation_jobs_done(
                        isolate::Isolate::optimizing_compile_dispatcher(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        )),
                    );
                    // The failed job is now sitting in OptimizingCompileDispatcher's output
                    // queue waiting for main-thread finalization. Trigger a GC to verify
                    // CanonicalHandlesMap unregistered its GCRootsProvider before zone
                    // teardown, and check that no compiler zones are retained while queued.
                    {
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool(OptimizingCompileDispatcher::has_jobs(
                                    isolate::Isolate::optimizing_compile_dispatcher(WithIsolateScopeMixinVtable::<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >::i_isolate(
                                        this as *const WithIsolateScopeMixinVtable<
                                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                        >
                                    ))
                                )),
                                expected_result: true
                            }
                        );
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t_2, Message);
                                rt::temp!(t_3, basic_string<i8>);
                                rt::temp!(t_4, AssertHelper);
                                Message::construct(t_2.p());
                                let a = t_2.live() as *const Message;
                                AssertHelper::construct_string_view(
                                    t_4.p(),
                                    TestPartResultType::FatalFailure,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                        __size: 50,
                                        _of: std::marker::PhantomData,
                                    },
                                    961,
                                    <basic_string<i8>>::to_string_view({
                                        get_bool_assertion_failure_message(
                                            t_3.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"i_isolate()->optimizing_compile_dispatcher()->HasJobs()".as_ptr(),
                                            c"false".as_ptr(),
                                            c"true".as_ptr(),
                                        );
                                        t_3.live()
                                    }),
                                );
                                AssertHelper::assign(t_4.live(), a);
                            }
                            return;
                        }
                    }
                    WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
                    let queued_zone_bytes = AccountingAllocator::get_current_memory_usage(
                        isolate::Isolate::allocator(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        )),
                    );
                    OptimizingCompileDispatcher::install_optimized_functions(
                        isolate::Isolate::optimizing_compile_dispatcher(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        )),
                    );
                    OptimizingCompileDispatcher::set_finalize(
                        isolate::Isolate::optimizing_compile_dispatcher(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        )),
                        true,
                    );
                    let finalized_zone_bytes = AccountingAllocator::get_current_memory_usage(
                        isolate::Isolate::allocator(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        )),
                    );
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<usize, usize>(
                            &raw mut gtest_ar,
                            c"queued_zone_bytes".as_ptr(),
                            c"finalized_zone_bytes".as_ptr(),
                            &raw const queued_zone_bytes,
                            &raw const finalized_zone_bytes,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_2, Message);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t_2.p());
                                let a = t_2.live() as *const Message;
                                AssertHelper::construct(
                                    t_3.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                    969,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_3.live(), a);
                            }
                        }
                    }
                }
            }
        }
        if MaglevConcurrentDispatcher::is_enabled(
            isolate::Isolate::maglev_concurrent_dispatcher(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
        ) {
            rt::object!(maglev = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).maglev, true));
            rt::object!(
                destroy_sync =
                    FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).maglev_destroy_on_background, false)
            );
            let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )));
            let wide = CompilerTestFailedConcurrentCompileReleasesZonesTestTestBodyClosure::call(
                &raw const prepare_wide_target,
            );
            Compiler::compile_optimized(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), wide, ConcurrencyMode::Concurrent, CodeKind::MAGLEV);
            MaglevConcurrentDispatcher::await_compile_jobs(
                isolate::Isolate::maglev_concurrent_dispatcher(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                )),
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(JSFunction::tiering_in_progress(
                            wide.arrow().arrow().arrow()
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                __size: 50,
                                _of: std::marker::PhantomData,
                            },
                            984,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"wide->tiering_in_progress()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
            let queued_zone_bytes = AccountingAllocator::get_current_memory_usage(
                isolate::Isolate::allocator(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                )),
            );
            MaglevConcurrentDispatcher::finalize_finished_jobs(
                isolate::Isolate::maglev_concurrent_dispatcher(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                )),
            );
            StackGuard::clear_install_maglev_code(isolate::Isolate::stack_guard(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(JSFunction::tiering_in_progress(
                            wide.arrow().arrow().arrow()
                        )),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                                __size: 50,
                                _of: std::marker::PhantomData,
                            },
                            990,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"wide->tiering_in_progress()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            let finalized_zone_bytes = AccountingAllocator::get_current_memory_usage(
                isolate::Isolate::allocator(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                )),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"queued_zone_bytes".as_ptr(),
                    c"finalized_zone_bytes".as_ptr(),
                    &raw const queued_zone_bytes,
                    &raw const finalized_zone_bytes,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            993,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static COMPILER_TEST_FAILED_CONCURRENT_COMPILE_RELEASES_ZONES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_compiler_test_failed_concurrent_compile_releases_zones_test_test_info() {
    *COMPILER_TEST_FAILED_CONCURRENT_COMPILE_RELEASES_ZONES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompilerTestFailedConcurrentCompileReleasesZonesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FailedConcurrentCompileReleasesZones".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    878,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                878,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                878,
            ),
            UniquePtrCompilerTestFailedConcurrentCompileReleasesZonesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompilerTestFailedConcurrentCompileReleasesZonesTest>>(TestFactoryImplVtable::<CompilerTestFailedConcurrentCompileReleasesZonesTest>::new_compiler_test_failed_concurrent_compile_releases_zones_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestFailedConcurrentCompileReleasesZonesTestTestBodyClosure {
    pub this_: *mut CompilerTestFailedConcurrentCompileReleasesZonesTest,
    pub js_source: *const basic_string<i8>,
}

impl CompilerTestFailedConcurrentCompileReleasesZonesTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> DirectHandle<JSFunction> {
        rt::object!(no_turbo = FlagScope::<*const i8>::construct(&raw mut (*V8_FLAGS.p()).turbo_filter, c"~".as_ptr()));
        rt::object!(
            no_maglev = FlagScope::<*const i8>::construct(&raw mut (*V8_FLAGS.p()).maglev_filter, c"~".as_ptr())
        );
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            (*this).this_
                as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            <basic_string<i8>>::c_str((*this).js_source),
        );
        isolate::Isolate::wait_for_concurrent_optimization_jobs(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            (*this).this_
                as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
        ));
        cast::<DirectHandle<Object>, DirectHandle<JSFunction>, JSFunction, Object>(get_global_property(
            c"wide_target".as_ptr(),
        ))
    }
}

impl CompilerTestFailedConcurrentCompileReleasesZonesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const COMPILER_TEST_FAILED_CONCURRENT_COMPILE_RELEASES_ZONES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: CompilerTestFailedConcurrentCompileReleasesZonesTestVtable {
        destroy: CompilerTestFailedConcurrentCompileReleasesZonesTest::destroy,
        delete: |p0| unsafe {
            CompilerTestFailedConcurrentCompileReleasesZonesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompilerTestFailedConcurrentCompileReleasesZonesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Dummy external source stream which returns the whole source in one go.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummySourceStream {
    pub base: ExternalSourceStream,
    pub source_length: i32,
    pub source_buffer: *const i8,
    pub done: bool,
}

impl DummySourceStream {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ExternalSourceStream::destroy(this as *mut ExternalSourceStream); }

    #[inline]
    pub unsafe fn new(source: *const i8) -> Self {
        let mut this = Self {
            base: ExternalSourceStream::new(),
            source_length: 0,
            source_buffer: std::ptr::null::<i8>(),
            done: false,
        };
        this.base.base.vptr = &raw const DUMMY_SOURCE_STREAM_VTABLE.0.0.slots as *const rt::Table;
        this.source_length = rt::strlen(source) as i32;
        this.source_buffer = source;
        this
    }

    #[inline]
    pub unsafe fn get_more_data(this: *mut Self, dest: *mut *const u8) -> usize {
        if (*this).done {
            return 0;
        }
        let buf = rt::operator_new(rt::array_size::<u8>((*this).source_length.wrapping_add(1) as usize, 0)) as *mut u8;
        rt::memcpy(
            buf as *mut rt::c_void,
            (*this).source_buffer as *const rt::c_void,
            (*this).source_length.wrapping_add(1) as usize,
        );
        *dest = buf;
        (*this).done = true;
        (*this).source_length as usize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummySourceStreamVtable {
    pub destroy: unsafe fn(*mut DummySourceStream),
    pub delete: unsafe fn(*mut DummySourceStream),
    pub get_more_data: unsafe fn(*mut DummySourceStream, *mut *const u8) -> usize,
}

pub static DUMMY_SOURCE_STREAM_VTABLE: rt::Const<(rt::VTable<DummySourceStreamVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DummySourceStreamVtable {
            destroy: DummySourceStream::destroy,
            delete: |p0| unsafe {
                DummySourceStream::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_more_data: DummySourceStream::get_more_data,
        },
    },));

/// Tests that doing something that causes source positions to need to be
/// collected after a background compilation task has started does result in
/// source positions being collected.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilerTestProfilerEnabledDuringBackgroundCompileTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CompilerTestProfilerEnabledDuringBackgroundCompileTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let source: *const i8 = c"var a = 0;".as_ptr();
        rt::object!(
            streamed_source = StreamedSource::construct_external_source_stream(
                UniquePtrExternalSourceStream::from_unique_ptr::<UniquePtrDummySourceStream_2, DummySourceStream>(
                    &mut rt::scoped(make_unique::<DummySourceStream>(DummySourceStream::new(source))).0
                ),
                StreamedSourceEncoding::UTF8
            )
        );
        rt::scoped!(UniquePtrScriptStreamingTask, task = UniquePtrScriptStreamingTask::with_p(ScriptCompiler::start_streaming(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), streamed_source, ScriptType::Classic, ScriptCompiler::NO_COMPILE_OPTIONS, None, std::ptr::null_mut::<rt::c_void>())));
        // Run the background compilation task. DummySourceStream::get_more_data won't
        // block, so it's OK to just join the background task.
        StreamerThread::start_thread_for_task_and_join(task.get());
        // Enable the CPU profiler.
        let cpu_profiler = CpuProfiler::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            CpuProfilingNamingMode::StandardNaming,
            CpuProfilingLoggingMode::LazyLogging,
        );
        let profile = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"profile".as_ptr());
        CpuProfiler::start_profiling(cpu_profiler, profile, false);
        // Finalize the background compilation task ensuring it completed
        // successfully.
        let script: Local<v8_script::Script> = {
            let mut t = rt::room!(ScriptOrigin);
            MaybeLocal::<v8_script::Script>::to_local_checked(&mut ScriptCompiler::compile_streamed_source(Isolate::get_current_context(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>)), streamed_source, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, source), {
                ScriptOrigin::construct(&raw mut t, Local::<Value>::from_local(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"foo".as_ptr())), 0, 0, false, -1, Local::<Value>::new(), false, false, false, Local::<Data>::new());
                &raw mut t
            }))
        };
        let obj = DirectHandle::<Object>::from_direct_handle_js_function(Utils::open_direct_handle_script(Local::<
            v8_script::Script,
        >::deref(
            &raw const script,
        )));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        SharedFunctionInfo::are_source_positions_available::<isolate::Isolate>(
                            JSFunction::shared(
                                cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(obj.deref_object())
                                    .arrow()
                            )
                            .arrow(),
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            )
                        )
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        1060,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i::Cast<i::JSFunction>(*obj)->shared()->AreSourcePositionsAvailable( i_isolate())"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        CpuProfiler::stop_profiling(cpu_profiler, profile);
    }
}

pub static COMPILER_TEST_PROFILER_ENABLED_DURING_BACKGROUND_COMPILE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_compiler_test_profiler_enabled_during_background_compile_test_test_info() {
    *COMPILER_TEST_PROFILER_ENABLED_DURING_BACKGROUND_COMPILE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompilerTestProfilerEnabledDuringBackgroundCompileTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompilerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ProfilerEnabledDuringBackgroundCompile".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1030,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                1030,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                1030,
            ),
            UniquePtrCompilerTestProfilerEnabledDuringBackgroundCompileTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompilerTestProfilerEnabledDuringBackgroundCompileTest>>(TestFactoryImplVtable::<CompilerTestProfilerEnabledDuringBackgroundCompileTest>::new_compiler_test_profiler_enabled_during_background_compile_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompilerTestProfilerEnabledDuringBackgroundCompileTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const COMPILER_TEST_PROFILER_ENABLED_DURING_BACKGROUND_COMPILE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Tests that doing something that causes source positions to need to be
        // collected after a background compilation task has started does result in
        // source positions being collected.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: CompilerTestProfilerEnabledDuringBackgroundCompileTestVtable {
        destroy: CompilerTestProfilerEnabledDuringBackgroundCompileTest::destroy,
        delete: |p0| unsafe {
            CompilerTestProfilerEnabledDuringBackgroundCompileTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompilerTestProfilerEnabledDuringBackgroundCompileTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Tests that a GC during merge doesn't break the merge.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundMergeTestGCDuringMergeTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl BackgroundMergeTestGCDuringMergeTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).verify_code_merge, true);
        let _handle_scope = rt::scoped(handles::HandleScope::new(WithInternalIsolateMixinTestWithContext::isolate(
            this as *const WithInternalIsolateMixinTestWithContext,
        )));
        // f is compiled eagerly thanks to the IIFE hack.
        // f is compiled eagerly, so g's SFI exists. But, it is not compiled.
        // g isn't compiled, so h's SFI does not exist.
        let source: *const i8 = c"f = (function f(x) {  let b = x;  return function g() {    return function h() {      return b;    }  }})".as_ptr();
        let mut source_string = Factory::new_string_from_utf8(
            isolate::Isolate::factory(WithInternalIsolateMixinTestWithContext::isolate(
                this as *const WithInternalIsolateMixinTestWithContext,
            )),
            basic_string_view::<i8, CharTraitsI8>::from_s(source),
            AllocationType::Young,
        )
        .to_handle_checked();
        let top_level_id: i32 = 0;
        let f_id: i32 = 1;
        let g_id: i32 = 2;
        let h_id: i32 = 3;
        // Compile the script once to warm up the compilation cache.
        let mut old_g = Handle::<JSFunction>::new();
        BackgroundMergeTestGCDuringMergeTestTestBodyClosure::call(
            &BackgroundMergeTestGCDuringMergeTestTestBodyClosure {
                this_: this,
                source_string: &raw mut source_string,
                old_g: &raw mut old_g,
            },
        );
        let old_script = Handle::<Script>::with_object(
            cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                JSFunction::shared(old_g.arrow().arrow()).arrow(),
            )),
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
        );
        // Make sure bytecode is cleared...
        for _ in 0..3i32 {
            // We need to invoke GC without stack, otherwise some objects may not be
            // reclaimed because of conservative stack scanning.
            rt::object!(
                no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(isolate::Isolate::heap(
                    WithInternalIsolateMixinTestWithContext::isolate(
                        this as *const WithInternalIsolateMixinTestWithContext
                    )
                ))
            );
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
        }
        check!(
            !JSFunction::is_compiled(
                old_g.arrow().arrow(),
                IsolateForSandbox::new::<isolate::Isolate>(WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                ))
            ),
            c"!old_g->is_compiled(isolate())"
        );
        // The top-level script should now be dead.
        check!(
            <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(
                Script::infos(old_script.arrow().arrow()).arrow()
                    as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                top_level_id as u32
            )
            .base
            .is_cleared(),
            c"old_script->infos()->get(kTopLevelId).IsCleared()"
        );
        // f should still be alive by global reference.
        check!(
            !<TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(
                Script::infos(old_script.arrow().arrow()).arrow()
                    as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                f_id as u32
            )
            .base
            .is_cleared(),
            c"!old_script->infos()->get(kFId).IsCleared()"
        );
        // g should be kept alive by our old_g handle.
        check!(
            !<TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(
                Script::infos(old_script.arrow().arrow()).arrow()
                    as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                g_id as u32
            )
            .base
            .is_cleared(),
            c"!old_script->infos()->get(kGId).IsCleared()"
        );
        // h should be dead since g's bytecode was flushed.
        check!(
            <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(
                Script::infos(old_script.arrow().arrow()).arrow()
                    as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                h_id as u32
            )
            .base
            .is_cleared(),
            c"old_script->infos()->get(kHId).IsCleared()"
        );
        // Copy the old_script_infos WeakFixedArray, so that we can inspect it after
        // the merge mutated the original.
        let unmutated_old_script_list = Factory::copy_weak_fixed_array(
            isolate::Isolate::factory(WithInternalIsolateMixinTestWithContext::isolate(
                this as *const WithInternalIsolateMixinTestWithContext,
            )),
            direct_handle_tagged::<Tagged<WeakFixedArray>, WeakFixedArray>(
                Script::infos(old_script.arrow().arrow()),
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext,
                ),
            ),
        );
        {
            let _scope = rt::scoped(handles::HandleScope::new(WithInternalIsolateMixinTestWithContext::isolate(
                this as *const WithInternalIsolateMixinTestWithContext,
            )));
            rt::object!(
                streamed_source = ScriptStreamingData::construct(
                    UniquePtrExternalSourceStreamBase::from_unique_ptr_dummy_source_stream(
                        &mut rt::scoped(make_unique::<DummySourceStream>(DummySourceStream::new(source))).0
                    ),
                    StreamedSourceEncoding::UTF8
                )
            );
            let mut details = CompilationDetails::new();
            UniquePtrBackgroundCompileTask::assign_move_unique_ptr_move(
                &raw mut (*streamed_source).task,
                &mut rt::scoped(make_unique_background_compile_task(
                    streamed_source,
                    WithInternalIsolateMixinTestWithContext::isolate(
                        this as *const WithInternalIsolateMixinTestWithContext,
                    ),
                    ScriptType::Classic,
                    ScriptCompiler::NO_COMPILE_OPTIONS,
                    &raw mut details,
                    None,
                    std::ptr::null_mut::<rt::c_void>(),
                ))
                .0,
            );
            BackgroundCompileTask::run_on_main_thread(
                (*streamed_source).task.arrow(),
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext,
                ),
            );
            let top_level_sfi: DirectHandle<SharedFunctionInfo>;
            {
                // Use a manual GC scope, because we want to test a GC in a very precise
                // spot in the merge.
                rt::object!(
                    manual_gc = ManualGCScope::construct(WithInternalIsolateMixinTestWithContext::isolate(
                        this as *const WithInternalIsolateMixinTestWithContext
                    ))
                );
                // There's one more reference to the old_g -- clear it so that nothing is
                // keeping it alive
                check!(
                    !<TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(
                        Script::infos(old_script.arrow().arrow()).arrow()
                            as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                        g_id as u32
                    )
                    .base
                    .is_cleared(),
                    c"!old_script->infos()->get(kGId).IsCleared()"
                );
                check!(
                    !<TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(
                        unmutated_old_script_list.arrow().arrow().arrow()
                            as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                        g_id as u32
                    )
                    .base
                    .is_cleared(),
                    c"!unmutated_old_script_list->get(kGId).IsCleared()"
                );
                Handle::<JSFunction>::patch_value(&raw mut old_g, <Tagged<JSFunction>>::new());
                check!(
                    !<TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(
                        Script::infos(old_script.arrow().arrow()).arrow()
                            as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                        f_id as u32
                    )
                    .base
                    .is_cleared(),
                    c"!old_script->infos()->get(kFId).IsCleared()"
                );
                BackgroundMergeTask::force_gc_during_next_merge_for_testing();
                top_level_sfi = DirectHandle::<SharedFunctionInfo>::from_handle(
                    BackgroundCompileTask::finalize_script(
                        (*streamed_source).task.arrow(),
                        WithInternalIsolateMixinTestWithContext::isolate(
                            this as *const WithInternalIsolateMixinTestWithContext,
                        ),
                        DirectHandle::<String>::from_handle(source_string),
                        &ScriptDetails::new(),
                        MaybeDirectHandle::<Script>::from_handle::<Script>(old_script),
                    )
                    .to_handle_checked(),
                );
                check!(
                    !<TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(
                        Script::infos(old_script.arrow().arrow()).arrow()
                            as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                        f_id as u32
                    )
                    .base
                    .is_cleared(),
                    c"!old_script->infos()->get(kFId).IsCleared()"
                );
            }
            let _cmp = cmp_eq_impl_heap_object(
                SharedFunctionInfo::script(top_level_sfi.arrow().arrow().arrow()),
                old_script.deref(),
            );
            rt::check!(_cmp, v8_fatal, c"top_level_sfi->script() == *old_script");
            let top_level: DirectHandle<JSFunction> = {
                rt::local!(
                    t = JSFunctionBuilder::construct(
                        WithInternalIsolateMixinTestWithContext::isolate(
                            this as *const WithInternalIsolateMixinTestWithContext
                        ),
                        top_level_sfi,
                        DirectHandle::<Context>::from_handle_native_context(isolate::Isolate::native_context(
                            WithInternalIsolateMixinTestWithContext::isolate(
                                this as *const WithInternalIsolateMixinTestWithContext
                            )
                        ))
                    )
                );
                DirectHandle::<JSFunction>::from_handle(JSFunctionBuilder::build(t))
            };
            let global = DirectHandle::<JSObject>::with_object(
                <Tagged<JSObject>>::from_tagged::<JSGlobalObject>(Context::global_object(
                    isolate::Isolate::context(WithInternalIsolateMixinTestWithContext::isolate(
                        this as *const WithInternalIsolateMixinTestWithContext,
                    ))
                    .arrow(),
                )),
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext,
                ),
            );
            let f =
                DirectHandle::<JSFunction>::from_handle(
                    cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(
                        JSReceiver::get_property_str(
                            WithInternalIsolateMixinTestWithContext::isolate(
                                this as *const WithInternalIsolateMixinTestWithContext,
                            ),
                            DirectHandle::<JSReceiver>::from_direct_handle_js_object(global),
                            c"f".as_ptr(),
                        )
                        .to_handle_checked(),
                    ),
                );
            // f should normally be compiled (with the old shared function info but the
            // new bytecode). However, the extra GCs in finalization might cause it to
            // be flushed, so we can't guarantee this check.
            // CHECK(f->is_compiled(isolate()));

            // Execute f to get g's SFI (no g bytecode yet)
            let g =
                DirectHandle::<JSFunction>::from_handle(
                    cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(
                        Execution::call(
                            WithInternalIsolateMixinTestWithContext::isolate(
                                this as *const WithInternalIsolateMixinTestWithContext,
                            ),
                            DirectHandle::<Object>::from_direct_handle_js_function(f),
                            DirectHandle::<Object>::from_direct_handle_js_object(global),
                            ConstVector::<DirectHandle<Object>>::new(),
                        )
                        .to_handle_checked(),
                    ),
                );
            check!(
                !JSFunction::is_compiled(
                    g.arrow().arrow().arrow(),
                    IsolateForSandbox::new::<isolate::Isolate>(WithInternalIsolateMixinTestWithContext::isolate(
                        this as *const WithInternalIsolateMixinTestWithContext
                    ))
                ),
                c"!g->is_compiled(isolate())"
            );
            // Execute g's SFI to initialize g's bytecode, and to get h.
            let h =
                DirectHandle::<JSFunction>::from_handle(
                    cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(
                        Execution::call(
                            WithInternalIsolateMixinTestWithContext::isolate(
                                this as *const WithInternalIsolateMixinTestWithContext,
                            ),
                            DirectHandle::<Object>::from_direct_handle_js_function(g),
                            DirectHandle::<Object>::from_direct_handle_js_object(global),
                            ConstVector::<DirectHandle<Object>>::new(),
                        )
                        .to_handle_checked(),
                    ),
                );
            check!(
                JSFunction::is_compiled(
                    g.arrow().arrow().arrow(),
                    IsolateForSandbox::new::<isolate::Isolate>(WithInternalIsolateMixinTestWithContext::isolate(
                        this as *const WithInternalIsolateMixinTestWithContext
                    ))
                ),
                c"g->is_compiled(isolate())"
            );
            check!(
                !JSFunction::is_compiled(
                    h.arrow().arrow().arrow(),
                    IsolateForSandbox::new::<isolate::Isolate>(WithInternalIsolateMixinTestWithContext::isolate(
                        this as *const WithInternalIsolateMixinTestWithContext
                    ))
                ),
                c"!h->is_compiled(isolate())"
            );
            check_eq!(
                SharedFunctionInfo::function_literal_id(
                    JSFunction::shared(top_level.arrow().arrow().arrow()).arrow(),
                    RELAXED_LOAD
                ),
                top_level_id,
                c"top_level->shared()->function_literal_id(kRelaxedLoad) == kTopLevelId"
            );
            check_eq!(
                SharedFunctionInfo::function_literal_id(
                    JSFunction::shared(f.arrow().arrow().arrow()).arrow(),
                    RELAXED_LOAD
                ),
                f_id,
                c"f->shared()->function_literal_id(kRelaxedLoad) == kFId"
            );
            check_eq!(
                SharedFunctionInfo::function_literal_id(
                    JSFunction::shared(g.arrow().arrow().arrow()).arrow(),
                    RELAXED_LOAD
                ),
                g_id,
                c"g->shared()->function_literal_id(kRelaxedLoad) == kGId"
            );
            check_eq!(
                SharedFunctionInfo::function_literal_id(
                    JSFunction::shared(h.arrow().arrow().arrow()).arrow(),
                    RELAXED_LOAD
                ),
                h_id,
                c"h->shared()->function_literal_id(kRelaxedLoad) == kHId"
            );
            let _cmp = cmp_eq_impl_heap_object(
                SharedFunctionInfo::script(JSFunction::shared(top_level.arrow().arrow().arrow()).arrow()),
                old_script.deref(),
            );
            rt::check!(_cmp, v8_fatal, c"top_level->shared()->script() == *old_script");
            let _cmp = cmp_eq_impl_heap_object(
                SharedFunctionInfo::script(JSFunction::shared(f.arrow().arrow().arrow()).arrow()),
                old_script.deref(),
            );
            rt::check!(_cmp, v8_fatal, c"f->shared()->script() == *old_script");
            let _cmp = cmp_eq_impl_heap_object(
                SharedFunctionInfo::script(JSFunction::shared(g.arrow().arrow().arrow()).arrow()),
                old_script.deref(),
            );
            rt::check!(_cmp, v8_fatal, c"g->shared()->script() == *old_script");
            let _cmp = cmp_eq_impl_heap_object(
                SharedFunctionInfo::script(JSFunction::shared(h.arrow().arrow().arrow()).arrow()),
                old_script.deref(),
            );
            rt::check!(_cmp, v8_fatal, c"h->shared()->script() == *old_script");
            let _cmp = cmp_eq_impl_shared_function_info(
                make_weak::<SharedFunctionInfo>(JSFunction::shared(top_level.arrow().arrow().arrow())),
                <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(
                    Script::infos(old_script.arrow().arrow()).arrow()
                        as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                    top_level_id as u32,
                ),
            );
            rt::check!(_cmp, v8_fatal, c"MakeWeak(top_level->shared()) == old_script->infos()->get(kTopLevelId)");
            let _cmp = cmp_eq_impl_shared_function_info(
                make_weak::<SharedFunctionInfo>(JSFunction::shared(f.arrow().arrow().arrow())),
                <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(
                    Script::infos(old_script.arrow().arrow()).arrow()
                        as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                    f_id as u32,
                ),
            );
            rt::check!(_cmp, v8_fatal, c"MakeWeak(f->shared()) == old_script->infos()->get(kFId)");
            let _cmp = cmp_eq_impl_shared_function_info(
                make_weak::<SharedFunctionInfo>(JSFunction::shared(g.arrow().arrow().arrow())),
                <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(
                    Script::infos(old_script.arrow().arrow()).arrow()
                        as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                    g_id as u32,
                ),
            );
            rt::check!(_cmp, v8_fatal, c"MakeWeak(g->shared()) == old_script->infos()->get(kGId)");
            let _cmp = cmp_eq_impl_shared_function_info(
                make_weak::<SharedFunctionInfo>(JSFunction::shared(h.arrow().arrow().arrow())),
                <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(
                    Script::infos(old_script.arrow().arrow()).arrow()
                        as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                    h_id as u32,
                ),
            );
            rt::check!(_cmp, v8_fatal, c"MakeWeak(h->shared()) == old_script->infos()->get(kHId)");
            // The old top-level died, so we have a new one.
            let _cmp = cmp_ne_impl_shared_function_info(
                make_weak::<SharedFunctionInfo>(JSFunction::shared(top_level.arrow().arrow().arrow())),
                <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(
                    unmutated_old_script_list.arrow().arrow().arrow()
                        as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                    top_level_id as u32,
                ),
            );
            rt::check!(_cmp, v8_fatal, c"MakeWeak(top_level->shared()) != unmutated_old_script_list->get(kTopLevelId)");
            // The old f was still alive, so it's the same.
            let _cmp = cmp_eq_impl_shared_function_info(
                make_weak::<SharedFunctionInfo>(JSFunction::shared(f.arrow().arrow().arrow())),
                <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(
                    unmutated_old_script_list.arrow().arrow().arrow()
                        as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                    f_id as u32,
                ),
            );
            rt::check!(_cmp, v8_fatal, c"MakeWeak(f->shared()) == unmutated_old_script_list->get(kFId)");
            // The old g was still alive, so it's the same.
            let _cmp = cmp_eq_impl_shared_function_info(
                make_weak::<SharedFunctionInfo>(JSFunction::shared(g.arrow().arrow().arrow())),
                <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(
                    unmutated_old_script_list.arrow().arrow().arrow()
                        as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                    g_id as u32,
                ),
            );
            rt::check!(_cmp, v8_fatal, c"MakeWeak(g->shared()) == unmutated_old_script_list->get(kGId)");
            // The old h died, so it's different.
            let _cmp = cmp_ne_impl_shared_function_info(
                make_weak::<SharedFunctionInfo>(JSFunction::shared(h.arrow().arrow().arrow())),
                <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(
                    unmutated_old_script_list.arrow().arrow().arrow()
                        as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                    h_id as u32,
                ),
            );
            rt::check!(_cmp, v8_fatal, c"MakeWeak(h->shared()) != unmutated_old_script_list->get(kHId)");
        }
    }
}

pub static BACKGROUND_MERGE_TEST_GC_DURING_MERGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_background_merge_test_gc_during_merge_test_test_info() {
    *BACKGROUND_MERGE_TEST_GC_DURING_MERGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBackgroundMergeTestGCDuringMergeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BackgroundMergeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GCDuringMerge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1068,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                1068,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                1068,
            ),
            UniquePtrBackgroundMergeTestGCDuringMergeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BackgroundMergeTestGCDuringMergeTest>>(TestFactoryImplVtable::<BackgroundMergeTestGCDuringMergeTest>::new_background_merge_test_gc_during_merge_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundMergeTestGCDuringMergeTestTestBodyClosure {
    pub this_: *mut BackgroundMergeTestGCDuringMergeTest,
    pub source_string: *mut Handle<String>,
    pub old_g: *mut Handle<JSFunction>,
}

impl BackgroundMergeTestGCDuringMergeTestTestBodyClosure {
    #[inline(never)]
    pub unsafe fn call(this: *const Self) {
        // Compile in a new handle scope inside a non-inlined function, so that the
        // script can die while select inner functions stay alive.
        rt::scoped!(
            handles::HandleScope,
            scope = handles::HandleScope::new(WithInternalIsolateMixinTestWithContext::isolate(
                (*this).this_ as *const WithInternalIsolateMixinTestWithContext
            ))
        );
        let mut compilation_details = CompilationDetails::new();
        let top_level_sfi = Compiler::get_shared_function_info_for_script(
            WithInternalIsolateMixinTestWithContext::isolate(
                (*this).this_ as *const WithInternalIsolateMixinTestWithContext,
            ),
            *(*this).source_string,
            &ScriptDetails::new(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
            NativesFlag::NOT_NATIVES_CODE,
            &raw mut compilation_details,
        )
        .to_handle_checked();
        let script = cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
            top_level_sfi.arrow().arrow().arrow(),
        ));
        check!(
            !<TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(
                Script::infos(script.arrow()).arrow() as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                0
            )
            .base
            .is_cleared(),
            c"!script->infos()->get(kTopLevelId).IsCleared()"
        );
        check!(
            !<TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(
                Script::infos(script.arrow()).arrow() as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                1
            )
            .base
            .is_cleared(),
            c"!script->infos()->get(kFId).IsCleared()"
        );
        check!(
            !<TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_u32_2(
                Script::infos(script.arrow()).arrow() as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                2
            )
            .base
            .is_cleared(),
            c"!script->infos()->get(kGId).IsCleared()"
        );
        // h in the script infos list was never initialized by the compilation, so
        // it's the default value for a WeakFixedArray, which is `undefined`.
        check!(
            is_union_tagged_2::<UnionHeapObject, Undefined, CastTraitsUndefined, TaggedObject, ()>(<TaggedArrayBase<
                WeakFixedArray,
                UnionHeapObject,
            >>::get_u32_2(
                Script::infos(script.arrow()).arrow() as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                3
            )),
            c"Is<Undefined>(script->infos()->get(kHId))"
        );
        let top_level: DirectHandle<JSFunction> = {
            rt::local!(
                t = JSFunctionBuilder::construct(
                    WithInternalIsolateMixinTestWithContext::isolate(
                        (*this).this_ as *const WithInternalIsolateMixinTestWithContext
                    ),
                    top_level_sfi,
                    DirectHandle::<Context>::from_handle_native_context(isolate::Isolate::native_context(
                        WithInternalIsolateMixinTestWithContext::isolate(
                            (*this).this_ as *const WithInternalIsolateMixinTestWithContext
                        )
                    ))
                )
            );
            DirectHandle::<JSFunction>::from_handle(JSFunctionBuilder::build(t))
        };
        let global = DirectHandle::<JSObject>::with_object(
            <Tagged<JSObject>>::from_tagged::<JSGlobalObject>(Context::global_object(
                isolate::Isolate::context(WithInternalIsolateMixinTestWithContext::isolate(
                    (*this).this_ as *const WithInternalIsolateMixinTestWithContext,
                ))
                .arrow(),
            )),
            WithInternalIsolateMixinTestWithContext::isolate(
                (*this).this_ as *const WithInternalIsolateMixinTestWithContext,
            ),
        );
        Execution::call_script(
            WithInternalIsolateMixinTestWithContext::isolate(
                (*this).this_ as *const WithInternalIsolateMixinTestWithContext,
            ),
            top_level,
            DirectHandle::<Object>::from_direct_handle_js_object(global),
            DirectHandle::<Object>::from_handle_fixed_array(FactoryBase::<Factory>::empty_fixed_array(
                isolate::Isolate::factory(WithInternalIsolateMixinTestWithContext::isolate(
                    (*this).this_ as *const WithInternalIsolateMixinTestWithContext,
                )) as *mut FactoryBase<Factory>,
            )),
        )
        .check();
        let f =
            DirectHandle::<JSFunction>::from_handle(cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(
                JSReceiver::get_property_str(
                    WithInternalIsolateMixinTestWithContext::isolate(
                        (*this).this_ as *const WithInternalIsolateMixinTestWithContext,
                    ),
                    DirectHandle::<JSReceiver>::from_direct_handle_js_object(global),
                    c"f".as_ptr(),
                )
                .to_handle_checked(),
            ));
        check!(
            JSFunction::is_compiled(
                f.arrow().arrow().arrow(),
                IsolateForSandbox::new::<isolate::Isolate>(WithInternalIsolateMixinTestWithContext::isolate(
                    (*this).this_ as *const WithInternalIsolateMixinTestWithContext
                ))
            ),
            c"f->is_compiled(isolate())"
        );
        // Execute f to get g's SFI (no g bytecode yet)
        let g = cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(
            Execution::call(
                WithInternalIsolateMixinTestWithContext::isolate(
                    (*this).this_ as *const WithInternalIsolateMixinTestWithContext,
                ),
                DirectHandle::<Object>::from_direct_handle_js_function(f),
                DirectHandle::<Object>::from_direct_handle_js_object(global),
                ConstVector::<DirectHandle<Object>>::new(),
            )
            .to_handle_checked(),
        );
        check!(
            !JSFunction::is_compiled(
                g.arrow().arrow(),
                IsolateForSandbox::new::<isolate::Isolate>(WithInternalIsolateMixinTestWithContext::isolate(
                    (*this).this_ as *const WithInternalIsolateMixinTestWithContext
                ))
            ),
            c"!g->is_compiled(isolate())"
        );
        // Execute g's SFI to initialize g's bytecode, and to get h.
        let h =
            DirectHandle::<JSFunction>::from_handle(cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(
                Execution::call(
                    WithInternalIsolateMixinTestWithContext::isolate(
                        (*this).this_ as *const WithInternalIsolateMixinTestWithContext,
                    ),
                    DirectHandle::<Object>::from_handle_js_function(g),
                    DirectHandle::<Object>::from_direct_handle_js_object(global),
                    ConstVector::<DirectHandle<Object>>::new(),
                )
                .to_handle_checked(),
            ));
        check!(
            JSFunction::is_compiled(
                g.arrow().arrow(),
                IsolateForSandbox::new::<isolate::Isolate>(WithInternalIsolateMixinTestWithContext::isolate(
                    (*this).this_ as *const WithInternalIsolateMixinTestWithContext
                ))
            ),
            c"g->is_compiled(isolate())"
        );
        check!(
            !JSFunction::is_compiled(
                h.arrow().arrow().arrow(),
                IsolateForSandbox::new::<isolate::Isolate>(WithInternalIsolateMixinTestWithContext::isolate(
                    (*this).this_ as *const WithInternalIsolateMixinTestWithContext
                ))
            ),
            c"!h->is_compiled(isolate())"
        );
        let _cmp = cmp_eq_impl_i32(
            SharedFunctionInfo::function_literal_id(
                JSFunction::shared(top_level.arrow().arrow().arrow()).arrow(),
                RELAXED_LOAD,
            ),
            0,
        );
        rt::check!(_cmp, v8_fatal, c"top_level->shared()->function_literal_id(kRelaxedLoad) == kTopLevelId");
        let _cmp = cmp_eq_impl_i32(
            SharedFunctionInfo::function_literal_id(
                JSFunction::shared(f.arrow().arrow().arrow()).arrow(),
                RELAXED_LOAD,
            ),
            1,
        );
        rt::check!(_cmp, v8_fatal, c"f->shared()->function_literal_id(kRelaxedLoad) == kFId");
        let _cmp = cmp_eq_impl_i32(
            SharedFunctionInfo::function_literal_id(JSFunction::shared(g.arrow().arrow()).arrow(), RELAXED_LOAD),
            2,
        );
        rt::check!(_cmp, v8_fatal, c"g->shared()->function_literal_id(kRelaxedLoad) == kGId");
        let _cmp = cmp_eq_impl_i32(
            SharedFunctionInfo::function_literal_id(
                JSFunction::shared(h.arrow().arrow().arrow()).arrow(),
                RELAXED_LOAD,
            ),
            3,
        );
        rt::check!(_cmp, v8_fatal, c"h->shared()->function_literal_id(kRelaxedLoad) == kHId");
        // Age everything so that subsequent GCs can pick it up if possible.
        SharedFunctionInfo::ensure_old_for_testing(JSFunction::shared(top_level.arrow().arrow().arrow()));
        SharedFunctionInfo::ensure_old_for_testing(JSFunction::shared(f.arrow().arrow().arrow()));
        SharedFunctionInfo::ensure_old_for_testing(JSFunction::shared(g.arrow().arrow()));
        SharedFunctionInfo::ensure_old_for_testing(JSFunction::shared(h.arrow().arrow().arrow()));
        *(*this).old_g = handles::HandleScope::close_and_escape::<JSFunction>(&raw mut scope, g);
    }
}

impl BackgroundMergeTestGCDuringMergeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const BACKGROUND_MERGE_TEST_GC_DURING_MERGE_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Tests that a GC during merge doesn't break the merge.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: BackgroundMergeTestGCDuringMergeTestVtable {
        destroy: BackgroundMergeTestGCDuringMergeTest::destroy,
        delete: |p0| unsafe {
            BackgroundMergeTestGCDuringMergeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BackgroundMergeTestGCDuringMergeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundMergeTestMergeWithEvalTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl BackgroundMergeTestMergeWithEvalTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).verify_code_merge, true);
        let _handle_scope = rt::scoped(handles::HandleScope::new(WithInternalIsolateMixinTestWithContext::isolate(
            this as *const WithInternalIsolateMixinTestWithContext,
        )));
        let source: *const i8 = c"var f = () => {  'use strict';  return eval('1');};".as_ptr();
        let source_string = Factory::new_string_from_utf8(
            isolate::Isolate::factory(WithInternalIsolateMixinTestWithContext::isolate(
                this as *const WithInternalIsolateMixinTestWithContext,
            )),
            basic_string_view::<i8, CharTraitsI8>::from_s(source),
            AllocationType::Young,
        )
        .to_handle_checked();
        let mut compilation_details = CompilationDetails::new();
        let top_level_sfi = Compiler::get_shared_function_info_for_script(
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
            source_string,
            &ScriptDetails::new(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
            NativesFlag::NOT_NATIVES_CODE,
            &raw mut compilation_details,
        )
        .to_handle_checked();
        let old_script = DirectHandle::<Script>::with_object(
            cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                top_level_sfi.arrow().arrow().arrow(),
            )),
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
        );
        let top_level: DirectHandle<JSFunction> = {
            rt::local!(
                t = JSFunctionBuilder::construct(
                    WithInternalIsolateMixinTestWithContext::isolate(
                        this as *const WithInternalIsolateMixinTestWithContext
                    ),
                    top_level_sfi,
                    DirectHandle::<Context>::from_handle_native_context(isolate::Isolate::native_context(
                        WithInternalIsolateMixinTestWithContext::isolate(
                            this as *const WithInternalIsolateMixinTestWithContext
                        )
                    ))
                )
            );
            DirectHandle::<JSFunction>::from_handle(JSFunctionBuilder::build(t))
        };
        let global = DirectHandle::<JSObject>::with_object(
            <Tagged<JSObject>>::from_tagged::<JSGlobalObject>(Context::global_object(
                isolate::Isolate::context(WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext,
                ))
                .arrow(),
            )),
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
        );
        Execution::call_script(
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
            top_level,
            DirectHandle::<Object>::from_direct_handle_js_object(global),
            DirectHandle::<Object>::from_handle_fixed_array(FactoryBase::<Factory>::empty_fixed_array(
                isolate::Isolate::factory(WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext,
                )) as *mut FactoryBase<Factory>,
            )),
        )
        .check();
        let f =
            DirectHandle::<JSFunction>::from_handle(cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(
                JSReceiver::get_property_str(
                    WithInternalIsolateMixinTestWithContext::isolate(
                        this as *const WithInternalIsolateMixinTestWithContext,
                    ),
                    DirectHandle::<JSReceiver>::from_direct_handle_js_object(global),
                    c"f".as_ptr(),
                )
                .to_handle_checked(),
            ));
        Execution::call(
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
            DirectHandle::<Object>::from_direct_handle_js_function(f),
            DirectHandle::<Object>::from_direct_handle_js_object(global),
            ConstVector::<DirectHandle<Object>>::new(),
        )
        .check();
        rt::object!(
            streamed_source = ScriptStreamingData::construct(
                UniquePtrExternalSourceStreamBase::from_unique_ptr_dummy_source_stream(
                    &mut rt::scoped(make_unique::<DummySourceStream>(DummySourceStream::new(source))).0
                ),
                StreamedSourceEncoding::UTF8
            )
        );
        let mut details = CompilationDetails::new();
        UniquePtrBackgroundCompileTask::assign_move_unique_ptr_move(
            &raw mut (*streamed_source).task,
            &mut rt::scoped(make_unique_background_compile_task(
                streamed_source,
                WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext,
                ),
                ScriptType::Classic,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                &raw mut details,
                None,
                std::ptr::null_mut::<rt::c_void>(),
            ))
            .0,
        );
        BackgroundCompileTask::run_on_main_thread(
            (*streamed_source).task.arrow(),
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
        );
        BackgroundCompileTask::finalize_script(
            (*streamed_source).task.arrow(),
            WithInternalIsolateMixinTestWithContext::isolate(this as *const WithInternalIsolateMixinTestWithContext),
            DirectHandle::<String>::from_handle(source_string),
            &ScriptDetails::new(),
            MaybeDirectHandle::<Script>::from_direct_handle(old_script),
        );
    }
}

pub static BACKGROUND_MERGE_TEST_MERGE_WITH_EVAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_background_merge_test_merge_with_eval_test_test_info() {
    *BACKGROUND_MERGE_TEST_MERGE_WITH_EVAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBackgroundMergeTestMergeWithEvalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BackgroundMergeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MergeWithEval".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1278,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                1278,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/compiler-unittest.cc".as_ptr(),
                1278,
            ),
            UniquePtrBackgroundMergeTestMergeWithEvalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BackgroundMergeTestMergeWithEvalTest>>(TestFactoryImplVtable::<BackgroundMergeTestMergeWithEvalTest>::new_background_merge_test_merge_with_eval_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BackgroundMergeTestMergeWithEvalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const BACKGROUND_MERGE_TEST_MERGE_WITH_EVAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: BackgroundMergeTestMergeWithEvalTestVtable {
        destroy: BackgroundMergeTestMergeWithEvalTest::destroy,
        delete: |p0| unsafe {
            BackgroundMergeTestMergeWithEvalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BackgroundMergeTestMergeWithEvalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
