// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/write-barrier-unittest.cc

use crate::include::v8_array_buffer::{ArrayBuffer, backing_store_initialization_mode};
use crate::include::v8_local_handle::Local_ArrayBuffer;
use crate::include::v8_persistent_handle::Global_Value;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::common::globals::{AllocationHint, allocation_type};
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_FixedArray, DirectHandle_HeapNumber, DirectHandle_Object, HandleScope, direct_handle_JSArrayBuffer,
};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::casting::{
    Cast_FixedArray_Object_Tagged, Cast_HeapObject_Object_Tagged, Cast_JSArrayBuffer_Object_Tagged,
};
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::js_array_buffer::{ArrayBufferExtension, JSArrayBuffer};
use crate::src::objects::tagged::Tagged_Object;
use crate::test_::unittests::copies::include::v8_persistent_handle::Global_ArrayBufferBase;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_2802_712_12802, make_unique_7baa, unique_ptr_b092, unique_ptr_ff00,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithHeapInternalsAndContext, SuiteApiResolver_TestWithHeapInternalsAndContext,
};
use crate::test_::unittests::heap::heap_utils::{ManualGCScope, TestWithHeapInternals};
use crate::test_::unittests::test_utils::{
    TestWithHeapInternalsAndContext, WithInternalIsolateMixin_091f, WithIsolateMixin_WithCppHeap_TestWithPlatform,
    WithIsolateScopeMixin_0583,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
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
pub struct HeapWriteBarrierTest_WriteBarrier_Marking_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapWriteBarrierTest_WriteBarrier_Marking_Test_vtable {
    pub destroy: unsafe fn(*mut HeapWriteBarrierTest_WriteBarrier_Marking_Test),
    pub delete: unsafe fn(*mut HeapWriteBarrierTest_WriteBarrier_Marking_Test),
    pub SetUp: unsafe fn(*mut HeapWriteBarrierTest_WriteBarrier_Marking_Test),
    pub TearDown: unsafe fn(*mut HeapWriteBarrierTest_WriteBarrier_Marking_Test),
    pub TestBody: unsafe fn(*mut HeapWriteBarrierTest_WriteBarrier_Marking_Test),
    pub Setup:
        unsafe fn(*mut HeapWriteBarrierTest_WriteBarrier_Marking_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapWriteBarrierTest_WriteBarrier_Marking_Test_VTABLE: rt::Const<(
    rt::VTable<HeapWriteBarrierTest_WriteBarrier_Marking_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapWriteBarrierTest_WriteBarrier_Marking_Test_vtable {
        destroy: HeapWriteBarrierTest_WriteBarrier_Marking_Test::dtor,
        delete: |p0| unsafe {
            HeapWriteBarrierTest_WriteBarrier_Marking_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapWriteBarrierTest_WriteBarrier_Marking_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapWriteBarrierTest_WriteBarrier_Marking_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const HeapWriteBarrierTest_WriteBarrier_Marking_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            return;
        }
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let objects = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                as *mut FactoryBase_Factory,
            3,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        let _global_objects = rt::scoped(Global_Value::new_Value(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            Utils::ToLocal_DirectHandle_Object(DirectHandle_Object::new_FixedArray_DirectHandle_FixedArray(objects)),
        ));
        {
            // Make sure that these objects are not immediately reachable from
            // the roots to prevent them being marked grey at the start of marking.
            let _inner = rt::scoped(HandleScope::new(WithIsolateScopeMixin_0583::i_isolate(
                this as *const WithIsolateScopeMixin_0583,
            )));
            let host = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                    as *mut FactoryBase_Factory,
                1,
                allocation_type::kYoung,
                AllocationHint::new(),
            ));
            let value1 = DirectHandle_HeapNumber::new_HeapNumber(FactoryBase_Factory::NewHeapNumber_0(
                WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                    as *mut FactoryBase_Factory,
                1.1,
            ));
            let value2 = DirectHandle_HeapNumber::new_HeapNumber(FactoryBase_Factory::NewHeapNumber_0(
                WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                    as *mut FactoryBase_Factory,
                1.2,
            ));
            TaggedArrayBase_FixedArray_Object::set(
                objects.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                0,
                Tagged_Object::new_TaggedImpl_1_usize(host.op_deref().base.base),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
            TaggedArrayBase_FixedArray_Object::set(
                objects.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                1,
                Tagged_Object::new_TaggedImpl_1_usize(value1.op_deref().base.base),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
            TaggedArrayBase_FixedArray_Object::set(
                objects.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                2,
                Tagged_Object::new_TaggedImpl_1_usize(value2.op_deref().base.base),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
        TestWithHeapInternals::SimulateIncrementalMarking(this as *mut TestWithHeapInternals, false);
        let host = Cast_FixedArray_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(
                objects.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                0,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let value1 = Cast_HeapObject_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(
                objects.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                1,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let value2 = Cast_HeapObject_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(
                objects.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                2,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*Heap::marking_state(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)))
                        .base
                        .IsUnmarked(host.base),
                ),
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
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(),
                            __size_: 51,
                        },
                        99,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap()->marking_state()->IsUnmarked(host)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*Heap::marking_state(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)))
                        .base
                        .IsUnmarked(value1),
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(),
                            __size_: 51,
                        },
                        100,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap()->marking_state()->IsUnmarked(value1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        // Trigger the barrier for the unmarked host and expect the bail out.
        WriteBarrier::MarkingForTesting(
            host.base,
            TaggedArrayBase_FixedArray_Object::RawFieldOfElementAt(
                host.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                0,
            ),
            Tagged_Object::new_TaggedImpl_1_usize(value1.base),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*Heap::marking_state(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)))
                        .base
                        .IsMarked(value1),
                ),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(),
                            __size_: 51,
                        },
                        103,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap()->marking_state()->IsMarked(value1)".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*Heap::marking_state(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)))
                        .base
                        .IsUnmarked(value2),
                ),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(),
                            __size_: 51,
                        },
                        105,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap()->marking_state()->IsUnmarked(value2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        WriteBarrier::MarkingForTesting(
            host.base,
            TaggedArrayBase_FixedArray_Object::RawFieldOfElementAt(
                host.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                0,
            ),
            Tagged_Object::new_TaggedImpl_1_usize(value2.base),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*Heap::marking_state(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)))
                        .base
                        .IsMarked(value2),
                ),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(),
                            __size_: 51,
                        },
                        107,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap()->marking_state()->IsMarked(value2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        TestWithHeapInternals::SimulateIncrementalMarking(this as *mut TestWithHeapInternals, true);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*Heap::marking_state(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)))
                        .base
                        .IsMarked(host.base),
                ),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(),
                            __size_: 51,
                        },
                        109,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap()->marking_state()->IsMarked(host)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*Heap::marking_state(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)))
                        .base
                        .IsMarked(value1),
                ),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(),
                            __size_: 51,
                        },
                        110,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap()->marking_state()->IsMarked(value1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*Heap::marking_state(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)))
                        .base
                        .IsMarked(value2),
                ),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(),
                            __size_: 51,
                        },
                        111,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap()->marking_state()->IsMarked(value2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
    }
}

pub static HeapWriteBarrierTest_WriteBarrier_Marking_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapWriteBarrierTest_WriteBarrier_Marking_Test_test_info_() {
    *HeapWriteBarrierTest_WriteBarrier_Marking_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ff00);
        string::ctor_0(t_1.p(), c"HeapWriteBarrierTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WriteBarrier_Marking".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    79,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(),
                79,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(),
                79,
            ),
            unique_ptr_ff00::release({
                *t_4.p() = __Cr_make_unique_2802_712_12802();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapWriteBarrierTest_WriteBarrier_Marking_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapWriteBarrierTest_WriteBarrier_MarkingExtension_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapWriteBarrierTest_WriteBarrier_MarkingExtension_Test_vtable {
    pub destroy: unsafe fn(*mut HeapWriteBarrierTest_WriteBarrier_MarkingExtension_Test),
    pub delete: unsafe fn(*mut HeapWriteBarrierTest_WriteBarrier_MarkingExtension_Test),
    pub SetUp: unsafe fn(*mut HeapWriteBarrierTest_WriteBarrier_MarkingExtension_Test),
    pub TearDown: unsafe fn(*mut HeapWriteBarrierTest_WriteBarrier_MarkingExtension_Test),
    pub TestBody: unsafe fn(*mut HeapWriteBarrierTest_WriteBarrier_MarkingExtension_Test),
    pub Setup: unsafe fn(
        *mut HeapWriteBarrierTest_WriteBarrier_MarkingExtension_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapWriteBarrierTest_WriteBarrier_MarkingExtension_Test_VTABLE: rt::Const<(
    rt::VTable<HeapWriteBarrierTest_WriteBarrier_MarkingExtension_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapWriteBarrierTest_WriteBarrier_MarkingExtension_Test_vtable {
        destroy: HeapWriteBarrierTest_WriteBarrier_MarkingExtension_Test::dtor,
        delete: |p0| unsafe {
            HeapWriteBarrierTest_WriteBarrier_MarkingExtension_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapWriteBarrierTest_WriteBarrier_MarkingExtension_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapWriteBarrierTest_WriteBarrier_MarkingExtension_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const HeapWriteBarrierTest_WriteBarrier_MarkingExtension_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            return;
        }
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let objects = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                as *mut FactoryBase_Factory,
            1,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        let mut extension = std::ptr::null_mut::<ArrayBufferExtension>();
        {
            let _inner = rt::scoped(HandleScope::new(WithIsolateScopeMixin_0583::i_isolate(
                this as *const WithIsolateScopeMixin_0583,
            )));
            let ab = ArrayBuffer::New_usize(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                100,
                backing_store_initialization_mode::kZeroInitialized,
            );
            let host = Utils::OpenDirectHandle_ArrayBuffer_ptr(Local_ArrayBuffer::op_deref(&raw const ab), false);
            extension = JSArrayBuffer::extension(host.op_arrow().op_arrow().op_arrow());
            TaggedArrayBase_FixedArray_Object::set(
                objects.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                0,
                Tagged_Object::new_TaggedImpl_1_usize(host.op_deref().base.base),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
        TestWithHeapInternals::SimulateIncrementalMarking(this as *mut TestWithHeapInternals, false);
        let host = Cast_JSArrayBuffer_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(
                objects.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                0,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*Heap::marking_state(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)))
                        .base
                        .IsUnmarked(host.base),
                ),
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
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(),
                            __size_: 51,
                        },
                        128,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap()->marking_state()->IsUnmarked(host)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ArrayBufferExtension::IsMarked(extension)),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(),
                            __size_: 51,
                        },
                        129,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"extension->IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        WriteBarrier::ForArrayBufferExtension_Isolate(
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
            host,
            extension,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ArrayBufferExtension::IsMarked(extension)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(),
                            __size_: 51,
                        },
                        132,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"extension->IsMarked()".as_ptr(),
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
        // Keep object alive using the global handle.
        let _global_host = rt::scoped(Global_ArrayBufferBase::new_ArrayBufferBase(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            Utils::ToLocal_DirectHandle_JSArrayBuffer(direct_handle_JSArrayBuffer(
                host,
                WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
            )),
        ));
        TestWithHeapInternals::SimulateIncrementalMarking(this as *mut TestWithHeapInternals, true);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*Heap::marking_state(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)))
                        .base
                        .IsMarked(host.base),
                ),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(),
                            __size_: 51,
                        },
                        137,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap()->marking_state()->IsMarked(host)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ArrayBufferExtension::IsMarked(extension)),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(),
                            __size_: 51,
                        },
                        138,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"extension->IsMarked()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
    }
}

pub static HeapWriteBarrierTest_WriteBarrier_MarkingExtension_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_HeapWriteBarrierTest_WriteBarrier_MarkingExtension_Test_test_info_() {
    *HeapWriteBarrierTest_WriteBarrier_MarkingExtension_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b092);
        string::ctor_0(t_1.p(), c"HeapWriteBarrierTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WriteBarrier_MarkingExtension".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    114,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(),
                114,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(),
                114,
            ),
            unique_ptr_b092::release({
                *t_4.p() = make_unique_7baa();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapWriteBarrierTest_WriteBarrier_MarkingExtension_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}
