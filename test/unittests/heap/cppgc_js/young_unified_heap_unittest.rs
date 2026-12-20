// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc

use crate::include::cppgc::allocation::{
    CanContainMixins, MakeGarbageCollectedTraitInternalAllocationDispatcher, make_garbage_collected,
    make_garbage_collected_3, make_garbage_collected_5,
};
use crate::include::cppgc::heap::HeapSweepingType;
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_cppgc::TraceTrait;
use crate::include::v8_internal::ValueHelper;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_object::Object;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_traced_handle::{BasicTracedReference, TracedReference};
use crate::include::v8_value::Value;
use crate::lib::algorithm::{includes, set_intersection};
use crate::lib::functional::less;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::back_inserter;
use crate::lib::memory::{
    UniquePtrYoungUnifiedHeapTestCollectUnreachableCppGCObjectTest,
    UniquePtrYoungUnifiedHeapTestFindingCppGCToV8ReferenceTest,
    UniquePtrYoungUnifiedHeapTestFindingV8ToCppGCReferenceTest,
    UniquePtrYoungUnifiedHeapTestGenerationalBarrierCppGCToV8NoInitializingStoreBarrierTest,
    UniquePtrYoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceCopyTest,
    UniquePtrYoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceMoveTest,
    UniquePtrYoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceResetTest,
    UniquePtrYoungUnifiedHeapTestGenerationalBarrierV8ToCppGCReferenceTest, UniquePtrYoungUnifiedHeapTestOnlyGCTest,
    UniquePtrYoungUnifiedHeapTestRegress513324065Test, allocator, make_unique,
};
use crate::lib::set::SetUsizeAllocator;
use crate::lib::source_location::source_location;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{TreeConstIteratorUsize, __tree_node};
use crate::lib::vector::{VectorElementOfImplCorpusTypeAllocator, VectorObjectTracedReferenceAllocator};
use crate::samples::cppgc::hello_world::Destroy;
use crate::src::api::api::Utils;
use crate::src::execution::isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::inspector::v8_console::Construct;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::slots::{FullObjectSlot, SlotBaseFullObjectSlot};
use crate::src::objects::string::New;
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::include::cppgc::allocation::make_garbage_collected_wrappable;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_128_VALUE, SOURCE_LOCATION_IMPL_30_VALUE, SOURCE_LOCATION_IMPL_330_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ge_usize_usize;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_young_unified_heap_test;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest;
use crate::test_::unittests::heap::cppgc_js::unified_heap_utils::{WithUnifiedHeapVtable, WrapperHelper};
use crate::test_::unittests::heap::heap_utils::WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin;
use crate::test_::unittests::test_utils::{WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithCppHeap};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

pub unsafe fn is_heap_object_young(obj: *mut rt::c_void) -> bool {
    HeapObjectHeader::is_young(HeapObjectHeader::from_object(obj))
}

pub unsafe fn is_heap_object_old(obj: *mut rt::c_void) -> bool { !is_heap_object_young(obj) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Wrappable {
    pub wrapper: TracedReference<Object>,
}

impl Wrappable {
    #[inline]
    pub unsafe fn new() -> Self { Self { wrapper: TracedReference::<Object>::new() } }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, local: Local<Object>) {
        TracedReference::<Object>::construct_with_isolate(&raw mut (*this).wrapper, isolate, local);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        TracedReference::<Object>::construct_copy(&raw mut (*this).wrapper, &raw const (*p1).wrapper);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        TracedReference::<Object>::construct_move(&raw mut (*this).wrapper, &raw mut (*p1).wrapper);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        TracedReference::<Object>::assign_rhs(&raw mut (*this).wrapper, &raw const (*p1).wrapper);
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        TracedReference::<Object>::assign_move(&raw mut (*this).wrapper, &raw mut (*p1).wrapper);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { *DESTRUCTOR_CALLCOUNT.p() = (*DESTRUCTOR_CALLCOUNT.p()).wrapping_add(1); }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace_object::<TracedReference<Object>, TraceTrait<TracedReference<Object>>>(
            visitor,
            &raw const (*this).wrapper,
        );
    }

    #[inline]
    pub unsafe fn set_wrapper(this: *mut Self, isolate: *mut Isolate, wrapper: Local<Object>) {
        TracedReference::<Object>::reset(&raw mut (*this).wrapper, isolate, &raw const wrapper);
    }

    #[inline]
    pub unsafe fn wrapper(this: *mut Self) -> *mut TracedReference<Object> { &raw mut (*this).wrapper }
}

impl New for Wrappable {
    #[inline(always)]
    unsafe fn new() -> Self { Wrappable::new() }
}

impl Construct<Isolate, Local<Object>> for Wrappable {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, isolate: *mut Isolate, local: Local<Object>) {
        Wrappable::construct(this, isolate, local)
    }
}

impl unified_heap_snapshot_unittest::Construct<Wrappable> for Wrappable {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: *mut Self) { Wrappable::construct_move(this, p1) }
}

impl Destroy for Wrappable {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Wrappable::destroy(this) }
}

pub static DESTRUCTOR_CALLCOUNT: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinorMSEnabler {
    pub minor_ms: FlagScope<bool>,
    pub cppgc_young_generation: FlagScope<bool>,
}

impl MinorMSEnabler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FlagScope::<bool>::destroy(&raw mut (*this).cppgc_young_generation);
        FlagScope::<bool>::destroy(&raw mut (*this).minor_ms);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { minor_ms: rt::room!(FlagScope<bool>), cppgc_young_generation: rt::room!(FlagScope<bool>) };
        FlagScope::<bool>::construct(&raw mut this.minor_ms, &raw mut (*V8_FLAGS.p()).minor_ms, true);
        FlagScope::<bool>::construct(
            &raw mut this.cppgc_young_generation,
            &raw mut (*V8_FLAGS.p()).cppgc_young_generation,
            true,
        );
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungWrapperCollector {
    pub base: RootVisitor,
    pub all_young_wrappers: SetUsizeAllocator,
}

impl YoungWrapperCollector {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut RootVisitor) = RootVisitor::new();
        (*this).base.vptr = &raw const YOUNG_WRAPPER_COLLECTOR_VTABLE.0.0.slots as *const rt::Table;
        SetUsizeAllocator::construct(&raw mut (*this).all_young_wrappers);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const YOUNG_WRAPPER_COLLECTOR_VTABLE.0.0.slots as *const rt::Table;
        SetUsizeAllocator::destroy(&raw mut (*this).all_young_wrappers);
        RootVisitor::destroy(this as *mut RootVisitor);
    }

    #[inline]
    pub unsafe fn visit_root_pointers(
        this: *mut Self,
        root: Root,
        p2: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let mut p = start;
        while p.base.lt(end.base) {
            SetUsizeAllocator::insert_2(&raw mut (*this).all_young_wrappers, p.base.location());
            SlotBaseFullObjectSlot::inc_2(&raw mut p.base);
        }
    }

    #[inline]
    pub unsafe fn get_wrappers(ret: *mut SetUsizeAllocator, this: *mut Self) {
        SetUsizeAllocator::construct_move(ret, &raw mut (*this).all_young_wrappers);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungWrapperCollectorVtable {
    pub destroy: unsafe fn(*mut YoungWrapperCollector),
    pub delete: unsafe fn(*mut YoungWrapperCollector),
    pub visit_root_pointers: unsafe fn(*mut YoungWrapperCollector, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut YoungWrapperCollector, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut YoungWrapperCollector, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut YoungWrapperCollector, usize, usize),
    pub synchronize: unsafe fn(*mut YoungWrapperCollector, u32),
    pub collector: unsafe fn(*const YoungWrapperCollector) -> i32,
}

impl rt::Destroy for YoungWrapperCollector {
    #[inline(always)]
    unsafe fn destroy(this: *mut YoungWrapperCollector) { YoungWrapperCollector::destroy(this) }
}

pub static YOUNG_WRAPPER_COLLECTOR_VTABLE: rt::Const<(rt::VTable<YoungWrapperCollectorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: YoungWrapperCollectorVtable {
            destroy: YoungWrapperCollector::destroy,
            delete: |p0| unsafe {
                YoungWrapperCollector::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                YoungWrapperCollector::visit_root_pointers(
                    p0,
                    Root::root(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                RootVisitor::visit_root_pointer(p0 as *mut RootVisitor, Root::root(p1), p2, rt::same_bytes(p3))
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                RootVisitor::visit_compressed_root_pointers(
                    p0 as *mut RootVisitor,
                    Root::root(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                RootVisitor::visit_running_code(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe { RootVisitor::synchronize(p0 as *mut RootVisitor, SyncTag::sync_tag(p1)) },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpectCppGCToV8GenerationalBarrierToFire {
    pub isolate: *mut isolate::Isolate,
    pub expected_wrappers: SetUsizeAllocator,
    pub young_wrappers_before: SetUsizeAllocator,
}

impl ExpectCppGCToV8GenerationalBarrierToFire {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, expected_wrappers: initializer_list<usize>) {
        (*this).isolate = isolate as *mut isolate::Isolate;
        SetUsizeAllocator::construct_with_il_2(
            &raw mut (*this).expected_wrappers,
            expected_wrappers,
            rt::zeroed!(less<usize>),
        );
        SetUsizeAllocator::construct(&raw mut (*this).young_wrappers_before);
        rt::object!(visitor = YoungWrapperCollector::construct());
        TracedHandles::iterate_young_roots_with_old_hosts_for_testing(
            isolate::Isolate::traced_handles((*this).isolate),
            visitor as *mut RootVisitor,
        );
        {
            rt::temp!(t, SetUsizeAllocator);
            YoungWrapperCollector::get_wrappers(t.p(), visitor);
            SetUsizeAllocator::assign_move(&raw mut (*this).young_wrappers_before, t.live());
        }
        rt::scoped!(VectorElementOfImplCorpusTypeAllocator, diff = VectorElementOfImplCorpusTypeAllocator::new());
        set_intersection::<TreeConstIteratorUsize, usize>(
            SetUsizeAllocator::begin(&raw mut (*this).young_wrappers_before),
            SetUsizeAllocator::end(&raw mut (*this).young_wrappers_before),
            SetUsizeAllocator::begin(&raw mut (*this).expected_wrappers),
            SetUsizeAllocator::end(&raw mut (*this).expected_wrappers),
            back_inserter::<VectorElementOfImplCorpusTypeAllocator>(&raw mut diff),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(VectorElementOfImplCorpusTypeAllocator::empty(
                        &raw const diff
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
                            __data: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        114,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"diff.empty()".as_ptr(),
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        {
            rt::object!(visitor = YoungWrapperCollector::construct());
            TracedHandles::iterate_young_roots_with_old_hosts_for_testing(
                isolate::Isolate::traced_handles((*this).isolate),
                visitor as *mut RootVisitor,
            );
            let mut young_wrappers_after = rt::room!(SetUsizeAllocator);
            YoungWrapperCollector::get_wrappers(&raw mut young_wrappers_after, visitor);
            let _young_wrappers_after = rt::guard(&raw mut young_wrappers_after);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_usize_usize(
                    &raw mut gtest_ar,
                    c"young_wrappers_after.size()".as_ptr(),
                    c"young_wrappers_before_.size()".as_ptr(),
                    &SetUsizeAllocator::size(&raw const young_wrappers_after),
                    &SetUsizeAllocator::size(&raw const (*this).young_wrappers_before),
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
                            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            122,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(includes::<usize>(
                            SetUsizeAllocator::begin_const(&raw const young_wrappers_after),
                            SetUsizeAllocator::end_const(&raw const young_wrappers_after),
                            SetUsizeAllocator::begin(&raw mut (*this).expected_wrappers),
                            SetUsizeAllocator::end(&raw mut (*this).expected_wrappers)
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
                                __data: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                                __size: 65,
                                _of: std::marker::PhantomData,
                            },
                            126,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"std::includes(young_wrappers_after.begin(), young_wrappers_after.end(), expected_wrappers_.begin(), expected_wrappers_.end())".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"expected_wrappers_.size()".as_ptr(),
                    c"young_wrappers_after.size() - young_wrappers_before_.size()".as_ptr(),
                    &SetUsizeAllocator::size(&raw const (*this).expected_wrappers),
                    &SetUsizeAllocator::size(&raw const young_wrappers_after)
                        .wrapping_sub(SetUsizeAllocator::size(&raw const (*this).young_wrappers_before)),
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
                            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            128,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        SetUsizeAllocator::destroy(&raw mut (*this).young_wrappers_before);
        SetUsizeAllocator::destroy(&raw mut (*this).expected_wrappers);
    }
}

impl rt::Destroy for ExpectCppGCToV8GenerationalBarrierToFire {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpectCppGCToV8GenerationalBarrierToFire) {
        ExpectCppGCToV8GenerationalBarrierToFire::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpectCppGCToV8NoGenerationalBarrier {
    pub isolate: *mut isolate::Isolate,
    pub young_wrappers_before: SetUsizeAllocator,
}

impl ExpectCppGCToV8NoGenerationalBarrier {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate as *mut isolate::Isolate;
        SetUsizeAllocator::construct(&raw mut (*this).young_wrappers_before);
        rt::object!(visitor = YoungWrapperCollector::construct());
        TracedHandles::iterate_young_roots_with_old_hosts_for_testing(
            isolate::Isolate::traced_handles((*this).isolate),
            visitor as *mut RootVisitor,
        );
        {
            rt::temp!(t, SetUsizeAllocator);
            YoungWrapperCollector::get_wrappers(t.p(), visitor);
            SetUsizeAllocator::assign_move(&raw mut (*this).young_wrappers_before, t.live());
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        {
            rt::object!(visitor = YoungWrapperCollector::construct());
            TracedHandles::iterate_young_roots_with_old_hosts_for_testing(
                isolate::Isolate::traced_handles((*this).isolate),
                visitor as *mut RootVisitor,
            );
            let mut young_wrappers_after = rt::room!(SetUsizeAllocator);
            YoungWrapperCollector::get_wrappers(&raw mut young_wrappers_after, visitor);
            let _young_wrappers_after = rt::guard(&raw mut young_wrappers_after);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_set::<usize, __tree_node<usize, usize>>(
                    &raw mut gtest_ar,
                    c"young_wrappers_before_".as_ptr(),
                    c"young_wrappers_after".as_ptr(),
                    &raw const (*this).young_wrappers_before,
                    &raw const young_wrappers_after,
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
                            c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            152,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        SetUsizeAllocator::destroy(&raw mut (*this).young_wrappers_before);
    }
}

impl rt::Destroy for ExpectCppGCToV8NoGenerationalBarrier {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpectCppGCToV8NoGenerationalBarrier) {
        ExpectCppGCToV8NoGenerationalBarrier::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTest {
    pub base_with_unified_heap: WithUnifiedHeapVtable<
        WithContextMixinVtable<
            WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
        >,
    >,
    pub base_minor_ms_enabler: MinorMSEnabler,
}

impl YoungUnifiedHeapTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::destroy(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>);
        MinorMSEnabler::destroy(&raw mut (*this).base_minor_ms_enabler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).base_minor_ms_enabler = MinorMSEnabler::new();
        WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::construct(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>);
        *(this as *mut *const rt::Table) = &raw const YOUNG_UNIFIED_HEAP_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Enable young generation flag and run GC. After the first run the heap
        // will enable minor GC.
        WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::collect_garbage_without_embedder_stack(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>, HeapSweepingType::Atomic);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTestVtable {
    pub destroy: unsafe fn(*mut YoungUnifiedHeapTest),
    pub delete: unsafe fn(*mut YoungUnifiedHeapTest),
    pub set_up: unsafe fn(*mut YoungUnifiedHeapTest),
    pub tear_down: unsafe fn(*mut YoungUnifiedHeapTest),
    pub test_body: unsafe fn(*mut YoungUnifiedHeapTest),
    pub setup: unsafe fn(*mut YoungUnifiedHeapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static YOUNG_UNIFIED_HEAP_TEST_VTABLE: rt::Const<(rt::VTable<YoungUnifiedHeapTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: YoungUnifiedHeapTestVtable {
            destroy: YoungUnifiedHeapTest::destroy,
            delete: |p0| unsafe {
                YoungUnifiedHeapTest::destroy(p0);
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
pub struct YoungUnifiedHeapTestOnlyGCTest {
    pub base: YoungUnifiedHeapTest,
}

impl YoungUnifiedHeapTestOnlyGCTest {
    pub unsafe fn test_body(this: *mut Self) {
        WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::collect_young_garbage_with_embedder_stack(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>, HeapSweepingType::Atomic);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrYoungUnifiedHeapTestOnlyGCTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"YoungUnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OnlyGC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_young_unified_heap_test(),
            SuiteApiResolver::<YoungUnifiedHeapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                171,
            ),
            SuiteApiResolver::<YoungUnifiedHeapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                171,
            ),
            UniquePtrYoungUnifiedHeapTestOnlyGCTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<YoungUnifiedHeapTestOnlyGCTest>>(
                    TestFactoryImplVtable::<YoungUnifiedHeapTestOnlyGCTest>::new_young_unified_heap_test_only_gc_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl YoungUnifiedHeapTestOnlyGCTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        YoungUnifiedHeapTest::construct(this as *mut YoungUnifiedHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const YOUNG_UNIFIED_HEAP_TEST_ONLY_GC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { YoungUnifiedHeapTest::destroy(this as *mut YoungUnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTestOnlyGCTestVtable {
    pub destroy: unsafe fn(*mut YoungUnifiedHeapTestOnlyGCTest),
    pub delete: unsafe fn(*mut YoungUnifiedHeapTestOnlyGCTest),
    pub set_up: unsafe fn(*mut YoungUnifiedHeapTestOnlyGCTest),
    pub tear_down: unsafe fn(*mut YoungUnifiedHeapTestOnlyGCTest),
    pub test_body: unsafe fn(*mut YoungUnifiedHeapTestOnlyGCTest),
    pub setup: unsafe fn(*mut YoungUnifiedHeapTestOnlyGCTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static YOUNG_UNIFIED_HEAP_TEST_ONLY_GC_TEST_VTABLE: rt::Const<(rt::VTable<YoungUnifiedHeapTestOnlyGCTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: YoungUnifiedHeapTestOnlyGCTestVtable {
            destroy: YoungUnifiedHeapTestOnlyGCTest::destroy,
            delete: |p0| unsafe {
                YoungUnifiedHeapTestOnlyGCTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: YoungUnifiedHeapTestOnlyGCTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTestCollectUnreachableCppGCObjectTest {
    pub base: YoungUnifiedHeapTest,
}

impl YoungUnifiedHeapTestCollectUnreachableCppGCObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        make_garbage_collected::<Wrappable, MakeGarbageCollectedTraitInternalAllocationDispatcher<Wrappable, { CanContainMixins::No as i32 }>, 0>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>));
        let api_object = WrapperHelper::create_wrapper(WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::context_test_with_heap_internals(this as *const WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>), std::ptr::null_mut::<rt::c_void>(), std::ptr::null::<i8>());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(api_object.base.base.is_empty()),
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
                            __data: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        177,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"api_object.IsEmpty()".as_ptr(),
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
        *DESTRUCTOR_CALLCOUNT.p() = 0;
        WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::collect_young_garbage_without_embedder_stack(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>, HeapSweepingType::Atomic);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"Wrappable::destructor_callcount".as_ptr(),
                &1,
                DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                        181,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static YOUNG_UNIFIED_HEAP_TEST_COLLECT_UNREACHABLE_CPP_GC_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_young_unified_heap_test_collect_unreachable_cpp_gc_object_test_test_info() {
    *YOUNG_UNIFIED_HEAP_TEST_COLLECT_UNREACHABLE_CPP_GC_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrYoungUnifiedHeapTestCollectUnreachableCppGCObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"YoungUnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CollectUnreachableCppGCObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_young_unified_heap_test(),
            SuiteApiResolver::<YoungUnifiedHeapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                173,
            ),
            SuiteApiResolver::<YoungUnifiedHeapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                173,
            ),
            UniquePtrYoungUnifiedHeapTestCollectUnreachableCppGCObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<YoungUnifiedHeapTestCollectUnreachableCppGCObjectTest>>(TestFactoryImplVtable::<YoungUnifiedHeapTestCollectUnreachableCppGCObjectTest>::new_young_unified_heap_test_collect_unreachable_cpp_gc_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl YoungUnifiedHeapTestCollectUnreachableCppGCObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        YoungUnifiedHeapTest::construct(this as *mut YoungUnifiedHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const YOUNG_UNIFIED_HEAP_TEST_COLLECT_UNREACHABLE_CPP_GC_OBJECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { YoungUnifiedHeapTest::destroy(this as *mut YoungUnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTestCollectUnreachableCppGCObjectTestVtable {
    pub destroy: unsafe fn(*mut YoungUnifiedHeapTestCollectUnreachableCppGCObjectTest),
    pub delete: unsafe fn(*mut YoungUnifiedHeapTestCollectUnreachableCppGCObjectTest),
    pub set_up: unsafe fn(*mut YoungUnifiedHeapTestCollectUnreachableCppGCObjectTest),
    pub tear_down: unsafe fn(*mut YoungUnifiedHeapTestCollectUnreachableCppGCObjectTest),
    pub test_body: unsafe fn(*mut YoungUnifiedHeapTestCollectUnreachableCppGCObjectTest),
    pub setup:
        unsafe fn(*mut YoungUnifiedHeapTestCollectUnreachableCppGCObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static YOUNG_UNIFIED_HEAP_TEST_COLLECT_UNREACHABLE_CPP_GC_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<YoungUnifiedHeapTestCollectUnreachableCppGCObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: YoungUnifiedHeapTestCollectUnreachableCppGCObjectTestVtable {
        destroy: YoungUnifiedHeapTestCollectUnreachableCppGCObjectTest::destroy,
        delete: |p0| unsafe {
            YoungUnifiedHeapTestCollectUnreachableCppGCObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: YoungUnifiedHeapTestCollectUnreachableCppGCObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTestFindingV8ToCppGCReferenceTest {
    pub base: YoungUnifiedHeapTest,
}

impl YoungUnifiedHeapTestFindingV8ToCppGCReferenceTest {
    pub unsafe fn test_body(this: *mut Self) {
        let wrappable_object = make_garbage_collected::<Wrappable, MakeGarbageCollectedTraitInternalAllocationDispatcher<Wrappable, { CanContainMixins::No as i32 }>, 0>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>));
        let api_object = WrapperHelper::create_wrapper(WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::context_test_with_heap_internals(this as *const WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>), wrappable_object as *mut rt::c_void, std::ptr::null::<i8>());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(api_object.base.base.is_empty()),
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
                            __data: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        189,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"api_object.IsEmpty()".as_ptr(),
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
        // With direct locals, api_object may be invalid after a stackless GC.
        let handle_api_object = Utils::open_indirect_handle_object(Local::<Object>::deref(&raw const api_object));
        *DESTRUCTOR_CALLCOUNT.p() = 0;
        WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::collect_young_garbage_without_embedder_stack(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>, HeapSweepingType::Atomic);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"Wrappable::destructor_callcount".as_ptr(),
                &0,
                DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                        195,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        WrapperHelper::reset_wrappable_connection(
            WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            ),
            Utils::to_local::<JSReceiver, Object>(handle_api_object),
        );
        WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::collect_garbage_without_embedder_stack(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>, HeapSweepingType::Atomic);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"Wrappable::destructor_callcount".as_ptr(),
                &1,
                DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                        200,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static YOUNG_UNIFIED_HEAP_TEST_FINDING_V8_TO_CPP_GC_REFERENCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_young_unified_heap_test_finding_v8_to_cpp_gc_reference_test_test_info() {
    *YOUNG_UNIFIED_HEAP_TEST_FINDING_V8_TO_CPP_GC_REFERENCE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrYoungUnifiedHeapTestFindingV8ToCppGCReferenceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"YoungUnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FindingV8ToCppGCReference".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_young_unified_heap_test(),
            SuiteApiResolver::<YoungUnifiedHeapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                184,
            ),
            SuiteApiResolver::<YoungUnifiedHeapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                184,
            ),
            UniquePtrYoungUnifiedHeapTestFindingV8ToCppGCReferenceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<YoungUnifiedHeapTestFindingV8ToCppGCReferenceTest>>(TestFactoryImplVtable::<YoungUnifiedHeapTestFindingV8ToCppGCReferenceTest>::new_young_unified_heap_test_finding_v8_to_cpp_gc_reference_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl YoungUnifiedHeapTestFindingV8ToCppGCReferenceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        YoungUnifiedHeapTest::construct(this as *mut YoungUnifiedHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const YOUNG_UNIFIED_HEAP_TEST_FINDING_V8_TO_CPP_GC_REFERENCE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { YoungUnifiedHeapTest::destroy(this as *mut YoungUnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTestFindingV8ToCppGCReferenceTestVtable {
    pub destroy: unsafe fn(*mut YoungUnifiedHeapTestFindingV8ToCppGCReferenceTest),
    pub delete: unsafe fn(*mut YoungUnifiedHeapTestFindingV8ToCppGCReferenceTest),
    pub set_up: unsafe fn(*mut YoungUnifiedHeapTestFindingV8ToCppGCReferenceTest),
    pub tear_down: unsafe fn(*mut YoungUnifiedHeapTestFindingV8ToCppGCReferenceTest),
    pub test_body: unsafe fn(*mut YoungUnifiedHeapTestFindingV8ToCppGCReferenceTest),
    pub setup: unsafe fn(*mut YoungUnifiedHeapTestFindingV8ToCppGCReferenceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static YOUNG_UNIFIED_HEAP_TEST_FINDING_V8_TO_CPP_GC_REFERENCE_TEST_VTABLE: rt::Const<(
    rt::VTable<YoungUnifiedHeapTestFindingV8ToCppGCReferenceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: YoungUnifiedHeapTestFindingV8ToCppGCReferenceTestVtable {
        destroy: YoungUnifiedHeapTestFindingV8ToCppGCReferenceTest::destroy,
        delete: |p0| unsafe {
            YoungUnifiedHeapTestFindingV8ToCppGCReferenceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: YoungUnifiedHeapTestFindingV8ToCppGCReferenceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTestFindingCppGCToV8ReferenceTest {
    pub base: YoungUnifiedHeapTest,
}

impl YoungUnifiedHeapTestFindingCppGCToV8ReferenceTest {
    pub unsafe fn test_body(this: *mut Self) {
        let wrappable_object = make_garbage_collected::<Wrappable, MakeGarbageCollectedTraitInternalAllocationDispatcher<Wrappable, { CanContainMixins::No as i32 }>, 0>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>));
        {
            let _inner_handle_scope =
                rt::scoped(HandleScope::new(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
                )));
            let local = Object::make(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            ));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Value::is_object(Local::<Object>::arrow(
                            &raw const local
                        )
                            as *const Value)),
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
                                __data: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                                __size: 65,
                                _of: std::marker::PhantomData,
                            },
                            210,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"local->IsObject()".as_ptr(),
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
            Wrappable::set_wrapper(
                wrappable_object,
                WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
                ),
                local,
            );
        }
        WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::collect_young_garbage_with_embedder_stack(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>, HeapSweepingType::Atomic);
        let local = BasicTracedReference::<Object>::get(
            Wrappable::wrapper(wrappable_object) as *const BasicTracedReference<Object>,
            WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::is_object(Local::<Object>::arrow(
                        &raw const local
                    )
                        as *const Value)),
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
                            __data: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        216,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"local->IsObject()".as_ptr(),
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

pub static YOUNG_UNIFIED_HEAP_TEST_FINDING_CPP_GC_TO_V8_REFERENCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_young_unified_heap_test_finding_cpp_gc_to_v8_reference_test_test_info() {
    *YOUNG_UNIFIED_HEAP_TEST_FINDING_CPP_GC_TO_V8_REFERENCE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrYoungUnifiedHeapTestFindingCppGCToV8ReferenceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"YoungUnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FindingCppGCToV8Reference".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_young_unified_heap_test(),
            SuiteApiResolver::<YoungUnifiedHeapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                203,
            ),
            SuiteApiResolver::<YoungUnifiedHeapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                203,
            ),
            UniquePtrYoungUnifiedHeapTestFindingCppGCToV8ReferenceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<YoungUnifiedHeapTestFindingCppGCToV8ReferenceTest>>(TestFactoryImplVtable::<YoungUnifiedHeapTestFindingCppGCToV8ReferenceTest>::new_young_unified_heap_test_finding_cpp_gc_to_v8_reference_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl YoungUnifiedHeapTestFindingCppGCToV8ReferenceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        YoungUnifiedHeapTest::construct(this as *mut YoungUnifiedHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const YOUNG_UNIFIED_HEAP_TEST_FINDING_CPP_GC_TO_V8_REFERENCE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { YoungUnifiedHeapTest::destroy(this as *mut YoungUnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTestFindingCppGCToV8ReferenceTestVtable {
    pub destroy: unsafe fn(*mut YoungUnifiedHeapTestFindingCppGCToV8ReferenceTest),
    pub delete: unsafe fn(*mut YoungUnifiedHeapTestFindingCppGCToV8ReferenceTest),
    pub set_up: unsafe fn(*mut YoungUnifiedHeapTestFindingCppGCToV8ReferenceTest),
    pub tear_down: unsafe fn(*mut YoungUnifiedHeapTestFindingCppGCToV8ReferenceTest),
    pub test_body: unsafe fn(*mut YoungUnifiedHeapTestFindingCppGCToV8ReferenceTest),
    pub setup: unsafe fn(*mut YoungUnifiedHeapTestFindingCppGCToV8ReferenceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static YOUNG_UNIFIED_HEAP_TEST_FINDING_CPP_GC_TO_V8_REFERENCE_TEST_VTABLE: rt::Const<(
    rt::VTable<YoungUnifiedHeapTestFindingCppGCToV8ReferenceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: YoungUnifiedHeapTestFindingCppGCToV8ReferenceTestVtable {
        destroy: YoungUnifiedHeapTestFindingCppGCToV8ReferenceTest::destroy,
        delete: |p0| unsafe {
            YoungUnifiedHeapTestFindingCppGCToV8ReferenceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: YoungUnifiedHeapTestFindingCppGCToV8ReferenceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTestGenerationalBarrierV8ToCppGCReferenceTest {
    pub base: YoungUnifiedHeapTest,
}

impl YoungUnifiedHeapTestGenerationalBarrierV8ToCppGCReferenceTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        rt::object!(
            no_incremental_marking = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).incremental_marking, false)
        );
        let api_object = WrapperHelper::create_wrapper(WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::context_test_with_heap_internals(this as *const WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>), std::ptr::null_mut::<rt::c_void>(), std::ptr::null::<i8>());
        // With direct locals, api_object may be invalid after a stackless GC.
        let handle_api_object = Utils::open_indirect_handle_object(Local::<Object>::deref(&raw const api_object));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapLayout::in_young_generation_heap_object(
                        handle_api_object.deref().base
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
                            __data: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        229,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapLayout::InYoungGeneration(*handle_api_object)".as_ptr(),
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
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_memory_reducing_major_gcs(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"Wrappable::destructor_callcount".as_ptr(),
                &0,
                DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                        231,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapLayout::in_young_generation_heap_object(
                        handle_api_object.deref().base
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
                            __data: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        232,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapLayout::InYoungGeneration(*handle_api_object)".as_ptr(),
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
        let wrappable = make_garbage_collected::<Wrappable, MakeGarbageCollectedTraitInternalAllocationDispatcher<Wrappable, { CanContainMixins::No as i32 }>, 0>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>));
        WrapperHelper::set_wrappable_connection(
            WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            ),
            Utils::to_local::<JSReceiver, Object>(handle_api_object),
            wrappable as *mut rt::c_void,
        );
        *DESTRUCTOR_CALLCOUNT.p() = 0;
        WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::collect_young_garbage_without_embedder_stack(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>, HeapSweepingType::Atomic);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"Wrappable::destructor_callcount".as_ptr(),
                &0,
                DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                        240,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_V8_TO_CPP_GC_REFERENCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_young_unified_heap_test_generational_barrier_v8_to_cpp_gc_reference_test_test_info() {
    *YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_V8_TO_CPP_GC_REFERENCE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrYoungUnifiedHeapTestGenerationalBarrierV8ToCppGCReferenceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"YoungUnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GenerationalBarrierV8ToCppGCReference".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_young_unified_heap_test(),
            SuiteApiResolver::<YoungUnifiedHeapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                219,
            ),
            SuiteApiResolver::<YoungUnifiedHeapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                219,
            ),
            UniquePtrYoungUnifiedHeapTestGenerationalBarrierV8ToCppGCReferenceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<YoungUnifiedHeapTestGenerationalBarrierV8ToCppGCReferenceTest>>(TestFactoryImplVtable::<YoungUnifiedHeapTestGenerationalBarrierV8ToCppGCReferenceTest>::new_young_unified_heap_test_generational_barrier_v8_to_cpp_gc_reference_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl YoungUnifiedHeapTestGenerationalBarrierV8ToCppGCReferenceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        YoungUnifiedHeapTest::construct(this as *mut YoungUnifiedHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_V8_TO_CPP_GC_REFERENCE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { YoungUnifiedHeapTest::destroy(this as *mut YoungUnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTestGenerationalBarrierV8ToCppGCReferenceTestVtable {
    pub destroy: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierV8ToCppGCReferenceTest),
    pub delete: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierV8ToCppGCReferenceTest),
    pub set_up: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierV8ToCppGCReferenceTest),
    pub tear_down: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierV8ToCppGCReferenceTest),
    pub test_body: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierV8ToCppGCReferenceTest),
    pub setup: unsafe fn(
        *mut YoungUnifiedHeapTestGenerationalBarrierV8ToCppGCReferenceTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_V8_TO_CPP_GC_REFERENCE_TEST_VTABLE: rt::Const<(
    rt::VTable<YoungUnifiedHeapTestGenerationalBarrierV8ToCppGCReferenceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: YoungUnifiedHeapTestGenerationalBarrierV8ToCppGCReferenceTestVtable {
        destroy: YoungUnifiedHeapTestGenerationalBarrierV8ToCppGCReferenceTest::destroy,
        delete: |p0| unsafe {
            YoungUnifiedHeapTestGenerationalBarrierV8ToCppGCReferenceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: YoungUnifiedHeapTestGenerationalBarrierV8ToCppGCReferenceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTestGenerationalBarrierCppGCToV8NoInitializingStoreBarrierTest {
    pub base: YoungUnifiedHeapTest,
}

impl YoungUnifiedHeapTestGenerationalBarrierCppGCToV8NoInitializingStoreBarrierTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        rt::object!(
            no_incremental_marking = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).incremental_marking, false)
        );
        let mut local = Object::make(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
        ));
        {
            rt::object!(
                expect_no_barrier = ExpectCppGCToV8NoGenerationalBarrier::construct(
                    WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                        this as *const WithIsolateMixinTestWithPlatformWithCppHeap
                    )
                )
            );
            let wrappable = make_garbage_collected_5::<*mut *mut Isolate, *mut Local<Object>, Wrappable, *mut Isolate, *mut Local<Object>>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>), &mut WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithCppHeap), &raw mut local);
            make_garbage_collected_wrappable(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>), wrappable);
            make_garbage_collected_3::<Wrappable, Wrappable>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>), wrappable);
        }
    }
}

pub static YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_CPP_GC_TO_V8_NO_INITIALIZING_STORE_BARRIER_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_young_unified_heap_test_generational_barrier_cpp_gc_to_v8_no_initializing_store_barrier_test_test_info()
 {
    *YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_CPP_GC_TO_V8_NO_INITIALIZING_STORE_BARRIER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrYoungUnifiedHeapTestGenerationalBarrierCppGCToV8NoInitializingStoreBarrierTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"YoungUnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GenerationalBarrierCppGCToV8NoInitializingStoreBarrier".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_young_unified_heap_test(),
            SuiteApiResolver::<YoungUnifiedHeapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                244,
            ),
            SuiteApiResolver::<YoungUnifiedHeapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                244,
            ),
            UniquePtrYoungUnifiedHeapTestGenerationalBarrierCppGCToV8NoInitializingStoreBarrierTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<
                        YoungUnifiedHeapTestGenerationalBarrierCppGCToV8NoInitializingStoreBarrierTest,
                    >,
                >(
                    TestFactoryImplVtable::<
                        YoungUnifiedHeapTestGenerationalBarrierCppGCToV8NoInitializingStoreBarrierTest,
                    >::new_young_unified_heap_test_generational_barrier_cpp_gc_to_v8_no_initializing_store_barrier_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl YoungUnifiedHeapTestGenerationalBarrierCppGCToV8NoInitializingStoreBarrierTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        YoungUnifiedHeapTest::construct(this as *mut YoungUnifiedHeapTest);
        *(this as *mut *const rt::Table) = &raw const YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_CPP_GC_TO_V8_NO_INITIALIZING_STORE_BARRIER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { YoungUnifiedHeapTest::destroy(this as *mut YoungUnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTestGenerationalBarrierCppGCToV8NoInitializingStoreBarrierTestVtable {
    pub destroy: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8NoInitializingStoreBarrierTest),
    pub delete: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8NoInitializingStoreBarrierTest),
    pub set_up: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8NoInitializingStoreBarrierTest),
    pub tear_down: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8NoInitializingStoreBarrierTest),
    pub test_body: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8NoInitializingStoreBarrierTest),
    pub setup: unsafe fn(
        *mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8NoInitializingStoreBarrierTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_CPP_GC_TO_V8_NO_INITIALIZING_STORE_BARRIER_TEST_VTABLE:
    rt::Const<(rt::VTable<YoungUnifiedHeapTestGenerationalBarrierCppGCToV8NoInitializingStoreBarrierTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: YoungUnifiedHeapTestGenerationalBarrierCppGCToV8NoInitializingStoreBarrierTestVtable {
            destroy: YoungUnifiedHeapTestGenerationalBarrierCppGCToV8NoInitializingStoreBarrierTest::destroy,
            delete: |p0| unsafe {
                YoungUnifiedHeapTestGenerationalBarrierCppGCToV8NoInitializingStoreBarrierTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: YoungUnifiedHeapTestGenerationalBarrierCppGCToV8NoInitializingStoreBarrierTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceResetTest {
    pub base: YoungUnifiedHeapTest,
}

impl YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceResetTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        rt::object!(
            no_incremental_marking = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).incremental_marking, false)
        );
        rt::object!(wrappable_object = BasicPersistent::<Wrappable, StrongPersistentPolicy>::construct_wrappable(make_garbage_collected::<Wrappable, MakeGarbageCollectedTraitInternalAllocationDispatcher<Wrappable, { CanContainMixins::No as i32 }>, 0>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>)), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_330_VALUE.p() })));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_heap_object_young(BasicPersistent::<
                        Wrappable,
                        StrongPersistentPolicy,
                    >::get(
                        wrappable_object
                    )
                        as *mut rt::c_void)),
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
                            __data: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        272,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsHeapObjectYoung(wrappable_object.Get())".as_ptr(),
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
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_memory_reducing_major_gcs(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"Wrappable::destructor_callcount".as_ptr(),
                &0,
                DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                        274,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_heap_object_old(BasicPersistent::<
                        Wrappable,
                        StrongPersistentPolicy,
                    >::get(
                        wrappable_object
                    )
                        as *mut rt::c_void)),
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
                            __data: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        275,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsHeapObjectOld(wrappable_object.Get())".as_ptr(),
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
            let _inner_handle_scope =
                rt::scoped(HandleScope::new(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
                )));
            let local = Object::make(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            ));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Value::is_object(Local::<Object>::arrow(
                            &raw const local
                        )
                            as *const Value)),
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
                                __data: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                                __size: 65,
                                _of: std::marker::PhantomData,
                            },
                            280,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"local->IsObject()".as_ptr(),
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
                rt::object!(
                    expect_barrier = ExpectCppGCToV8GenerationalBarrierToFire::construct(
                        WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                            this as *const WithIsolateMixinTestWithPlatformWithCppHeap
                        ),
                        initializer_list::<usize> {
                            __begin: &[ValueHelper::value_as_address::<Object>(Local::<Object>::deref(
                                &raw const local
                            ))] as *const [usize; 1] as *const usize,
                            __size: 1
                        }
                    )
                );
                Wrappable::set_wrapper(
                    BasicPersistent::<Wrappable, StrongPersistentPolicy>::arrow(wrappable_object),
                    WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                        this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
                    ),
                    local,
                );
            }
        }
        WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::collect_young_garbage_without_embedder_stack(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>, HeapSweepingType::Atomic);
        let local = BasicTracedReference::<Object>::get(
            Wrappable::wrapper(BasicPersistent::<Wrappable, StrongPersistentPolicy>::arrow(wrappable_object))
                as *const BasicTracedReference<Object>,
            WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::is_object(Local::<Object>::arrow(
                        &raw const local
                    )
                        as *const Value)),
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
                            __data: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        290,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"local->IsObject()".as_ptr(),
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

pub static YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_CPP_GC_TO_V8_REFERENCE_RESET_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_young_unified_heap_test_generational_barrier_cpp_gc_to_v8_reference_reset_test_test_info() {
    *YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_CPP_GC_TO_V8_REFERENCE_RESET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrYoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceResetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"YoungUnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GenerationalBarrierCppGCToV8ReferenceReset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_young_unified_heap_test(),
            SuiteApiResolver::<YoungUnifiedHeapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                264,
            ),
            SuiteApiResolver::<YoungUnifiedHeapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                264,
            ),
            UniquePtrYoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceResetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceResetTest>>(TestFactoryImplVtable::<YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceResetTest>::new_young_unified_heap_test_generational_barrier_cpp_gc_to_v8_reference_reset_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceResetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        YoungUnifiedHeapTest::construct(this as *mut YoungUnifiedHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_CPP_GC_TO_V8_REFERENCE_RESET_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { YoungUnifiedHeapTest::destroy(this as *mut YoungUnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceResetTestVtable {
    pub destroy: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceResetTest),
    pub delete: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceResetTest),
    pub set_up: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceResetTest),
    pub tear_down: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceResetTest),
    pub test_body: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceResetTest),
    pub setup: unsafe fn(
        *mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceResetTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_CPP_GC_TO_V8_REFERENCE_RESET_TEST_VTABLE: rt::Const<(
    rt::VTable<YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceResetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceResetTestVtable {
        destroy: YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceResetTest::destroy,
        delete: |p0| unsafe {
            YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceResetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceResetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceCopyTest {
    pub base: YoungUnifiedHeapTest,
}

impl YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceCopyTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        rt::object!(
            no_incremental_marking = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).incremental_marking, false)
        );
        rt::object!(wrappable_object = BasicPersistent::<Wrappable, StrongPersistentPolicy>::construct_wrappable(make_garbage_collected::<Wrappable, MakeGarbageCollectedTraitInternalAllocationDispatcher<Wrappable, { CanContainMixins::No as i32 }>, 0>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>)), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_30_VALUE.p() })));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_heap_object_young(BasicPersistent::<
                        Wrappable,
                        StrongPersistentPolicy,
                    >::get(
                        wrappable_object
                    )
                        as *mut rt::c_void)),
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
                            __data: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        301,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsHeapObjectYoung(wrappable_object.Get())".as_ptr(),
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
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_memory_reducing_major_gcs(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"Wrappable::destructor_callcount".as_ptr(),
                &0,
                DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                        303,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_heap_object_old(BasicPersistent::<
                        Wrappable,
                        StrongPersistentPolicy,
                    >::get(
                        wrappable_object
                    )
                        as *mut rt::c_void)),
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
                            __data: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        304,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsHeapObjectOld(wrappable_object.Get())".as_ptr(),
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
            let _inner_handle_scope =
                rt::scoped(HandleScope::new(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
                )));
            let local = Object::make(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            ));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Value::is_object(Local::<Object>::arrow(
                            &raw const local
                        )
                            as *const Value)),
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
                                __data: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                                __size: 65,
                                _of: std::marker::PhantomData,
                            },
                            309,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"local->IsObject()".as_ptr(),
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
            let another_wrappable_object: *mut Wrappable;
            {
                // Assign to young host and expect no barrier.
                rt::object!(
                    expect_no_barrier = ExpectCppGCToV8NoGenerationalBarrier::construct(
                        WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                            this as *const WithIsolateMixinTestWithPlatformWithCppHeap
                        )
                    )
                );
                another_wrappable_object = make_garbage_collected::<Wrappable, MakeGarbageCollectedTraitInternalAllocationDispatcher<Wrappable, { CanContainMixins::No as i32 }>, 0>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>));
                Wrappable::set_wrapper(
                    another_wrappable_object,
                    WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                        this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
                    ),
                    local,
                );
            }
            {
                // Assign to old object using TracedReference::operator= and expect
                // the barrier to trigger.
                rt::object!(
                    expect_barrier = ExpectCppGCToV8GenerationalBarrierToFire::construct(
                        WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                            this as *const WithIsolateMixinTestWithPlatformWithCppHeap
                        ),
                        initializer_list::<usize> {
                            __begin: &[ValueHelper::value_as_address::<Object>(Local::<Object>::deref(
                                &raw const local
                            ))] as *const [usize; 1] as *const usize,
                            __size: 1
                        }
                    )
                );
                Wrappable::assign(
                    BasicPersistent::<Wrappable, StrongPersistentPolicy>::deref(wrappable_object),
                    another_wrappable_object,
                );
            }
        }
        WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::collect_young_garbage_without_embedder_stack(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>, HeapSweepingType::Atomic);
        let local = BasicTracedReference::<Object>::get(
            Wrappable::wrapper(BasicPersistent::<Wrappable, StrongPersistentPolicy>::arrow(wrappable_object))
                as *const BasicTracedReference<Object>,
            WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::is_object(Local::<Object>::arrow(
                        &raw const local
                    )
                        as *const Value)),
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
                            __data: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        330,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"local->IsObject()".as_ptr(),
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

pub static YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_CPP_GC_TO_V8_REFERENCE_COPY_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_young_unified_heap_test_generational_barrier_cpp_gc_to_v8_reference_copy_test_test_info() {
    *YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_CPP_GC_TO_V8_REFERENCE_COPY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrYoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceCopyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"YoungUnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GenerationalBarrierCppGCToV8ReferenceCopy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_young_unified_heap_test(),
            SuiteApiResolver::<YoungUnifiedHeapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                293,
            ),
            SuiteApiResolver::<YoungUnifiedHeapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                293,
            ),
            UniquePtrYoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceCopyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceCopyTest>>(TestFactoryImplVtable::<YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceCopyTest>::new_young_unified_heap_test_generational_barrier_cpp_gc_to_v8_reference_copy_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceCopyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        YoungUnifiedHeapTest::construct(this as *mut YoungUnifiedHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_CPP_GC_TO_V8_REFERENCE_COPY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { YoungUnifiedHeapTest::destroy(this as *mut YoungUnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceCopyTestVtable {
    pub destroy: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceCopyTest),
    pub delete: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceCopyTest),
    pub set_up: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceCopyTest),
    pub tear_down: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceCopyTest),
    pub test_body: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceCopyTest),
    pub setup: unsafe fn(
        *mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceCopyTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_CPP_GC_TO_V8_REFERENCE_COPY_TEST_VTABLE: rt::Const<(
    rt::VTable<YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceCopyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceCopyTestVtable {
        destroy: YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceCopyTest::destroy,
        delete: |p0| unsafe {
            YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceCopyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceCopyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceMoveTest {
    pub base: YoungUnifiedHeapTest,
}

impl YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceMoveTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        rt::object!(
            no_incremental_marking = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).incremental_marking, false)
        );
        rt::object!(wrappable_object = BasicPersistent::<Wrappable, StrongPersistentPolicy>::construct_wrappable(make_garbage_collected::<Wrappable, MakeGarbageCollectedTraitInternalAllocationDispatcher<Wrappable, { CanContainMixins::No as i32 }>, 0>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>)), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_128_VALUE.p() })));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_heap_object_young(BasicPersistent::<
                        Wrappable,
                        StrongPersistentPolicy,
                    >::get(
                        wrappable_object
                    )
                        as *mut rt::c_void)),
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
                            __data: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        341,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsHeapObjectYoung(wrappable_object.Get())".as_ptr(),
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
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_memory_reducing_major_gcs(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"Wrappable::destructor_callcount".as_ptr(),
                &0,
                DESTRUCTOR_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                        343,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_heap_object_old(BasicPersistent::<
                        Wrappable,
                        StrongPersistentPolicy,
                    >::get(
                        wrappable_object
                    )
                        as *mut rt::c_void)),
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
                            __data: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        344,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsHeapObjectOld(wrappable_object.Get())".as_ptr(),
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
            let _inner_handle_scope =
                rt::scoped(HandleScope::new(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
                )));
            let local = Object::make(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            ));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Value::is_object(Local::<Object>::arrow(
                            &raw const local
                        )
                            as *const Value)),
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
                                __data: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                                __size: 65,
                                _of: std::marker::PhantomData,
                            },
                            349,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"local->IsObject()".as_ptr(),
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
            let another_wrappable_object: *mut Wrappable;
            {
                // Assign to young host and expect no barrier.
                rt::object!(
                    expect_no_barrier = ExpectCppGCToV8NoGenerationalBarrier::construct(
                        WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                            this as *const WithIsolateMixinTestWithPlatformWithCppHeap
                        )
                    )
                );
                another_wrappable_object = make_garbage_collected::<Wrappable, MakeGarbageCollectedTraitInternalAllocationDispatcher<Wrappable, { CanContainMixins::No as i32 }>, 0>(WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::allocation_handle(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>));
                Wrappable::set_wrapper(
                    another_wrappable_object,
                    WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                        this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
                    ),
                    local,
                );
            }
            {
                // Assign to old object using TracedReference::operator= and expect
                // the barrier to trigger.
                rt::object!(
                    expect_barrier = ExpectCppGCToV8GenerationalBarrierToFire::construct(
                        WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                            this as *const WithIsolateMixinTestWithPlatformWithCppHeap
                        ),
                        initializer_list::<usize> {
                            __begin: &[ValueHelper::value_as_address::<Object>(Local::<Object>::deref(
                                &raw const local
                            ))] as *const [usize; 1] as *const usize,
                            __size: 1
                        }
                    )
                );
                Wrappable::assign_move(
                    BasicPersistent::<Wrappable, StrongPersistentPolicy>::deref(wrappable_object),
                    another_wrappable_object,
                );
            }
        }
        WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::collect_young_garbage_without_embedder_stack(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>, HeapSweepingType::Atomic);
        let local = BasicTracedReference::<Object>::get(
            Wrappable::wrapper(BasicPersistent::<Wrappable, StrongPersistentPolicy>::arrow(wrappable_object))
                as *const BasicTracedReference<Object>,
            WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Value::is_object(Local::<Object>::arrow(
                        &raw const local
                    )
                        as *const Value)),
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
                            __data: c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                            __size: 65,
                            _of: std::marker::PhantomData,
                        },
                        370,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"local->IsObject()".as_ptr(),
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

pub static YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_CPP_GC_TO_V8_REFERENCE_MOVE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_young_unified_heap_test_generational_barrier_cpp_gc_to_v8_reference_move_test_test_info() {
    *YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_CPP_GC_TO_V8_REFERENCE_MOVE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrYoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceMoveTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"YoungUnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GenerationalBarrierCppGCToV8ReferenceMove".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_young_unified_heap_test(),
            SuiteApiResolver::<YoungUnifiedHeapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                333,
            ),
            SuiteApiResolver::<YoungUnifiedHeapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                333,
            ),
            UniquePtrYoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceMoveTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceMoveTest>>(TestFactoryImplVtable::<YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceMoveTest>::new_young_unified_heap_test_generational_barrier_cpp_gc_to_v8_reference_move_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceMoveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        YoungUnifiedHeapTest::construct(this as *mut YoungUnifiedHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_CPP_GC_TO_V8_REFERENCE_MOVE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { YoungUnifiedHeapTest::destroy(this as *mut YoungUnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceMoveTestVtable {
    pub destroy: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceMoveTest),
    pub delete: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceMoveTest),
    pub set_up: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceMoveTest),
    pub tear_down: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceMoveTest),
    pub test_body: unsafe fn(*mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceMoveTest),
    pub setup: unsafe fn(
        *mut YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceMoveTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static YOUNG_UNIFIED_HEAP_TEST_GENERATIONAL_BARRIER_CPP_GC_TO_V8_REFERENCE_MOVE_TEST_VTABLE: rt::Const<(
    rt::VTable<YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceMoveTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceMoveTestVtable {
        destroy: YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceMoveTest::destroy,
        delete: |p0| unsafe {
            YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceMoveTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: YoungUnifiedHeapTestGenerationalBarrierCppGCToV8ReferenceMoveTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTestRegress513324065Test {
    pub base: YoungUnifiedHeapTest,
}

impl YoungUnifiedHeapTestRegress513324065Test {
    pub unsafe fn test_body(this: *mut Self) {
        // TracedNodeBlock::MIN_CAPACITY is 256 on 64-bit, 1 on ASAN.
        // With 1200 handles we'll have at least two blocks.
        let num_handles: usize = 1200;
        rt::scoped!(VectorObjectTracedReferenceAllocator, handles = VectorObjectTracedReferenceAllocator::new());
        VectorObjectTracedReferenceAllocator::reserve_object(&raw mut handles, num_handles);
        let i_isolate = WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
        ) as *mut isolate::Isolate;
        let traced_handles = isolate::Isolate::traced_handles(i_isolate);
        let initial_used_nodes = TracedHandles::used_node_count(traced_handles);
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            )));
            for _ in 0..num_handles {
                let obj = Object::make(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
                ));
                VectorObjectTracedReferenceAllocator::emplace_back_isolate_ptr(
                    &raw mut handles,
                    WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                        this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
                    ),
                    obj,
                );
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"initial_used_nodes + kNumHandles".as_ptr(),
                c"traced_handles->used_node_count()".as_ptr(),
                &initial_used_nodes.wrapping_add(num_handles),
                &TracedHandles::used_node_count(traced_handles),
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
                        c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                        393,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Trigger a minor GC.
        WithUnifiedHeapVtable::<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>::collect_young_garbage_without_embedder_stack(this as *mut WithUnifiedHeapVtable<WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>, HeapSweepingType::Atomic);
        // We expect all handles to be reset because they were all unreachable.
        let used_after_gc = TracedHandles::used_node_count(traced_handles);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"initial_used_nodes".as_ptr(),
                c"used_after_gc".as_ptr(),
                &raw const initial_used_nodes,
                &raw const used_after_gc,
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
                        c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                        401,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static YOUNG_UNIFIED_HEAP_TEST_REGRESS_513324065_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_young_unified_heap_test_regress_513324065_test_test_info() {
    *YOUNG_UNIFIED_HEAP_TEST_REGRESS_513324065_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrYoungUnifiedHeapTestRegress513324065Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"YoungUnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Regress_513324065".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_young_unified_heap_test(),
            SuiteApiResolver::<YoungUnifiedHeapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                373,
            ),
            SuiteApiResolver::<YoungUnifiedHeapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/young-unified-heap-unittest.cc".as_ptr(),
                373,
            ),
            UniquePtrYoungUnifiedHeapTestRegress513324065Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<YoungUnifiedHeapTestRegress513324065Test>>(TestFactoryImplVtable::<YoungUnifiedHeapTestRegress513324065Test>::new_young_unified_heap_test_regress_513324065_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl YoungUnifiedHeapTestRegress513324065Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        YoungUnifiedHeapTest::construct(this as *mut YoungUnifiedHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const YOUNG_UNIFIED_HEAP_TEST_REGRESS513324065_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { YoungUnifiedHeapTest::destroy(this as *mut YoungUnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungUnifiedHeapTestRegress513324065TestVtable {
    pub destroy: unsafe fn(*mut YoungUnifiedHeapTestRegress513324065Test),
    pub delete: unsafe fn(*mut YoungUnifiedHeapTestRegress513324065Test),
    pub set_up: unsafe fn(*mut YoungUnifiedHeapTestRegress513324065Test),
    pub tear_down: unsafe fn(*mut YoungUnifiedHeapTestRegress513324065Test),
    pub test_body: unsafe fn(*mut YoungUnifiedHeapTestRegress513324065Test),
    pub setup: unsafe fn(*mut YoungUnifiedHeapTestRegress513324065Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static YOUNG_UNIFIED_HEAP_TEST_REGRESS513324065_TEST_VTABLE: rt::Const<(
    rt::VTable<YoungUnifiedHeapTestRegress513324065TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: YoungUnifiedHeapTestRegress513324065TestVtable {
        destroy: YoungUnifiedHeapTestRegress513324065Test::destroy,
        delete: |p0| unsafe {
            YoungUnifiedHeapTestRegress513324065Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: YoungUnifiedHeapTestRegress513324065Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
