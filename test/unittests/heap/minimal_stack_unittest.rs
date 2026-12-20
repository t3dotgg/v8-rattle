// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/minimal-stack-unittest.cc

use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_local_handle::{
    HandleScope, Local_Data, Local_Number, Local_Value, MaybeLocal_ObjectTemplate, MaybeLocal_String_,
    MaybeLocal_Value, v8_Local_Script_c65f6, v8_MaybeLocal_Script_d6e5f,
};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_primitive::{Number, String_, new_string_type};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue_bool, v8_flags};
use crate::src::heap::gc_callbacks::GCCallbacksInSafepoint;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::paged_spaces::PagedSpace;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{make_unique_6987, unique_ptr_49a2};
use crate::test_::unittests::copies::lib::__vector::vector::vector_Handle_FixedArray;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithHeapInternals, SuiteApiResolver_TestWithHeapInternals,
};
use crate::test_::unittests::heap::heap_utils::TestWithHeapInternals;
use crate::test_::unittests::test_utils::{
    CrashKeyStore, WithIsolateMixin_WithCppHeap_TestWithPlatform, WithIsolateScopeMixin_0583,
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
    CodeLocation, TestFactoryBase,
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
        TestWithHeapInternals::ctor(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const MinimalStackTest_MinimalStackInTurbofanAllocate_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut crash_key_store = rt::room!(CrashKeyStore);
        CrashKeyStore::ctor(&raw mut crash_key_store);
        let _crash_key_store = rt::guard(&raw mut crash_key_store);
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        )));
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).lazy_feedback_allocation, false);
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).stress_concurrent_allocation, false);
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).enable_lazy_source_positions, true);
        let context = Context::New(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        // Set up the run() method and ensure it is compiled by Turbofan.
        let script_src_part1: *const i8 = c"function run(x) {\n  return x + 1.1;\n}\n%PrepareFunctionForOptimization(run);\nrun(1);\nrun(2);\n%OptimizeFunctionOnNextCall(run);\nrun(3);\n".as_ptr();
        // This code should have only one allocation: the HeapNumber returned from `x
        // + 1.1`.
        let script_src_part2: *const i8 = c"run(4);\n".as_ptr();
        let source_part1 = MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            script_src_part1,
            new_string_type::kNormal,
            -1,
        ));
        let mut origin_part1 = rt::room!(ScriptOrigin);
        ScriptOrigin::ctor(
            &raw mut origin_part1,
            Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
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
            Local_Value::new(),
            false,
            false,
            false,
            Local_Data::new(),
        );
        let script_part1 = v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut Script::Compile(
            context,
            source_part1,
            &raw mut origin_part1,
        ));
        MaybeLocal_Value::ToLocalChecked(&mut Script::Run(
            v8_Local_Script_c65f6::op_arrow(&raw const script_part1),
            context,
        ));
        let source_part2 = MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            script_src_part2,
            new_string_type::kNormal,
            -1,
        ));
        let mut origin_part2 = rt::room!(ScriptOrigin);
        ScriptOrigin::ctor(
            &raw mut origin_part2,
            Local_Value::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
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
            Local_Value::new(),
            false,
            false,
            false,
            Local_Data::new(),
        );
        let script_part2 = v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut Script::Compile(
            context,
            source_part2,
            &raw mut origin_part2,
        ));
        // Disable inline allocation so that allocating the HeapNumber triggers the
        // slow path.
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).inline_new, false);
        Heap::DisableInlineAllocation(Isolate::heap(WithIsolateScopeMixin_0583::i_isolate(
            this as *const WithIsolateScopeMixin_0583,
        )));
        // Register a GC epilogue callback to trigger Isolate::BuildMinimalStack().
        let gc_epilogue_callback = MinimalStackTest_MinimalStackInTurbofanAllocate_Test_TestBody_Lambda { _empty: 0 };
        let local_heap = Heap::main_thread_local_heap(Isolate::heap(WithIsolateScopeMixin_0583::i_isolate(
            this as *const WithIsolateScopeMixin_0583,
        )));
        LocalHeap::AddGCEpilogueCallback(
            local_heap,
            MinimalStackTest_MinimalStackInTurbofanAllocate_Test_TestBody_Lambda::to_fn(
                &raw const gc_epilogue_callback,
            ),
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583) as *mut rt::c_void,
            GCCallbacksInSafepoint::kAll,
        );
        // Force a GC on the HeapNumber allocation to trigger the GC epilogue
        // callback.
        Heap::set_force_gc_on_next_allocation(
            Isolate::heap(WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583)),
            true,
        );
        if !Heap::new_space(Isolate::heap(WithIsolateScopeMixin_0583::i_isolate(
            this as *const WithIsolateScopeMixin_0583,
        )))
        .is_null()
        {
            TestWithHeapInternals::SimulateFullSpace_NewSpace_ptr(
                this as *mut TestWithHeapInternals,
                Heap::new_space(Isolate::heap(WithIsolateScopeMixin_0583::i_isolate(
                    this as *const WithIsolateScopeMixin_0583,
                ))),
                std::ptr::null_mut::<vector_Handle_FixedArray>(),
            );
        } else {
            TestWithHeapInternals::SimulateFullSpace(Heap::old_space(Isolate::heap(
                WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
            )) as *mut PagedSpace);
        }
        let result = MaybeLocal_Value::ToLocalChecked(&mut Script::Run(
            v8_Local_Script_c65f6::op_arrow(&raw const script_part2),
            context,
        ));
        LocalHeap::RemoveGCEpilogueCallback(
            local_heap,
            MinimalStackTest_MinimalStackInTurbofanAllocate_Test_TestBody_Lambda::to_fn(
                &raw const gc_epilogue_callback,
            ),
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583) as *mut rt::c_void,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::IsNumber(Local_Value::op_arrow(
                    &raw const result,
                ))),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/minimal-stack-unittest.cc".as_ptr(),
                            __size_: 51,
                        },
                        87,
                        string::to_string_view({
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
                Number::Value(Local_Number::op_arrow(&result.As_Number())),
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
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_8, string);
                string::ctor_0(t_8.p(), c"v8-oom-stack".as_ptr(), rt::zeroed!(allocator_i8));
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(CrashKeyStore::HasKey(
                        &raw const crash_key_store,
                        t_8.live(),
                    )),
                    expected_result: true,
                }
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/minimal-stack-unittest.cc".as_ptr(),
                            __size_: 51,
                        },
                        91,
                        string::to_string_view({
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
        let mut output = rt::room!(string);
        {
            rt::temp!(t_13, string);
            string::ctor_0(t_13.p(), c"v8-oom-stack".as_ptr(), rt::zeroed!(allocator_i8));
            CrashKeyStore::ValueForKey(&raw mut output, &raw const crash_key_store, t_13.live());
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_49a2);
        string::ctor_0(t_1.p(), c"MinimalStackTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MinimalStackInTurbofanAllocate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/minimal-stack-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    17,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver_TestWithHeapInternals::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/minimal-stack-unittest.cc".as_ptr(),
                17,
            ),
            SuiteApiResolver_TestWithHeapInternals::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/minimal-stack-unittest.cc".as_ptr(),
                17,
            ),
            unique_ptr_49a2::release({
                *t_4.p() = make_unique_6987();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MinimalStackTest_MinimalStackInTurbofanAllocate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeapInternals::dtor(this as *mut TestWithHeapInternals); }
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
