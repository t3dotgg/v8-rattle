// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/write-barrier-unittest.cc

use crate::include::cppgc::common::embedder_stack_state;
use crate::include::cppgc::garbage_collected::GarbageCollectedMixin;
use crate::include::cppgc::heap::heap_marking_type;
use crate::include::cppgc::heap_consistency::HeapConsistency;
use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::cppgc::internal::write_barrier::{
    WriteBarrier, WriteBarrier_Params, WriteBarrier_Type, write_barrier_type,
};
use crate::include::cppgc::sentinel_pointer::kSentinelPointer;
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::Visitor;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__memory::unique_ptr::{unique_ptr_Marker, unique_ptr_MarkerBase};
use crate::src::copies::lib::__vector::vector::vector_void_ptr;
use crate::src::copies::lib::initializer_list::initializer_list_void_ptr;
use crate::src::heap::base::worklist::{
    Worklist_HeapObjectHeader_ptr_16_Local, Worklist_HeapObjectHeader_ptr_64_Local, Worklist_TraceDescriptor_512_Local,
};
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{MarkingConfig, collection_type, marking_config_is_forced_gc};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marker::MarkerBase;
use crate::src::heap::cppgc_internal::marking_state::{BasicMarkingState, MarkingStateBase, MutatorMarkingState};
use crate::test_::shared::copies::lib::__memory::shared_ptr::shared_ptr_TestPlatform;
use crate::test_::unittests::copies::include::cppgc::allocation::{
    MakeGarbageCollected_7368, MakeGarbageCollected_GCed_GCed_ptr_ref, MakeGarbageCollected_ParentWithMixinPointer,
    cppgc_MakeGarbageCollected_Child_AllocationHandle_ref_336_0058c,
    cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_f2fb0,
};
use crate::test_::unittests::copies::include::cppgc::member::{BasicMember_GCed_ccab, BasicMember_Mixin_67a9};
use crate::test_::unittests::copies::include::cppgc::trace_trait::TraceTraitBase_InlinedObject;
use crate::test_::unittests::copies::lib::__algorithm::find::{find_51e2, find___wrap_iter_void_ptr_ptr_u8_ptr};
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_const_void_ptr_ptr_c9163, op_eq___wrap_iter_void_ptr_ptr_ref,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_04f1_712_b04f1, __Cr_make_unique_0604_712_f0604, __Cr_make_unique_6e84_712_06e84,
    __Cr_make_unique_7a8c_712_f7a8c, __Cr_make_unique_aefd_712_2aefd, __Cr_make_unique_ca4c_712_3ca4c,
    __Cr_make_unique_fa1e_712_afa1e, __Cr_unique_ptr_4dab_14dab, __Cr_unique_ptr_7161_a7161,
    __Cr_unique_ptr_9a3d_69a3d, make_unique_052b, make_unique_1f2a, make_unique_4891, make_unique_49ec,
    make_unique_78ec, make_unique_Marker_Heap_ref_5f6e, make_unique_b0ec, make_unique_e31e, make_unique_e51e,
    make_unique_edd2, make_unique_f402, unique_ptr_1c7b, unique_ptr_2584, unique_ptr_2f2d, unique_ptr_3079,
    unique_ptr_32c4, unique_ptr_3fd5, unique_ptr_45df, unique_ptr_570a, unique_ptr_5b34, unique_ptr_6288,
    unique_ptr_6e96, unique_ptr_7549, unique_ptr_a2bb, unique_ptr_d6e0,
};
use crate::test_::unittests::copies::lib::__vector::vector::{
    vector_HeapObjectHeader_ptr, vector_pair_HeapObjectHeader_ptr_bool,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperNE_void_ptr_void_ptr;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_NoWriteBarrierTest, GetTypeId_WriteBarrierTest, SuiteApiResolver_NoWriteBarrierTest,
    SuiteApiResolver_WriteBarrierTest,
};
use crate::test_::unittests::heap::cppgc::tests::{TestWithHeap, TestWithPlatform};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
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
pub struct IncrementalMarkingScope {
    pub marker_: *mut MarkerBase,
}

impl rt::Destroy for IncrementalMarkingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut IncrementalMarkingScope) { IncrementalMarkingScope::dtor(this) }
}

impl IncrementalMarkingScope {
    #[inline]
    pub unsafe fn new(marker: *mut MarkerBase) -> Self { Self { marker_: marker } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MarkerBase::FinishMarking((*this).marker_, Self::kIncrementalConfig.stack_state);
    }

    pub const kIncrementalConfig: MarkingConfig = MarkingConfig {
        collection_type: collection_type::kMajor,
        stack_state: embedder_stack_state::kNoHeapPointers,
        marking_type: heap_marking_type::kIncremental,
        is_forced_gc: marking_config_is_forced_gc::kNotForced,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpectWriteBarrierFires {
    pub base: IncrementalMarkingScope,
    pub marking_worklist_: *mut Worklist_TraceDescriptor_512_Local,
    pub write_barrier_worklist_: *mut Worklist_HeapObjectHeader_ptr_64_Local,
    pub retrace_marked_objects_worklist_: *mut Worklist_HeapObjectHeader_ptr_16_Local,
    pub objects_: vector_void_ptr,
    pub headers_: vector_HeapObjectHeader_ptr,
}

impl rt::Destroy for ExpectWriteBarrierFires {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpectWriteBarrierFires) { ExpectWriteBarrierFires::dtor(this) }
}

impl ExpectWriteBarrierFires {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, marker: *mut MarkerBase, objects: initializer_list_void_ptr) {
        *(this as *mut IncrementalMarkingScope) = IncrementalMarkingScope::new(marker);
        (*this).marking_worklist_ = MarkingStateBase::marking_worklist(
            MarkerBase::MutatorMarkingStateForTesting(marker) as *mut MarkingStateBase,
        );
        (*this).write_barrier_worklist_ = BasicMarkingState::write_barrier_worklist(
            MarkerBase::MutatorMarkingStateForTesting(marker) as *mut BasicMarkingState,
        );
        (*this).retrace_marked_objects_worklist_ =
            MutatorMarkingState::retrace_marked_objects_worklist(MarkerBase::MutatorMarkingStateForTesting(marker));
        vector_void_ptr::ctor(&raw mut (*this).objects_, objects);
        (*this).headers_ = vector_HeapObjectHeader_ptr::new();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Worklist_TraceDescriptor_512_Local::IsGlobalEmpty(
                    (*this).marking_worklist_,
                )),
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
                            __data_: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            __size_: 57,
                        },
                        58,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"marking_worklist_.IsGlobalEmpty()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Worklist_HeapObjectHeader_ptr_64_Local::IsGlobalEmpty(
                    (*this).write_barrier_worklist_,
                )),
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
                            __data_: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            __size_: 57,
                        },
                        59,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"write_barrier_worklist_.IsGlobalEmpty()".as_ptr(),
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
        for object in rt::values(objects.begin(), objects.end()) {
            vector_HeapObjectHeader_ptr::push_back(
                &raw mut (*this).headers_,
                &mut HeapObjectHeader::internal_FromObject_void_ptr_e86a1(object),
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(
                        *vector_HeapObjectHeader_ptr::back(&raw mut (*this).headers_),
                    )),
                    expected_result: false,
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
                                __data_: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                                __size_: 57,
                            },
                            62,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_12.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"headers_.back()->IsMarked()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_12.live()
                            }),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        {
            let mut item = rt::room!(TraceDescriptor);
            while Worklist_TraceDescriptor_512_Local::Pop((*this).marking_worklist_, &raw mut item) {
                let pos = find_51e2(
                    vector_void_ptr::begin(&raw mut (*this).objects_),
                    vector_void_ptr::end(&raw mut (*this).objects_),
                    &raw const item.base_object_payload,
                );
                let a_2 = vector_void_ptr::end(&raw mut (*this).objects_);
                if !op_eq___wrap_iter_void_ptr_ptr_ref(pos, a_2) {
                    vector_void_ptr::erase(
                        &raw mut (*this).objects_,
                        __Cr___wrap_iter_const_void_ptr_ptr_c9163::new_void_ptr_ptr_0(pos),
                    );
                }
            }
        }
        let mut item = std::ptr::null_mut::<HeapObjectHeader>();
        while Worklist_HeapObjectHeader_ptr_64_Local::Pop((*this).write_barrier_worklist_, &raw mut item) {
            let pos = find___wrap_iter_void_ptr_ptr_u8_ptr(
                vector_void_ptr::begin(&raw mut (*this).objects_),
                vector_void_ptr::end(&raw mut (*this).objects_),
                &HeapObjectHeader::ObjectStart(item),
            );
            let a_4 = vector_void_ptr::end(&raw mut (*this).objects_);
            if !op_eq___wrap_iter_void_ptr_ptr_ref(pos, a_4) {
                vector_void_ptr::erase(
                    &raw mut (*this).objects_,
                    __Cr___wrap_iter_const_void_ptr_ptr_c9163::new_void_ptr_ptr_0(pos),
                );
            }
        }
        let mut item = std::ptr::null_mut::<HeapObjectHeader>();
        while Worklist_HeapObjectHeader_ptr_16_Local::Pop((*this).retrace_marked_objects_worklist_, &raw mut item) {
            let pos = find___wrap_iter_void_ptr_ptr_u8_ptr(
                vector_void_ptr::begin(&raw mut (*this).objects_),
                vector_void_ptr::end(&raw mut (*this).objects_),
                &HeapObjectHeader::ObjectStart(item),
            );
            let a_6 = vector_void_ptr::end(&raw mut (*this).objects_);
            if !op_eq___wrap_iter_void_ptr_ptr_ref(pos, a_6) {
                vector_void_ptr::erase(
                    &raw mut (*this).objects_,
                    __Cr___wrap_iter_const_void_ptr_ptr_c9163::new_void_ptr_ptr_0(pos),
                );
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(vector_void_ptr::empty(&raw const (*this).objects_)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, string);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            __size_: 57,
                        },
                        91,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"objects_.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        for header in rt::values(
            vector_HeapObjectHeader_ptr::begin(&raw mut (*this).headers_).__i_,
            vector_HeapObjectHeader_ptr::end(&raw mut (*this).headers_).__i_,
        ) {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_11, Message);
                        rt::temp!(t_14, string);
                        rt::temp!(t_13, AssertHelper);
                        Message::ctor(t_11.p());
                        let a_12 = t_11.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_13.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                                __size_: 57,
                            },
                            93,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_14.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"header->IsMarked()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_14.live()
                            }),
                        );
                        AssertHelper::op_assign(t_13.live(), a_12);
                    }
                }
            }
            HeapObjectHeader::Unmark_0(header);
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Worklist_TraceDescriptor_512_Local::IsGlobalEmpty(
                    (*this).marking_worklist_,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_18, string);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            __size_: 57,
                        },
                        96,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"marking_worklist_.IsGlobalEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Worklist_HeapObjectHeader_ptr_64_Local::IsGlobalEmpty(
                    (*this).write_barrier_worklist_,
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_22, string);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            __size_: 57,
                        },
                        97,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_22.p(),
                                &raw const gtest_are_.assertion_result,
                                c"write_barrier_worklist_.IsGlobalEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_22.live()
                        }),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        vector_HeapObjectHeader_ptr::dtor(&raw mut (*this).headers_);
        vector_void_ptr::dtor(&raw mut (*this).objects_);
        IncrementalMarkingScope::dtor(this as *mut IncrementalMarkingScope);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpectNoWriteBarrierFires {
    pub base: IncrementalMarkingScope,
    pub marking_worklist_: *mut Worklist_TraceDescriptor_512_Local,
    pub write_barrier_worklist_: *mut Worklist_HeapObjectHeader_ptr_64_Local,
    pub headers_: vector_pair_HeapObjectHeader_ptr_bool,
}

impl rt::Destroy for ExpectNoWriteBarrierFires {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpectNoWriteBarrierFires) { ExpectNoWriteBarrierFires::dtor(this) }
}

impl ExpectNoWriteBarrierFires {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, marker: *mut MarkerBase, objects: initializer_list_void_ptr) {
        *(this as *mut IncrementalMarkingScope) = IncrementalMarkingScope::new(marker);
        (*this).marking_worklist_ = MarkingStateBase::marking_worklist(
            MarkerBase::MutatorMarkingStateForTesting(marker) as *mut MarkingStateBase,
        );
        (*this).write_barrier_worklist_ = BasicMarkingState::write_barrier_worklist(
            MarkerBase::MutatorMarkingStateForTesting(marker) as *mut BasicMarkingState,
        );
        (*this).headers_ = vector_pair_HeapObjectHeader_ptr_bool::new();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Worklist_TraceDescriptor_512_Local::IsGlobalEmpty(
                    (*this).marking_worklist_,
                )),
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
                            __data_: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            __size_: 57,
                        },
                        119,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"marking_worklist_.IsGlobalEmpty()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Worklist_HeapObjectHeader_ptr_64_Local::IsGlobalEmpty(
                    (*this).write_barrier_worklist_,
                )),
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
                            __data_: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            __size_: 57,
                        },
                        120,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"write_barrier_worklist_.IsGlobalEmpty()".as_ptr(),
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
        for object in rt::values(objects.begin(), objects.end()) {
            let mut header = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(object);
            vector_pair_HeapObjectHeader_ptr_bool::emplace_back_HeapObjectHeader_ptr_ref_bool(
                &raw mut (*this).headers_,
                &raw mut header,
                &mut HeapObjectHeader::IsMarked_0(header),
            );
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Worklist_TraceDescriptor_512_Local::IsGlobalEmpty(
                    (*this).marking_worklist_,
                )),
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
                            __data_: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            __size_: 57,
                        },
                        128,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"marking_worklist_.IsGlobalEmpty()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Worklist_HeapObjectHeader_ptr_64_Local::IsGlobalEmpty(
                    (*this).write_barrier_worklist_,
                )),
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
                            __data_: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            __size_: 57,
                        },
                        129,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"write_barrier_worklist_.IsGlobalEmpty()".as_ptr(),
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
        for pair in rt::each(
            vector_pair_HeapObjectHeader_ptr_bool::begin(&raw mut (*this).headers_).__i_,
            vector_pair_HeapObjectHeader_ptr_bool::end(&raw mut (*this).headers_).__i_,
        ) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"pair.second".as_ptr(),
                    c"pair.first->IsMarked()".as_ptr(),
                    &raw const (*pair).second,
                    &HeapObjectHeader::IsMarked_0((*pair).first),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_9, Message);
                        rt::temp!(t_11, AssertHelper);
                        Message::ctor(t_9.p());
                        let a_10 = t_9.live() as *const Message;
                        AssertHelper::ctor(
                            t_11.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            131,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                }
            }
        }
        vector_pair_HeapObjectHeader_ptr_bool::dtor(&raw mut (*this).headers_);
        IncrementalMarkingScope::dtor(this as *mut IncrementalMarkingScope);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub next_: BasicMember_GCed_ccab,
}

impl GCed {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { next_: BasicMember_GCed_ccab::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()) }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, next: *mut Self) { BasicMember_GCed_ccab::ctor(&raw mut (*this).next_, next); }

    #[inline]
    pub unsafe fn Trace(this: *const Self, v: *mut Visitor) {
        Visitor::Trace_GCed_BasicMember_GCed_ccab_ref(v, &raw const (*this).next_);
    }

    #[inline]
    pub unsafe fn IsMarked(this: *const Self) -> bool {
        HeapObjectHeader::IsMarked_0(HeapObjectHeader::internal_FromObject_void_ptr_b0838(this as *const rt::c_void))
    }

    #[inline]
    pub unsafe fn set_next(this: *mut Self, next: *mut Self) {
        BasicMember_GCed_ccab::op_assign(&raw mut (*this).next_, next);
    }

    #[inline]
    pub unsafe fn next_ref(this: *mut Self) -> *mut BasicMember_GCed_ccab { &raw mut (*this).next_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTest {
    pub base: TestWithHeap,
    pub internal_heap_: *mut Heap,
    pub marker_: *mut MarkerBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTest_vtable {
    pub destroy: unsafe fn(*mut WriteBarrierTest),
    pub delete: unsafe fn(*mut WriteBarrierTest),
    pub SetUp: unsafe fn(*mut WriteBarrierTest),
    pub TearDown: unsafe fn(*mut WriteBarrierTest),
    pub TestBody: unsafe fn(*mut WriteBarrierTest),
    pub Setup: unsafe fn(*mut WriteBarrierTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WriteBarrierTest_VTABLE: rt::Const<(rt::VTable<WriteBarrierTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WriteBarrierTest_vtable {
        destroy: WriteBarrierTest::dtor,
        delete: |p0| unsafe {
            WriteBarrierTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WriteBarrierTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeap::ctor(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const WriteBarrierTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).internal_heap_ = Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(this as *const TestWithHeap));
        {
            rt::temp!(t_2, shared_ptr_TestPlatform);
            rt::temp!(t_3, unique_ptr_Marker);
            *t_3.p() = make_unique_Marker_Heap_ref_5f6e(
                (*this).internal_heap_,
                (*{
                    *t_2.p() = TestWithPlatform::GetPlatformHandle(&raw const (*this).base.base);
                    t_2.live()
                })
                .get(),
                IncrementalMarkingScope::kIncrementalConfig,
            );
            let a_1 = t_3.live();
            unique_ptr_MarkerBase::op_assign_Marker_6346(TestWithHeap::GetMarkerRef(this as *mut TestWithHeap), a_1)
        };
        (*this).marker_ = (*TestWithHeap::GetMarkerRef(this as *mut TestWithHeap)).get();
        MarkerBase::StartMarking((*this).marker_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WriteBarrierTest_VTABLE.0.0.slots as *const rt::Table;
        MarkerBase::ClearAllWorklistsForTesting((*this).marker_);
        unique_ptr_MarkerBase::reset(
            TestWithHeap::GetMarkerRef(this as *mut TestWithHeap),
            std::ptr::null_mut::<MarkerBase>(),
        );
        TestWithHeap::dtor(this as *mut TestWithHeap);
    }

    #[inline]
    pub unsafe fn marker(this: *const Self) -> *mut MarkerBase { (*this).marker_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoWriteBarrierTest {
    pub base: TestWithHeap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoWriteBarrierTest_vtable {
    pub destroy: unsafe fn(*mut NoWriteBarrierTest),
    pub delete: unsafe fn(*mut NoWriteBarrierTest),
    pub SetUp: unsafe fn(*mut NoWriteBarrierTest),
    pub TearDown: unsafe fn(*mut NoWriteBarrierTest),
    pub TestBody: unsafe fn(*mut NoWriteBarrierTest),
    pub Setup: unsafe fn(*mut NoWriteBarrierTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NoWriteBarrierTest_VTABLE: rt::Const<(rt::VTable<NoWriteBarrierTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NoWriteBarrierTest_vtable {
            destroy: NoWriteBarrierTest::dtor,
            delete: |p0| unsafe {
                NoWriteBarrierTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl NoWriteBarrierTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeap::ctor(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const NoWriteBarrierTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeap::dtor(this as *mut TestWithHeap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTest_EnableDisableIncrementalMarking_Test {
    pub base: WriteBarrierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTest_EnableDisableIncrementalMarking_Test_vtable {
    pub destroy: unsafe fn(*mut WriteBarrierTest_EnableDisableIncrementalMarking_Test),
    pub delete: unsafe fn(*mut WriteBarrierTest_EnableDisableIncrementalMarking_Test),
    pub SetUp: unsafe fn(*mut WriteBarrierTest_EnableDisableIncrementalMarking_Test),
    pub TearDown: unsafe fn(*mut WriteBarrierTest_EnableDisableIncrementalMarking_Test),
    pub TestBody: unsafe fn(*mut WriteBarrierTest_EnableDisableIncrementalMarking_Test),
    pub Setup: unsafe fn(
        *mut WriteBarrierTest_EnableDisableIncrementalMarking_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WriteBarrierTest_EnableDisableIncrementalMarking_Test_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTest_EnableDisableIncrementalMarking_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WriteBarrierTest_EnableDisableIncrementalMarking_Test_vtable {
        destroy: WriteBarrierTest_EnableDisableIncrementalMarking_Test::dtor,
        delete: |p0| unsafe {
            WriteBarrierTest_EnableDisableIncrementalMarking_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WriteBarrierTest_EnableDisableIncrementalMarking_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WriteBarrierTest_EnableDisableIncrementalMarking_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            let _scope =
                rt::scoped(IncrementalMarkingScope::new(WriteBarrierTest::marker(this as *const WriteBarrierTest)));
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(WriteBarrier::IsEnabled()),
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
                                __data_: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                                __size_: 57,
                            },
                            194,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"WriteBarrier::IsEnabled()".as_ptr(),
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
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WriteBarrierTest::ctor(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            &raw const WriteBarrierTest_EnableDisableIncrementalMarking_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WriteBarrierTest_EnableDisableIncrementalMarking_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WriteBarrierTest_EnableDisableIncrementalMarking_Test_test_info_() {
    *WriteBarrierTest_EnableDisableIncrementalMarking_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_45df);
        string::ctor_0(t_1.p(), c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EnableDisableIncrementalMarking".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    191,
                );
                t_2.live()
            },
            GetTypeId_WriteBarrierTest(),
            SuiteApiResolver_WriteBarrierTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                191,
            ),
            SuiteApiResolver_WriteBarrierTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                191,
            ),
            unique_ptr_45df::release({
                *t_4.p() = __Cr_make_unique_ca4c_712_3ca4c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WriteBarrierTest_EnableDisableIncrementalMarking_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WriteBarrierTest::dtor(this as *mut WriteBarrierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTest_TriggersWhenMarkingIsOn_Test {
    pub base: WriteBarrierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTest_TriggersWhenMarkingIsOn_Test_vtable {
    pub destroy: unsafe fn(*mut WriteBarrierTest_TriggersWhenMarkingIsOn_Test),
    pub delete: unsafe fn(*mut WriteBarrierTest_TriggersWhenMarkingIsOn_Test),
    pub SetUp: unsafe fn(*mut WriteBarrierTest_TriggersWhenMarkingIsOn_Test),
    pub TearDown: unsafe fn(*mut WriteBarrierTest_TriggersWhenMarkingIsOn_Test),
    pub TestBody: unsafe fn(*mut WriteBarrierTest_TriggersWhenMarkingIsOn_Test),
    pub Setup: unsafe fn(*mut WriteBarrierTest_TriggersWhenMarkingIsOn_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WriteBarrierTest_TriggersWhenMarkingIsOn_Test_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTest_TriggersWhenMarkingIsOn_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WriteBarrierTest_TriggersWhenMarkingIsOn_Test_vtable {
        destroy: WriteBarrierTest_TriggersWhenMarkingIsOn_Test::dtor,
        delete: |p0| unsafe {
            WriteBarrierTest_TriggersWhenMarkingIsOn_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WriteBarrierTest_TriggersWhenMarkingIsOn_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WriteBarrierTest_TriggersWhenMarkingIsOn_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let object1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_f2fb0(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        let object2 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_f2fb0(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        {
            let mut scope = rt::room!(ExpectWriteBarrierFires);
            ExpectWriteBarrierFires::ctor(
                &raw mut scope,
                WriteBarrierTest::marker(this as *const WriteBarrierTest),
                initializer_list_void_ptr {
                    __begin_: &[object1 as *mut rt::c_void] as *const [*mut rt::c_void; 1] as *const *mut rt::c_void,
                    __size_: 1,
                },
            );
            let _scope = rt::guard(&raw mut scope);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(GCed::IsMarked(object1)),
                    expected_result: false,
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
                                __data_: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                                __size_: 57,
                            },
                            203,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"object1->IsMarked()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            GCed::set_next(object2, object1);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(GCed::IsMarked(object1)),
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
                                __data_: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                                __size_: 57,
                            },
                            205,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"object1->IsMarked()".as_ptr(),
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
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WriteBarrierTest::ctor(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            &raw const WriteBarrierTest_TriggersWhenMarkingIsOn_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WriteBarrierTest_TriggersWhenMarkingIsOn_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WriteBarrierTest_TriggersWhenMarkingIsOn_Test_test_info_() {
    *WriteBarrierTest_TriggersWhenMarkingIsOn_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d6e0);
        string::ctor_0(t_1.p(), c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TriggersWhenMarkingIsOn".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    198,
                );
                t_2.live()
            },
            GetTypeId_WriteBarrierTest(),
            SuiteApiResolver_WriteBarrierTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                198,
            ),
            SuiteApiResolver_WriteBarrierTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                198,
            ),
            unique_ptr_d6e0::release({
                *t_4.p() = make_unique_f402();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WriteBarrierTest_TriggersWhenMarkingIsOn_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WriteBarrierTest::dtor(this as *mut WriteBarrierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoWriteBarrierTest_BailoutWhenMarkingIsOff_Test {
    pub base: NoWriteBarrierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoWriteBarrierTest_BailoutWhenMarkingIsOff_Test_vtable {
    pub destroy: unsafe fn(*mut NoWriteBarrierTest_BailoutWhenMarkingIsOff_Test),
    pub delete: unsafe fn(*mut NoWriteBarrierTest_BailoutWhenMarkingIsOff_Test),
    pub SetUp: unsafe fn(*mut NoWriteBarrierTest_BailoutWhenMarkingIsOff_Test),
    pub TearDown: unsafe fn(*mut NoWriteBarrierTest_BailoutWhenMarkingIsOff_Test),
    pub TestBody: unsafe fn(*mut NoWriteBarrierTest_BailoutWhenMarkingIsOff_Test),
    pub Setup:
        unsafe fn(*mut NoWriteBarrierTest_BailoutWhenMarkingIsOff_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NoWriteBarrierTest_BailoutWhenMarkingIsOff_Test_VTABLE: rt::Const<(
    rt::VTable<NoWriteBarrierTest_BailoutWhenMarkingIsOff_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NoWriteBarrierTest_BailoutWhenMarkingIsOff_Test_vtable {
        destroy: NoWriteBarrierTest_BailoutWhenMarkingIsOff_Test::dtor,
        delete: |p0| unsafe {
            NoWriteBarrierTest_BailoutWhenMarkingIsOff_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NoWriteBarrierTest_BailoutWhenMarkingIsOff_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NoWriteBarrierTest_BailoutWhenMarkingIsOff_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NoWriteBarrierTest::ctor(this as *mut NoWriteBarrierTest);
        *(this as *mut *const rt::Table) =
            &raw const NoWriteBarrierTest_BailoutWhenMarkingIsOff_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_f2fb0(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        let object2 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_f2fb0(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(GCed::IsMarked(object1)),
                expected_result: false,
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
                            __data_: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            __size_: 57,
                        },
                        212,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"object1->IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        GCed::set_next(object2, object1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(GCed::IsMarked(object1)),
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
                            __data_: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            __size_: 57,
                        },
                        214,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"object1->IsMarked()".as_ptr(),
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
    }
}

pub static NoWriteBarrierTest_BailoutWhenMarkingIsOff_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NoWriteBarrierTest_BailoutWhenMarkingIsOff_Test_test_info_() {
    *NoWriteBarrierTest_BailoutWhenMarkingIsOff_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3079);
        string::ctor_0(t_1.p(), c"NoWriteBarrierTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BailoutWhenMarkingIsOff".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    209,
                );
                t_2.live()
            },
            GetTypeId_NoWriteBarrierTest(),
            SuiteApiResolver_NoWriteBarrierTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                209,
            ),
            SuiteApiResolver_NoWriteBarrierTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                209,
            ),
            unique_ptr_3079::release({
                *t_4.p() = __Cr_make_unique_04f1_712_b04f1();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NoWriteBarrierTest_BailoutWhenMarkingIsOff_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NoWriteBarrierTest::dtor(this as *mut NoWriteBarrierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTest_BailoutIfMarked_Test {
    pub base: WriteBarrierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTest_BailoutIfMarked_Test_vtable {
    pub destroy: unsafe fn(*mut WriteBarrierTest_BailoutIfMarked_Test),
    pub delete: unsafe fn(*mut WriteBarrierTest_BailoutIfMarked_Test),
    pub SetUp: unsafe fn(*mut WriteBarrierTest_BailoutIfMarked_Test),
    pub TearDown: unsafe fn(*mut WriteBarrierTest_BailoutIfMarked_Test),
    pub TestBody: unsafe fn(*mut WriteBarrierTest_BailoutIfMarked_Test),
    pub Setup: unsafe fn(*mut WriteBarrierTest_BailoutIfMarked_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WriteBarrierTest_BailoutIfMarked_Test_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTest_BailoutIfMarked_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WriteBarrierTest_BailoutIfMarked_Test_vtable {
        destroy: WriteBarrierTest_BailoutIfMarked_Test::dtor,
        delete: |p0| unsafe {
            WriteBarrierTest_BailoutIfMarked_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WriteBarrierTest_BailoutIfMarked_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WriteBarrierTest_BailoutIfMarked_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let object1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_f2fb0(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        let object2 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_f2fb0(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::TryMarkAtomic(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(object1 as *mut rt::c_void),
                )),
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
                            __data_: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            __size_: 57,
                        },
                        220,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(object1).TryMarkAtomic()".as_ptr(),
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
            let mut scope = rt::room!(ExpectNoWriteBarrierFires);
            ExpectNoWriteBarrierFires::ctor(
                &raw mut scope,
                WriteBarrierTest::marker(this as *const WriteBarrierTest),
                initializer_list_void_ptr {
                    __begin_: &[object1 as *mut rt::c_void] as *const [*mut rt::c_void; 1] as *const *mut rt::c_void,
                    __size_: 1,
                },
            );
            let _scope = rt::guard(&raw mut scope);
            GCed::set_next(object2, object1);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WriteBarrierTest::ctor(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            &raw const WriteBarrierTest_BailoutIfMarked_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WriteBarrierTest_BailoutIfMarked_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WriteBarrierTest_BailoutIfMarked_Test_test_info_() {
    *WriteBarrierTest_BailoutIfMarked_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6288);
        string::ctor_0(t_1.p(), c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BailoutIfMarked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    217,
                );
                t_2.live()
            },
            GetTypeId_WriteBarrierTest(),
            SuiteApiResolver_WriteBarrierTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                217,
            ),
            SuiteApiResolver_WriteBarrierTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                217,
            ),
            unique_ptr_6288::release({
                *t_4.p() = make_unique_4891();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WriteBarrierTest_BailoutIfMarked_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WriteBarrierTest::dtor(this as *mut WriteBarrierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTest_MemberInitializingStoreNoBarrier_Test {
    pub base: WriteBarrierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTest_MemberInitializingStoreNoBarrier_Test_vtable {
    pub destroy: unsafe fn(*mut WriteBarrierTest_MemberInitializingStoreNoBarrier_Test),
    pub delete: unsafe fn(*mut WriteBarrierTest_MemberInitializingStoreNoBarrier_Test),
    pub SetUp: unsafe fn(*mut WriteBarrierTest_MemberInitializingStoreNoBarrier_Test),
    pub TearDown: unsafe fn(*mut WriteBarrierTest_MemberInitializingStoreNoBarrier_Test),
    pub TestBody: unsafe fn(*mut WriteBarrierTest_MemberInitializingStoreNoBarrier_Test),
    pub Setup: unsafe fn(
        *mut WriteBarrierTest_MemberInitializingStoreNoBarrier_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WriteBarrierTest_MemberInitializingStoreNoBarrier_Test_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTest_MemberInitializingStoreNoBarrier_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WriteBarrierTest_MemberInitializingStoreNoBarrier_Test_vtable {
        destroy: WriteBarrierTest_MemberInitializingStoreNoBarrier_Test::dtor,
        delete: |p0| unsafe {
            WriteBarrierTest_MemberInitializingStoreNoBarrier_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WriteBarrierTest_MemberInitializingStoreNoBarrier_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WriteBarrierTest_MemberInitializingStoreNoBarrier_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut object1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_f2fb0(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        {
            let mut scope = rt::room!(ExpectNoWriteBarrierFires);
            ExpectNoWriteBarrierFires::ctor(
                &raw mut scope,
                WriteBarrierTest::marker(this as *const WriteBarrierTest),
                initializer_list_void_ptr {
                    __begin_: &[object1 as *mut rt::c_void] as *const [*mut rt::c_void; 1] as *const *mut rt::c_void,
                    __size_: 1,
                },
            );
            let _scope = rt::guard(&raw mut scope);
            let object2 = MakeGarbageCollected_GCed_GCed_ptr_ref(
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
                &raw mut object1,
            );
            let object2_header: *mut HeapObjectHeader =
                HeapObjectHeader::internal_FromObject_void_ptr_e86a1(object2 as *mut rt::c_void);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(object2_header)),
                    expected_result: false,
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
                                __data_: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                                __size_: 57,
                            },
                            233,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"object2_header.IsMarked()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WriteBarrierTest::ctor(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            &raw const WriteBarrierTest_MemberInitializingStoreNoBarrier_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WriteBarrierTest_MemberInitializingStoreNoBarrier_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WriteBarrierTest_MemberInitializingStoreNoBarrier_Test_test_info_() {
    *WriteBarrierTest_MemberInitializingStoreNoBarrier_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_7161_a7161);
        string::ctor_0(t_1.p(), c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MemberInitializingStoreNoBarrier".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    227,
                );
                t_2.live()
            },
            GetTypeId_WriteBarrierTest(),
            SuiteApiResolver_WriteBarrierTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                227,
            ),
            SuiteApiResolver_WriteBarrierTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                227,
            ),
            __Cr_unique_ptr_7161_a7161::release({
                *t_4.p() = __Cr_make_unique_0604_712_f0604();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WriteBarrierTest_MemberInitializingStoreNoBarrier_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WriteBarrierTest::dtor(this as *mut WriteBarrierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTest_MemberReferenceAssignMember_Test {
    pub base: WriteBarrierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTest_MemberReferenceAssignMember_Test_vtable {
    pub destroy: unsafe fn(*mut WriteBarrierTest_MemberReferenceAssignMember_Test),
    pub delete: unsafe fn(*mut WriteBarrierTest_MemberReferenceAssignMember_Test),
    pub SetUp: unsafe fn(*mut WriteBarrierTest_MemberReferenceAssignMember_Test),
    pub TearDown: unsafe fn(*mut WriteBarrierTest_MemberReferenceAssignMember_Test),
    pub TestBody: unsafe fn(*mut WriteBarrierTest_MemberReferenceAssignMember_Test),
    pub Setup:
        unsafe fn(*mut WriteBarrierTest_MemberReferenceAssignMember_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WriteBarrierTest_MemberReferenceAssignMember_Test_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTest_MemberReferenceAssignMember_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WriteBarrierTest_MemberReferenceAssignMember_Test_vtable {
        destroy: WriteBarrierTest_MemberReferenceAssignMember_Test::dtor,
        delete: |p0| unsafe {
            WriteBarrierTest_MemberReferenceAssignMember_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WriteBarrierTest_MemberReferenceAssignMember_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WriteBarrierTest_MemberReferenceAssignMember_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let obj = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_f2fb0(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base,
        ));
        let ref_obj = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_f2fb0(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        let m2: *mut BasicMember_GCed_ccab = GCed::next_ref(ref_obj);
        let mut m3 = rt::room!(BasicMember_GCed_ccab);
        BasicMember_GCed_ccab::ctor(&raw mut m3, obj);
        {
            let mut scope = rt::room!(ExpectWriteBarrierFires);
            ExpectWriteBarrierFires::ctor(
                &raw mut scope,
                WriteBarrierTest::marker(this as *const WriteBarrierTest),
                initializer_list_void_ptr {
                    __begin_: &[obj as *mut rt::c_void] as *const [*mut rt::c_void; 1] as *const *mut rt::c_void,
                    __size_: 1,
                },
            );
            let _scope = rt::guard(&raw mut scope);
            BasicMember_GCed_ccab::op_assign_BasicMember_GCed_ccab_ref(m2, &raw const m3);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WriteBarrierTest::ctor(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            &raw const WriteBarrierTest_MemberReferenceAssignMember_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WriteBarrierTest_MemberReferenceAssignMember_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WriteBarrierTest_MemberReferenceAssignMember_Test_test_info_() {
    *WriteBarrierTest_MemberReferenceAssignMember_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_570a);
        string::ctor_0(t_1.p(), c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MemberReferenceAssignMember".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    237,
                );
                t_2.live()
            },
            GetTypeId_WriteBarrierTest(),
            SuiteApiResolver_WriteBarrierTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                237,
            ),
            SuiteApiResolver_WriteBarrierTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                237,
            ),
            unique_ptr_570a::release({
                *t_4.p() = __Cr_make_unique_aefd_712_2aefd();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WriteBarrierTest_MemberReferenceAssignMember_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WriteBarrierTest::dtor(this as *mut WriteBarrierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTest_MemberSetSentinelValueNoBarrier_Test {
    pub base: WriteBarrierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTest_MemberSetSentinelValueNoBarrier_Test_vtable {
    pub destroy: unsafe fn(*mut WriteBarrierTest_MemberSetSentinelValueNoBarrier_Test),
    pub delete: unsafe fn(*mut WriteBarrierTest_MemberSetSentinelValueNoBarrier_Test),
    pub SetUp: unsafe fn(*mut WriteBarrierTest_MemberSetSentinelValueNoBarrier_Test),
    pub TearDown: unsafe fn(*mut WriteBarrierTest_MemberSetSentinelValueNoBarrier_Test),
    pub TestBody: unsafe fn(*mut WriteBarrierTest_MemberSetSentinelValueNoBarrier_Test),
    pub Setup: unsafe fn(
        *mut WriteBarrierTest_MemberSetSentinelValueNoBarrier_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WriteBarrierTest_MemberSetSentinelValueNoBarrier_Test_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTest_MemberSetSentinelValueNoBarrier_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WriteBarrierTest_MemberSetSentinelValueNoBarrier_Test_vtable {
        destroy: WriteBarrierTest_MemberSetSentinelValueNoBarrier_Test::dtor,
        delete: |p0| unsafe {
            WriteBarrierTest_MemberSetSentinelValueNoBarrier_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WriteBarrierTest_MemberSetSentinelValueNoBarrier_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WriteBarrierTest_MemberSetSentinelValueNoBarrier_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let obj = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_f2fb0(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base,
        ));
        let m: *mut BasicMember_GCed_ccab = GCed::next_ref(obj);
        {
            let mut scope = rt::room!(ExpectNoWriteBarrierFires);
            ExpectNoWriteBarrierFires::ctor(
                &raw mut scope,
                WriteBarrierTest::marker(this as *const WriteBarrierTest),
                initializer_list_void_ptr::new(),
            );
            let _scope = rt::guard(&raw mut scope);
            BasicMember_GCed_ccab::op_assign_SentinelPointer(m, kSentinelPointer);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WriteBarrierTest::ctor(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            &raw const WriteBarrierTest_MemberSetSentinelValueNoBarrier_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WriteBarrierTest_MemberSetSentinelValueNoBarrier_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WriteBarrierTest_MemberSetSentinelValueNoBarrier_Test_test_info_() {
    *WriteBarrierTest_MemberSetSentinelValueNoBarrier_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a2bb);
        string::ctor_0(t_1.p(), c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MemberSetSentinelValueNoBarrier".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    248,
                );
                t_2.live()
            },
            GetTypeId_WriteBarrierTest(),
            SuiteApiResolver_WriteBarrierTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                248,
            ),
            SuiteApiResolver_WriteBarrierTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                248,
            ),
            unique_ptr_a2bb::release({
                *t_4.p() = make_unique_78ec();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WriteBarrierTest_MemberSetSentinelValueNoBarrier_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WriteBarrierTest::dtor(this as *mut WriteBarrierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTest_MemberCopySentinelValueNoBarrier_Test {
    pub base: WriteBarrierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTest_MemberCopySentinelValueNoBarrier_Test_vtable {
    pub destroy: unsafe fn(*mut WriteBarrierTest_MemberCopySentinelValueNoBarrier_Test),
    pub delete: unsafe fn(*mut WriteBarrierTest_MemberCopySentinelValueNoBarrier_Test),
    pub SetUp: unsafe fn(*mut WriteBarrierTest_MemberCopySentinelValueNoBarrier_Test),
    pub TearDown: unsafe fn(*mut WriteBarrierTest_MemberCopySentinelValueNoBarrier_Test),
    pub TestBody: unsafe fn(*mut WriteBarrierTest_MemberCopySentinelValueNoBarrier_Test),
    pub Setup: unsafe fn(
        *mut WriteBarrierTest_MemberCopySentinelValueNoBarrier_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WriteBarrierTest_MemberCopySentinelValueNoBarrier_Test_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTest_MemberCopySentinelValueNoBarrier_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WriteBarrierTest_MemberCopySentinelValueNoBarrier_Test_vtable {
        destroy: WriteBarrierTest_MemberCopySentinelValueNoBarrier_Test::dtor,
        delete: |p0| unsafe {
            WriteBarrierTest_MemberCopySentinelValueNoBarrier_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WriteBarrierTest_MemberCopySentinelValueNoBarrier_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WriteBarrierTest_MemberCopySentinelValueNoBarrier_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let obj1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_f2fb0(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base,
        ));
        let m1: *mut BasicMember_GCed_ccab = GCed::next_ref(obj1);
        BasicMember_GCed_ccab::op_assign_SentinelPointer(m1, kSentinelPointer);
        {
            let mut scope = rt::room!(ExpectNoWriteBarrierFires);
            ExpectNoWriteBarrierFires::ctor(
                &raw mut scope,
                WriteBarrierTest::marker(this as *const WriteBarrierTest),
                initializer_list_void_ptr::new(),
            );
            let _scope = rt::guard(&raw mut scope);
            let obj2 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_f2fb0(
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            );
            BasicMember_GCed_ccab::op_assign_BasicMember_GCed_ccab_ref(GCed::next_ref(obj2), m1);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WriteBarrierTest::ctor(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            &raw const WriteBarrierTest_MemberCopySentinelValueNoBarrier_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WriteBarrierTest_MemberCopySentinelValueNoBarrier_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WriteBarrierTest_MemberCopySentinelValueNoBarrier_Test_test_info_() {
    *WriteBarrierTest_MemberCopySentinelValueNoBarrier_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6e96);
        string::ctor_0(t_1.p(), c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MemberCopySentinelValueNoBarrier".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    257,
                );
                t_2.live()
            },
            GetTypeId_WriteBarrierTest(),
            SuiteApiResolver_WriteBarrierTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                257,
            ),
            SuiteApiResolver_WriteBarrierTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                257,
            ),
            unique_ptr_6e96::release({
                *t_4.p() = __Cr_make_unique_6e84_712_06e84();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WriteBarrierTest_MemberCopySentinelValueNoBarrier_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WriteBarrierTest::dtor(this as *mut WriteBarrierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mixin_vtable {
    pub Trace: unsafe fn(*const Mixin, *mut Visitor),
    pub Bar: unsafe fn(*mut Mixin),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mixin {
    pub base: GarbageCollectedMixin,
    pub next_: BasicMember_GCed_ccab,
}

pub static Mixin_VTABLE: rt::Const<(rt::VTable<Mixin_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Mixin_vtable { Trace: Mixin::Trace, Bar: Mixin::Bar },
},));

impl Mixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GarbageCollectedMixin::new(), next_: BasicMember_GCed_ccab::new() };
        this.base.vptr = &raw const Mixin_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_GCed_BasicMember_GCed_ccab_ref(visitor, &raw const (*this).next_);
    }

    #[inline]
    pub unsafe fn Bar(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassWithVirtual_vtable {
    pub Foo: unsafe fn(*mut ClassWithVirtual),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassWithVirtual {
    pub vptr: *const rt::Table,
}

pub static ClassWithVirtual_VTABLE: rt::Const<(rt::VTable<ClassWithVirtual_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ClassWithVirtual_vtable { Foo: ClassWithVirtual::Foo },
},));

impl ClassWithVirtual {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const ClassWithVirtual_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn Foo(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Child_vtable {
    pub Foo: unsafe fn(*mut Child),
    pub Trace: unsafe fn(*const Child, *mut Visitor),
    pub Bar: unsafe fn(*mut Child),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Child {
    pub base_ClassWithVirtual: ClassWithVirtual,
    pub base_Mixin: Mixin,
}

pub static Child_VTABLE: rt::Const<(rt::VTable<Child_vtable>, rt::VTable<Mixin_vtable>)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Child_vtable { Foo: Child::Foo, Trace: Child::Trace, Bar: Child::Bar },
    },
    rt::VTable {
        offset_to_top: -8,
        type_info: std::ptr::null(),
        slots: Mixin_vtable {
            Trace: |p0, p1| unsafe { Child::Trace((p0 as *const u8).sub(8) as *const Child, p1) },
            Bar: |p0| unsafe { Child::Bar((p0 as *mut u8).sub(8) as *mut Child) },
        },
    },
));

impl Child {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base_ClassWithVirtual: ClassWithVirtual::new(), base_Mixin: Mixin::new() };
        this.base_ClassWithVirtual.vptr = &raw const Child_VTABLE.0.0.slots as *const rt::Table;
        this.base_Mixin.base.vptr = &raw const Child_VTABLE.0.1.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Mixin::Trace(&raw const (*this).base_Mixin, visitor);
    }

    #[inline]
    pub unsafe fn Foo(this: *mut Self) {}

    #[inline]
    pub unsafe fn Bar(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParentWithMixinPointer_vtable {
    pub Trace: unsafe fn(*const ParentWithMixinPointer, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParentWithMixinPointer {
    pub vptr: *const rt::Table,
    pub mixin_: BasicMember_Mixin_67a9,
}

pub static ParentWithMixinPointer_VTABLE: rt::Const<(rt::VTable<ParentWithMixinPointer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ParentWithMixinPointer_vtable { Trace: ParentWithMixinPointer::Trace },
    },));

impl ParentWithMixinPointer {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: &raw const ParentWithMixinPointer_VTABLE.0.0.slots as *const rt::Table,
            mixin_: BasicMember_Mixin_67a9::new(),
        }
    }

    #[inline]
    pub unsafe fn set_mixin(this: *mut Self, mixin: *mut Mixin) {
        BasicMember_Mixin_67a9::op_assign(&raw mut (*this).mixin_, mixin);
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_Mixin_BasicMember_Mixin_67a9_ref(visitor, &raw const (*this).mixin_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTest_WriteBarrierOnUnmarkedMixinApplication_Test {
    pub base: WriteBarrierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTest_WriteBarrierOnUnmarkedMixinApplication_Test_vtable {
    pub destroy: unsafe fn(*mut WriteBarrierTest_WriteBarrierOnUnmarkedMixinApplication_Test),
    pub delete: unsafe fn(*mut WriteBarrierTest_WriteBarrierOnUnmarkedMixinApplication_Test),
    pub SetUp: unsafe fn(*mut WriteBarrierTest_WriteBarrierOnUnmarkedMixinApplication_Test),
    pub TearDown: unsafe fn(*mut WriteBarrierTest_WriteBarrierOnUnmarkedMixinApplication_Test),
    pub TestBody: unsafe fn(*mut WriteBarrierTest_WriteBarrierOnUnmarkedMixinApplication_Test),
    pub Setup: unsafe fn(
        *mut WriteBarrierTest_WriteBarrierOnUnmarkedMixinApplication_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WriteBarrierTest_WriteBarrierOnUnmarkedMixinApplication_Test_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTest_WriteBarrierOnUnmarkedMixinApplication_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WriteBarrierTest_WriteBarrierOnUnmarkedMixinApplication_Test_vtable {
        destroy: WriteBarrierTest_WriteBarrierOnUnmarkedMixinApplication_Test::dtor,
        delete: |p0| unsafe {
            WriteBarrierTest_WriteBarrierOnUnmarkedMixinApplication_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WriteBarrierTest_WriteBarrierOnUnmarkedMixinApplication_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WriteBarrierTest_WriteBarrierOnUnmarkedMixinApplication_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let parent = MakeGarbageCollected_ParentWithMixinPointer(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base,
        ));
        let child = cppgc_MakeGarbageCollected_Child_AllocationHandle_ref_336_0058c(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base,
        ));
        let mixin: *mut Mixin =
            if child.is_null() { std::ptr::null_mut::<Mixin>() } else { &raw mut (*child).base_Mixin };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_void_ptr_void_ptr(
                &raw mut gtest_ar,
                c"static_cast<void*>(child)".as_ptr(),
                c"static_cast<void*>(mixin)".as_ptr(),
                &(child as *mut rt::c_void),
                &(mixin as *mut rt::c_void),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                        321,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut scope = rt::room!(ExpectWriteBarrierFires);
            ExpectWriteBarrierFires::ctor(
                &raw mut scope,
                WriteBarrierTest::marker(this as *const WriteBarrierTest),
                initializer_list_void_ptr {
                    __begin_: &[child as *mut rt::c_void] as *const [*mut rt::c_void; 1] as *const *mut rt::c_void,
                    __size_: 1,
                },
            );
            let _scope = rt::guard(&raw mut scope);
            ParentWithMixinPointer::set_mixin(parent, mixin);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WriteBarrierTest::ctor(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            &raw const WriteBarrierTest_WriteBarrierOnUnmarkedMixinApplication_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WriteBarrierTest_WriteBarrierOnUnmarkedMixinApplication_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WriteBarrierTest_WriteBarrierOnUnmarkedMixinApplication_Test_test_info_() {
    *WriteBarrierTest_WriteBarrierOnUnmarkedMixinApplication_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7549);
        string::ctor_0(t_1.p(), c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WriteBarrierOnUnmarkedMixinApplication".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    316,
                );
                t_2.live()
            },
            GetTypeId_WriteBarrierTest(),
            SuiteApiResolver_WriteBarrierTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                316,
            ),
            SuiteApiResolver_WriteBarrierTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                316,
            ),
            unique_ptr_7549::release({
                *t_4.p() = make_unique_052b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WriteBarrierTest_WriteBarrierOnUnmarkedMixinApplication_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WriteBarrierTest::dtor(this as *mut WriteBarrierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTest_NoWriteBarrierOnMarkedMixinApplication_Test {
    pub base: WriteBarrierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTest_NoWriteBarrierOnMarkedMixinApplication_Test_vtable {
    pub destroy: unsafe fn(*mut WriteBarrierTest_NoWriteBarrierOnMarkedMixinApplication_Test),
    pub delete: unsafe fn(*mut WriteBarrierTest_NoWriteBarrierOnMarkedMixinApplication_Test),
    pub SetUp: unsafe fn(*mut WriteBarrierTest_NoWriteBarrierOnMarkedMixinApplication_Test),
    pub TearDown: unsafe fn(*mut WriteBarrierTest_NoWriteBarrierOnMarkedMixinApplication_Test),
    pub TestBody: unsafe fn(*mut WriteBarrierTest_NoWriteBarrierOnMarkedMixinApplication_Test),
    pub Setup: unsafe fn(
        *mut WriteBarrierTest_NoWriteBarrierOnMarkedMixinApplication_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WriteBarrierTest_NoWriteBarrierOnMarkedMixinApplication_Test_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTest_NoWriteBarrierOnMarkedMixinApplication_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WriteBarrierTest_NoWriteBarrierOnMarkedMixinApplication_Test_vtable {
        destroy: WriteBarrierTest_NoWriteBarrierOnMarkedMixinApplication_Test::dtor,
        delete: |p0| unsafe {
            WriteBarrierTest_NoWriteBarrierOnMarkedMixinApplication_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WriteBarrierTest_NoWriteBarrierOnMarkedMixinApplication_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WriteBarrierTest_NoWriteBarrierOnMarkedMixinApplication_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let parent = MakeGarbageCollected_ParentWithMixinPointer(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base,
        ));
        let child = cppgc_MakeGarbageCollected_Child_AllocationHandle_ref_336_0058c(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base,
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::TryMarkAtomic(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(child as *mut rt::c_void),
                )),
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
                            __data_: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            __size_: 57,
                        },
                        332,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(child).TryMarkAtomic()".as_ptr(),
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
        let mixin: *mut Mixin =
            if child.is_null() { std::ptr::null_mut::<Mixin>() } else { &raw mut (*child).base_Mixin };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_void_ptr_void_ptr(
                &raw mut gtest_ar,
                c"static_cast<void*>(child)".as_ptr(),
                c"static_cast<void*>(mixin)".as_ptr(),
                &(child as *mut rt::c_void),
                &(mixin as *mut rt::c_void),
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
                        c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                        334,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut scope = rt::room!(ExpectNoWriteBarrierFires);
            ExpectNoWriteBarrierFires::ctor(
                &raw mut scope,
                WriteBarrierTest::marker(this as *const WriteBarrierTest),
                initializer_list_void_ptr {
                    __begin_: &[child as *mut rt::c_void] as *const [*mut rt::c_void; 1] as *const *mut rt::c_void,
                    __size_: 1,
                },
            );
            let _scope = rt::guard(&raw mut scope);
            ParentWithMixinPointer::set_mixin(parent, mixin);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WriteBarrierTest::ctor(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            &raw const WriteBarrierTest_NoWriteBarrierOnMarkedMixinApplication_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WriteBarrierTest_NoWriteBarrierOnMarkedMixinApplication_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WriteBarrierTest_NoWriteBarrierOnMarkedMixinApplication_Test_test_info_() {
    *WriteBarrierTest_NoWriteBarrierOnMarkedMixinApplication_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2584);
        string::ctor_0(t_1.p(), c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NoWriteBarrierOnMarkedMixinApplication".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    328,
                );
                t_2.live()
            },
            GetTypeId_WriteBarrierTest(),
            SuiteApiResolver_WriteBarrierTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                328,
            ),
            SuiteApiResolver_WriteBarrierTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                328,
            ),
            unique_ptr_2584::release({
                *t_4.p() = make_unique_49ec();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WriteBarrierTest_NoWriteBarrierOnMarkedMixinApplication_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WriteBarrierTest::dtor(this as *mut WriteBarrierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoWriteBarrierTest_WriteBarrierBailoutWhenMarkingIsOff_Test {
    pub base: NoWriteBarrierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoWriteBarrierTest_WriteBarrierBailoutWhenMarkingIsOff_Test_vtable {
    pub destroy: unsafe fn(*mut NoWriteBarrierTest_WriteBarrierBailoutWhenMarkingIsOff_Test),
    pub delete: unsafe fn(*mut NoWriteBarrierTest_WriteBarrierBailoutWhenMarkingIsOff_Test),
    pub SetUp: unsafe fn(*mut NoWriteBarrierTest_WriteBarrierBailoutWhenMarkingIsOff_Test),
    pub TearDown: unsafe fn(*mut NoWriteBarrierTest_WriteBarrierBailoutWhenMarkingIsOff_Test),
    pub TestBody: unsafe fn(*mut NoWriteBarrierTest_WriteBarrierBailoutWhenMarkingIsOff_Test),
    pub Setup: unsafe fn(
        *mut NoWriteBarrierTest_WriteBarrierBailoutWhenMarkingIsOff_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NoWriteBarrierTest_WriteBarrierBailoutWhenMarkingIsOff_Test_VTABLE: rt::Const<(
    rt::VTable<NoWriteBarrierTest_WriteBarrierBailoutWhenMarkingIsOff_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NoWriteBarrierTest_WriteBarrierBailoutWhenMarkingIsOff_Test_vtable {
        destroy: NoWriteBarrierTest_WriteBarrierBailoutWhenMarkingIsOff_Test::dtor,
        delete: |p0| unsafe {
            NoWriteBarrierTest_WriteBarrierBailoutWhenMarkingIsOff_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NoWriteBarrierTest_WriteBarrierBailoutWhenMarkingIsOff_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NoWriteBarrierTest_WriteBarrierBailoutWhenMarkingIsOff_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NoWriteBarrierTest::ctor(this as *mut NoWriteBarrierTest);
        *(this as *mut *const rt::Table) =
            &raw const NoWriteBarrierTest_WriteBarrierBailoutWhenMarkingIsOff_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut object1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_f2fb0(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        let object2 = MakeGarbageCollected_GCed_GCed_ptr_ref(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            &raw mut object1,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(GCed::IsMarked(object1)),
                expected_result: false,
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
                            __data_: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            __size_: 57,
                        },
                        353,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"object1->IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut params = WriteBarrier_Params::new();
        let expected: WriteBarrier_Type = if HeapBase::generational_gc_supported(Heap::internal_From_Heap_ptr_ec67b(
            TestWithHeap::GetHeap(&raw const (*this).base.base),
        ) as *const HeapBase)
        {
            write_barrier_type::kGenerational
        } else {
            write_barrier_type::kNone
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_Type_Type_i8_ptr_i8_ptr_Type_ref_Type_ref_1415_af291(&raw mut gtest_ar, c"expected".as_ptr(), c"HeapConsistency::GetWriteBarrierType( object2->next_ref().GetSlotForTesting(), object2->next_ref().Get(), params)".as_ptr(), &raw const expected, &HeapConsistency::GetWriteBarrierType_void_ptr(BasicMember_GCed_ccab::GetSlotForTesting(GCed::next_ref(object2)) as *const rt::c_void, BasicMember_GCed_ccab::Get(GCed::next_ref(object2)) as *const rt::c_void, &raw mut params));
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
                        c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                        361,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(GCed::IsMarked(object1)),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            __size_: 57,
                        },
                        362,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"object1->IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }
}

pub static NoWriteBarrierTest_WriteBarrierBailoutWhenMarkingIsOff_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_NoWriteBarrierTest_WriteBarrierBailoutWhenMarkingIsOff_Test_test_info_() {
    *NoWriteBarrierTest_WriteBarrierBailoutWhenMarkingIsOff_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5b34);
        string::ctor_0(t_1.p(), c"NoWriteBarrierTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WriteBarrierBailoutWhenMarkingIsOff".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    349,
                );
                t_2.live()
            },
            GetTypeId_NoWriteBarrierTest(),
            SuiteApiResolver_NoWriteBarrierTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                349,
            ),
            SuiteApiResolver_NoWriteBarrierTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                349,
            ),
            unique_ptr_5b34::release({
                *t_4.p() = make_unique_1f2a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NoWriteBarrierTest_WriteBarrierBailoutWhenMarkingIsOff_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NoWriteBarrierTest::dtor(this as *mut NoWriteBarrierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTest_DijkstraWriteBarrierTriggersWhenMarkingIsOn_Test {
    pub base: WriteBarrierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTest_DijkstraWriteBarrierTriggersWhenMarkingIsOn_Test_vtable {
    pub destroy: unsafe fn(*mut WriteBarrierTest_DijkstraWriteBarrierTriggersWhenMarkingIsOn_Test),
    pub delete: unsafe fn(*mut WriteBarrierTest_DijkstraWriteBarrierTriggersWhenMarkingIsOn_Test),
    pub SetUp: unsafe fn(*mut WriteBarrierTest_DijkstraWriteBarrierTriggersWhenMarkingIsOn_Test),
    pub TearDown: unsafe fn(*mut WriteBarrierTest_DijkstraWriteBarrierTriggersWhenMarkingIsOn_Test),
    pub TestBody: unsafe fn(*mut WriteBarrierTest_DijkstraWriteBarrierTriggersWhenMarkingIsOn_Test),
    pub Setup: unsafe fn(
        *mut WriteBarrierTest_DijkstraWriteBarrierTriggersWhenMarkingIsOn_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WriteBarrierTest_DijkstraWriteBarrierTriggersWhenMarkingIsOn_Test_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTest_DijkstraWriteBarrierTriggersWhenMarkingIsOn_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WriteBarrierTest_DijkstraWriteBarrierTriggersWhenMarkingIsOn_Test_vtable {
        destroy: WriteBarrierTest_DijkstraWriteBarrierTriggersWhenMarkingIsOn_Test::dtor,
        delete: |p0| unsafe {
            WriteBarrierTest_DijkstraWriteBarrierTriggersWhenMarkingIsOn_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WriteBarrierTest_DijkstraWriteBarrierTriggersWhenMarkingIsOn_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WriteBarrierTest_DijkstraWriteBarrierTriggersWhenMarkingIsOn_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut object1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_f2fb0(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        let object2 = MakeGarbageCollected_GCed_GCed_ptr_ref(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            &raw mut object1,
        );
        {
            let mut scope = rt::room!(ExpectWriteBarrierFires);
            ExpectWriteBarrierFires::ctor(
                &raw mut scope,
                WriteBarrierTest::marker(this as *const WriteBarrierTest),
                initializer_list_void_ptr {
                    __begin_: &[object1 as *mut rt::c_void] as *const [*mut rt::c_void; 1] as *const *mut rt::c_void,
                    __size_: 1,
                },
            );
            let _scope = rt::guard(&raw mut scope);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(GCed::IsMarked(object1)),
                    expected_result: false,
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
                                __data_: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                                __size_: 57,
                            },
                            371,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"object1->IsMarked()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            let mut params = WriteBarrier_Params::new();
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_Type_Type_i8_ptr_i8_ptr_Type_ref_Type_ref_1415_af291(&raw mut gtest_ar, c"WriteBarrierType::kMarking".as_ptr(), c"HeapConsistency::GetWriteBarrierType( object2->next_ref().GetSlotForTesting(), object2->next_ref().Get(), params)".as_ptr(), &write_barrier_type::kMarking, &HeapConsistency::GetWriteBarrierType_void_ptr(BasicMember_GCed_ccab::GetSlotForTesting(GCed::next_ref(object2)) as *const rt::c_void, BasicMember_GCed_ccab::Get(GCed::next_ref(object2)) as *const rt::c_void, &raw mut params));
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
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            376,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
            HeapConsistency::DijkstraWriteBarrier(
                &raw const params,
                BasicMember_GCed_ccab::Get(GCed::next_ref(object2)) as *const rt::c_void,
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(GCed::IsMarked(object1)),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_11, string);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_10.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                                __size_: 57,
                            },
                            378,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_11.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"object1->IsMarked()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_11.live()
                            }),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WriteBarrierTest::ctor(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            &raw const WriteBarrierTest_DijkstraWriteBarrierTriggersWhenMarkingIsOn_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WriteBarrierTest_DijkstraWriteBarrierTriggersWhenMarkingIsOn_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WriteBarrierTest_DijkstraWriteBarrierTriggersWhenMarkingIsOn_Test_test_info_() {
    *WriteBarrierTest_DijkstraWriteBarrierTriggersWhenMarkingIsOn_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2f2d);
        string::ctor_0(t_1.p(), c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DijkstraWriteBarrierTriggersWhenMarkingIsOn".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    366,
                );
                t_2.live()
            },
            GetTypeId_WriteBarrierTest(),
            SuiteApiResolver_WriteBarrierTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                366,
            ),
            SuiteApiResolver_WriteBarrierTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                366,
            ),
            unique_ptr_2f2d::release({
                *t_4.p() = make_unique_b0ec();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WriteBarrierTest_DijkstraWriteBarrierTriggersWhenMarkingIsOn_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WriteBarrierTest::dtor(this as *mut WriteBarrierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTest_DijkstraWriteBarrierBailoutIfMarked_Test {
    pub base: WriteBarrierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTest_DijkstraWriteBarrierBailoutIfMarked_Test_vtable {
    pub destroy: unsafe fn(*mut WriteBarrierTest_DijkstraWriteBarrierBailoutIfMarked_Test),
    pub delete: unsafe fn(*mut WriteBarrierTest_DijkstraWriteBarrierBailoutIfMarked_Test),
    pub SetUp: unsafe fn(*mut WriteBarrierTest_DijkstraWriteBarrierBailoutIfMarked_Test),
    pub TearDown: unsafe fn(*mut WriteBarrierTest_DijkstraWriteBarrierBailoutIfMarked_Test),
    pub TestBody: unsafe fn(*mut WriteBarrierTest_DijkstraWriteBarrierBailoutIfMarked_Test),
    pub Setup: unsafe fn(
        *mut WriteBarrierTest_DijkstraWriteBarrierBailoutIfMarked_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WriteBarrierTest_DijkstraWriteBarrierBailoutIfMarked_Test_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTest_DijkstraWriteBarrierBailoutIfMarked_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WriteBarrierTest_DijkstraWriteBarrierBailoutIfMarked_Test_vtable {
        destroy: WriteBarrierTest_DijkstraWriteBarrierBailoutIfMarked_Test::dtor,
        delete: |p0| unsafe {
            WriteBarrierTest_DijkstraWriteBarrierBailoutIfMarked_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WriteBarrierTest_DijkstraWriteBarrierBailoutIfMarked_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WriteBarrierTest_DijkstraWriteBarrierBailoutIfMarked_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut object1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_f2fb0(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        let object2 = MakeGarbageCollected_GCed_GCed_ptr_ref(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            &raw mut object1,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::TryMarkAtomic(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(object1 as *mut rt::c_void),
                )),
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
                            __data_: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            __size_: 57,
                        },
                        385,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(object1).TryMarkAtomic()".as_ptr(),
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
            let mut scope = rt::room!(ExpectNoWriteBarrierFires);
            ExpectNoWriteBarrierFires::ctor(
                &raw mut scope,
                WriteBarrierTest::marker(this as *const WriteBarrierTest),
                initializer_list_void_ptr {
                    __begin_: &[object1 as *mut rt::c_void] as *const [*mut rt::c_void; 1] as *const *mut rt::c_void,
                    __size_: 1,
                },
            );
            let _scope = rt::guard(&raw mut scope);
            let mut params = WriteBarrier_Params::new();
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_Type_Type_i8_ptr_i8_ptr_Type_ref_Type_ref_1415_af291(&raw mut gtest_ar, c"WriteBarrierType::kMarking".as_ptr(), c"HeapConsistency::GetWriteBarrierType( object2->next_ref().GetSlotForTesting(), object2->next_ref().Get(), params)".as_ptr(), &write_barrier_type::kMarking, &HeapConsistency::GetWriteBarrierType_void_ptr(BasicMember_GCed_ccab::GetSlotForTesting(GCed::next_ref(object2)) as *const rt::c_void, BasicMember_GCed_ccab::Get(GCed::next_ref(object2)) as *const rt::c_void, &raw mut params));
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
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            392,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
            HeapConsistency::DijkstraWriteBarrier(
                &raw const params,
                BasicMember_GCed_ccab::Get(GCed::next_ref(object2)) as *const rt::c_void,
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WriteBarrierTest::ctor(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            &raw const WriteBarrierTest_DijkstraWriteBarrierBailoutIfMarked_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WriteBarrierTest_DijkstraWriteBarrierBailoutIfMarked_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WriteBarrierTest_DijkstraWriteBarrierBailoutIfMarked_Test_test_info_() {
    *WriteBarrierTest_DijkstraWriteBarrierBailoutIfMarked_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_32c4);
        string::ctor_0(t_1.p(), c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DijkstraWriteBarrierBailoutIfMarked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    382,
                );
                t_2.live()
            },
            GetTypeId_WriteBarrierTest(),
            SuiteApiResolver_WriteBarrierTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                382,
            ),
            SuiteApiResolver_WriteBarrierTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                382,
            ),
            unique_ptr_32c4::release({
                *t_4.p() = make_unique_e51e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WriteBarrierTest_DijkstraWriteBarrierBailoutIfMarked_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WriteBarrierTest::dtor(this as *mut WriteBarrierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InlinedObject {
    pub ref_: BasicMember_GCed_ccab,
}

impl InlinedObject {
    #[inline]
    pub unsafe fn new() -> Self { Self { ref_: BasicMember_GCed_ccab::new() } }

    #[inline]
    pub unsafe fn Trace(this: *const Self, v: *mut Visitor) {
        Visitor::Trace_GCed_BasicMember_GCed_ccab_ref(v, &raw const (*this).ref_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithInlinedArray {
    pub objects: [InlinedObject; 4],
}

impl GCedWithInlinedArray {
    pub const kNumReferences: usize = 4;

    #[inline]
    pub unsafe fn ctor(this: *mut Self, value2: *mut GCed) {
        rt::construct_array(&raw mut (*this).objects as *mut InlinedObject, 4usize, |e_1| *e_1 = InlinedObject::new());
        let p_2 = &raw mut (*this).objects[2].ref_;
        BasicMember_GCed_ccab::ctor(p_2, value2);
        p_2;
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, v: *mut Visitor) {
        for i in 0..Self::kNumReferences {
            Visitor::Trace_InlinedObject(v, (&raw const (*this).objects as *const InlinedObject).add(i));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTest_DijkstraWriteBarrierRangeTriggersWhenMarkingIsOn_Test {
    pub base: WriteBarrierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTest_DijkstraWriteBarrierRangeTriggersWhenMarkingIsOn_Test_vtable {
    pub destroy: unsafe fn(*mut WriteBarrierTest_DijkstraWriteBarrierRangeTriggersWhenMarkingIsOn_Test),
    pub delete: unsafe fn(*mut WriteBarrierTest_DijkstraWriteBarrierRangeTriggersWhenMarkingIsOn_Test),
    pub SetUp: unsafe fn(*mut WriteBarrierTest_DijkstraWriteBarrierRangeTriggersWhenMarkingIsOn_Test),
    pub TearDown: unsafe fn(*mut WriteBarrierTest_DijkstraWriteBarrierRangeTriggersWhenMarkingIsOn_Test),
    pub TestBody: unsafe fn(*mut WriteBarrierTest_DijkstraWriteBarrierRangeTriggersWhenMarkingIsOn_Test),
    pub Setup: unsafe fn(
        *mut WriteBarrierTest_DijkstraWriteBarrierRangeTriggersWhenMarkingIsOn_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WriteBarrierTest_DijkstraWriteBarrierRangeTriggersWhenMarkingIsOn_Test_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTest_DijkstraWriteBarrierRangeTriggersWhenMarkingIsOn_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WriteBarrierTest_DijkstraWriteBarrierRangeTriggersWhenMarkingIsOn_Test_vtable {
        destroy: WriteBarrierTest_DijkstraWriteBarrierRangeTriggersWhenMarkingIsOn_Test::dtor,
        delete: |p0| unsafe {
            WriteBarrierTest_DijkstraWriteBarrierRangeTriggersWhenMarkingIsOn_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WriteBarrierTest_DijkstraWriteBarrierRangeTriggersWhenMarkingIsOn_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WriteBarrierTest_DijkstraWriteBarrierRangeTriggersWhenMarkingIsOn_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut object1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_f2fb0(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        let object2 = MakeGarbageCollected_7368(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            &raw mut object1,
        );
        {
            let mut scope = rt::room!(ExpectWriteBarrierFires);
            ExpectWriteBarrierFires::ctor(
                &raw mut scope,
                WriteBarrierTest::marker(this as *const WriteBarrierTest),
                initializer_list_void_ptr {
                    __begin_: &[object1 as *mut rt::c_void] as *const [*mut rt::c_void; 1] as *const *mut rt::c_void,
                    __size_: 1,
                },
            );
            let _scope = rt::guard(&raw mut scope);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(GCed::IsMarked(object1)),
                    expected_result: false,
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
                                __data_: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                                __size_: 57,
                            },
                            432,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"object1->IsMarked()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            let mut params = WriteBarrier_Params::new();
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_Type_Type_i8_ptr_i8_ptr_Type_ref_Type_ref_1415_af291(&raw mut gtest_ar, c"WriteBarrierType::kMarking".as_ptr(), c"HeapConsistency::GetWriteBarrierType( object2->objects, params, [this]() -> HeapHandle& { return GetHeap()->GetHeapHandle(); })".as_ptr(), &write_barrier_type::kMarking, &HeapConsistency::subtle_GetWriteBarrierType_Lambda_void_ptr_Params_ref_Lambda_90_1cc48(&raw mut (*object2).objects as *const rt::c_void, &raw mut params, WriteBarrierTest_DijkstraWriteBarrierRangeTriggersWhenMarkingIsOn_Test_TestBody_Lambda { this_: this }));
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
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            438,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
            HeapConsistency::DijkstraWriteBarrierRange(
                &raw const params,
                &raw mut (*object2).objects as *const rt::c_void,
                size_of::<InlinedObject>(),
                4,
                Some(TraceTraitBase_InlinedObject::Trace),
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(GCed::IsMarked(object1)),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_11, string);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_10.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                                __size_: 57,
                            },
                            442,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_11.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"object1->IsMarked()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_11.live()
                            }),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WriteBarrierTest::ctor(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            &raw const WriteBarrierTest_DijkstraWriteBarrierRangeTriggersWhenMarkingIsOn_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WriteBarrierTest_DijkstraWriteBarrierRangeTriggersWhenMarkingIsOn_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WriteBarrierTest_DijkstraWriteBarrierRangeTriggersWhenMarkingIsOn_Test_test_info_() {
    *WriteBarrierTest_DijkstraWriteBarrierRangeTriggersWhenMarkingIsOn_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3fd5);
        string::ctor_0(t_1.p(), c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DijkstraWriteBarrierRangeTriggersWhenMarkingIsOn".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    426,
                );
                t_2.live()
            },
            GetTypeId_WriteBarrierTest(),
            SuiteApiResolver_WriteBarrierTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                426,
            ),
            SuiteApiResolver_WriteBarrierTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                426,
            ),
            unique_ptr_3fd5::release({
                *t_4.p() = __Cr_make_unique_fa1e_712_afa1e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WriteBarrierTest_DijkstraWriteBarrierRangeTriggersWhenMarkingIsOn_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WriteBarrierTest::dtor(this as *mut WriteBarrierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTest_DijkstraWriteBarrierRangeTriggersWhenMarkingIsOn_Test_TestBody_Lambda {
    pub this_: *mut WriteBarrierTest_DijkstraWriteBarrierRangeTriggersWhenMarkingIsOn_Test,
}

impl WriteBarrierTest_DijkstraWriteBarrierRangeTriggersWhenMarkingIsOn_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut HeapHandle {
        crate::include::cppgc::heap::Heap::GetHeapHandle(TestWithHeap::GetHeap(&raw const (*(*this).this_).base.base))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTest_DijkstraWriteBarrierRangeBailoutIfMarked_Test {
    pub base: WriteBarrierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTest_DijkstraWriteBarrierRangeBailoutIfMarked_Test_vtable {
    pub destroy: unsafe fn(*mut WriteBarrierTest_DijkstraWriteBarrierRangeBailoutIfMarked_Test),
    pub delete: unsafe fn(*mut WriteBarrierTest_DijkstraWriteBarrierRangeBailoutIfMarked_Test),
    pub SetUp: unsafe fn(*mut WriteBarrierTest_DijkstraWriteBarrierRangeBailoutIfMarked_Test),
    pub TearDown: unsafe fn(*mut WriteBarrierTest_DijkstraWriteBarrierRangeBailoutIfMarked_Test),
    pub TestBody: unsafe fn(*mut WriteBarrierTest_DijkstraWriteBarrierRangeBailoutIfMarked_Test),
    pub Setup: unsafe fn(
        *mut WriteBarrierTest_DijkstraWriteBarrierRangeBailoutIfMarked_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WriteBarrierTest_DijkstraWriteBarrierRangeBailoutIfMarked_Test_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTest_DijkstraWriteBarrierRangeBailoutIfMarked_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WriteBarrierTest_DijkstraWriteBarrierRangeBailoutIfMarked_Test_vtable {
        destroy: WriteBarrierTest_DijkstraWriteBarrierRangeBailoutIfMarked_Test::dtor,
        delete: |p0| unsafe {
            WriteBarrierTest_DijkstraWriteBarrierRangeBailoutIfMarked_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WriteBarrierTest_DijkstraWriteBarrierRangeBailoutIfMarked_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WriteBarrierTest_DijkstraWriteBarrierRangeBailoutIfMarked_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut object1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_f2fb0(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        let object2 = MakeGarbageCollected_7368(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            &raw mut object1,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::TryMarkAtomic(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(object1 as *mut rt::c_void),
                )),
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
                            __data_: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            __size_: 57,
                        },
                        450,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(object1).TryMarkAtomic()".as_ptr(),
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
            let mut scope = rt::room!(ExpectNoWriteBarrierFires);
            ExpectNoWriteBarrierFires::ctor(
                &raw mut scope,
                WriteBarrierTest::marker(this as *const WriteBarrierTest),
                initializer_list_void_ptr {
                    __begin_: &[object1 as *mut rt::c_void] as *const [*mut rt::c_void; 1] as *const *mut rt::c_void,
                    __size_: 1,
                },
            );
            let _scope = rt::guard(&raw mut scope);
            let mut params = WriteBarrier_Params::new();
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_Type_Type_i8_ptr_i8_ptr_Type_ref_Type_ref_1415_af291(&raw mut gtest_ar, c"WriteBarrierType::kMarking".as_ptr(), c"HeapConsistency::GetWriteBarrierType( object2->objects, params, [this]() -> HeapHandle& { return GetHeap()->GetHeapHandle(); })".as_ptr(), &write_barrier_type::kMarking, &HeapConsistency::subtle_GetWriteBarrierType_Lambda_void_ptr_Params_ref_Lambda_90_78f62(&raw mut (*object2).objects as *const rt::c_void, &raw mut params, WriteBarrierTest_DijkstraWriteBarrierRangeBailoutIfMarked_Test_TestBody_Lambda { this_: this }));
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
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            458,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
            HeapConsistency::DijkstraWriteBarrierRange(
                &raw const params,
                &raw mut (*object2).objects as *const rt::c_void,
                size_of::<InlinedObject>(),
                4,
                Some(TraceTraitBase_InlinedObject::Trace),
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WriteBarrierTest::ctor(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            &raw const WriteBarrierTest_DijkstraWriteBarrierRangeBailoutIfMarked_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WriteBarrierTest_DijkstraWriteBarrierRangeBailoutIfMarked_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WriteBarrierTest_DijkstraWriteBarrierRangeBailoutIfMarked_Test_test_info_() {
    *WriteBarrierTest_DijkstraWriteBarrierRangeBailoutIfMarked_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9a3d_69a3d);
        string::ctor_0(t_1.p(), c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DijkstraWriteBarrierRangeBailoutIfMarked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    446,
                );
                t_2.live()
            },
            GetTypeId_WriteBarrierTest(),
            SuiteApiResolver_WriteBarrierTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                446,
            ),
            SuiteApiResolver_WriteBarrierTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                446,
            ),
            __Cr_unique_ptr_9a3d_69a3d::release({
                *t_4.p() = make_unique_e31e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WriteBarrierTest_DijkstraWriteBarrierRangeBailoutIfMarked_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WriteBarrierTest::dtor(this as *mut WriteBarrierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTest_DijkstraWriteBarrierRangeBailoutIfMarked_Test_TestBody_Lambda {
    pub this_: *mut WriteBarrierTest_DijkstraWriteBarrierRangeBailoutIfMarked_Test,
}

impl WriteBarrierTest_DijkstraWriteBarrierRangeBailoutIfMarked_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut HeapHandle {
        crate::include::cppgc::heap::Heap::GetHeapHandle(TestWithHeap::GetHeap(&raw const (*(*this).this_).base.base))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTest_SteeleWriteBarrierTriggersWhenMarkingIsOn_Test {
    pub base: WriteBarrierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTest_SteeleWriteBarrierTriggersWhenMarkingIsOn_Test_vtable {
    pub destroy: unsafe fn(*mut WriteBarrierTest_SteeleWriteBarrierTriggersWhenMarkingIsOn_Test),
    pub delete: unsafe fn(*mut WriteBarrierTest_SteeleWriteBarrierTriggersWhenMarkingIsOn_Test),
    pub SetUp: unsafe fn(*mut WriteBarrierTest_SteeleWriteBarrierTriggersWhenMarkingIsOn_Test),
    pub TearDown: unsafe fn(*mut WriteBarrierTest_SteeleWriteBarrierTriggersWhenMarkingIsOn_Test),
    pub TestBody: unsafe fn(*mut WriteBarrierTest_SteeleWriteBarrierTriggersWhenMarkingIsOn_Test),
    pub Setup: unsafe fn(
        *mut WriteBarrierTest_SteeleWriteBarrierTriggersWhenMarkingIsOn_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WriteBarrierTest_SteeleWriteBarrierTriggersWhenMarkingIsOn_Test_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTest_SteeleWriteBarrierTriggersWhenMarkingIsOn_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WriteBarrierTest_SteeleWriteBarrierTriggersWhenMarkingIsOn_Test_vtable {
        destroy: WriteBarrierTest_SteeleWriteBarrierTriggersWhenMarkingIsOn_Test::dtor,
        delete: |p0| unsafe {
            WriteBarrierTest_SteeleWriteBarrierTriggersWhenMarkingIsOn_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WriteBarrierTest_SteeleWriteBarrierTriggersWhenMarkingIsOn_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WriteBarrierTest_SteeleWriteBarrierTriggersWhenMarkingIsOn_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut object1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_f2fb0(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        let object2 = MakeGarbageCollected_GCed_GCed_ptr_ref(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            &raw mut object1,
        );
        {
            let mut scope = rt::room!(ExpectWriteBarrierFires);
            ExpectWriteBarrierFires::ctor(
                &raw mut scope,
                WriteBarrierTest::marker(this as *const WriteBarrierTest),
                initializer_list_void_ptr {
                    __begin_: &[object1 as *mut rt::c_void] as *const [*mut rt::c_void; 1] as *const *mut rt::c_void,
                    __size_: 1,
                },
            );
            let _scope = rt::guard(&raw mut scope);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::TryMarkAtomic(
                        HeapObjectHeader::internal_FromObject_void_ptr_e86a1(object1 as *mut rt::c_void),
                    )),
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
                                __data_: c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                                __size_: 57,
                            },
                            470,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"HeapObjectHeader::FromObject(object1).TryMarkAtomic()".as_ptr(),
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
            let mut params = WriteBarrier_Params::new();
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_Type_Type_i8_ptr_i8_ptr_Type_ref_Type_ref_1415_af291(
                    &raw mut gtest_ar,
                    c"WriteBarrierType::kMarking".as_ptr(),
                    c"HeapConsistency::GetWriteBarrierType( &object2->next_ref(), object2->next_ref().Get(), params)"
                        .as_ptr(),
                    &write_barrier_type::kMarking,
                    &HeapConsistency::GetWriteBarrierType_void_ptr(
                        GCed::next_ref(object2) as *const rt::c_void,
                        BasicMember_GCed_ccab::Get(GCed::next_ref(object2)) as *const rt::c_void,
                        &raw mut params,
                    ),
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
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            474,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
            HeapConsistency::SteeleWriteBarrier(
                &raw const params,
                BasicMember_GCed_ccab::Get(GCed::next_ref(object2)) as *const rt::c_void,
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WriteBarrierTest::ctor(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            &raw const WriteBarrierTest_SteeleWriteBarrierTriggersWhenMarkingIsOn_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WriteBarrierTest_SteeleWriteBarrierTriggersWhenMarkingIsOn_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WriteBarrierTest_SteeleWriteBarrierTriggersWhenMarkingIsOn_Test_test_info_() {
    *WriteBarrierTest_SteeleWriteBarrierTriggersWhenMarkingIsOn_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4dab_14dab);
        string::ctor_0(t_1.p(), c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SteeleWriteBarrierTriggersWhenMarkingIsOn".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    465,
                );
                t_2.live()
            },
            GetTypeId_WriteBarrierTest(),
            SuiteApiResolver_WriteBarrierTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                465,
            ),
            SuiteApiResolver_WriteBarrierTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                465,
            ),
            __Cr_unique_ptr_4dab_14dab::release({
                *t_4.p() = __Cr_make_unique_7a8c_712_f7a8c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WriteBarrierTest_SteeleWriteBarrierTriggersWhenMarkingIsOn_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WriteBarrierTest::dtor(this as *mut WriteBarrierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTest_SteeleWriteBarrierTriggersEvenIfNotMarked_Test {
    pub base: WriteBarrierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierTest_SteeleWriteBarrierTriggersEvenIfNotMarked_Test_vtable {
    pub destroy: unsafe fn(*mut WriteBarrierTest_SteeleWriteBarrierTriggersEvenIfNotMarked_Test),
    pub delete: unsafe fn(*mut WriteBarrierTest_SteeleWriteBarrierTriggersEvenIfNotMarked_Test),
    pub SetUp: unsafe fn(*mut WriteBarrierTest_SteeleWriteBarrierTriggersEvenIfNotMarked_Test),
    pub TearDown: unsafe fn(*mut WriteBarrierTest_SteeleWriteBarrierTriggersEvenIfNotMarked_Test),
    pub TestBody: unsafe fn(*mut WriteBarrierTest_SteeleWriteBarrierTriggersEvenIfNotMarked_Test),
    pub Setup: unsafe fn(
        *mut WriteBarrierTest_SteeleWriteBarrierTriggersEvenIfNotMarked_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WriteBarrierTest_SteeleWriteBarrierTriggersEvenIfNotMarked_Test_VTABLE: rt::Const<(
    rt::VTable<WriteBarrierTest_SteeleWriteBarrierTriggersEvenIfNotMarked_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WriteBarrierTest_SteeleWriteBarrierTriggersEvenIfNotMarked_Test_vtable {
        destroy: WriteBarrierTest_SteeleWriteBarrierTriggersEvenIfNotMarked_Test::dtor,
        delete: |p0| unsafe {
            WriteBarrierTest_SteeleWriteBarrierTriggersEvenIfNotMarked_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WriteBarrierTest_SteeleWriteBarrierTriggersEvenIfNotMarked_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WriteBarrierTest_SteeleWriteBarrierTriggersEvenIfNotMarked_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut object1 = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_f2fb0(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        let object2 = MakeGarbageCollected_GCed_GCed_ptr_ref(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            &raw mut object1,
        );
        {
            let mut scope = rt::room!(ExpectWriteBarrierFires);
            ExpectWriteBarrierFires::ctor(
                &raw mut scope,
                WriteBarrierTest::marker(this as *const WriteBarrierTest),
                initializer_list_void_ptr {
                    __begin_: &[object1 as *mut rt::c_void] as *const [*mut rt::c_void; 1] as *const *mut rt::c_void,
                    __size_: 1,
                },
            );
            let _scope = rt::guard(&raw mut scope);
            let mut params = WriteBarrier_Params::new();
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_Type_Type_i8_ptr_i8_ptr_Type_ref_Type_ref_1415_af291(
                    &raw mut gtest_ar,
                    c"WriteBarrierType::kMarking".as_ptr(),
                    c"HeapConsistency::GetWriteBarrierType( &object2->next_ref(), object2->next_ref().Get(), params)"
                        .as_ptr(),
                    &write_barrier_type::kMarking,
                    &HeapConsistency::GetWriteBarrierType_void_ptr(
                        GCed::next_ref(object2) as *const rt::c_void,
                        BasicMember_GCed_ccab::Get(GCed::next_ref(object2)) as *const rt::c_void,
                        &raw mut params,
                    ),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            487,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            HeapConsistency::SteeleWriteBarrier(
                &raw const params,
                BasicMember_GCed_ccab::Get(GCed::next_ref(object2)) as *const rt::c_void,
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WriteBarrierTest::ctor(this as *mut WriteBarrierTest);
        *(this as *mut *const rt::Table) =
            &raw const WriteBarrierTest_SteeleWriteBarrierTriggersEvenIfNotMarked_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WriteBarrierTest_SteeleWriteBarrierTriggersEvenIfNotMarked_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WriteBarrierTest_SteeleWriteBarrierTriggersEvenIfNotMarked_Test_test_info_() {
    *WriteBarrierTest_SteeleWriteBarrierTriggersEvenIfNotMarked_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1c7b);
        string::ctor_0(t_1.p(), c"WriteBarrierTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SteeleWriteBarrierTriggersEvenIfNotMarked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    479,
                );
                t_2.live()
            },
            GetTypeId_WriteBarrierTest(),
            SuiteApiResolver_WriteBarrierTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                479,
            ),
            SuiteApiResolver_WriteBarrierTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/write-barrier-unittest.cc".as_ptr(),
                479,
            ),
            unique_ptr_1c7b::release({
                *t_4.p() = make_unique_edd2();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WriteBarrierTest_SteeleWriteBarrierTriggersEvenIfNotMarked_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WriteBarrierTest::dtor(this as *mut WriteBarrierTest); }
}
