// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/iterators-unittest.cc

use crate::include::v8_isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::src::api::api::Utils;
use crate::src::base::logging::check;
use crate::src::execution::isolate::Isolate;
use crate::src::objects::tagged::{TaggedHeapObject, TaggedObject};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{AssertHelper, Test, TestInfo};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};
#[cfg(feature = "unittests")]
use crate::lib::memory::{
    UniquePtrIteratorsTestCombinedHeapObjectIteratorNullPastEndTest,
    UniquePtrIteratorsTestCombinedHeapObjectIteratorTest, UniquePtrIteratorsTestHeapObjectIteratorMultipleSpacesTest,
    UniquePtrIteratorsTestHeapObjectIteratorNullPastEndTest, UniquePtrIteratorsTestHeapObjectIteratorTest,
    UniquePtrIteratorsTestPagedSpaceIteratorTest, UniquePtrIteratorsTestReadOnlyHeapObjectIteratorNullPastEndTest,
    UniquePtrIteratorsTestReadOnlyHeapObjectIteratorTest, UniquePtrIteratorsTestSpaceIteratorTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::heap::iterators_unittest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::base::logging::{cmp_ne_impl_object_heap_object, cmp_ne_impl_space};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_native_context;
#[cfg(feature = "unittests")]
use crate::test_::unittests::test_utils::{
    CountersMode, TestWithIsolate, TestWithNativeContext, TestWithPlatform, WithIsolateMixin,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::bit_reference::__bit_reference;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{allocator, make_unique};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::string;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::string_view;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::VectorHeapObjectHandle;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::logging::{check_null, cmp_eq_impl_ptr_2, v8_fatal};
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::globals::{AllocationType, MAX_REGULAR_HEAP_OBJECT_SIZE};
#[cfg(not(feature = "libv8.so"))]
use crate::src::copies::lib::vector::VectorBool;
#[cfg(not(feature = "libv8.so"))]
use crate::src::flags::flags::V8_FLAGS;
#[cfg(not(feature = "libv8.so"))]
use crate::src::handles::handles::{Handle, HandleScope, handle};
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::base_space::BaseSpace;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::combined_heap::{CombinedHeapObjectIterator, is_valid_heap_object};
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::factory::Factory;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::factory_base::FactoryBase;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::heap::{Heap, HeapObjectIterator, HeapObjectsFiltering, PagedSpaceIterator};
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::paged_spaces::{CodeSpace, OldSpace, PagedSpace, SharedSpace, SharedTrustedSpace, TrustedSpace};
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::read_only_heap::{ReadOnlyHeap, ReadOnlyHeapObjectIterator};
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::spaces::SpaceIterator;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::elements_kind::ElementsKind;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::heap_object::HeapObject;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_array::JSArray;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::map::Map;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::string::String;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::tagged::Tagged;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestSetupShouldBeSpelledSetUp;

pub trait Next: Sized {
    unsafe fn next(this: *mut Self) -> TaggedHeapObject;
}

pub unsafe fn test_iterator<T: Copy>(it: *mut T)
where
    T: Next,
{
    while !<T as Next>::next(it).is_null() {}
    for _ in 0..20i32 {
        check!(<T as Next>::next(it).is_null(), c"it.Next().is_null()");
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTestHeapObjectIteratorNullPastEndTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
impl IteratorsTestHeapObjectIteratorNullPastEndTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, HeapObjectIterator);
            HeapObjectIterator::construct(
                t.p(),
                Isolate::heap_mut(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                HeapObjectsFiltering::NoFiltering,
            );
            test_iterator::<HeapObjectIterator>(t.live());
        }
    }
}

#[cfg(feature = "unittests")]
pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"IteratorsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"HeapObjectIteratorNullPastEnd".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 32)).0, get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(), 32), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(), 32), UniquePtrIteratorsTestHeapObjectIteratorNullPastEndTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<IteratorsTestHeapObjectIteratorNullPastEndTest>, UniquePtrIteratorsTestHeapObjectIteratorNullPastEndTest>(TestFactoryImpl::<IteratorsTestHeapObjectIteratorNullPastEndTest>::new_iterators_test_heap_object_iterator_null_past_end_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl IteratorsTestHeapObjectIteratorNullPastEndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithNativeContext::construct_test_with_context(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) = rt::table!(ITERATORS_TEST_HEAP_OBJECT_ITERATOR_NULL_PAST_END_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithNativeContext::destroy_test_with_context(this as *mut TestWithNativeContext);
    }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTestReadOnlyHeapObjectIteratorNullPastEndTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
impl IteratorsTestReadOnlyHeapObjectIteratorNullPastEndTest {
    pub unsafe fn test_body(this: *mut Self) {
        iterators_unittest::test_iterator({
            rt::local!(
                v = ReadOnlyHeapObjectIterator::construct(Isolate::read_only_heap(TestWithIsolate::i_isolate(
                    this as *const TestWithIsolate
                )))
            );
            *v
        });
    }
}

#[cfg(feature = "unittests")]
pub static ITERATORS_TEST_READ_ONLY_HEAP_OBJECT_ITERATOR_NULL_PAST_END_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_iterators_test_read_only_heap_object_iterator_null_past_end_test_test_info() {
    *ITERATORS_TEST_READ_ONLY_HEAP_OBJECT_ITERATOR_NULL_PAST_END_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"IteratorsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ReadOnlyHeapObjectIteratorNullPastEnd".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 37)).0, get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(), 37), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(), 37), UniquePtrIteratorsTestReadOnlyHeapObjectIteratorNullPastEndTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<IteratorsTestReadOnlyHeapObjectIteratorNullPastEndTest>, UniquePtrIteratorsTestReadOnlyHeapObjectIteratorNullPastEndTest>(TestFactoryImpl::<IteratorsTestReadOnlyHeapObjectIteratorNullPastEndTest>::new_iterators_test_read_only_heap_object_iterator_null_past_end_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl IteratorsTestReadOnlyHeapObjectIteratorNullPastEndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithNativeContext::construct_test_with_context(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            rt::table!(ITERATORS_TEST_READ_ONLY_HEAP_OBJECT_ITERATOR_NULL_PAST_END_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithNativeContext::destroy_test_with_context(this as *mut TestWithNativeContext);
    }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTestCombinedHeapObjectIteratorNullPastEndTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
impl IteratorsTestCombinedHeapObjectIteratorNullPastEndTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, CombinedHeapObjectIterator);
            CombinedHeapObjectIterator::construct(
                t.p(),
                Isolate::heap_mut(TestWithIsolate::i_isolate(this as *const TestWithIsolate)),
                HeapObjectsFiltering::NoFiltering,
            );
            test_iterator::<CombinedHeapObjectIterator>(t.live());
        }
    }
}

#[cfg(feature = "unittests")]
pub static ITERATORS_TEST_COMBINED_HEAP_OBJECT_ITERATOR_NULL_PAST_END_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_iterators_test_combined_heap_object_iterator_null_past_end_test_test_info() {
    *ITERATORS_TEST_COMBINED_HEAP_OBJECT_ITERATOR_NULL_PAST_END_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"IteratorsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"CombinedHeapObjectIteratorNullPastEnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                43,
            ))
            .0,
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                43,
            ),
            SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                43,
            ),
            UniquePtrIteratorsTestCombinedHeapObjectIteratorNullPastEndTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<IteratorsTestCombinedHeapObjectIteratorNullPastEndTest>,
                    UniquePtrIteratorsTestCombinedHeapObjectIteratorNullPastEndTest,
                >(TestFactoryImpl::<
                    IteratorsTestCombinedHeapObjectIteratorNullPastEndTest,
                >::new_iterators_test_combined_heap_object_iterator_null_past_end_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl IteratorsTestCombinedHeapObjectIteratorNullPastEndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithNativeContext::construct_test_with_context(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            rt::table!(ITERATORS_TEST_COMBINED_HEAP_OBJECT_ITERATOR_NULL_PAST_END_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithNativeContext::destroy_test_with_context(this as *mut TestWithNativeContext);
    }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTestReadOnlyHeapObjectIteratorTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
impl IteratorsTestReadOnlyHeapObjectIteratorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        let sample_object = create_writable_object(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>,
        ));
        rt::local!(
            iterator = ReadOnlyHeapObjectIterator::construct(Isolate::read_only_heap(TestWithIsolate::i_isolate(
                this as *const TestWithIsolate
            )))
        );
        let mut obj = ReadOnlyHeapObjectIterator::next(iterator);
        while !obj.is_null() {
            check!(ReadOnlyHeap::contains_heap_object(obj), c"ReadOnlyHeap::Contains(obj)");
            check!(
                !Heap::contains(Isolate::heap_mut(TestWithIsolate::i_isolate(this as *const TestWithIsolate)), obj),
                c"!i_isolate()->heap()->Contains(obj)"
            );
            let _cmp = cmp_ne_impl_object_heap_object(sample_object, obj);
            rt::check!(_cmp, v8_fatal, c"sample_object != obj");
            obj = ReadOnlyHeapObjectIterator::next(iterator);
        }
    }
}

#[cfg(feature = "unittests")]
pub static ITERATORS_TEST_READ_ONLY_HEAP_OBJECT_ITERATOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_iterators_test_read_only_heap_object_iterator_test_test_info() {
    *ITERATORS_TEST_READ_ONLY_HEAP_OBJECT_ITERATOR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"IteratorsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ReadOnlyHeapObjectIterator".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 54)).0, get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(), 54), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(), 54), UniquePtrIteratorsTestReadOnlyHeapObjectIteratorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<IteratorsTestReadOnlyHeapObjectIteratorTest>, UniquePtrIteratorsTestReadOnlyHeapObjectIteratorTest>(TestFactoryImpl::<IteratorsTestReadOnlyHeapObjectIteratorTest>::new_iterators_test_read_only_heap_object_iterator_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl IteratorsTestReadOnlyHeapObjectIteratorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithNativeContext::construct_test_with_context(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) = rt::table!(ITERATORS_TEST_READ_ONLY_HEAP_OBJECT_ITERATOR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithNativeContext::destroy_test_with_context(this as *mut TestWithNativeContext);
    }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTestHeapObjectIteratorTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
impl IteratorsTestHeapObjectIteratorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let heap = Isolate::heap_mut(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        let sample_object = create_writable_object(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>,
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

#[cfg(feature = "unittests")]
pub static ITERATORS_TEST_HEAP_OBJECT_ITERATOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_iterators_test_heap_object_iterator_test_test_info() {
    *ITERATORS_TEST_HEAP_OBJECT_ITERATOR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"IteratorsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"HeapObjectIterator".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 66)).0, get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(), 66), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(), 66), UniquePtrIteratorsTestHeapObjectIteratorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<IteratorsTestHeapObjectIteratorTest>, UniquePtrIteratorsTestHeapObjectIteratorTest>(TestFactoryImpl::<IteratorsTestHeapObjectIteratorTest>::new_iterators_test_heap_object_iterator_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl IteratorsTestHeapObjectIteratorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithNativeContext::construct_test_with_context(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) = rt::table!(ITERATORS_TEST_HEAP_OBJECT_ITERATOR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithNativeContext::destroy_test_with_context(this as *mut TestWithNativeContext);
    }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTestCombinedHeapObjectIteratorTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
impl IteratorsTestCombinedHeapObjectIteratorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let heap = Isolate::heap_mut(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        let sample_object = create_writable_object(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>,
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

#[cfg(feature = "unittests")]
pub static ITERATORS_TEST_COMBINED_HEAP_OBJECT_ITERATOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_iterators_test_combined_heap_object_iterator_test_test_info() {
    *ITERATORS_TEST_COMBINED_HEAP_OBJECT_ITERATOR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"IteratorsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CombinedHeapObjectIterator".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 81)).0, get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(), 81), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(), 81), UniquePtrIteratorsTestCombinedHeapObjectIteratorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<IteratorsTestCombinedHeapObjectIteratorTest>, UniquePtrIteratorsTestCombinedHeapObjectIteratorTest>(TestFactoryImpl::<IteratorsTestCombinedHeapObjectIteratorTest>::new_iterators_test_combined_heap_object_iterator_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl IteratorsTestCombinedHeapObjectIteratorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithNativeContext::construct_test_with_context(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) = rt::table!(ITERATORS_TEST_COMBINED_HEAP_OBJECT_ITERATOR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithNativeContext::destroy_test_with_context(this as *mut TestWithNativeContext);
    }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTestPagedSpaceIteratorTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
impl IteratorsTestPagedSpaceIteratorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let heap = Isolate::heap_mut(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let mut iterator = PagedSpaceIterator::new(heap);
        let _cmp = cmp_eq_impl_ptr_2::<OldSpace, PagedSpace>(
            Heap::old_space(heap),
            PagedSpaceIterator::next(&raw mut iterator),
        );
        rt::check!(_cmp, v8_fatal, c"heap->old_space() == iterator.Next()");
        let _cmp = cmp_eq_impl_ptr_2::<CodeSpace, PagedSpace>(
            Heap::code_space(heap),
            PagedSpaceIterator::next(&raw mut iterator),
        );
        rt::check!(_cmp, v8_fatal, c"heap->code_space() == iterator.Next()");
        if V8_FLAGS.shared_heap.to_bool() {
            let _cmp = cmp_eq_impl_ptr_2::<SharedSpace, PagedSpace>(
                Heap::shared_space(heap),
                PagedSpaceIterator::next(&raw mut iterator),
            );
            rt::check!(_cmp, v8_fatal, c"heap->shared_space() == iterator.Next()");
        }
        let _cmp = cmp_eq_impl_ptr_2::<TrustedSpace, PagedSpace>(
            Heap::trusted_space(heap),
            PagedSpaceIterator::next(&raw mut iterator),
        );
        rt::check!(_cmp, v8_fatal, c"heap->trusted_space() == iterator.Next()");
        if V8_FLAGS.shared_heap.to_bool() {
            let _cmp = cmp_eq_impl_ptr_2::<SharedTrustedSpace, PagedSpace>(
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

#[cfg(feature = "unittests")]
pub static ITERATORS_TEST_PAGED_SPACE_ITERATOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_iterators_test_paged_space_iterator_test_test_info() {
    *ITERATORS_TEST_PAGED_SPACE_ITERATOR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"IteratorsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"PagedSpaceIterator".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 95)).0, get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(), 95), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(), 95), UniquePtrIteratorsTestPagedSpaceIteratorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<IteratorsTestPagedSpaceIteratorTest>, UniquePtrIteratorsTestPagedSpaceIteratorTest>(TestFactoryImpl::<IteratorsTestPagedSpaceIteratorTest>::new_iterators_test_paged_space_iterator_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl IteratorsTestPagedSpaceIteratorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithNativeContext::construct_test_with_context(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) = rt::table!(ITERATORS_TEST_PAGED_SPACE_ITERATOR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithNativeContext::destroy_test_with_context(this as *mut TestWithNativeContext);
    }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTestSpaceIteratorTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
impl IteratorsTestSpaceIteratorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let read_only_space = ReadOnlyHeap::read_only_space(Isolate::read_only_heap(TestWithIsolate::i_isolate(
            this as *const TestWithIsolate,
        )));
        {
            rt::object!(
                it = SpaceIterator::construct(Isolate::heap_mut(TestWithIsolate::i_isolate(
                    this as *const TestWithIsolate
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

#[cfg(feature = "unittests")]
pub static ITERATORS_TEST_SPACE_ITERATOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_iterators_test_space_iterator_test_test_info() {
    *ITERATORS_TEST_SPACE_ITERATOR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"IteratorsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SpaceIterator".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                112,
            ))
            .0,
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                112,
            ),
            SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(),
                112,
            ),
            UniquePtrIteratorsTestSpaceIteratorTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<IteratorsTestSpaceIteratorTest>,
                    UniquePtrIteratorsTestSpaceIteratorTest,
                >(
                    TestFactoryImpl::<IteratorsTestSpaceIteratorTest>::new_iterators_test_space_iterator_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl IteratorsTestSpaceIteratorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithNativeContext::construct_test_with_context(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) = rt::table!(ITERATORS_TEST_SPACE_ITERATOR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithNativeContext::destroy_test_with_context(this as *mut TestWithNativeContext);
    }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTestHeapObjectIteratorMultipleSpacesTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
impl IteratorsTestHeapObjectIteratorMultipleSpacesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let heap = Isolate::heap_mut(TestWithIsolate::i_isolate(this as *const TestWithIsolate));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        rt::scoped!(VectorHeapObjectHandle, objs = VectorHeapObjectHandle::new());
        // Allocate a JS array in Young Space and Old Space.
        VectorHeapObjectHandle::push_back_move(
            &raw mut objs,
            Handle::<HeapObject>::from_handle::<JSArray>(Factory::new_js_array(
                factory,
                10,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                AllocationType::Young,
            )),
        );
        VectorHeapObjectHandle::push_back_move(
            &raw mut objs,
            Handle::<HeapObject>::from_handle::<JSArray>(Factory::new_js_array(
                factory,
                10,
                ElementsKind::HOLEY_ELEMENTS,
                AllocationType::Old,
            )),
        );
        // Allocate a small string in Young Space and Old Space.
        VectorHeapObjectHandle::push_back_move(
            &raw mut objs,
            Handle::<HeapObject>::from_handle::<String>(Factory::new_string_from_static_chars::<11>(
                factory,
                rt::literal(b"abcdefghij\0"),
                AllocationType::Young,
            )),
        );
        VectorHeapObjectHandle::push_back_move(
            &raw mut objs,
            Handle::<HeapObject>::from_handle::<String>(Factory::new_string_from_static_chars::<11>(
                factory,
                rt::literal(b"abcdefghij\0"),
                AllocationType::Old,
            )),
        );
        // Allocate a large string in Large Object Space.
        let large_size = MAX_REGULAR_HEAP_OBJECT_SIZE + 1;
        rt::scoped!(
            string,
            large_str = string::with_n((large_size - 1) as usize, b'a' as i8, rt::zeroed!(allocator<i8>))
        );
        VectorHeapObjectHandle::push_back_move(
            &raw mut objs,
            Handle::<HeapObject>::from_handle::<String>(FactoryBase::<Factory>::new_string_from_ascii_checked(
                factory as *mut FactoryBase<Factory>,
                string::c_str(&raw const large_str),
                AllocationType::Old,
            )),
        );
        // Add a Map object to check.
        VectorHeapObjectHandle::push_back_move(
            &raw mut objs,
            Handle::<HeapObject>::from_handle::<Map>(handle::<Tagged<Map>, Map>(
                HeapObject::map((*VectorHeapObjectHandle::index_mut(&raw mut objs, 0)).arrow_heap_object().arrow()),
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            )),
        );
        rt::object!(found = VectorBool::construct_with_x(VectorHeapObjectHandle::size(&raw const objs), &false));
        rt::object!(iterator = HeapObjectIterator::construct(heap, HeapObjectsFiltering::NoFiltering));
        let mut obj = HeapObjectIterator::next(iterator);
        while !obj.is_null() {
            let mut i: usize = 0;
            while i < VectorHeapObjectHandle::size(&raw const objs) {
                if HeapObject::ptr((*VectorHeapObjectHandle::index_mut(&raw mut objs, i)).arrow_heap_object().arrow())
                    == obj.base.ptr()
                {
                    __bit_reference::<VectorBool>::assign(&mut VectorBool::index_mut(found, i), true);
                }
                i += 1;
            }
            obj = HeapObjectIterator::next(iterator);
        }
        let mut i: usize = 0;
        while i < VectorBool::size(found) {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool_vector(VectorBool::index_mut(found, i)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a_2 = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/iterators-unittest.cc"),
                            160,
                            string::to_string_view({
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

#[cfg(feature = "unittests")]
pub static ITERATORS_TEST_HEAP_OBJECT_ITERATOR_MULTIPLE_SPACES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_iterators_test_heap_object_iterator_multiple_spaces_test_test_info() {
    *ITERATORS_TEST_HEAP_OBJECT_ITERATOR_MULTIPLE_SPACES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"IteratorsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"HeapObjectIteratorMultipleSpaces".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 122)).0, get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(), 122), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/iterators-unittest.cc".as_ptr(), 122), UniquePtrIteratorsTestHeapObjectIteratorMultipleSpacesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<IteratorsTestHeapObjectIteratorMultipleSpacesTest>, UniquePtrIteratorsTestHeapObjectIteratorMultipleSpacesTest>(TestFactoryImpl::<IteratorsTestHeapObjectIteratorMultipleSpacesTest>::new_iterators_test_heap_object_iterator_multiple_spaces_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl IteratorsTestHeapObjectIteratorMultipleSpacesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithNativeContext::construct_test_with_context(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) = rt::table!(ITERATORS_TEST_HEAP_OBJECT_ITERATOR_MULTIPLE_SPACES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithNativeContext::destroy_test_with_context(this as *mut TestWithNativeContext);
    }
}

#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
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
