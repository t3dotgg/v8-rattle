// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/minor-gc-unittest.cc

use crate::include::cppgc::allocation::{
    AllocationDispatcher, CanContainMixins, make_garbage_collected, make_garbage_collected_allocation_handle_7,
};
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::internal::pointer_policies::DijkstraWriteBarrierPolicy;
use crate::include::cppgc::member::BasicMember;
use crate::include::cppgc::visitor::Visitor;
use crate::lib::set::SetHeapObjectHeader;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::opaque::StrongMemberTag;
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    GCOnConstruction, GCType, Large, LargeVtable, MinorGCTest, MinorGCTestForType,
    MinorGCTestForTypeGenerationalBarrierDeferredTracingTest,
    MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable,
    MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest,
    MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable,
    MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest,
    MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable, MinorGCTestForTypeMinorCollectionTest,
    MinorGCTestForTypeMinorCollectionTestVtable, MinorGCTestForTypeOldObjectIsNotVisitedTest,
    MinorGCTestForTypeOldObjectIsNotVisitedTestVtable, MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest,
    MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTestVtable,
    MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest,
    MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTestVtable,
    MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest,
    MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable, MinorGCTestForTypeStickyBitsTest,
    MinorGCTestForTypeStickyBitsTestVtable, MinorGCTestForTypeVtable, SimpleGCed, SimpleGCedBase, SimpleGCedVtable,
    Small, SmallVtable, inter_generational_pointer_test, is_heap_object_old, is_heap_object_young,
    test_remembered_set_invalidation,
};
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{AssertHelper, EqHelper, Test};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message;
use rt::offset_of;

impl Large {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        let made = SimpleGCedBase::new();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            offset_of!(SimpleGCedBase, next)
                + size_of::<BasicMember<SimpleGCedBase, StrongMemberTag, DijkstraWriteBarrierPolicy>>(),
        );
        (*this).vptr = rt::table!(SIMPLE_G_CED_131072_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SimpleGCedBase::destroy(this as *mut SimpleGCedBase); }
}

impl SimpleGCed<16> {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            vptr: std::ptr::null::<rt::Table>(),
            next: rt::zeroed!(BasicMember<SimpleGCedBase, StrongMemberTag, DijkstraWriteBarrierPolicy>),
            array: [0; 16],
        };
        let made = SimpleGCedBase::new();
        rt::copy_bytes(
            &raw mut this as *mut u8,
            &raw const made as *const u8,
            offset_of!(SimpleGCedBase, next)
                + size_of::<BasicMember<SimpleGCedBase, StrongMemberTag, DijkstraWriteBarrierPolicy>>(),
        );
        this.vptr = rt::table!(SIMPLE_G_CED_16_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SimpleGCedBase::destroy(this as *mut SimpleGCedBase); }
}

impl Small {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            vptr: std::ptr::null::<rt::Table>(),
            next: rt::zeroed!(BasicMember<SimpleGCedBase, StrongMemberTag, DijkstraWriteBarrierPolicy>),
            array: [0; 64],
        };
        let made = SimpleGCedBase::new();
        rt::copy_bytes(
            &raw mut this as *mut u8,
            &raw const made as *const u8,
            offset_of!(SimpleGCedBase, next)
                + size_of::<BasicMember<SimpleGCedBase, StrongMemberTag, DijkstraWriteBarrierPolicy>>(),
        );
        this.vptr = rt::table!(SIMPLE_G_CED_64_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SimpleGCedBase::destroy(this as *mut SimpleGCedBase); }
}

pub static SIMPLE_G_CED_131072_VTABLE: rt::Const<(rt::VTable<LargeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LargeVtable {
        destroy: Large::destroy,
        delete: |p0| unsafe {
            Large::destroy(p0);
            GarbageCollected::<SimpleGCedBase>::operator_delete(p0 as *mut rt::c_void);
        },
        trace: |p0, p1| unsafe { SimpleGCedBase::trace(p0 as *const SimpleGCedBase, p1) },
    },
},));

pub static SIMPLE_G_CED_16_VTABLE: rt::Const<(rt::VTable<SimpleGCedVtable<16>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SimpleGCedVtable::<16> {
        destroy: SimpleGCed::<16>::destroy,
        delete: |p0| unsafe {
            SimpleGCed::<16>::destroy(p0);
            GarbageCollected::<SimpleGCedBase>::operator_delete(p0 as *mut rt::c_void);
        },
        trace: |p0, p1| unsafe { SimpleGCedBase::trace(p0 as *const SimpleGCedBase, p1) },
    },
},));

pub static SIMPLE_G_CED_64_VTABLE: rt::Const<(rt::VTable<SmallVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SmallVtable {
        destroy: Small::destroy,
        delete: |p0| unsafe {
            Small::destroy(p0);
            GarbageCollected::<SimpleGCedBase>::operator_delete(p0 as *mut rt::c_void);
        },
        trace: |p0, p1| unsafe { SimpleGCedBase::trace(p0 as *const SimpleGCedBase, p1) },
    },
},));

impl MinorGCTestForType<Large> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTest::construct(this as *mut MinorGCTest);
        *(this as *mut *const rt::Table) = rt::table!(MINOR_GC_TEST_FOR_TYPE_LARGE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MinorGCTest::destroy(this as *mut MinorGCTest); }
}

impl MinorGCTestForType<Small> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTest::construct(this as *mut MinorGCTest);
        *(this as *mut *const rt::Table) = rt::table!(MINOR_GC_TEST_FOR_TYPE_SMALL_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MinorGCTest::destroy(this as *mut MinorGCTest); }
}

pub static MINOR_GC_TEST_FOR_TYPE_LARGE_VTABLE: rt::Const<(rt::VTable<MinorGCTestForTypeVtable<Large>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MinorGCTestForTypeVtable::<Large> {
            destroy: MinorGCTestForType::<Large>::destroy,
            delete: |p0| unsafe {
                MinorGCTestForType::<Large>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub static MINOR_GC_TEST_FOR_TYPE_SMALL_VTABLE: rt::Const<(rt::VTable<MinorGCTestForTypeVtable<Small>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MinorGCTestForTypeVtable::<Small> {
            destroy: MinorGCTestForType::<Small>::destroy,
            delete: |p0| unsafe {
                MinorGCTestForType::<Small>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },));

pub unsafe fn run_gc_and_expect_objects_promoted_with(test: *mut MinorGCTest, args: *mut Small) {
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(is_heap_object_young(args as *mut rt::c_void)),
                expected_result: true
            }
        );
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, string);
                rt::temp!(t_3, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct_string_view(
                    t_3.p(),
                    TestPartResultType::NonFatalFailure,
                    string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc"),
                    201,
                    string::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"(IsHeapObjectYoung(args) && ...)".as_ptr(),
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
    MinorGCTest::collect_minor_with_stack(test);
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(is_heap_object_old(args as *mut rt::c_void)),
                expected_result: true
            }
        );
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, string);
                rt::temp!(t_3, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct_string_view(
                    t_3.p(),
                    TestPartResultType::NonFatalFailure,
                    string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc"),
                    215,
                    string::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"(IsHeapObjectOld(args) && ...)".as_ptr(),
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

pub unsafe fn run_gc_and_expect_objects_promoted_without(test: *mut MinorGCTest, args: *mut Small) {
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(is_heap_object_young(args as *mut rt::c_void)),
                expected_result: true
            }
        );
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, string);
                rt::temp!(t_3, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct_string_view(
                    t_3.p(),
                    TestPartResultType::NonFatalFailure,
                    string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc"),
                    201,
                    string::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"(IsHeapObjectYoung(args) && ...)".as_ptr(),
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
    MinorGCTest::collect_minor(test);
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(is_heap_object_old(args as *mut rt::c_void)),
                expected_result: true
            }
        );
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, string);
                rt::temp!(t_3, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct_string_view(
                    t_3.p(),
                    TestPartResultType::NonFatalFailure,
                    string_view::of(c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc"),
                    215,
                    string::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"(IsHeapObjectOld(args) && ...)".as_ptr(),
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

impl MinorGCTestForTypeMinorCollectionTest<Large> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTestForType::<Large>::construct(this as *mut MinorGCTestForType<Large>);
        *(this as *mut *const rt::Table) = rt::table!(MINOR_GC_TEST_FOR_TYPE_MINOR_COLLECTION_TEST_LARGE_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MinorGCTestForType::<Large>::destroy(this as *mut MinorGCTestForType<Large>);
    }
}

impl MinorGCTestForTypeMinorCollectionTest<Small> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTestForType::<Small>::construct(this as *mut MinorGCTestForType<Small>);
        *(this as *mut *const rt::Table) = rt::table!(MINOR_GC_TEST_FOR_TYPE_MINOR_COLLECTION_TEST_SMALL_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MinorGCTestForType::<Small>::destroy(this as *mut MinorGCTestForType<Small>);
    }
}

pub static MINOR_GC_TEST_FOR_TYPE_MINOR_COLLECTION_TEST_LARGE_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeMinorCollectionTestVtable<Large>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeMinorCollectionTestVtable::<Large> {
        destroy: MinorGCTestForTypeMinorCollectionTest::<Large>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeMinorCollectionTest::<Large>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestForTypeMinorCollectionTest::<Large>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static MINOR_GC_TEST_FOR_TYPE_MINOR_COLLECTION_TEST_SMALL_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeMinorCollectionTestVtable<Small>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeMinorCollectionTestVtable::<Small> {
        destroy: MinorGCTestForTypeMinorCollectionTest::<Small>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeMinorCollectionTest::<Small>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestForTypeMinorCollectionTest::<Small>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl MinorGCTestForTypeStickyBitsTest<Large> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTestForType::<Large>::construct(this as *mut MinorGCTestForType<Large>);
        *(this as *mut *const rt::Table) = rt::table!(MINOR_GC_TEST_FOR_TYPE_STICKY_BITS_TEST_LARGE_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MinorGCTestForType::<Large>::destroy(this as *mut MinorGCTestForType<Large>);
    }
}

impl MinorGCTestForTypeStickyBitsTest<Small> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTestForType::<Small>::construct(this as *mut MinorGCTestForType<Small>);
        *(this as *mut *const rt::Table) = rt::table!(MINOR_GC_TEST_FOR_TYPE_STICKY_BITS_TEST_SMALL_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MinorGCTestForType::<Small>::destroy(this as *mut MinorGCTestForType<Small>);
    }
}

pub static MINOR_GC_TEST_FOR_TYPE_STICKY_BITS_TEST_LARGE_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeStickyBitsTestVtable<Large>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeStickyBitsTestVtable::<Large> {
        destroy: MinorGCTestForTypeStickyBitsTest::<Large>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeStickyBitsTest::<Large>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestForTypeStickyBitsTest::<Large>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static MINOR_GC_TEST_FOR_TYPE_STICKY_BITS_TEST_SMALL_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeStickyBitsTestVtable<Small>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeStickyBitsTestVtable::<Small> {
        destroy: MinorGCTestForTypeStickyBitsTest::<Small>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeStickyBitsTest::<Small>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestForTypeStickyBitsTest::<Small>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl MinorGCTestForTypeOldObjectIsNotVisitedTest<Large> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTestForType::<Large>::construct(this as *mut MinorGCTestForType<Large>);
        *(this as *mut *const rt::Table) =
            rt::table!(MINOR_GC_TEST_FOR_TYPE_OLD_OBJECT_IS_NOT_VISITED_TEST_LARGE_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MinorGCTestForType::<Large>::destroy(this as *mut MinorGCTestForType<Large>);
    }
}

impl MinorGCTestForTypeOldObjectIsNotVisitedTest<Small> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTestForType::<Small>::construct(this as *mut MinorGCTestForType<Small>);
        *(this as *mut *const rt::Table) =
            rt::table!(MINOR_GC_TEST_FOR_TYPE_OLD_OBJECT_IS_NOT_VISITED_TEST_SMALL_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MinorGCTestForType::<Small>::destroy(this as *mut MinorGCTestForType<Small>);
    }
}

pub static MINOR_GC_TEST_FOR_TYPE_OLD_OBJECT_IS_NOT_VISITED_TEST_LARGE_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeOldObjectIsNotVisitedTestVtable<Large>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeOldObjectIsNotVisitedTestVtable::<Large> {
        destroy: MinorGCTestForTypeOldObjectIsNotVisitedTest::<Large>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeOldObjectIsNotVisitedTest::<Large>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestForTypeOldObjectIsNotVisitedTest::<Large>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static MINOR_GC_TEST_FOR_TYPE_OLD_OBJECT_IS_NOT_VISITED_TEST_SMALL_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeOldObjectIsNotVisitedTestVtable<Small>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeOldObjectIsNotVisitedTestVtable::<Small> {
        destroy: MinorGCTestForTypeOldObjectIsNotVisitedTest::<Small>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeOldObjectIsNotVisitedTest::<Small>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestForTypeOldObjectIsNotVisitedTest::<Small>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest<Large> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTestForType::<Large>::construct(this as *mut MinorGCTestForType<Large>);
        *(this as *mut *const rt::Table) =
            rt::table!(MINOR_GC_TEST_FOR_TYPE_INTER_GENERATIONAL_POINTER_FOR_SAME_PAGE_TYPES_TEST_LARGE_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        inter_generational_pointer_test::<131072, 131072>(
            &raw mut (*this).base.base,
            TestWithHeap::get_heap(&raw const (*this).base.base.base),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MinorGCTestForType::<Large>::destroy(this as *mut MinorGCTestForType<Large>);
    }
}

impl MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest<Small> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTestForType::<Small>::construct(this as *mut MinorGCTestForType<Small>);
        *(this as *mut *const rt::Table) =
            rt::table!(MINOR_GC_TEST_FOR_TYPE_INTER_GENERATIONAL_POINTER_FOR_SAME_PAGE_TYPES_TEST_SMALL_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        inter_generational_pointer_test::<64, 64>(
            &raw mut (*this).base.base,
            TestWithHeap::get_heap(&raw const (*this).base.base.base),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MinorGCTestForType::<Small>::destroy(this as *mut MinorGCTestForType<Small>);
    }
}

pub static MINOR_GC_TEST_FOR_TYPE_INTER_GENERATIONAL_POINTER_FOR_SAME_PAGE_TYPES_TEST_LARGE_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable<Large>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable::<Large> {
        destroy: MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest::<Large>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest::<Large>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest::<Large>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static MINOR_GC_TEST_FOR_TYPE_INTER_GENERATIONAL_POINTER_FOR_SAME_PAGE_TYPES_TEST_SMALL_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable<Small>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTestVtable::<Small> {
        destroy: MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest::<Small>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest::<Small>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestForTypeInterGenerationalPointerForSamePageTypesTest::<Small>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest<Large> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTestForType::<Large>::construct(this as *mut MinorGCTestForType<Large>);
        *(this as *mut *const rt::Table) =
            rt::table!(MINOR_GC_TEST_FOR_TYPE_INTER_GENERATIONAL_POINTER_FOR_DIFFERENT_PAGE_TYPES_TEST_LARGE_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        inter_generational_pointer_test::<131072, 64>(
            &raw mut (*this).base.base,
            TestWithHeap::get_heap(&raw const (*this).base.base.base),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MinorGCTestForType::<Large>::destroy(this as *mut MinorGCTestForType<Large>);
    }
}

impl MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest<Small> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTestForType::<Small>::construct(this as *mut MinorGCTestForType<Small>);
        *(this as *mut *const rt::Table) =
            rt::table!(MINOR_GC_TEST_FOR_TYPE_INTER_GENERATIONAL_POINTER_FOR_DIFFERENT_PAGE_TYPES_TEST_SMALL_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        inter_generational_pointer_test::<64, 131072>(
            &raw mut (*this).base.base,
            TestWithHeap::get_heap(&raw const (*this).base.base.base),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MinorGCTestForType::<Small>::destroy(this as *mut MinorGCTestForType<Small>);
    }
}

pub static MINOR_GC_TEST_FOR_TYPE_INTER_GENERATIONAL_POINTER_FOR_DIFFERENT_PAGE_TYPES_TEST_LARGE_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable<Large>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable::<Large> {
        destroy: MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest::<Large>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest::<Large>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest::<Large>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static MINOR_GC_TEST_FOR_TYPE_INTER_GENERATIONAL_POINTER_FOR_DIFFERENT_PAGE_TYPES_TEST_SMALL_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable<Small>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTestVtable::<Small> {
        destroy: MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest::<Small>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest::<Small>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestForTypeInterGenerationalPointerForDifferentPageTypesTest::<Small>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest<Large> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTestForType::<Large>::construct(this as *mut MinorGCTestForType<Large>);
        *(this as *mut *const rt::Table) =
            rt::table!(MINOR_GC_TEST_FOR_TYPE_OMIT_GENERATIONAL_BARRIER_FOR_ON_STACK_OBJECT_TEST_LARGE_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MinorGCTestForType::<Large>::destroy(this as *mut MinorGCTestForType<Large>);
    }
}

impl MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest<Small> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTestForType::<Small>::construct(this as *mut MinorGCTestForType<Small>);
        *(this as *mut *const rt::Table) =
            rt::table!(MINOR_GC_TEST_FOR_TYPE_OMIT_GENERATIONAL_BARRIER_FOR_ON_STACK_OBJECT_TEST_SMALL_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MinorGCTestForType::<Small>::destroy(this as *mut MinorGCTestForType<Small>);
    }
}

pub static MINOR_GC_TEST_FOR_TYPE_OMIT_GENERATIONAL_BARRIER_FOR_ON_STACK_OBJECT_TEST_LARGE_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTestVtable<Large>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTestVtable::<Large> {
        destroy: MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest::<Large>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest::<Large>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest::<Large>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static MINOR_GC_TEST_FOR_TYPE_OMIT_GENERATIONAL_BARRIER_FOR_ON_STACK_OBJECT_TEST_SMALL_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTestVtable<Small>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTestVtable::<Small> {
        destroy: MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest::<Small>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest::<Small>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestForTypeOmitGenerationalBarrierForOnStackObjectTest::<Small>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest<Large> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTestForType::<Large>::construct(this as *mut MinorGCTestForType<Large>);
        *(this as *mut *const rt::Table) =
            rt::table!(MINOR_GC_TEST_FOR_TYPE_OMIT_GENERATIONAL_BARRIER_FOR_SENTINELS_TEST_LARGE_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MinorGCTestForType::<Large>::destroy(this as *mut MinorGCTestForType<Large>);
    }
}

impl MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest<Small> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTestForType::<Small>::construct(this as *mut MinorGCTestForType<Small>);
        *(this as *mut *const rt::Table) =
            rt::table!(MINOR_GC_TEST_FOR_TYPE_OMIT_GENERATIONAL_BARRIER_FOR_SENTINELS_TEST_SMALL_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MinorGCTestForType::<Small>::destroy(this as *mut MinorGCTestForType<Small>);
    }
}

pub static MINOR_GC_TEST_FOR_TYPE_OMIT_GENERATIONAL_BARRIER_FOR_SENTINELS_TEST_LARGE_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTestVtable<Large>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTestVtable::<Large> {
        destroy: MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest::<Large>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest::<Large>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest::<Large>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static MINOR_GC_TEST_FOR_TYPE_OMIT_GENERATIONAL_BARRIER_FOR_SENTINELS_TEST_SMALL_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTestVtable<Small>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTestVtable::<Small> {
        destroy: MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest::<Small>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest::<Small>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestForTypeOmitGenerationalBarrierForSentinelsTest::<Small>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest<Large> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTestForType::<Large>::construct(this as *mut MinorGCTestForType<Large>);
        *(this as *mut *const rt::Table) =
            rt::table!(MINOR_GC_TEST_FOR_TYPE_REMEMBERED_SET_INVALIDATION_ON_PROMPTLY_FREE_TEST_LARGE_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        test_remembered_set_invalidation::<131072, 131072>(&raw mut (*this).base.base);
        test_remembered_set_invalidation::<131072, 64>(&raw mut (*this).base.base);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MinorGCTestForType::<Large>::destroy(this as *mut MinorGCTestForType<Large>);
    }
}

impl MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest<Small> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTestForType::<Small>::construct(this as *mut MinorGCTestForType<Small>);
        *(this as *mut *const rt::Table) =
            rt::table!(MINOR_GC_TEST_FOR_TYPE_REMEMBERED_SET_INVALIDATION_ON_PROMPTLY_FREE_TEST_SMALL_VTABLE);
    }

    pub unsafe fn test_body(this: *mut Self) {
        test_remembered_set_invalidation::<64, 64>(&raw mut (*this).base.base);
        test_remembered_set_invalidation::<64, 131072>(&raw mut (*this).base.base);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MinorGCTestForType::<Small>::destroy(this as *mut MinorGCTestForType<Small>);
    }
}

pub static MINOR_GC_TEST_FOR_TYPE_REMEMBERED_SET_INVALIDATION_ON_PROMPTLY_FREE_TEST_LARGE_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable<Large>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable::<Large> {
        destroy: MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest::<Large>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest::<Large>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest::<Large>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static MINOR_GC_TEST_FOR_TYPE_REMEMBERED_SET_INVALIDATION_ON_PROMPTLY_FREE_TEST_SMALL_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable<Small>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTestVtable::<Small> {
        destroy: MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest::<Small>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest::<Small>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestForTypeRememberedSetInvalidationOnPromptlyFreeTest::<Small>::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub const NUM_OBJECTS: usize = 16;

impl MinorGCTestForTypeGenerationalBarrierDeferredTracingTest<Large> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTestForType::<Large>::construct(this as *mut MinorGCTestForType<Large>);
        *(this as *mut *const rt::Table) =
            rt::table!(MINOR_GC_TEST_FOR_TYPE_GENERATIONAL_BARRIER_DEFERRED_TRACING_TEST_LARGE_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MinorGCTestForType::<Large>::destroy(this as *mut MinorGCTestForType<Large>);
    }
}

impl MinorGCTestForTypeGenerationalBarrierDeferredTracingTest<Small> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MinorGCTestForType::<Small>::construct(this as *mut MinorGCTestForType<Small>);
        *(this as *mut *const rt::Table) =
            rt::table!(MINOR_GC_TEST_FOR_TYPE_GENERATIONAL_BARRIER_DEFERRED_TRACING_TEST_SMALL_VTABLE);
    }

    pub unsafe fn test_body_by_pointer(this: *mut Self) { Self::test_body(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MinorGCTestForType::<Small>::destroy(this as *mut MinorGCTestForType<Small>);
    }
}

pub static MINOR_GC_TEST_FOR_TYPE_GENERATIONAL_BARRIER_DEFERRED_TRACING_TEST_LARGE_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable<Large>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable::<Large> {
        destroy: MinorGCTestForTypeGenerationalBarrierDeferredTracingTest::<Large>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeGenerationalBarrierDeferredTracingTest::<Large>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestForTypeGenerationalBarrierDeferredTracingTest::<Large>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

pub static MINOR_GC_TEST_FOR_TYPE_GENERATIONAL_BARRIER_DEFERRED_TRACING_TEST_SMALL_VTABLE: rt::Const<(
    rt::VTable<MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable<Small>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MinorGCTestForTypeGenerationalBarrierDeferredTracingTestVtable::<Small> {
        destroy: MinorGCTestForTypeGenerationalBarrierDeferredTracingTest::<Small>::destroy,
        delete: |p0| unsafe {
            MinorGCTestForTypeGenerationalBarrierDeferredTracingTest::<Small>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MinorGCTestForTypeGenerationalBarrierDeferredTracingTest::<Small>::test_body_by_pointer,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        _of: std::marker::PhantomData,
    },
},));

impl GCOnConstruction<{ GCType::Major as i32 }> {
    #[inline]
    pub unsafe fn new_major(test: *mut MinorGCTest, depth: usize) -> Self {
        let this = Self { _empty: 0 };
        MinorGCTest::collect_major_with_stack(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"depth".as_ptr(),
                c"test.RememberedInConstructionObjects().size()".as_ptr(),
                &raw const depth,
                &SetHeapObjectHeader::size(MinorGCTest::remembered_in_construction_objects(test)),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        746,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        this
    }
}

impl GCOnConstruction<{ GCType::Minor as i32 }> {
    #[inline]
    pub unsafe fn new_minor(test: *mut MinorGCTest, depth: usize) -> Self {
        let this = Self { _empty: 0 };
        MinorGCTest::collect_minor_with_stack(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"depth".as_ptr(),
                c"test.RememberedInConstructionObjects().size()".as_ptr(),
                &raw const depth,
                &SetHeapObjectHeader::size(MinorGCTest::remembered_in_construction_objects(test)),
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
                        c"../../test/unittests/heap/cppgc/minor-gc-unittest.cc".as_ptr(),
                        746,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NestedInConstructionWithYoungRef {
    pub current_depth: usize,
    pub max_depth: usize,
    pub next: BasicMember<NestedInConstructionWithYoungRef, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    pub call_gc: GCOnConstruction<{ GCType::Minor as i32 }>,
    pub m: BasicMember<Small, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

impl NestedInConstructionWithYoungRef {
    #[inline]
    pub unsafe fn construct(this: *mut Self, test: *mut MinorGCTest, depth: usize) {
        Self::construct_with_max_depth(this, test, 1, depth);
    }

    #[inline]
    pub unsafe fn construct_with_max_depth(
        this: *mut Self,
        test: *mut MinorGCTest,
        current_depth: usize,
        mut max_depth: usize,
    ) {
        (*this).current_depth = current_depth;
        (*this).max_depth = max_depth;
        {
            let mut t = rt::room!(usize);
            <BasicMember<Self, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(
                &raw mut (*this).next,
                if current_depth != max_depth {
                    make_garbage_collected_allocation_handle_7::<MinorGCTest, usize, usize, Self, usize, *mut usize>(
                        TestWithHeap::get_allocation_handle(test as *const TestWithHeap),
                        test,
                        {
                            t = current_depth.wrapping_add(1);
                            &raw mut t
                        },
                        &raw mut max_depth,
                    )
                } else {
                    std::ptr::null_mut::<Self>()
                },
            );
        }
        _ = GCOnConstruction::<{ GCType::Minor as i32 }>::new_minor(test, current_depth);
        <BasicMember<Small, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(
            &raw mut (*this).m,
            make_garbage_collected::<Small, AllocationDispatcher<Small, { CanContainMixins::No as i32 }>, 0>(
                TestWithHeap::get_allocation_handle(test as *const TestWithHeap),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, v: *mut Visitor) {
        Visitor::trace::<Self>(v, &raw const (*this).next);
        Visitor::trace::<Small>(v, &raw const (*this).m);
    }
}
