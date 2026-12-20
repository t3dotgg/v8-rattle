// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/write-barrier-unittest.cc

use crate::include::v8_array_buffer::{ArrayBuffer, ArrayBufferBase, backing_store_initialization_mode};
use crate::include::v8_local_handle::Local;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_b092, unique_ptr_ff00};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::api::api::Utils;
use crate::src::common::globals::{AllocationHint, allocation_type};
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, HandleScope, internal_direct_handle_T_Isolate_ptr_140_6c2a3};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::casting::{Cast_HeapObject_Object_Tagged, internal_Cast_Tagged_Object_SourceLocation_520_19179};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, kDefaultMode};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::js_array_buffer::{ArrayBufferExtension, JSArrayBuffer};
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::Tagged_Object;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithHeapInternalsAndContext;
use crate::test_::unittests::heap::heap_utils::{ManualGCScope, TestWithHeapInternals, WithCppHeap};
use crate::test_::unittests::test_utils::{
    WithContextMixin, WithDefaultPlatformMixin, WithInternalIsolateMixin,
    WithIsolateMixin_WithCppHeap_TestWithPlatform, WithIsolateScopeMixin,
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
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapWriteBarrierTest_WriteBarrier_Marking_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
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
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const HeapWriteBarrierTest_WriteBarrier_Marking_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            return;
        }
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let objects = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::factory::<WithCppHeap<WithDefaultPlatformMixin<Test>>>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>) as *mut FactoryBase<Factory>, 3, allocation_type::kYoung, AllocationHint::new()));
        let _global_objects = rt::scoped(Global::<Value>::new_Isolate_ptr_T_367(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            Utils::ToLocal_DirectHandle_Object(DirectHandle::<Object>::new_T_669::<FixedArray>(objects)),
        ));
        {
            // Make sure that these objects are not immediately reachable from
            // the roots to prevent them being marked grey at the start of marking.
            let _inner = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
                WithIsolateMixin_WithCppHeap_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            )));
            let host = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::factory::<WithCppHeap<WithDefaultPlatformMixin<Test>>>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>) as *mut FactoryBase<Factory>, 1, allocation_type::kYoung, AllocationHint::new()));
            let value1 = DirectHandle::<HeapNumber>::internal_new_T_674_f08ef(FactoryBase::<Factory>::NewHeapNumber::<0>(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::factory::<WithCppHeap<WithDefaultPlatformMixin<Test>>>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>) as *mut FactoryBase<Factory>, 1.1));
            let value2 = DirectHandle::<HeapNumber>::internal_new_T_674_f08ef(FactoryBase::<Factory>::NewHeapNumber::<0>(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::factory::<WithCppHeap<WithDefaultPlatformMixin<Test>>>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>) as *mut FactoryBase<Factory>, 1.2));
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                objects.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase<FixedArray, Object>,
                0,
                Tagged_Object::new_TaggedImpl_1_usize(host.internal_op_deref_const_6bcd5().base.base),
                kDefaultMode,
            );
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                objects.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase<FixedArray, Object>,
                1,
                Tagged_Object::new_TaggedImpl_1_usize(value1.internal_op_deref_const_6bcd5().base.base),
                kDefaultMode,
            );
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                objects.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase<FixedArray, Object>,
                2,
                Tagged_Object::new_TaggedImpl_1_usize(value2.internal_op_deref_const_6bcd5().base.base),
                kDefaultMode,
            );
        }
        TestWithHeapInternals::SimulateIncrementalMarking(this as *mut TestWithHeapInternals, false);
        let host = internal_Cast_Tagged_Object_SourceLocation_520_19179::<FixedArray>(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                objects.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                0,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let value1 = Cast_HeapObject_Object_Tagged(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                objects.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                1,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let value2 = Cast_HeapObject_Object_Tagged(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                objects.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                2,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*Heap::marking_state(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)))
                        .base
                        .internal_IsUnmarked_Tagged_HeapObject_const_18954(host.base),
                ),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        99,
                        <basic_string<i8>>::to_string_view({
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
                        .internal_IsUnmarked_Tagged_HeapObject_const_18954(value1),
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        100,
                        <basic_string<i8>>::to_string_view({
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
            <TaggedArrayBase<FixedArray, Object>>::internal_RawFieldOfElementAt_u32_const_0861e(
                host.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                0,
            ),
            Tagged_Object::new_TaggedImpl_1_usize(value1.base),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*Heap::marking_state(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)))
                        .base
                        .internal_IsMarked_Tagged_HeapObject_const_70ed4(value1),
                ),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        103,
                        <basic_string<i8>>::to_string_view({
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
                        .internal_IsUnmarked_Tagged_HeapObject_const_18954(value2),
                ),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        105,
                        <basic_string<i8>>::to_string_view({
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
            <TaggedArrayBase<FixedArray, Object>>::internal_RawFieldOfElementAt_u32_const_0861e(
                host.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                0,
            ),
            Tagged_Object::new_TaggedImpl_1_usize(value2.base),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*Heap::marking_state(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)))
                        .base
                        .internal_IsMarked_Tagged_HeapObject_const_70ed4(value2),
                ),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, basic_string<i8>);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        107,
                        <basic_string<i8>>::to_string_view({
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
                        .internal_IsMarked_Tagged_HeapObject_const_70ed4(host.base),
                ),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, basic_string<i8>);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        109,
                        <basic_string<i8>>::to_string_view({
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
                        .internal_IsMarked_Tagged_HeapObject_const_70ed4(value1),
                ),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, basic_string<i8>);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        110,
                        <basic_string<i8>>::to_string_view({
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
                        .internal_IsMarked_Tagged_HeapObject_const_70ed4(value2),
                ),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        111,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ff00);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HeapWriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"WriteBarrier_Marking".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 79);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(), 79), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(), 79), unique_ptr_ff00::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapWriteBarrierTest_WriteBarrier_Marking_Test>>(TestFactoryImpl::<HeapWriteBarrierTest_WriteBarrier_Marking_Test>::internal_new_691d3());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl HeapWriteBarrierTest_WriteBarrier_Marking_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapWriteBarrierTest_WriteBarrier_MarkingExtension_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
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
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const HeapWriteBarrierTest_WriteBarrier_MarkingExtension_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            return;
        }
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let objects = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::factory::<WithCppHeap<WithDefaultPlatformMixin<Test>>>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>) as *mut FactoryBase<Factory>, 1, allocation_type::kYoung, AllocationHint::new()));
        let extension: *mut ArrayBufferExtension;
        {
            let _inner = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
                WithIsolateMixin_WithCppHeap_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            )));
            let ab = ArrayBuffer::New_usize(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                100,
                backing_store_initialization_mode::kZeroInitialized,
            );
            let host = Utils::OpenDirectHandle_ArrayBuffer_ptr(Local::<ArrayBuffer>::op_deref(&raw const ab), false);
            extension = JSArrayBuffer::extension(host.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                objects.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase<FixedArray, Object>,
                0,
                Tagged_Object::new_TaggedImpl_1_usize(host.internal_op_deref_const_6bcd5().base.base),
                kDefaultMode,
            );
        }
        TestWithHeapInternals::SimulateIncrementalMarking(this as *mut TestWithHeapInternals, false);
        let host = internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSArrayBuffer>(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                objects.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                0,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*Heap::marking_state(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)))
                        .base
                        .internal_IsUnmarked_Tagged_HeapObject_const_18954(host.base),
                ),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        128,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        129,
                        <basic_string<i8>>::to_string_view({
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
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
            host,
            extension,
        );
        // Concurrent marking barrier should mark the value now.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ArrayBufferExtension::IsMarked(extension)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        132,
                        <basic_string<i8>>::to_string_view({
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
        let _global_host = rt::scoped(Global::<ArrayBufferBase>::new_Isolate_ptr_T_367(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            Utils::ToLocal_DirectHandle_JSArrayBuffer(internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSArrayBuffer>(
                host,
                WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                ),
            )),
        ));
        TestWithHeapInternals::SimulateIncrementalMarking(this as *mut TestWithHeapInternals, true);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    (*Heap::marking_state(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)))
                        .base
                        .internal_IsMarked_Tagged_HeapObject_const_70ed4(host.base),
                ),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        137,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_20, basic_string<i8>);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        138,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b092);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HeapWriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"WriteBarrier_MarkingExtension".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 114);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(), 114), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(), 114), unique_ptr_b092::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapWriteBarrierTest_WriteBarrier_MarkingExtension_Test>>(TestFactoryImpl::<HeapWriteBarrierTest_WriteBarrier_MarkingExtension_Test>::internal_new_f9d4e());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl HeapWriteBarrierTest_WriteBarrier_MarkingExtension_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}
