// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc

use crate::include::cppgc::heap::heap_sweeping_type;
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_internal::ValueHelper;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_object::Object;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_traced_handle::{BasicTracedReference, TracedReference};
use crate::include::v8_value::Value;
use crate::lib::__algorithm::includes::includes_da0f;
use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__iterator::back_insert_iterator::back_inserter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_c833_cc833, make_unique_T_712, unique_ptr_179f, unique_ptr_21e2, unique_ptr_2f06, unique_ptr_452c,
    unique_ptr_7ee5, unique_ptr_95d9, unique_ptr_a8f9, unique_ptr_b956, unique_ptr_cf4d,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::__Cr___tree_node_c55ed;
use crate::lib::__vector::vector::{vector_ElementOfImplCorpusType, vector_TracedReference_Object};
use crate::lib::initializer_list::initializer_list;
use crate::lib::set::set_usize;
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::api::api::Utils;
use crate::src::common::globals::GarbageCollector;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::objects::slots::{FullObjectSlot, SlotBase_FullObjectSlot_usize_8, internal_kSlotDataSize_e5c4a};
use crate::src::objects::visitors::{Root, RootVisitor, VisitorSynchronization_SyncTag};
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::include::cppgc::allocation::{
    MakeGarbageCollected_Wrappable_Wrappable, MakeGarbageCollected_Wrappable_Wrappable_ref,
    MakeGarbageCollected_Wrappable_c235, cppgc_MakeGarbageCollected_Wrappable_AllocationHandle_ref_336_299de,
};
use crate::test_::unittests::copies::lib::__algorithm::set_intersection::set_intersection_5152;
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_8e27d, __Cr_source_location___impl_value_ae787,
    __Cr_source_location___impl_value_cd46e,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperGE_usize_usize;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_YoungUnifiedHeapTest;
use crate::test_::unittests::heap::cppgc_js::unified_heap_utils::{WithUnifiedHeap, WrapperHelper};
use crate::test_::unittests::heap::heap_utils::{TestWithHeapInternals, WithCppHeap};
use crate::test_::unittests::test_utils::{
    WithContextMixin, WithDefaultPlatformMixin, WithIsolateMixin_WithCppHeap_TestWithPlatform,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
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

pub unsafe fn IsHeapObjectYoung(obj: *mut rt::c_void) -> bool {
    HeapObjectHeader::IsYoung_0(HeapObjectHeader::internal_FromObject_void_ptr_e86a1(obj))
}

pub unsafe fn IsHeapObjectOld(obj: *mut rt::c_void) -> bool { !IsHeapObjectYoung(obj) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Wrappable {
    pub wrapper_: TracedReference<Object>,
}

impl Wrappable {
    #[inline]
    pub unsafe fn new() -> Self { Self { wrapper_: TracedReference::<Object>::new() } }

    #[inline]
    pub unsafe fn ctor_Isolate_ptr(this: *mut Self, isolate: *mut Isolate, local: Local<Object>) {
        TracedReference::<Object>::ctor_Isolate_ptr(&raw mut (*this).wrapper_, isolate, local);
    }

    #[inline]
    pub unsafe fn local_ctor_Wrappable_ref_4db84(this: *mut Self, p1: *const Self) {
        TracedReference::<Object>::v8_ctor_TracedReference_Object_ref_44ebd(
            &raw mut (*this).wrapper_,
            &raw const (*p1).wrapper_,
        );
    }

    #[inline]
    pub unsafe fn local_ctor_Wrappable_ref_43e7b(this: *mut Self, p1: *mut Self) {
        TracedReference::<Object>::v8_ctor_TracedReference_Object_ref_266b2(
            &raw mut (*this).wrapper_,
            &raw mut (*p1).wrapper_,
        );
    }

    #[inline]
    pub unsafe fn local_op_assign_Wrappable_ref_336f0(this: *mut Self, p1: *const Self) -> *mut Self {
        TracedReference::<Object>::v8_op_assign_T_0fc3d(&raw mut (*this).wrapper_, &raw const (*p1).wrapper_);
        this
    }

    #[inline]
    pub unsafe fn local_op_assign_Wrappable_ref_43058(this: *mut Self, p1: *mut Self) -> *mut Self {
        TracedReference::<Object>::v8_op_assign_T_fe425(&raw mut (*this).wrapper_, &raw mut (*p1).wrapper_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *Wrappable_destructor_callcount.p() = (*Wrappable_destructor_callcount.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_172::<Object>(visitor, &raw const (*this).wrapper_);
    }

    #[inline]
    pub unsafe fn SetWrapper(this: *mut Self, isolate: *mut Isolate, wrapper: Local<Object>) {
        TracedReference::<Object>::v8_Reset_Isolate_ptr_T_358_bf12d(
            &raw mut (*this).wrapper_,
            isolate,
            &raw const wrapper,
        );
    }

    #[inline]
    pub unsafe fn wrapper(this: *mut Self) -> *mut TracedReference<Object> { &raw mut (*this).wrapper_ }
}

pub static Wrappable_destructor_callcount: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorMSEnabler {
    pub minor_ms_: FlagScope<bool>,
    pub cppgc_young_generation_: FlagScope<bool>,
}

impl MinorMSEnabler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        FlagScope::<bool>::internal_dtor_04877(&raw mut (*this).cppgc_young_generation_);
        FlagScope::<bool>::internal_dtor_04877(&raw mut (*this).minor_ms_);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { minor_ms_: rt::room!(FlagScope<bool>), cppgc_young_generation_: rt::room!(FlagScope<bool>) };
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(&raw mut this.minor_ms_, &raw mut (*v8_flags.p()).minor_ms, true);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            &raw mut this.cppgc_young_generation_,
            &raw mut (*v8_flags.p()).cppgc_young_generation,
            true,
        );
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungWrapperCollector {
    pub base: RootVisitor,
    pub all_young_wrappers_: set_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungWrapperCollector_vtable {
    pub destroy: unsafe fn(*mut YoungWrapperCollector),
    pub delete: unsafe fn(*mut YoungWrapperCollector),
    pub VisitRootPointers: unsafe fn(*mut YoungWrapperCollector, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut YoungWrapperCollector, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut YoungWrapperCollector, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut YoungWrapperCollector, usize, usize),
    pub Synchronize: unsafe fn(*mut YoungWrapperCollector, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const YoungWrapperCollector) -> GarbageCollector,
}

impl rt::Destroy for YoungWrapperCollector {
    #[inline(always)]
    unsafe fn destroy(this: *mut YoungWrapperCollector) { YoungWrapperCollector::dtor(this) }
}

pub static YoungWrapperCollector_VTABLE: rt::Const<(rt::VTable<YoungWrapperCollector_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: YoungWrapperCollector_vtable {
            destroy: YoungWrapperCollector::dtor,
            delete: |p0| unsafe {
                YoungWrapperCollector::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                YoungWrapperCollector::VisitRootPointers(p0, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
            },
            VisitRootPointer: |p0, p1, p2, p3| unsafe {
                RootVisitor::VisitRootPointer(p0 as *mut RootVisitor, p1, p2, rt::same_bytes(p3))
            },
            VisitCompressedRootPointers: |p0, p1, p2, p3, p4| unsafe {
                RootVisitor::VisitCompressedRootPointers(
                    p0 as *mut RootVisitor,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitRunningCode: |p0, p1, p2| unsafe {
                RootVisitor::VisitRunningCode(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            Synchronize: |p0, p1| unsafe { RootVisitor::Synchronize(p0 as *mut RootVisitor, p1) },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
        },
    },));

impl YoungWrapperCollector {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut RootVisitor) = RootVisitor::new();
        (*this).base.vptr = &raw const YoungWrapperCollector_VTABLE.0.0.slots as *const rt::Table;
        set_usize::ctor(&raw mut (*this).all_young_wrappers_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const YoungWrapperCollector_VTABLE.0.0.slots as *const rt::Table;
        set_usize::__Cr_dtor_573f9(&raw mut (*this).all_young_wrappers_);
        RootVisitor::dtor(this as *mut RootVisitor);
    }

    #[inline]
    pub unsafe fn VisitRootPointers(
        this: *mut Self,
        root: Root,
        p2: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let mut p = start;
        while p.base.op_lt(end.base) {
            set_usize::__Cr_insert_usize_ref_aaf95(&raw mut (*this).all_young_wrappers_, p.base.location());
            SlotBase_FullObjectSlot_usize_8::op_inc::<{ internal_kSlotDataSize_e5c4a }>(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn get_wrappers(ret: *mut set_usize, this: *mut Self) {
        set_usize::ctor_T(ret, &raw mut (*this).all_young_wrappers_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpectCppGCToV8GenerationalBarrierToFire {
    pub isolate_: *mut crate::src::execution::isolate::Isolate,
    pub expected_wrappers_: set_usize,
    pub young_wrappers_before_: set_usize,
}

impl rt::Destroy for ExpectCppGCToV8GenerationalBarrierToFire {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpectCppGCToV8GenerationalBarrierToFire) {
        ExpectCppGCToV8GenerationalBarrierToFire::dtor(this)
    }
}

impl ExpectCppGCToV8GenerationalBarrierToFire {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, expected_wrappers: initializer_list<usize>) {
        (*this).isolate_ = isolate as *mut crate::src::execution::isolate::Isolate;
        set_usize::ctor_initializer_list_usize(
            &raw mut (*this).expected_wrappers_,
            expected_wrappers,
            rt::zeroed!(__Cr_less_755af<usize>),
        );
        set_usize::ctor(&raw mut (*this).young_wrappers_before_);
        rt::local!(visitor, YoungWrapperCollector);
        YoungWrapperCollector::ctor(visitor);
        let _visitor = rt::guard(visitor);
        TracedHandles::IterateYoungRootsWithOldHostsForTesting(
            crate::src::execution::isolate::Isolate::traced_handles((*this).isolate_),
            visitor as *mut RootVisitor,
        );
        {
            rt::temp!(t_1, set_usize);
            YoungWrapperCollector::get_wrappers(t_1.p(), visitor);
            set_usize::__Cr_op_assign_T_15021(&raw mut (*this).young_wrappers_before_, t_1.live());
        }
        let mut diff = vector_ElementOfImplCorpusType::new();
        let _diff = rt::guard(&raw mut diff);
        set_intersection_5152(
            set_usize::__Cr_begin_23251::<__Cr___tree_node_c55ed<usize, usize>>(
                &raw mut (*this).young_wrappers_before_,
            ),
            set_usize::__Cr_end_f4c17::<__Cr___tree_node_c55ed<usize, usize>>(&raw mut (*this).young_wrappers_before_),
            set_usize::__Cr_begin_23251::<__Cr___tree_node_c55ed<usize, usize>>(&raw mut (*this).expected_wrappers_),
            set_usize::__Cr_end_f4c17::<__Cr___tree_node_c55ed<usize, usize>>(&raw mut (*this).expected_wrappers_),
            back_inserter::<vector_ElementOfImplCorpusType>(&raw mut diff),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(vector_ElementOfImplCorpusType::empty(&raw const diff)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            __size_: 65,
                            _of: std::marker::PhantomData,
                        },
                        114,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"diff.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        {
            rt::local!(visitor, YoungWrapperCollector);
            YoungWrapperCollector::ctor(visitor);
            let _visitor = rt::guard(visitor);
            TracedHandles::IterateYoungRootsWithOldHostsForTesting(
                crate::src::execution::isolate::Isolate::traced_handles((*this).isolate_),
                visitor as *mut RootVisitor,
            );
            let mut young_wrappers_after = rt::room!(set_usize);
            YoungWrapperCollector::get_wrappers(&raw mut young_wrappers_after, visitor);
            let _young_wrappers_after = rt::guard(&raw mut young_wrappers_after);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_usize_usize(
                    &raw mut gtest_ar,
                    c"young_wrappers_after.size()".as_ptr(),
                    c"young_wrappers_before_.size()".as_ptr(),
                    &set_usize::__Cr_size_const_35003(&raw const young_wrappers_after),
                    &set_usize::__Cr_size_const_35003(&raw const (*this).young_wrappers_before_),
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
                            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            122,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(includes_da0f(
                        set_usize::__Cr_begin_const_c3da7::<__Cr___tree_node_c55ed<usize, usize>>(
                            &raw const young_wrappers_after,
                        ),
                        set_usize::__Cr_end_const_3a711::<__Cr___tree_node_c55ed<usize, usize>>(
                            &raw const young_wrappers_after,
                        ),
                        set_usize::__Cr_begin_23251::<__Cr___tree_node_c55ed<usize, usize>>(
                            &raw mut (*this).expected_wrappers_,
                        ),
                        set_usize::__Cr_end_f4c17::<__Cr___tree_node_c55ed<usize, usize>>(
                            &raw mut (*this).expected_wrappers_,
                        ),
                    )),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_7, basic_string<i8>);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                                __size_: 65,
                                _of: std::marker::PhantomData,
                            },
                            126,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(t_7.p(), &raw const gtest_are_.assertion_result, c"std::includes(young_wrappers_after.begin(), young_wrappers_after.end(), expected_wrappers_.begin(), expected_wrappers_.end())".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_7.live()
                            }),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"expected_wrappers_.size()".as_ptr(),
                    c"young_wrappers_after.size() - young_wrappers_before_.size()".as_ptr(),
                    &set_usize::__Cr_size_const_35003(&raw const (*this).expected_wrappers_),
                    &set_usize::__Cr_size_const_35003(&raw const young_wrappers_after)
                        .wrapping_sub(set_usize::__Cr_size_const_35003(&raw const (*this).young_wrappers_before_)),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor(
                            t_10.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            128,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
        }
        set_usize::__Cr_dtor_573f9(&raw mut (*this).young_wrappers_before_);
        set_usize::__Cr_dtor_573f9(&raw mut (*this).expected_wrappers_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpectCppGCToV8NoGenerationalBarrier {
    pub isolate_: *mut crate::src::execution::isolate::Isolate,
    pub young_wrappers_before_: set_usize,
}

impl rt::Destroy for ExpectCppGCToV8NoGenerationalBarrier {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpectCppGCToV8NoGenerationalBarrier) {
        ExpectCppGCToV8NoGenerationalBarrier::dtor(this)
    }
}

impl ExpectCppGCToV8NoGenerationalBarrier {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate as *mut crate::src::execution::isolate::Isolate;
        set_usize::ctor(&raw mut (*this).young_wrappers_before_);
        rt::local!(visitor, YoungWrapperCollector);
        YoungWrapperCollector::ctor(visitor);
        let _visitor = rt::guard(visitor);
        TracedHandles::IterateYoungRootsWithOldHostsForTesting(
            crate::src::execution::isolate::Isolate::traced_handles((*this).isolate_),
            visitor as *mut RootVisitor,
        );
        {
            rt::temp!(t_1, set_usize);
            YoungWrapperCollector::get_wrappers(t_1.p(), visitor);
            set_usize::__Cr_op_assign_T_15021(&raw mut (*this).young_wrappers_before_, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        {
            rt::local!(visitor, YoungWrapperCollector);
            YoungWrapperCollector::ctor(visitor);
            let _visitor = rt::guard(visitor);
            TracedHandles::IterateYoungRootsWithOldHostsForTesting(
                crate::src::execution::isolate::Isolate::traced_handles((*this).isolate_),
                visitor as *mut RootVisitor,
            );
            let mut young_wrappers_after = rt::room!(set_usize);
            YoungWrapperCollector::get_wrappers(&raw mut young_wrappers_after, visitor);
            let _young_wrappers_after = rt::guard(&raw mut young_wrappers_after);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_set_usize_set_usize(
                    &raw mut gtest_ar,
                    c"young_wrappers_before_".as_ptr(),
                    c"young_wrappers_after".as_ptr(),
                    &raw const (*this).young_wrappers_before_,
                    &raw const young_wrappers_after,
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
                            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            152,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
        set_usize::__Cr_dtor_573f9(&raw mut (*this).young_wrappers_before_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTest {
    pub base_UnifiedHeapTest: WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
    pub base_MinorMSEnabler: MinorMSEnabler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTest_vtable {
    pub destroy: unsafe fn(*mut YoungUnifiedHeapTest),
    pub delete: unsafe fn(*mut YoungUnifiedHeapTest),
    pub SetUp: unsafe fn(*mut YoungUnifiedHeapTest),
    pub TearDown: unsafe fn(*mut YoungUnifiedHeapTest),
    pub TestBody: unsafe fn(*mut YoungUnifiedHeapTest),
    pub Setup: unsafe fn(*mut YoungUnifiedHeapTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static YoungUnifiedHeapTest_VTABLE: rt::Const<(rt::VTable<YoungUnifiedHeapTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: YoungUnifiedHeapTest_vtable {
            destroy: YoungUnifiedHeapTest::dtor,
            delete: |p0| unsafe {
                YoungUnifiedHeapTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl YoungUnifiedHeapTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_dtor_17a71(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
        MinorMSEnabler::dtor(&raw mut (*this).base_MinorMSEnabler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).base_MinorMSEnabler = MinorMSEnabler::new();
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::internal_ctor_f1083(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        );
        *(this as *mut *const rt::Table) = &raw const YoungUnifiedHeapTest_VTABLE.0.0.slots as *const rt::Table;
        // Enable young generation flag and run GC. After the first run the heap
        // will enable minor GC.
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::CollectGarbageWithoutEmbedderStack(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            heap_sweeping_type::kAtomic,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTest_OnlyGC_Test {
    pub base: YoungUnifiedHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTest_OnlyGC_Test_vtable {
    pub destroy: unsafe fn(*mut YoungUnifiedHeapTest_OnlyGC_Test),
    pub delete: unsafe fn(*mut YoungUnifiedHeapTest_OnlyGC_Test),
    pub SetUp: unsafe fn(*mut YoungUnifiedHeapTest_OnlyGC_Test),
    pub TearDown: unsafe fn(*mut YoungUnifiedHeapTest_OnlyGC_Test),
    pub TestBody: unsafe fn(*mut YoungUnifiedHeapTest_OnlyGC_Test),
    pub Setup: unsafe fn(*mut YoungUnifiedHeapTest_OnlyGC_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static YoungUnifiedHeapTest_OnlyGC_Test_VTABLE: rt::Const<(rt::VTable<YoungUnifiedHeapTest_OnlyGC_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: YoungUnifiedHeapTest_OnlyGC_Test_vtable {
            destroy: YoungUnifiedHeapTest_OnlyGC_Test::dtor,
            delete: |p0| unsafe {
                YoungUnifiedHeapTest_OnlyGC_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: YoungUnifiedHeapTest_OnlyGC_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl YoungUnifiedHeapTest_OnlyGC_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::CollectYoungGarbageWithEmbedderStack(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            heap_sweeping_type::kAtomic,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        YoungUnifiedHeapTest::ctor(this as *mut YoungUnifiedHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const YoungUnifiedHeapTest_OnlyGC_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static YoungUnifiedHeapTest_OnlyGC_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_YoungUnifiedHeapTest_OnlyGC_Test_test_info_() {
    *YoungUnifiedHeapTest_OnlyGC_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b956);
        <basic_string<i8>>::ctor_0(t_1.p(), c"YoungUnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OnlyGC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    171,
                );
                t_2.live()
            },
            GetTypeId_YoungUnifiedHeapTest(),
            SuiteApiResolver::<YoungUnifiedHeapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                171,
            ),
            SuiteApiResolver::<YoungUnifiedHeapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                171,
            ),
            unique_ptr_b956::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<YoungUnifiedHeapTest_OnlyGC_Test>>(TestFactoryImpl::<
                    YoungUnifiedHeapTest_OnlyGC_Test,
                >::internal_new_c1cf1(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl YoungUnifiedHeapTest_OnlyGC_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { YoungUnifiedHeapTest::dtor(this as *mut YoungUnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTest_CollectUnreachableCppGCObject_Test {
    pub base: YoungUnifiedHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTest_CollectUnreachableCppGCObject_Test_vtable {
    pub destroy: unsafe fn(*mut YoungUnifiedHeapTest_CollectUnreachableCppGCObject_Test),
    pub delete: unsafe fn(*mut YoungUnifiedHeapTest_CollectUnreachableCppGCObject_Test),
    pub SetUp: unsafe fn(*mut YoungUnifiedHeapTest_CollectUnreachableCppGCObject_Test),
    pub TearDown: unsafe fn(*mut YoungUnifiedHeapTest_CollectUnreachableCppGCObject_Test),
    pub TestBody: unsafe fn(*mut YoungUnifiedHeapTest_CollectUnreachableCppGCObject_Test),
    pub Setup: unsafe fn(
        *mut YoungUnifiedHeapTest_CollectUnreachableCppGCObject_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static YoungUnifiedHeapTest_CollectUnreachableCppGCObject_Test_VTABLE: rt::Const<(
    rt::VTable<YoungUnifiedHeapTest_CollectUnreachableCppGCObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: YoungUnifiedHeapTest_CollectUnreachableCppGCObject_Test_vtable {
        destroy: YoungUnifiedHeapTest_CollectUnreachableCppGCObject_Test::dtor,
        delete: |p0| unsafe {
            YoungUnifiedHeapTest_CollectUnreachableCppGCObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: YoungUnifiedHeapTest_CollectUnreachableCppGCObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl YoungUnifiedHeapTest_CollectUnreachableCppGCObject_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        cppgc_MakeGarbageCollected_Wrappable_AllocationHandle_ref_336_299de(WithUnifiedHeap::<
            WithContextMixin<TestWithHeapInternals>,
        >::allocation_handle(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        ));
        let api_object = WrapperHelper::CreateWrapper(
            WithContextMixin::<TestWithHeapInternals>::context::<WithCppHeap<WithDefaultPlatformMixin<Test>>>(
                this as *const WithContextMixin<TestWithHeapInternals>,
            ),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null::<i8>(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(api_object.base.base.IsEmpty()),
                expected_result: false,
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
                            __data_: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            __size_: 65,
                            _of: std::marker::PhantomData,
                        },
                        177,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"api_object.IsEmpty()".as_ptr(),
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
        *Wrappable_destructor_callcount.p() = 0;
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::CollectYoungGarbageWithoutEmbedderStack(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            heap_sweeping_type::kAtomic,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"Wrappable::destructor_callcount".as_ptr(),
                &1,
                Wrappable_destructor_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                        181,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        YoungUnifiedHeapTest::ctor(this as *mut YoungUnifiedHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const YoungUnifiedHeapTest_CollectUnreachableCppGCObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static YoungUnifiedHeapTest_CollectUnreachableCppGCObject_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_YoungUnifiedHeapTest_CollectUnreachableCppGCObject_Test_test_info_() {
    *YoungUnifiedHeapTest_CollectUnreachableCppGCObject_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_c833_cc833);
        <basic_string<i8>>::ctor_0(t_1.p(), c"YoungUnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CollectUnreachableCppGCObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    173,
                );
                t_2.live()
            },
            GetTypeId_YoungUnifiedHeapTest(),
            SuiteApiResolver::<YoungUnifiedHeapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                173,
            ),
            SuiteApiResolver::<YoungUnifiedHeapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                173,
            ),
            __Cr_unique_ptr_c833_cc833::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<YoungUnifiedHeapTest_CollectUnreachableCppGCObject_Test>>(
                    TestFactoryImpl::<YoungUnifiedHeapTest_CollectUnreachableCppGCObject_Test>::internal_new_60cb6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl YoungUnifiedHeapTest_CollectUnreachableCppGCObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { YoungUnifiedHeapTest::dtor(this as *mut YoungUnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTest_FindingV8ToCppGCReference_Test {
    pub base: YoungUnifiedHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTest_FindingV8ToCppGCReference_Test_vtable {
    pub destroy: unsafe fn(*mut YoungUnifiedHeapTest_FindingV8ToCppGCReference_Test),
    pub delete: unsafe fn(*mut YoungUnifiedHeapTest_FindingV8ToCppGCReference_Test),
    pub SetUp: unsafe fn(*mut YoungUnifiedHeapTest_FindingV8ToCppGCReference_Test),
    pub TearDown: unsafe fn(*mut YoungUnifiedHeapTest_FindingV8ToCppGCReference_Test),
    pub TestBody: unsafe fn(*mut YoungUnifiedHeapTest_FindingV8ToCppGCReference_Test),
    pub Setup:
        unsafe fn(*mut YoungUnifiedHeapTest_FindingV8ToCppGCReference_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static YoungUnifiedHeapTest_FindingV8ToCppGCReference_Test_VTABLE: rt::Const<(
    rt::VTable<YoungUnifiedHeapTest_FindingV8ToCppGCReference_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: YoungUnifiedHeapTest_FindingV8ToCppGCReference_Test_vtable {
        destroy: YoungUnifiedHeapTest_FindingV8ToCppGCReference_Test::dtor,
        delete: |p0| unsafe {
            YoungUnifiedHeapTest_FindingV8ToCppGCReference_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: YoungUnifiedHeapTest_FindingV8ToCppGCReference_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl YoungUnifiedHeapTest_FindingV8ToCppGCReference_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let wrappable_object = cppgc_MakeGarbageCollected_Wrappable_AllocationHandle_ref_336_299de(WithUnifiedHeap::<
            WithContextMixin<TestWithHeapInternals>,
        >::allocation_handle(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        ));
        let api_object = WrapperHelper::CreateWrapper(
            WithContextMixin::<TestWithHeapInternals>::context::<WithCppHeap<WithDefaultPlatformMixin<Test>>>(
                this as *const WithContextMixin<TestWithHeapInternals>,
            ),
            wrappable_object as *mut rt::c_void,
            std::ptr::null::<i8>(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(api_object.base.base.IsEmpty()),
                expected_result: false,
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
                            __data_: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            __size_: 65,
                            _of: std::marker::PhantomData,
                        },
                        189,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"api_object.IsEmpty()".as_ptr(),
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
        // With direct locals, api_object may be invalid after a stackless GC.
        let handle_api_object =
            Utils::OpenIndirectHandle_Object_ptr(Local::<Object>::op_deref(&raw const api_object), false);
        *Wrappable_destructor_callcount.p() = 0;
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::CollectYoungGarbageWithoutEmbedderStack(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            heap_sweeping_type::kAtomic,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"Wrappable::destructor_callcount".as_ptr(),
                &0,
                Wrappable_destructor_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                        195,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        WrapperHelper::ResetWrappableConnection(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            Utils::ToLocal_Handle_JSReceiver(handle_api_object),
        );
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::CollectGarbageWithoutEmbedderStack(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            heap_sweeping_type::kAtomic,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"Wrappable::destructor_callcount".as_ptr(),
                &1,
                Wrappable_destructor_callcount.p(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                        200,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        YoungUnifiedHeapTest::ctor(this as *mut YoungUnifiedHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const YoungUnifiedHeapTest_FindingV8ToCppGCReference_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static YoungUnifiedHeapTest_FindingV8ToCppGCReference_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_YoungUnifiedHeapTest_FindingV8ToCppGCReference_Test_test_info_() {
    *YoungUnifiedHeapTest_FindingV8ToCppGCReference_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7ee5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"YoungUnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FindingV8ToCppGCReference".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    184,
                );
                t_2.live()
            },
            GetTypeId_YoungUnifiedHeapTest(),
            SuiteApiResolver::<YoungUnifiedHeapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                184,
            ),
            SuiteApiResolver::<YoungUnifiedHeapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                184,
            ),
            unique_ptr_7ee5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<YoungUnifiedHeapTest_FindingV8ToCppGCReference_Test>>(
                    TestFactoryImpl::<YoungUnifiedHeapTest_FindingV8ToCppGCReference_Test>::internal_new_edd07(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl YoungUnifiedHeapTest_FindingV8ToCppGCReference_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { YoungUnifiedHeapTest::dtor(this as *mut YoungUnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTest_FindingCppGCToV8Reference_Test {
    pub base: YoungUnifiedHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTest_FindingCppGCToV8Reference_Test_vtable {
    pub destroy: unsafe fn(*mut YoungUnifiedHeapTest_FindingCppGCToV8Reference_Test),
    pub delete: unsafe fn(*mut YoungUnifiedHeapTest_FindingCppGCToV8Reference_Test),
    pub SetUp: unsafe fn(*mut YoungUnifiedHeapTest_FindingCppGCToV8Reference_Test),
    pub TearDown: unsafe fn(*mut YoungUnifiedHeapTest_FindingCppGCToV8Reference_Test),
    pub TestBody: unsafe fn(*mut YoungUnifiedHeapTest_FindingCppGCToV8Reference_Test),
    pub Setup:
        unsafe fn(*mut YoungUnifiedHeapTest_FindingCppGCToV8Reference_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static YoungUnifiedHeapTest_FindingCppGCToV8Reference_Test_VTABLE: rt::Const<(
    rt::VTable<YoungUnifiedHeapTest_FindingCppGCToV8Reference_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: YoungUnifiedHeapTest_FindingCppGCToV8Reference_Test_vtable {
        destroy: YoungUnifiedHeapTest_FindingCppGCToV8Reference_Test::dtor,
        delete: |p0| unsafe {
            YoungUnifiedHeapTest_FindingCppGCToV8Reference_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: YoungUnifiedHeapTest_FindingCppGCToV8Reference_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl YoungUnifiedHeapTest_FindingCppGCToV8Reference_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let wrappable_object = cppgc_MakeGarbageCollected_Wrappable_AllocationHandle_ref_336_299de(WithUnifiedHeap::<
            WithContextMixin<TestWithHeapInternals>,
        >::allocation_handle(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        ));
        {
            let _inner_handle_scope =
                rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                )));
            let local = Object::New(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ));
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Value::IsObject(Local::<Object>::op_arrow(
                        &raw const local,
                    )
                        as *const Value)),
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
                                __data_: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                                __size_: 65,
                                _of: std::marker::PhantomData,
                            },
                            210,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"local->IsObject()".as_ptr(),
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
            Wrappable::SetWrapper(
                wrappable_object,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                local,
            );
        }
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::CollectYoungGarbageWithEmbedderStack(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            heap_sweeping_type::kAtomic,
        );
        let local = BasicTracedReference::<Object>::Get(
            Wrappable::wrapper(wrappable_object) as *const BasicTracedReference<Object>,
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::IsObject(Local::<Object>::op_arrow(
                    &raw const local,
                ) as *const Value)),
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
                            __data_: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            __size_: 65,
                            _of: std::marker::PhantomData,
                        },
                        216,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"local->IsObject()".as_ptr(),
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        YoungUnifiedHeapTest::ctor(this as *mut YoungUnifiedHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const YoungUnifiedHeapTest_FindingCppGCToV8Reference_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static YoungUnifiedHeapTest_FindingCppGCToV8Reference_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_YoungUnifiedHeapTest_FindingCppGCToV8Reference_Test_test_info_() {
    *YoungUnifiedHeapTest_FindingCppGCToV8Reference_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_21e2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"YoungUnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FindingCppGCToV8Reference".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    203,
                );
                t_2.live()
            },
            GetTypeId_YoungUnifiedHeapTest(),
            SuiteApiResolver::<YoungUnifiedHeapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                203,
            ),
            SuiteApiResolver::<YoungUnifiedHeapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                203,
            ),
            unique_ptr_21e2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<YoungUnifiedHeapTest_FindingCppGCToV8Reference_Test>>(
                    TestFactoryImpl::<YoungUnifiedHeapTest_FindingCppGCToV8Reference_Test>::internal_new_f1c60(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl YoungUnifiedHeapTest_FindingCppGCToV8Reference_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { YoungUnifiedHeapTest::dtor(this as *mut YoungUnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTest_GenerationalBarrierV8ToCppGCReference_Test {
    pub base: YoungUnifiedHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTest_GenerationalBarrierV8ToCppGCReference_Test_vtable {
    pub destroy: unsafe fn(*mut YoungUnifiedHeapTest_GenerationalBarrierV8ToCppGCReference_Test),
    pub delete: unsafe fn(*mut YoungUnifiedHeapTest_GenerationalBarrierV8ToCppGCReference_Test),
    pub SetUp: unsafe fn(*mut YoungUnifiedHeapTest_GenerationalBarrierV8ToCppGCReference_Test),
    pub TearDown: unsafe fn(*mut YoungUnifiedHeapTest_GenerationalBarrierV8ToCppGCReference_Test),
    pub TestBody: unsafe fn(*mut YoungUnifiedHeapTest_GenerationalBarrierV8ToCppGCReference_Test),
    pub Setup: unsafe fn(
        *mut YoungUnifiedHeapTest_GenerationalBarrierV8ToCppGCReference_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static YoungUnifiedHeapTest_GenerationalBarrierV8ToCppGCReference_Test_VTABLE: rt::Const<(
    rt::VTable<YoungUnifiedHeapTest_GenerationalBarrierV8ToCppGCReference_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: YoungUnifiedHeapTest_GenerationalBarrierV8ToCppGCReference_Test_vtable {
        destroy: YoungUnifiedHeapTest_GenerationalBarrierV8ToCppGCReference_Test::dtor,
        delete: |p0| unsafe {
            YoungUnifiedHeapTest_GenerationalBarrierV8ToCppGCReference_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: YoungUnifiedHeapTest_GenerationalBarrierV8ToCppGCReference_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl YoungUnifiedHeapTest_GenerationalBarrierV8ToCppGCReference_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        rt::local!(no_incremental_marking, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            no_incremental_marking,
            &raw mut (*v8_flags.p()).incremental_marking,
            false,
        );
        let _no_incremental_marking = rt::guard(no_incremental_marking);
        let api_object = WrapperHelper::CreateWrapper(
            WithContextMixin::<TestWithHeapInternals>::context::<WithCppHeap<WithDefaultPlatformMixin<Test>>>(
                this as *const WithContextMixin<TestWithHeapInternals>,
            ),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null::<i8>(),
        );
        // With direct locals, api_object may be invalid after a stackless GC.
        let handle_api_object =
            Utils::OpenIndirectHandle_Object_ptr(Local::<Object>::op_deref(&raw const api_object), false);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapLayout::InYoungGeneration_Tagged_HeapObject(
                    handle_api_object.internal_op_deref_const_a21ff().base,
                )),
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
                            __data_: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            __size_: 65,
                            _of: std::marker::PhantomData,
                        },
                        229,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapLayout::InYoungGeneration(*handle_api_object)".as_ptr(),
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
        TestWithHeapInternals::InvokeMemoryReducingMajorGCs(this as *mut TestWithHeapInternals);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"Wrappable::destructor_callcount".as_ptr(),
                &0,
                Wrappable_destructor_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                        231,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapLayout::InYoungGeneration_Tagged_HeapObject(
                    handle_api_object.internal_op_deref_const_a21ff().base,
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            __size_: 65,
                            _of: std::marker::PhantomData,
                        },
                        232,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapLayout::InYoungGeneration(*handle_api_object)".as_ptr(),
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
        let wrappable = cppgc_MakeGarbageCollected_Wrappable_AllocationHandle_ref_336_299de(WithUnifiedHeap::<
            WithContextMixin<TestWithHeapInternals>,
        >::allocation_handle(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
        ));
        WrapperHelper::SetWrappableConnection(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            Utils::ToLocal_Handle_JSReceiver(handle_api_object),
            wrappable as *mut rt::c_void,
        );
        *Wrappable_destructor_callcount.p() = 0;
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::CollectYoungGarbageWithoutEmbedderStack(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            heap_sweeping_type::kAtomic,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"Wrappable::destructor_callcount".as_ptr(),
                &0,
                Wrappable_destructor_callcount.p(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                        240,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        YoungUnifiedHeapTest::ctor(this as *mut YoungUnifiedHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const YoungUnifiedHeapTest_GenerationalBarrierV8ToCppGCReference_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static YoungUnifiedHeapTest_GenerationalBarrierV8ToCppGCReference_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_YoungUnifiedHeapTest_GenerationalBarrierV8ToCppGCReference_Test_test_info_() {
    *YoungUnifiedHeapTest_GenerationalBarrierV8ToCppGCReference_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a8f9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"YoungUnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GenerationalBarrierV8ToCppGCReference".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    219,
                );
                t_2.live()
            },
            GetTypeId_YoungUnifiedHeapTest(),
            SuiteApiResolver::<YoungUnifiedHeapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                219,
            ),
            SuiteApiResolver::<YoungUnifiedHeapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                219,
            ),
            unique_ptr_a8f9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<YoungUnifiedHeapTest_GenerationalBarrierV8ToCppGCReference_Test>,
                >(TestFactoryImpl::<
                    YoungUnifiedHeapTest_GenerationalBarrierV8ToCppGCReference_Test,
                >::internal_new_55d9f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl YoungUnifiedHeapTest_GenerationalBarrierV8ToCppGCReference_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { YoungUnifiedHeapTest::dtor(this as *mut YoungUnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8NoInitializingStoreBarrier_Test {
    pub base: YoungUnifiedHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8NoInitializingStoreBarrier_Test_vtable {
    pub destroy: unsafe fn(*mut YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8NoInitializingStoreBarrier_Test),
    pub delete: unsafe fn(*mut YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8NoInitializingStoreBarrier_Test),
    pub SetUp: unsafe fn(*mut YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8NoInitializingStoreBarrier_Test),
    pub TearDown: unsafe fn(*mut YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8NoInitializingStoreBarrier_Test),
    pub TestBody: unsafe fn(*mut YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8NoInitializingStoreBarrier_Test),
    pub Setup: unsafe fn(
        *mut YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8NoInitializingStoreBarrier_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8NoInitializingStoreBarrier_Test_VTABLE: rt::Const<(
    rt::VTable<YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8NoInitializingStoreBarrier_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8NoInitializingStoreBarrier_Test_vtable {
        destroy: YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8NoInitializingStoreBarrier_Test::dtor,
        delete: |p0| unsafe {
            YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8NoInitializingStoreBarrier_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8NoInitializingStoreBarrier_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8NoInitializingStoreBarrier_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        rt::local!(no_incremental_marking, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            no_incremental_marking,
            &raw mut (*v8_flags.p()).incremental_marking,
            false,
        );
        let _no_incremental_marking = rt::guard(no_incremental_marking);
        let mut local = Object::New(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        ));
        {
            rt::local!(expect_no_barrier, ExpectCppGCToV8NoGenerationalBarrier);
            ExpectCppGCToV8NoGenerationalBarrier::ctor(
                expect_no_barrier,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
            );
            let _expect_no_barrier = rt::guard(expect_no_barrier);
            let wrappable = MakeGarbageCollected_Wrappable_c235(
                WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                    this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
                ),
                &mut WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                &raw mut local,
            );
            MakeGarbageCollected_Wrappable_Wrappable_ref(
                WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                    this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
                ),
                wrappable,
            );
            MakeGarbageCollected_Wrappable_Wrappable(
                WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::allocation_handle(
                    this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
                ),
                wrappable,
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        YoungUnifiedHeapTest::ctor(this as *mut YoungUnifiedHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8NoInitializingStoreBarrier_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8NoInitializingStoreBarrier_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8NoInitializingStoreBarrier_Test_test_info_() {
    *YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8NoInitializingStoreBarrier_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cf4d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"YoungUnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GenerationalBarrierCppGCToV8NoInitializingStoreBarrier".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    244,
                );
                t_2.live()
            },
            GetTypeId_YoungUnifiedHeapTest(),
            SuiteApiResolver::<YoungUnifiedHeapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                244,
            ),
            SuiteApiResolver::<YoungUnifiedHeapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                244,
            ),
            unique_ptr_cf4d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8NoInitializingStoreBarrier_Test>,
                >(TestFactoryImpl::<
                    YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8NoInitializingStoreBarrier_Test,
                >::internal_new_f655e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8NoInitializingStoreBarrier_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { YoungUnifiedHeapTest::dtor(this as *mut YoungUnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceReset_Test {
    pub base: YoungUnifiedHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceReset_Test_vtable {
    pub destroy: unsafe fn(*mut YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceReset_Test),
    pub delete: unsafe fn(*mut YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceReset_Test),
    pub SetUp: unsafe fn(*mut YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceReset_Test),
    pub TearDown: unsafe fn(*mut YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceReset_Test),
    pub TestBody: unsafe fn(*mut YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceReset_Test),
    pub Setup: unsafe fn(
        *mut YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceReset_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceReset_Test_VTABLE: rt::Const<(
    rt::VTable<YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceReset_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceReset_Test_vtable {
        destroy: YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceReset_Test::dtor,
        delete: |p0| unsafe {
            YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceReset_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceReset_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceReset_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        rt::local!(no_incremental_marking, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            no_incremental_marking,
            &raw mut (*v8_flags.p()).incremental_marking,
            false,
        );
        let _no_incremental_marking = rt::guard(no_incremental_marking);
        rt::local!(wrappable_object, BasicPersistent<Wrappable, StrongPersistentPolicy>);
        BasicPersistent::<Wrappable, StrongPersistentPolicy>::internal_ctor_Wrappable_ptr_SourceLocation_224f0(
            wrappable_object,
            cppgc_MakeGarbageCollected_Wrappable_AllocationHandle_ref_336_299de(WithUnifiedHeap::<
                WithContextMixin<TestWithHeapInternals>,
            >::allocation_handle(
                this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8e27d.p() }),
        );
        let _wrappable_object = rt::guard(wrappable_object);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsHeapObjectYoung(BasicPersistent::<
                    Wrappable,
                    StrongPersistentPolicy,
                >::internal_Get_const_4bcfd(
                    wrappable_object
                ) as *mut rt::c_void)),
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
                            __data_: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            __size_: 65,
                            _of: std::marker::PhantomData,
                        },
                        272,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsHeapObjectYoung(wrappable_object.Get())".as_ptr(),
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
        TestWithHeapInternals::InvokeMemoryReducingMajorGCs(this as *mut TestWithHeapInternals);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"Wrappable::destructor_callcount".as_ptr(),
                &0,
                Wrappable_destructor_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                        274,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsHeapObjectOld(BasicPersistent::<
                    Wrappable,
                    StrongPersistentPolicy,
                >::internal_Get_const_4bcfd(
                    wrappable_object
                ) as *mut rt::c_void)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            __size_: 65,
                            _of: std::marker::PhantomData,
                        },
                        275,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsHeapObjectOld(wrappable_object.Get())".as_ptr(),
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
        {
            let _inner_handle_scope =
                rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                )));
            let local = Object::New(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ));
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Value::IsObject(Local::<Object>::op_arrow(
                        &raw const local,
                    )
                        as *const Value)),
                    expected_result: true,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_12, Message);
                        rt::temp!(t_15, basic_string<i8>);
                        rt::temp!(t_14, AssertHelper);
                        Message::ctor(t_12.p());
                        let a_13 = t_12.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_14.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                                __size_: 65,
                                _of: std::marker::PhantomData,
                            },
                            280,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_15.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"local->IsObject()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_15.live()
                            }),
                        );
                        AssertHelper::op_assign(t_14.live(), a_13);
                    }
                }
            }
            {
                rt::local!(expect_barrier, ExpectCppGCToV8GenerationalBarrierToFire);
                ExpectCppGCToV8GenerationalBarrierToFire::ctor(
                    expect_barrier,
                    WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                        this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                    ),
                    initializer_list::<usize> {
                        __begin_: &[ValueHelper::ValueAsAddress::<Object>(Local::<Object>::op_deref(&raw const local))]
                            as *const [usize; 1] as *const usize,
                        __size_: 1,
                    },
                );
                let _expect_barrier = rt::guard(expect_barrier);
                Wrappable::SetWrapper(
                    BasicPersistent::<Wrappable, StrongPersistentPolicy>::op_arrow(wrappable_object),
                    WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                        this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                    ),
                    local,
                );
            }
        }
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::CollectYoungGarbageWithoutEmbedderStack(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            heap_sweeping_type::kAtomic,
        );
        let local = BasicTracedReference::<Object>::Get(
            Wrappable::wrapper(BasicPersistent::<Wrappable, StrongPersistentPolicy>::op_arrow(wrappable_object))
                as *const BasicTracedReference<Object>,
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::IsObject(Local::<Object>::op_arrow(
                    &raw const local,
                ) as *const Value)),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_19, basic_string<i8>);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            __size_: 65,
                            _of: std::marker::PhantomData,
                        },
                        290,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_19.p(),
                                &raw const gtest_are_.assertion_result,
                                c"local->IsObject()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_19.live()
                        }),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        YoungUnifiedHeapTest::ctor(this as *mut YoungUnifiedHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceReset_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceReset_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceReset_Test_test_info_() {
    *YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceReset_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2f06);
        <basic_string<i8>>::ctor_0(t_1.p(), c"YoungUnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GenerationalBarrierCppGCToV8ReferenceReset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    264,
                );
                t_2.live()
            },
            GetTypeId_YoungUnifiedHeapTest(),
            SuiteApiResolver::<YoungUnifiedHeapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                264,
            ),
            SuiteApiResolver::<YoungUnifiedHeapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                264,
            ),
            unique_ptr_2f06::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceReset_Test>,
                >(TestFactoryImpl::<
                    YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceReset_Test,
                >::internal_new_aee48());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceReset_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { YoungUnifiedHeapTest::dtor(this as *mut YoungUnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceCopy_Test {
    pub base: YoungUnifiedHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceCopy_Test_vtable {
    pub destroy: unsafe fn(*mut YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceCopy_Test),
    pub delete: unsafe fn(*mut YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceCopy_Test),
    pub SetUp: unsafe fn(*mut YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceCopy_Test),
    pub TearDown: unsafe fn(*mut YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceCopy_Test),
    pub TestBody: unsafe fn(*mut YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceCopy_Test),
    pub Setup: unsafe fn(
        *mut YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceCopy_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceCopy_Test_VTABLE: rt::Const<(
    rt::VTable<YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceCopy_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceCopy_Test_vtable {
        destroy: YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceCopy_Test::dtor,
        delete: |p0| unsafe {
            YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceCopy_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceCopy_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceCopy_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        rt::local!(no_incremental_marking, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            no_incremental_marking,
            &raw mut (*v8_flags.p()).incremental_marking,
            false,
        );
        let _no_incremental_marking = rt::guard(no_incremental_marking);
        rt::local!(wrappable_object, BasicPersistent<Wrappable, StrongPersistentPolicy>);
        BasicPersistent::<Wrappable, StrongPersistentPolicy>::internal_ctor_Wrappable_ptr_SourceLocation_224f0(
            wrappable_object,
            cppgc_MakeGarbageCollected_Wrappable_AllocationHandle_ref_336_299de(WithUnifiedHeap::<
                WithContextMixin<TestWithHeapInternals>,
            >::allocation_handle(
                this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ae787.p() }),
        );
        let _wrappable_object = rt::guard(wrappable_object);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsHeapObjectYoung(BasicPersistent::<
                    Wrappable,
                    StrongPersistentPolicy,
                >::internal_Get_const_4bcfd(
                    wrappable_object
                ) as *mut rt::c_void)),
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
                            __data_: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            __size_: 65,
                            _of: std::marker::PhantomData,
                        },
                        301,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsHeapObjectYoung(wrappable_object.Get())".as_ptr(),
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
        TestWithHeapInternals::InvokeMemoryReducingMajorGCs(this as *mut TestWithHeapInternals);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"Wrappable::destructor_callcount".as_ptr(),
                &0,
                Wrappable_destructor_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                        303,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsHeapObjectOld(BasicPersistent::<
                    Wrappable,
                    StrongPersistentPolicy,
                >::internal_Get_const_4bcfd(
                    wrappable_object
                ) as *mut rt::c_void)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            __size_: 65,
                            _of: std::marker::PhantomData,
                        },
                        304,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsHeapObjectOld(wrappable_object.Get())".as_ptr(),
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
        {
            let _inner_handle_scope =
                rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                )));
            let local = Object::New(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ));
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Value::IsObject(Local::<Object>::op_arrow(
                        &raw const local,
                    )
                        as *const Value)),
                    expected_result: true,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_12, Message);
                        rt::temp!(t_15, basic_string<i8>);
                        rt::temp!(t_14, AssertHelper);
                        Message::ctor(t_12.p());
                        let a_13 = t_12.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_14.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                                __size_: 65,
                                _of: std::marker::PhantomData,
                            },
                            309,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_15.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"local->IsObject()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_15.live()
                            }),
                        );
                        AssertHelper::op_assign(t_14.live(), a_13);
                    }
                }
            }
            let another_wrappable_object: *mut Wrappable;
            {
                // Assign to young host and expect no barrier.
                rt::local!(expect_no_barrier, ExpectCppGCToV8NoGenerationalBarrier);
                ExpectCppGCToV8NoGenerationalBarrier::ctor(
                    expect_no_barrier,
                    WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                        this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                    ),
                );
                let _expect_no_barrier = rt::guard(expect_no_barrier);
                another_wrappable_object =
                    cppgc_MakeGarbageCollected_Wrappable_AllocationHandle_ref_336_299de(WithUnifiedHeap::<
                        WithContextMixin<TestWithHeapInternals>,
                    >::allocation_handle(
                        this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
                    ));
                Wrappable::SetWrapper(
                    another_wrappable_object,
                    WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                        this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                    ),
                    local,
                );
            }
            {
                // Assign to old object using TracedReference::operator= and expect
                // the barrier to trigger.
                rt::local!(expect_barrier, ExpectCppGCToV8GenerationalBarrierToFire);
                ExpectCppGCToV8GenerationalBarrierToFire::ctor(
                    expect_barrier,
                    WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                        this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                    ),
                    initializer_list::<usize> {
                        __begin_: &[ValueHelper::ValueAsAddress::<Object>(Local::<Object>::op_deref(&raw const local))]
                            as *const [usize; 1] as *const usize,
                        __size_: 1,
                    },
                );
                let _expect_barrier = rt::guard(expect_barrier);
                Wrappable::local_op_assign_Wrappable_ref_336f0(
                    BasicPersistent::<Wrappable, StrongPersistentPolicy>::op_deref(wrappable_object),
                    another_wrappable_object,
                );
            }
        }
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::CollectYoungGarbageWithoutEmbedderStack(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            heap_sweeping_type::kAtomic,
        );
        let local = BasicTracedReference::<Object>::Get(
            Wrappable::wrapper(BasicPersistent::<Wrappable, StrongPersistentPolicy>::op_arrow(wrappable_object))
                as *const BasicTracedReference<Object>,
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::IsObject(Local::<Object>::op_arrow(
                    &raw const local,
                ) as *const Value)),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_19, basic_string<i8>);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            __size_: 65,
                            _of: std::marker::PhantomData,
                        },
                        330,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_19.p(),
                                &raw const gtest_are_.assertion_result,
                                c"local->IsObject()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_19.live()
                        }),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        YoungUnifiedHeapTest::ctor(this as *mut YoungUnifiedHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceCopy_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceCopy_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceCopy_Test_test_info_() {
    *YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceCopy_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_95d9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"YoungUnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GenerationalBarrierCppGCToV8ReferenceCopy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    293,
                );
                t_2.live()
            },
            GetTypeId_YoungUnifiedHeapTest(),
            SuiteApiResolver::<YoungUnifiedHeapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                293,
            ),
            SuiteApiResolver::<YoungUnifiedHeapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                293,
            ),
            unique_ptr_95d9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceCopy_Test>,
                >(TestFactoryImpl::<
                    YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceCopy_Test,
                >::internal_new_0d2ba());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceCopy_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { YoungUnifiedHeapTest::dtor(this as *mut YoungUnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceMove_Test {
    pub base: YoungUnifiedHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceMove_Test_vtable {
    pub destroy: unsafe fn(*mut YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceMove_Test),
    pub delete: unsafe fn(*mut YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceMove_Test),
    pub SetUp: unsafe fn(*mut YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceMove_Test),
    pub TearDown: unsafe fn(*mut YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceMove_Test),
    pub TestBody: unsafe fn(*mut YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceMove_Test),
    pub Setup: unsafe fn(
        *mut YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceMove_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceMove_Test_VTABLE: rt::Const<(
    rt::VTable<YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceMove_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceMove_Test_vtable {
        destroy: YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceMove_Test::dtor,
        delete: |p0| unsafe {
            YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceMove_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceMove_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceMove_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        rt::local!(no_incremental_marking, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            no_incremental_marking,
            &raw mut (*v8_flags.p()).incremental_marking,
            false,
        );
        let _no_incremental_marking = rt::guard(no_incremental_marking);
        rt::local!(wrappable_object, BasicPersistent<Wrappable, StrongPersistentPolicy>);
        BasicPersistent::<Wrappable, StrongPersistentPolicy>::internal_ctor_Wrappable_ptr_SourceLocation_224f0(
            wrappable_object,
            cppgc_MakeGarbageCollected_Wrappable_AllocationHandle_ref_336_299de(WithUnifiedHeap::<
                WithContextMixin<TestWithHeapInternals>,
            >::allocation_handle(
                this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cd46e.p() }),
        );
        let _wrappable_object = rt::guard(wrappable_object);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsHeapObjectYoung(BasicPersistent::<
                    Wrappable,
                    StrongPersistentPolicy,
                >::internal_Get_const_4bcfd(
                    wrappable_object
                ) as *mut rt::c_void)),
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
                            __data_: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            __size_: 65,
                            _of: std::marker::PhantomData,
                        },
                        341,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsHeapObjectYoung(wrappable_object.Get())".as_ptr(),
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
        TestWithHeapInternals::InvokeMemoryReducingMajorGCs(this as *mut TestWithHeapInternals);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"Wrappable::destructor_callcount".as_ptr(),
                &0,
                Wrappable_destructor_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                        343,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsHeapObjectOld(BasicPersistent::<
                    Wrappable,
                    StrongPersistentPolicy,
                >::internal_Get_const_4bcfd(
                    wrappable_object
                ) as *mut rt::c_void)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            __size_: 65,
                            _of: std::marker::PhantomData,
                        },
                        344,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsHeapObjectOld(wrappable_object.Get())".as_ptr(),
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
        {
            let _inner_handle_scope =
                rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                )));
            let local = Object::New(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ));
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Value::IsObject(Local::<Object>::op_arrow(
                        &raw const local,
                    )
                        as *const Value)),
                    expected_result: true,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_12, Message);
                        rt::temp!(t_15, basic_string<i8>);
                        rt::temp!(t_14, AssertHelper);
                        Message::ctor(t_12.p());
                        let a_13 = t_12.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_14.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                                __size_: 65,
                                _of: std::marker::PhantomData,
                            },
                            349,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_15.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"local->IsObject()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_15.live()
                            }),
                        );
                        AssertHelper::op_assign(t_14.live(), a_13);
                    }
                }
            }
            let another_wrappable_object: *mut Wrappable;
            {
                // Assign to young host and expect no barrier.
                rt::local!(expect_no_barrier, ExpectCppGCToV8NoGenerationalBarrier);
                ExpectCppGCToV8NoGenerationalBarrier::ctor(
                    expect_no_barrier,
                    WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                        this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                    ),
                );
                let _expect_no_barrier = rt::guard(expect_no_barrier);
                another_wrappable_object =
                    cppgc_MakeGarbageCollected_Wrappable_AllocationHandle_ref_336_299de(WithUnifiedHeap::<
                        WithContextMixin<TestWithHeapInternals>,
                    >::allocation_handle(
                        this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
                    ));
                Wrappable::SetWrapper(
                    another_wrappable_object,
                    WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                        this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                    ),
                    local,
                );
            }
            {
                // Assign to old object using TracedReference::operator= and expect
                // the barrier to trigger.
                rt::local!(expect_barrier, ExpectCppGCToV8GenerationalBarrierToFire);
                ExpectCppGCToV8GenerationalBarrierToFire::ctor(
                    expect_barrier,
                    WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                        this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                    ),
                    initializer_list::<usize> {
                        __begin_: &[ValueHelper::ValueAsAddress::<Object>(Local::<Object>::op_deref(&raw const local))]
                            as *const [usize; 1] as *const usize,
                        __size_: 1,
                    },
                );
                let _expect_barrier = rt::guard(expect_barrier);
                Wrappable::local_op_assign_Wrappable_ref_43058(
                    BasicPersistent::<Wrappable, StrongPersistentPolicy>::op_deref(wrappable_object),
                    another_wrappable_object,
                );
            }
        }
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::CollectYoungGarbageWithoutEmbedderStack(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            heap_sweeping_type::kAtomic,
        );
        let local = BasicTracedReference::<Object>::Get(
            Wrappable::wrapper(BasicPersistent::<Wrappable, StrongPersistentPolicy>::op_arrow(wrappable_object))
                as *const BasicTracedReference<Object>,
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::IsObject(Local::<Object>::op_arrow(
                    &raw const local,
                ) as *const Value)),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_19, basic_string<i8>);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            __size_: 65,
                            _of: std::marker::PhantomData,
                        },
                        370,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_19.p(),
                                &raw const gtest_are_.assertion_result,
                                c"local->IsObject()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_19.live()
                        }),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        YoungUnifiedHeapTest::ctor(this as *mut YoungUnifiedHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceMove_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceMove_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceMove_Test_test_info_() {
    *YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceMove_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_452c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"YoungUnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GenerationalBarrierCppGCToV8ReferenceMove".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    333,
                );
                t_2.live()
            },
            GetTypeId_YoungUnifiedHeapTest(),
            SuiteApiResolver::<YoungUnifiedHeapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                333,
            ),
            SuiteApiResolver::<YoungUnifiedHeapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                333,
            ),
            unique_ptr_452c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceMove_Test>,
                >(TestFactoryImpl::<
                    YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceMove_Test,
                >::internal_new_5e9cd());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl YoungUnifiedHeapTest_GenerationalBarrierCppGCToV8ReferenceMove_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { YoungUnifiedHeapTest::dtor(this as *mut YoungUnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTest_Regress_513324065_Test {
    pub base: YoungUnifiedHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTest_Regress_513324065_Test_vtable {
    pub destroy: unsafe fn(*mut YoungUnifiedHeapTest_Regress_513324065_Test),
    pub delete: unsafe fn(*mut YoungUnifiedHeapTest_Regress_513324065_Test),
    pub SetUp: unsafe fn(*mut YoungUnifiedHeapTest_Regress_513324065_Test),
    pub TearDown: unsafe fn(*mut YoungUnifiedHeapTest_Regress_513324065_Test),
    pub TestBody: unsafe fn(*mut YoungUnifiedHeapTest_Regress_513324065_Test),
    pub Setup: unsafe fn(*mut YoungUnifiedHeapTest_Regress_513324065_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static YoungUnifiedHeapTest_Regress_513324065_Test_VTABLE: rt::Const<(
    rt::VTable<YoungUnifiedHeapTest_Regress_513324065_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: YoungUnifiedHeapTest_Regress_513324065_Test_vtable {
        destroy: YoungUnifiedHeapTest_Regress_513324065_Test::dtor,
        delete: |p0| unsafe {
            YoungUnifiedHeapTest_Regress_513324065_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: YoungUnifiedHeapTest_Regress_513324065_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl YoungUnifiedHeapTest_Regress_513324065_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // TracedNodeBlock::kMinCapacity is 256 on 64-bit, 1 on ASAN.
        // With 1200 handles we'll have at least two blocks.
        let kNumHandles: usize = 1200;
        let mut handles = vector_TracedReference_Object::new();
        let _handles = rt::guard(&raw mut handles);
        vector_TracedReference_Object::__Cr_reserve_usize_976d8(&raw mut handles, kNumHandles);
        let i_isolate = WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        ) as *mut crate::src::execution::isolate::Isolate;
        let traced_handles = crate::src::execution::isolate::Isolate::traced_handles(i_isolate);
        let initial_used_nodes = TracedHandles::used_node_count(traced_handles);
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )));
            for _ in 0..kNumHandles {
                let obj = Object::New(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ));
                vector_TracedReference_Object::emplace_back_Isolate_ptr_Local_Object_ref(
                    &raw mut handles,
                    WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                        this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                    ),
                    obj,
                );
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"initial_used_nodes + kNumHandles".as_ptr(),
                c"traced_handles->used_node_count()".as_ptr(),
                &initial_used_nodes.wrapping_add(kNumHandles),
                &TracedHandles::used_node_count(traced_handles),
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
                        c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                        393,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // Trigger a minor GC.
        WithUnifiedHeap::<WithContextMixin<TestWithHeapInternals>>::CollectYoungGarbageWithoutEmbedderStack(
            this as *mut WithUnifiedHeap<WithContextMixin<TestWithHeapInternals>>,
            heap_sweeping_type::kAtomic,
        );
        // We expect all handles to be reset because they were all unreachable.
        let used_after_gc = TracedHandles::used_node_count(traced_handles);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"initial_used_nodes".as_ptr(),
                c"used_after_gc".as_ptr(),
                &raw const initial_used_nodes,
                &raw const used_after_gc,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                        401,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        YoungUnifiedHeapTest::ctor(this as *mut YoungUnifiedHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const YoungUnifiedHeapTest_Regress_513324065_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static YoungUnifiedHeapTest_Regress_513324065_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_YoungUnifiedHeapTest_Regress_513324065_Test_test_info_() {
    *YoungUnifiedHeapTest_Regress_513324065_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_179f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"YoungUnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Regress_513324065".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    373,
                );
                t_2.live()
            },
            GetTypeId_YoungUnifiedHeapTest(),
            SuiteApiResolver::<YoungUnifiedHeapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                373,
            ),
            SuiteApiResolver::<YoungUnifiedHeapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                373,
            ),
            unique_ptr_179f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<YoungUnifiedHeapTest_Regress_513324065_Test>>(
                    TestFactoryImpl::<YoungUnifiedHeapTest_Regress_513324065_Test>::internal_new_30b9a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl YoungUnifiedHeapTest_Regress_513324065_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { YoungUnifiedHeapTest::dtor(this as *mut YoungUnifiedHeapTest); }
}
