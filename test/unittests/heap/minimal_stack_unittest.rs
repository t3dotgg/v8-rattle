// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/minimal-stack-unittest.cc

use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_primitive::{Number, String_, new_string_type};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_49a2};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_Handle_FixedArray;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::heap::gc_callbacks::GCCallbacksInSafepoint;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::paged_spaces::PagedSpace;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithHeapInternals;
use crate::test_::unittests::heap::heap_utils::TestWithHeapInternals;
use crate::test_::unittests::test_utils::{
    CrashKeyStore, WithIsolateMixin_WithCppHeap_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, CmpHelperFloatingPointEQ_f64, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinimalStackTest_MinimalStackInTurbofanAllocate_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinimalStackTest_MinimalStackInTurbofanAllocate_Test_vtable {
    pub destroy: unsafe fn(*mut MinimalStackTest_MinimalStackInTurbofanAllocate_Test),
    pub delete: unsafe fn(*mut MinimalStackTest_MinimalStackInTurbofanAllocate_Test),
    pub SetUp: unsafe fn(*mut MinimalStackTest_MinimalStackInTurbofanAllocate_Test),
    pub TearDown: unsafe fn(*mut MinimalStackTest_MinimalStackInTurbofanAllocate_Test),
    pub TestBody: unsafe fn(*mut MinimalStackTest_MinimalStackInTurbofanAllocate_Test),
    pub Setup:
        unsafe fn(*mut MinimalStackTest_MinimalStackInTurbofanAllocate_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MinimalStackTest_MinimalStackInTurbofanAllocate_Test_VTABLE: rt::Const<(
    rt::VTable<MinimalStackTest_MinimalStackInTurbofanAllocate_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinimalStackTest_MinimalStackInTurbofanAllocate_Test_vtable {
        destroy: MinimalStackTest_MinimalStackInTurbofanAllocate_Test::dtor,
        delete: |p0| unsafe {
            MinimalStackTest_MinimalStackInTurbofanAllocate_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MinimalStackTest_MinimalStackInTurbofanAllocate_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MinimalStackTest_MinimalStackInTurbofanAllocate_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::internal_ctor_86710(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const MinimalStackTest_MinimalStackInTurbofanAllocate_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(crash_key_store, CrashKeyStore);
        CrashKeyStore::ctor(crash_key_store);
        let _crash_key_store = rt::guard(crash_key_store);
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        )));
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).lazy_feedback_allocation, false);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).stress_concurrent_allocation, false);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).enable_lazy_source_positions, true);
        let context = Context::New(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        // Set up the run() method and ensure it is compiled by Turbofan.
        let script_src_part1: *const i8 = c"function run(x) {\n  return x + 1.1;\n}\n%PrepareFunctionForOptimization(run);\nrun(1);\nrun(2);\n%OptimizeFunctionOnNextCall(run);\nrun(3);\n".as_ptr();
        // This code should have only one allocation: the HeapNumber returned from `x
        // + 1.1`.
        let script_src_part2: *const i8 = c"run(4);\n".as_ptr();
        let source_part1 = MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            script_src_part1,
            new_string_type::kNormal,
            -1,
        ));
        rt::local!(origin_part1, ScriptOrigin);
        ScriptOrigin::ctor(
            origin_part1,
            Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                c"test_part1.js".as_ptr(),
                new_string_type::kNormal,
                -1,
            ))),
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
        let script_part1 =
            MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(context, source_part1, origin_part1));
        MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
            Local::<Script>::op_arrow(&raw const script_part1),
            context,
        ));
        let source_part2 = MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            script_src_part2,
            new_string_type::kNormal,
            -1,
        ));
        rt::local!(origin_part2, ScriptOrigin);
        ScriptOrigin::ctor(
            origin_part2,
            Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                c"test_part2.js".as_ptr(),
                new_string_type::kNormal,
                -1,
            ))),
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
        let script_part2 =
            MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(context, source_part2, origin_part2));
        // Disable inline allocation so that allocating the HeapNumber triggers the
        // slow path.
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).inline_new, false);
        Heap::DisableInlineAllocation(Isolate::heap(WithIsolateScopeMixin::<
            WithIsolateMixin_WithCppHeap_TestWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        )));
        // Register a GC epilogue callback to trigger Isolate::BuildMinimalStack().
        let gc_epilogue_callback = MinimalStackTest_MinimalStackInTurbofanAllocate_Test_TestBody_Lambda { _empty: 0 };
        let local_heap = Heap::main_thread_local_heap(Isolate::heap(WithIsolateScopeMixin::<
            WithIsolateMixin_WithCppHeap_TestWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        )));
        LocalHeap::AddGCEpilogueCallback(
            local_heap,
            MinimalStackTest_MinimalStackInTurbofanAllocate_Test_TestBody_Lambda::to_fn(
                &raw const gc_epilogue_callback,
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ) as *mut rt::c_void,
            GCCallbacksInSafepoint::kAll,
        );
        // Force a GC on the HeapNumber allocation to trigger the GC epilogue
        // callback.
        Heap::set_force_gc_on_next_allocation(
            Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            )),
            true,
        );
        if !Heap::new_space(Isolate::heap(
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        ))
        .is_null()
        {
            TestWithHeapInternals::SimulateFullSpace_NewSpace_ptr(
                this as *mut TestWithHeapInternals,
                Heap::new_space(Isolate::heap(
                    WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                    ),
                )),
                std::ptr::null_mut::<vector_Handle_FixedArray>(),
            );
        } else {
            TestWithHeapInternals::SimulateFullSpace(Heap::old_space(Isolate::heap(WithIsolateScopeMixin::<
                WithIsolateMixin_WithCppHeap_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ))) as *mut PagedSpace);
        }
        let result = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
            Local::<Script>::op_arrow(&raw const script_part2),
            context,
        ));
        LocalHeap::RemoveGCEpilogueCallback(
            local_heap,
            MinimalStackTest_MinimalStackInTurbofanAllocate_Test_TestBody_Lambda::to_fn(
                &raw const gc_epilogue_callback,
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ) as *mut rt::c_void,
        );
        // Just for sanity.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::IsNumber(Local::<Value>::op_arrow(
                    &raw const result,
                ))),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/minimal-stack-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        87,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result->IsNumber()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperFloatingPointEQ_f64(
                &raw mut gtest_ar,
                c"5.1".as_ptr(),
                c"result.As<v8::Number>()->Value()".as_ptr(),
                5.1,
                Number::Value(Local::<Number>::op_arrow(&result.v8_As_const_432_fa655::<Number>())),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/minimal-stack-unittest.cc".as_ptr(),
                        88,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        // Assert that the run() method is reported on the stack trace.
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_8, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_8.p(), c"v8-oom-stack".as_ptr(), rt::zeroed!(allocator<i8>));
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(CrashKeyStore::HasKey(crash_key_store, t_8.live())),
                    expected_result: true,
                }
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/minimal-stack-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        91,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"crash_key_store.HasKey(\"v8-oom-stack\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        let mut output = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_13, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_13.p(), c"v8-oom-stack".as_ptr(), rt::zeroed!(allocator<i8>));
            CrashKeyStore::ValueForKey(&raw mut output, crash_key_store, t_13.live());
        }
        let _output = rt::guard(&raw mut output);
        let expected_output: *const i8 = c"run in test_part1.js\n<none> in test_part2.js\n$\n".as_ptr();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_string_const_i8_ptr(
                &raw mut gtest_ar,
                c"output".as_ptr(),
                c"expected_output".as_ptr(),
                &raw const output,
                &raw const expected_output,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/minimal-stack-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
    }
}

pub static MinimalStackTest_MinimalStackInTurbofanAllocate_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MinimalStackTest_MinimalStackInTurbofanAllocate_Test_test_info_() {
    *MinimalStackTest_MinimalStackInTurbofanAllocate_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_49a2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MinimalStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MinimalStackInTurbofanAllocate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/minimal-stack-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    17,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/minimal-stack-unittest.cc".as_ptr(),
                17,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/minimal-stack-unittest.cc".as_ptr(),
                17,
            ),
            unique_ptr_49a2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MinimalStackTest_MinimalStackInTurbofanAllocate_Test>>(
                    TestFactoryImpl::<MinimalStackTest_MinimalStackInTurbofanAllocate_Test>::internal_new_dbc3d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MinimalStackTest_MinimalStackInTurbofanAllocate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternals::internal_dtor_21f86(this as *mut TestWithHeapInternals);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinimalStackTest_MinimalStackInTurbofanAllocate_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl MinimalStackTest_MinimalStackInTurbofanAllocate_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn __invoke(data: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), data); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut rt::c_void) {
        let isolate = data as *mut Isolate;
        Heap::set_force_gc_on_next_allocation(Isolate::heap(isolate), false);
        Isolate::ReportStackAsCrashKey(isolate);
    }
}
