// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/iterators-unittest.cc

use crate::include::v8_isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::lib::bit_reference::__bit_reference;
use crate::lib::memory::{
    UniquePtrIteratorsTestCombinedHeapObjectIteratorNullPastEndTest,
    UniquePtrIteratorsTestCombinedHeapObjectIteratorTest, UniquePtrIteratorsTestHeapObjectIteratorMultipleSpacesTest,
    UniquePtrIteratorsTestHeapObjectIteratorNullPastEndTest, UniquePtrIteratorsTestHeapObjectIteratorTest,
    UniquePtrIteratorsTestPagedSpaceIteratorTest, UniquePtrIteratorsTestReadOnlyHeapObjectIteratorNullPastEndTest,
    UniquePtrIteratorsTestReadOnlyHeapObjectIteratorTest, UniquePtrIteratorsTestSpaceIteratorTest, allocator,
    make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorHeapObjectHandleAllocator;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_null, cmp_eq_impl_ptr_3, v8_fatal};
use crate::src::common::globals::{AllocationType, MAX_REGULAR_HEAP_OBJECT_SIZE};
use crate::src::copies::lib::vector::VectorBoolAllocator;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{Handle, HandleScope, handle};
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::combined_heap::{CombinedHeapObjectIterator, Next, is_valid_heap_object};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{Heap, HeapObjectIterator, HeapObjectsFiltering, PagedSpaceIterator};
use crate::src::heap::paged_spaces::{CodeSpace, OldSpace, PagedSpace, SharedSpace, SharedTrustedSpace, TrustedSpace};
use crate::src::heap::read_only_heap::{ReadOnlyHeap, ReadOnlyHeapObjectIterator};
use crate::src::heap::spaces::SpaceIterator;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::map::Map;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::test_::unittests::copies::src::base::logging::{cmp_ne_impl_object_heap_object, cmp_ne_impl_space};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_native_context;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixinTestWithContext, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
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

pub unsafe fn test_iterator<T: Copy>(it: *mut T)
where
    T: Next,
{
    while !<T as Next>::next(it).is_null() {}
    for _ in 0..20i32 {
        check!(<T as Next>::next(it).is_null(), c"it.Next().is_null()");
    }
}

pub unsafe fn test_iterator_read_only_heap_object_iterator(mut it: ReadOnlyHeapObjectIterator) {
    while !ReadOnlyHeapObjectIterator::next(&raw mut it).is_null() {}
    for _ in 0..20i32 {
        check!(ReadOnlyHeapObjectIterator::next(&raw mut it).is_null(), c"it.Next().is_null()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTestHeapObjectIteratorNullPastEndTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl IteratorsTestHeapObjectIteratorNullPastEndTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, HeapObjectIterator);
            HeapObjectIterator::construct(
                t.p(),
                Isolate::heap(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                )),
                HeapObjectsFiltering::NoFiltering,
            );
            test_iterator::<HeapObjectIterator>(t.live());
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIteratorsTestHeapObjectIteratorNullPastEndTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IteratorsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HeapObjectIteratorNullPastEnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    32,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                32,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                32,
            ),
            UniquePtrIteratorsTestHeapObjectIteratorNullPastEndTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IteratorsTestHeapObjectIteratorNullPastEndTest>>(TestFactoryImplVtable::<IteratorsTestHeapObjectIteratorNullPastEndTest>::new_iterators_test_heap_object_iterator_null_past_end_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IteratorsTestHeapObjectIteratorNullPastEndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ITERATORS_TEST_HEAP_OBJECT_ITERATOR_NULL_PAST_END_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTestHeapObjectIteratorNullPastEndTestVtable {
    pub destroy: unsafe fn(*mut IteratorsTestHeapObjectIteratorNullPastEndTest),
    pub delete: unsafe fn(*mut IteratorsTestHeapObjectIteratorNullPastEndTest),
    pub set_up: unsafe fn(*mut IteratorsTestHeapObjectIteratorNullPastEndTest),
    pub tear_down: unsafe fn(*mut IteratorsTestHeapObjectIteratorNullPastEndTest),
    pub test_body: unsafe fn(*mut IteratorsTestHeapObjectIteratorNullPastEndTest),
    pub setup: unsafe fn(*mut IteratorsTestHeapObjectIteratorNullPastEndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ITERATORS_TEST_HEAP_OBJECT_ITERATOR_NULL_PAST_END_TEST_VTABLE: rt::Const<(
    rt::VTable<IteratorsTestHeapObjectIteratorNullPastEndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IteratorsTestHeapObjectIteratorNullPastEndTestVtable {
        destroy: IteratorsTestHeapObjectIteratorNullPastEndTest::destroy,
        delete: |p0| unsafe {
            IteratorsTestHeapObjectIteratorNullPastEndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IteratorsTestHeapObjectIteratorNullPastEndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTestReadOnlyHeapObjectIteratorNullPastEndTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl IteratorsTestReadOnlyHeapObjectIteratorNullPastEndTest {
    pub unsafe fn test_body(this: *mut Self) {
        test_iterator_read_only_heap_object_iterator({
            rt::local!(
                v = ReadOnlyHeapObjectIterator::construct(Isolate::read_only_heap(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )))
            );
            *v
        });
    }
}

pub static ITERATORS_TEST_READ_ONLY_HEAP_OBJECT_ITERATOR_NULL_PAST_END_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_iterators_test_read_only_heap_object_iterator_null_past_end_test_test_info() {
    *ITERATORS_TEST_READ_ONLY_HEAP_OBJECT_ITERATOR_NULL_PAST_END_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIteratorsTestReadOnlyHeapObjectIteratorNullPastEndTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IteratorsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReadOnlyHeapObjectIteratorNullPastEnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    37,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                37,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                37,
            ),
            UniquePtrIteratorsTestReadOnlyHeapObjectIteratorNullPastEndTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IteratorsTestReadOnlyHeapObjectIteratorNullPastEndTest>>(TestFactoryImplVtable::<IteratorsTestReadOnlyHeapObjectIteratorNullPastEndTest>::new_iterators_test_read_only_heap_object_iterator_null_past_end_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IteratorsTestReadOnlyHeapObjectIteratorNullPastEndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ITERATORS_TEST_READ_ONLY_HEAP_OBJECT_ITERATOR_NULL_PAST_END_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTestReadOnlyHeapObjectIteratorNullPastEndTestVtable {
    pub destroy: unsafe fn(*mut IteratorsTestReadOnlyHeapObjectIteratorNullPastEndTest),
    pub delete: unsafe fn(*mut IteratorsTestReadOnlyHeapObjectIteratorNullPastEndTest),
    pub set_up: unsafe fn(*mut IteratorsTestReadOnlyHeapObjectIteratorNullPastEndTest),
    pub tear_down: unsafe fn(*mut IteratorsTestReadOnlyHeapObjectIteratorNullPastEndTest),
    pub test_body: unsafe fn(*mut IteratorsTestReadOnlyHeapObjectIteratorNullPastEndTest),
    pub setup:
        unsafe fn(*mut IteratorsTestReadOnlyHeapObjectIteratorNullPastEndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ITERATORS_TEST_READ_ONLY_HEAP_OBJECT_ITERATOR_NULL_PAST_END_TEST_VTABLE: rt::Const<(
    rt::VTable<IteratorsTestReadOnlyHeapObjectIteratorNullPastEndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IteratorsTestReadOnlyHeapObjectIteratorNullPastEndTestVtable {
        destroy: IteratorsTestReadOnlyHeapObjectIteratorNullPastEndTest::destroy,
        delete: |p0| unsafe {
            IteratorsTestReadOnlyHeapObjectIteratorNullPastEndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IteratorsTestReadOnlyHeapObjectIteratorNullPastEndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTestCombinedHeapObjectIteratorNullPastEndTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl IteratorsTestCombinedHeapObjectIteratorNullPastEndTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, CombinedHeapObjectIterator);
            CombinedHeapObjectIterator::construct(
                t.p(),
                Isolate::heap(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                )),
                HeapObjectsFiltering::NoFiltering,
            );
            test_iterator::<CombinedHeapObjectIterator>(t.live());
        }
    }
}

pub static ITERATORS_TEST_COMBINED_HEAP_OBJECT_ITERATOR_NULL_PAST_END_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_iterators_test_combined_heap_object_iterator_null_past_end_test_test_info() {
    *ITERATORS_TEST_COMBINED_HEAP_OBJECT_ITERATOR_NULL_PAST_END_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIteratorsTestCombinedHeapObjectIteratorNullPastEndTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IteratorsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CombinedHeapObjectIteratorNullPastEnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    43,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                43,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                43,
            ),
            UniquePtrIteratorsTestCombinedHeapObjectIteratorNullPastEndTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IteratorsTestCombinedHeapObjectIteratorNullPastEndTest>>(TestFactoryImplVtable::<IteratorsTestCombinedHeapObjectIteratorNullPastEndTest>::new_iterators_test_combined_heap_object_iterator_null_past_end_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IteratorsTestCombinedHeapObjectIteratorNullPastEndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ITERATORS_TEST_COMBINED_HEAP_OBJECT_ITERATOR_NULL_PAST_END_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTestCombinedHeapObjectIteratorNullPastEndTestVtable {
    pub destroy: unsafe fn(*mut IteratorsTestCombinedHeapObjectIteratorNullPastEndTest),
    pub delete: unsafe fn(*mut IteratorsTestCombinedHeapObjectIteratorNullPastEndTest),
    pub set_up: unsafe fn(*mut IteratorsTestCombinedHeapObjectIteratorNullPastEndTest),
    pub tear_down: unsafe fn(*mut IteratorsTestCombinedHeapObjectIteratorNullPastEndTest),
    pub test_body: unsafe fn(*mut IteratorsTestCombinedHeapObjectIteratorNullPastEndTest),
    pub setup:
        unsafe fn(*mut IteratorsTestCombinedHeapObjectIteratorNullPastEndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ITERATORS_TEST_COMBINED_HEAP_OBJECT_ITERATOR_NULL_PAST_END_TEST_VTABLE: rt::Const<(
    rt::VTable<IteratorsTestCombinedHeapObjectIteratorNullPastEndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IteratorsTestCombinedHeapObjectIteratorNullPastEndTestVtable {
        destroy: IteratorsTestCombinedHeapObjectIteratorNullPastEndTest::destroy,
        delete: |p0| unsafe {
            IteratorsTestCombinedHeapObjectIteratorNullPastEndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IteratorsTestCombinedHeapObjectIteratorNullPastEndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// An arbitrary object guaranteed to live on the non-read-only heap.
pub unsafe fn create_writable_object(isolate: *mut v8_isolate::Isolate) -> TaggedObject {
    TaggedObject::from_tagged_impl(
        Utils::open_direct_handle_object(Local::<Object>::deref(&Object::make(isolate))).deref().base.base,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTestReadOnlyHeapObjectIteratorTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl IteratorsTestReadOnlyHeapObjectIteratorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let sample_object =
            create_writable_object(WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ));
        rt::local!(
            iterator = ReadOnlyHeapObjectIterator::construct(Isolate::read_only_heap(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )))
        );
        let mut obj = ReadOnlyHeapObjectIterator::next(iterator);
        while !obj.is_null() {
            check!(ReadOnlyHeap::contains_heap_object(obj), c"ReadOnlyHeap::Contains(obj)");
            check!(
                !Heap::contains(
                    Isolate::heap(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::i_isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >
                    )),
                    obj
                ),
                c"!i_isolate()->heap()->Contains(obj)"
            );
            let _cmp = cmp_ne_impl_object_heap_object(sample_object, obj);
            rt::check!(_cmp, v8_fatal, c"sample_object != obj");
            obj = ReadOnlyHeapObjectIterator::next(iterator);
        }
    }
}

pub static ITERATORS_TEST_READ_ONLY_HEAP_OBJECT_ITERATOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_iterators_test_read_only_heap_object_iterator_test_test_info() {
    *ITERATORS_TEST_READ_ONLY_HEAP_OBJECT_ITERATOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIteratorsTestReadOnlyHeapObjectIteratorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IteratorsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReadOnlyHeapObjectIterator".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    54,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                54,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                54,
            ),
            UniquePtrIteratorsTestReadOnlyHeapObjectIteratorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IteratorsTestReadOnlyHeapObjectIteratorTest>>(TestFactoryImplVtable::<IteratorsTestReadOnlyHeapObjectIteratorTest>::new_iterators_test_read_only_heap_object_iterator_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IteratorsTestReadOnlyHeapObjectIteratorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ITERATORS_TEST_READ_ONLY_HEAP_OBJECT_ITERATOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTestReadOnlyHeapObjectIteratorTestVtable {
    pub destroy: unsafe fn(*mut IteratorsTestReadOnlyHeapObjectIteratorTest),
    pub delete: unsafe fn(*mut IteratorsTestReadOnlyHeapObjectIteratorTest),
    pub set_up: unsafe fn(*mut IteratorsTestReadOnlyHeapObjectIteratorTest),
    pub tear_down: unsafe fn(*mut IteratorsTestReadOnlyHeapObjectIteratorTest),
    pub test_body: unsafe fn(*mut IteratorsTestReadOnlyHeapObjectIteratorTest),
    pub setup: unsafe fn(*mut IteratorsTestReadOnlyHeapObjectIteratorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ITERATORS_TEST_READ_ONLY_HEAP_OBJECT_ITERATOR_TEST_VTABLE: rt::Const<(
    rt::VTable<IteratorsTestReadOnlyHeapObjectIteratorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IteratorsTestReadOnlyHeapObjectIteratorTestVtable {
        destroy: IteratorsTestReadOnlyHeapObjectIteratorTest::destroy,
        delete: |p0| unsafe {
            IteratorsTestReadOnlyHeapObjectIteratorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IteratorsTestReadOnlyHeapObjectIteratorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTestHeapObjectIteratorTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl IteratorsTestHeapObjectIteratorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let heap = Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let sample_object =
            create_writable_object(WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ));
        let mut seen_sample_object = false;
        rt::object!(iterator = HeapObjectIterator::construct(heap, HeapObjectsFiltering::NoFiltering));
        let mut obj = HeapObjectIterator::next(iterator);
        while !obj.is_null() {
            check!(!ReadOnlyHeap::contains_heap_object(obj), c"!ReadOnlyHeap::Contains(obj)");
            check!(Heap::contains(heap, obj), c"heap->Contains(obj)");
            if sample_object.base.safe_equals(obj.base) {
                seen_sample_object = true;
            }
            obj = HeapObjectIterator::next(iterator);
        }
        check!(seen_sample_object, c"seen_sample_object");
    }
}

pub static ITERATORS_TEST_HEAP_OBJECT_ITERATOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_iterators_test_heap_object_iterator_test_test_info() {
    *ITERATORS_TEST_HEAP_OBJECT_ITERATOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIteratorsTestHeapObjectIteratorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IteratorsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HeapObjectIterator".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    66,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                66,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                66,
            ),
            UniquePtrIteratorsTestHeapObjectIteratorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IteratorsTestHeapObjectIteratorTest>>(TestFactoryImplVtable::<IteratorsTestHeapObjectIteratorTest>::new_iterators_test_heap_object_iterator_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IteratorsTestHeapObjectIteratorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ITERATORS_TEST_HEAP_OBJECT_ITERATOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTestHeapObjectIteratorTestVtable {
    pub destroy: unsafe fn(*mut IteratorsTestHeapObjectIteratorTest),
    pub delete: unsafe fn(*mut IteratorsTestHeapObjectIteratorTest),
    pub set_up: unsafe fn(*mut IteratorsTestHeapObjectIteratorTest),
    pub tear_down: unsafe fn(*mut IteratorsTestHeapObjectIteratorTest),
    pub test_body: unsafe fn(*mut IteratorsTestHeapObjectIteratorTest),
    pub setup: unsafe fn(*mut IteratorsTestHeapObjectIteratorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ITERATORS_TEST_HEAP_OBJECT_ITERATOR_TEST_VTABLE: rt::Const<(
    rt::VTable<IteratorsTestHeapObjectIteratorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IteratorsTestHeapObjectIteratorTestVtable {
        destroy: IteratorsTestHeapObjectIteratorTest::destroy,
        delete: |p0| unsafe {
            IteratorsTestHeapObjectIteratorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IteratorsTestHeapObjectIteratorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTestCombinedHeapObjectIteratorTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl IteratorsTestCombinedHeapObjectIteratorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let heap = Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let sample_object =
            create_writable_object(WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ));
        let mut seen_sample_object = false;
        rt::object!(iterator = CombinedHeapObjectIterator::construct(heap, HeapObjectsFiltering::NoFiltering));
        let mut obj = CombinedHeapObjectIterator::next(iterator);
        while !obj.is_null() {
            check!(is_valid_heap_object(heap, obj), c"IsValidHeapObject(heap, obj)");
            if sample_object.base.safe_equals(obj.base) {
                seen_sample_object = true;
            }
            obj = CombinedHeapObjectIterator::next(iterator);
        }
        check!(seen_sample_object, c"seen_sample_object");
    }
}

pub static ITERATORS_TEST_COMBINED_HEAP_OBJECT_ITERATOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_iterators_test_combined_heap_object_iterator_test_test_info() {
    *ITERATORS_TEST_COMBINED_HEAP_OBJECT_ITERATOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIteratorsTestCombinedHeapObjectIteratorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IteratorsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CombinedHeapObjectIterator".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    81,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                81,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                81,
            ),
            UniquePtrIteratorsTestCombinedHeapObjectIteratorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IteratorsTestCombinedHeapObjectIteratorTest>>(TestFactoryImplVtable::<IteratorsTestCombinedHeapObjectIteratorTest>::new_iterators_test_combined_heap_object_iterator_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IteratorsTestCombinedHeapObjectIteratorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ITERATORS_TEST_COMBINED_HEAP_OBJECT_ITERATOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTestCombinedHeapObjectIteratorTestVtable {
    pub destroy: unsafe fn(*mut IteratorsTestCombinedHeapObjectIteratorTest),
    pub delete: unsafe fn(*mut IteratorsTestCombinedHeapObjectIteratorTest),
    pub set_up: unsafe fn(*mut IteratorsTestCombinedHeapObjectIteratorTest),
    pub tear_down: unsafe fn(*mut IteratorsTestCombinedHeapObjectIteratorTest),
    pub test_body: unsafe fn(*mut IteratorsTestCombinedHeapObjectIteratorTest),
    pub setup: unsafe fn(*mut IteratorsTestCombinedHeapObjectIteratorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ITERATORS_TEST_COMBINED_HEAP_OBJECT_ITERATOR_TEST_VTABLE: rt::Const<(
    rt::VTable<IteratorsTestCombinedHeapObjectIteratorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IteratorsTestCombinedHeapObjectIteratorTestVtable {
        destroy: IteratorsTestCombinedHeapObjectIteratorTest::destroy,
        delete: |p0| unsafe {
            IteratorsTestCombinedHeapObjectIteratorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IteratorsTestCombinedHeapObjectIteratorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTestPagedSpaceIteratorTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl IteratorsTestPagedSpaceIteratorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let heap = Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let mut iterator = PagedSpaceIterator::new(heap);
        let _cmp = cmp_eq_impl_ptr_3::<OldSpace, PagedSpace>(
            Heap::old_space(heap),
            PagedSpaceIterator::next(&raw mut iterator),
        );
        rt::check!(_cmp, v8_fatal, c"heap->old_space() == iterator.Next()");
        let _cmp = cmp_eq_impl_ptr_3::<CodeSpace, PagedSpace>(
            Heap::code_space(heap),
            PagedSpaceIterator::next(&raw mut iterator),
        );
        rt::check!(_cmp, v8_fatal, c"heap->code_space() == iterator.Next()");
        if (*V8_FLAGS.p()).shared_heap.to_bool() {
            let _cmp = cmp_eq_impl_ptr_3::<SharedSpace, PagedSpace>(
                Heap::shared_space(heap),
                PagedSpaceIterator::next(&raw mut iterator),
            );
            rt::check!(_cmp, v8_fatal, c"heap->shared_space() == iterator.Next()");
        }
        let _cmp = cmp_eq_impl_ptr_3::<TrustedSpace, PagedSpace>(
            Heap::trusted_space(heap),
            PagedSpaceIterator::next(&raw mut iterator),
        );
        rt::check!(_cmp, v8_fatal, c"heap->trusted_space() == iterator.Next()");
        if (*V8_FLAGS.p()).shared_heap.to_bool() {
            let _cmp = cmp_eq_impl_ptr_3::<SharedTrustedSpace, PagedSpace>(
                Heap::shared_trusted_space(heap),
                PagedSpaceIterator::next(&raw mut iterator),
            );
            rt::check!(_cmp, v8_fatal, c"heap->shared_trusted_space() == iterator.Next()");
        }
        for _ in 0..20i32 {
            check_null!(PagedSpaceIterator::next(&raw mut iterator), c"(iterator.Next()) == nullptr");
        }
    }
}

pub static ITERATORS_TEST_PAGED_SPACE_ITERATOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_iterators_test_paged_space_iterator_test_test_info() {
    *ITERATORS_TEST_PAGED_SPACE_ITERATOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIteratorsTestPagedSpaceIteratorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IteratorsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PagedSpaceIterator".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    95,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                95,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                95,
            ),
            UniquePtrIteratorsTestPagedSpaceIteratorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IteratorsTestPagedSpaceIteratorTest>>(TestFactoryImplVtable::<IteratorsTestPagedSpaceIteratorTest>::new_iterators_test_paged_space_iterator_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IteratorsTestPagedSpaceIteratorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ITERATORS_TEST_PAGED_SPACE_ITERATOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTestPagedSpaceIteratorTestVtable {
    pub destroy: unsafe fn(*mut IteratorsTestPagedSpaceIteratorTest),
    pub delete: unsafe fn(*mut IteratorsTestPagedSpaceIteratorTest),
    pub set_up: unsafe fn(*mut IteratorsTestPagedSpaceIteratorTest),
    pub tear_down: unsafe fn(*mut IteratorsTestPagedSpaceIteratorTest),
    pub test_body: unsafe fn(*mut IteratorsTestPagedSpaceIteratorTest),
    pub setup: unsafe fn(*mut IteratorsTestPagedSpaceIteratorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ITERATORS_TEST_PAGED_SPACE_ITERATOR_TEST_VTABLE: rt::Const<(
    rt::VTable<IteratorsTestPagedSpaceIteratorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IteratorsTestPagedSpaceIteratorTestVtable {
        destroy: IteratorsTestPagedSpaceIteratorTest::destroy,
        delete: |p0| unsafe {
            IteratorsTestPagedSpaceIteratorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IteratorsTestPagedSpaceIteratorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTestSpaceIteratorTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl IteratorsTestSpaceIteratorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let read_only_space = ReadOnlyHeap::read_only_space(Isolate::read_only_heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        {
            rt::object!(
                it = SpaceIterator::construct(Isolate::heap(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )))
            );
            while SpaceIterator::has_next(it) {
                // ReadOnlySpace is not actually a Space but is instead a BaseSpace, but
                // ensure it's not been inserted incorrectly.
                let _cmp = cmp_ne_impl_space(SpaceIterator::next(it), read_only_space as *mut BaseSpace);
                rt::check!(_cmp, v8_fatal, c"it.Next() != reinterpret_cast<BaseSpace*>(read_only_space)");
            }
        }
    }
}

pub static ITERATORS_TEST_SPACE_ITERATOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_iterators_test_space_iterator_test_test_info() {
    *ITERATORS_TEST_SPACE_ITERATOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIteratorsTestSpaceIteratorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IteratorsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SpaceIterator".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    112,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                112,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                112,
            ),
            UniquePtrIteratorsTestSpaceIteratorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IteratorsTestSpaceIteratorTest>>(
                    TestFactoryImplVtable::<IteratorsTestSpaceIteratorTest>::new_iterators_test_space_iterator_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IteratorsTestSpaceIteratorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ITERATORS_TEST_SPACE_ITERATOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTestSpaceIteratorTestVtable {
    pub destroy: unsafe fn(*mut IteratorsTestSpaceIteratorTest),
    pub delete: unsafe fn(*mut IteratorsTestSpaceIteratorTest),
    pub set_up: unsafe fn(*mut IteratorsTestSpaceIteratorTest),
    pub tear_down: unsafe fn(*mut IteratorsTestSpaceIteratorTest),
    pub test_body: unsafe fn(*mut IteratorsTestSpaceIteratorTest),
    pub setup: unsafe fn(*mut IteratorsTestSpaceIteratorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ITERATORS_TEST_SPACE_ITERATOR_TEST_VTABLE: rt::Const<(rt::VTable<IteratorsTestSpaceIteratorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IteratorsTestSpaceIteratorTestVtable {
            destroy: IteratorsTestSpaceIteratorTest::destroy,
            delete: |p0| unsafe {
                IteratorsTestSpaceIteratorTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: IteratorsTestSpaceIteratorTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTestHeapObjectIteratorMultipleSpacesTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl IteratorsTestHeapObjectIteratorMultipleSpacesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let heap = Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::scoped!(VectorHeapObjectHandleAllocator, objs = VectorHeapObjectHandleAllocator::new());
        // Allocate a JS array in Young Space and Old Space.
        VectorHeapObjectHandleAllocator::push_back_move_move(
            &raw mut objs,
            Handle::<HeapObject>::from_handle::<JSArray>(Factory::new_js_array(
                factory,
                10,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                AllocationType::Young,
            )),
        );
        VectorHeapObjectHandleAllocator::push_back_move_move(
            &raw mut objs,
            Handle::<HeapObject>::from_handle::<JSArray>(Factory::new_js_array(
                factory,
                10,
                ElementsKind::HOLEY_ELEMENTS,
                AllocationType::Old,
            )),
        );
        // Allocate a small string in Young Space and Old Space.
        VectorHeapObjectHandleAllocator::push_back_move_move(
            &raw mut objs,
            Handle::<HeapObject>::from_handle::<String>(Factory::new_string_from_static_chars::<11>(
                factory,
                rt::literal(b"abcdefghij\0"),
                AllocationType::Young,
            )),
        );
        VectorHeapObjectHandleAllocator::push_back_move_move(
            &raw mut objs,
            Handle::<HeapObject>::from_handle::<String>(Factory::new_string_from_static_chars::<11>(
                factory,
                rt::literal(b"abcdefghij\0"),
                AllocationType::Old,
            )),
        );
        // Allocate a large string in Large Object Space.
        let large_size = MAX_REGULAR_HEAP_OBJECT_SIZE + 1;
        rt::object!(
            basic_string<i8>,
            large_str =
                <basic_string<i8>>::construct_with_n((large_size - 1) as usize, b'a' as i8, rt::zeroed!(allocator<i8>))
        );
        VectorHeapObjectHandleAllocator::push_back_move_move(
            &raw mut objs,
            Handle::<HeapObject>::from_handle::<String>(FactoryBase::<Factory>::new_string_from_ascii_checked(
                factory as *mut FactoryBase<Factory>,
                <basic_string<i8>>::c_str(large_str),
                AllocationType::Old,
            )),
        );
        // Add a Map object to check.
        VectorHeapObjectHandleAllocator::push_back_move_move(&raw mut objs, Handle::<HeapObject>::from_handle::<Map>(handle::<Tagged<Map>, Map>(HeapObject::map((*VectorHeapObjectHandleAllocator::index(&raw mut objs, 0)).arrow_heap_object().arrow()), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>))));
        rt::object!(
            found =
                VectorBoolAllocator::construct_with_x(VectorHeapObjectHandleAllocator::size(&raw const objs), &false)
        );
        rt::object!(iterator = HeapObjectIterator::construct(heap, HeapObjectsFiltering::NoFiltering));
        let mut obj = HeapObjectIterator::next(iterator);
        while !obj.is_null() {
            let mut i: usize = 0;
            while i < VectorHeapObjectHandleAllocator::size(&raw const objs) {
                if HeapObject::ptr(
                    (*VectorHeapObjectHandleAllocator::index(&raw mut objs, i)).arrow_heap_object().arrow(),
                ) == obj.base.ptr()
                {
                    __bit_reference::<VectorBoolAllocator>::assign(&mut VectorBoolAllocator::index(found, i), true);
                }
                i += 1;
            }
            obj = HeapObjectIterator::next(iterator);
        }
        let mut i: usize = 0;
        while i < VectorBoolAllocator::size(found) {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool_vector___bit_reference(
                            VectorBoolAllocator::index(found, i)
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
                        let a_2 = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                                __size: 47,
                                _of: std::marker::PhantomData,
                            },
                            160,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"found[i]".as_ptr(),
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
            i += 1;
        }
    }
}

pub static ITERATORS_TEST_HEAP_OBJECT_ITERATOR_MULTIPLE_SPACES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_iterators_test_heap_object_iterator_multiple_spaces_test_test_info() {
    *ITERATORS_TEST_HEAP_OBJECT_ITERATOR_MULTIPLE_SPACES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIteratorsTestHeapObjectIteratorMultipleSpacesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IteratorsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HeapObjectIteratorMultipleSpaces".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    122,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                122,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                122,
            ),
            UniquePtrIteratorsTestHeapObjectIteratorMultipleSpacesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IteratorsTestHeapObjectIteratorMultipleSpacesTest>>(TestFactoryImplVtable::<IteratorsTestHeapObjectIteratorMultipleSpacesTest>::new_iterators_test_heap_object_iterator_multiple_spaces_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IteratorsTestHeapObjectIteratorMultipleSpacesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ITERATORS_TEST_HEAP_OBJECT_ITERATOR_MULTIPLE_SPACES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTestHeapObjectIteratorMultipleSpacesTestVtable {
    pub destroy: unsafe fn(*mut IteratorsTestHeapObjectIteratorMultipleSpacesTest),
    pub delete: unsafe fn(*mut IteratorsTestHeapObjectIteratorMultipleSpacesTest),
    pub set_up: unsafe fn(*mut IteratorsTestHeapObjectIteratorMultipleSpacesTest),
    pub tear_down: unsafe fn(*mut IteratorsTestHeapObjectIteratorMultipleSpacesTest),
    pub test_body: unsafe fn(*mut IteratorsTestHeapObjectIteratorMultipleSpacesTest),
    pub setup: unsafe fn(*mut IteratorsTestHeapObjectIteratorMultipleSpacesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ITERATORS_TEST_HEAP_OBJECT_ITERATOR_MULTIPLE_SPACES_TEST_VTABLE: rt::Const<(
    rt::VTable<IteratorsTestHeapObjectIteratorMultipleSpacesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IteratorsTestHeapObjectIteratorMultipleSpacesTestVtable {
        destroy: IteratorsTestHeapObjectIteratorMultipleSpacesTest::destroy,
        delete: |p0| unsafe {
            IteratorsTestHeapObjectIteratorMultipleSpacesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IteratorsTestHeapObjectIteratorMultipleSpacesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
