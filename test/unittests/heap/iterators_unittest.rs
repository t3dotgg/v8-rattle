// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/iterators-unittest.cc

use std::ptr;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_object::Object;
use crate::lib::memory::{
    UniquePtrIteratorsTestCombinedHeapObjectIteratorNullPastEndTest,
    UniquePtrIteratorsTestCombinedHeapObjectIteratorTest, UniquePtrIteratorsTestHeapObjectIteratorMultipleSpacesTest,
    UniquePtrIteratorsTestHeapObjectIteratorNullPastEndTest, UniquePtrIteratorsTestHeapObjectIteratorTest,
    UniquePtrIteratorsTestPagedSpaceIteratorTest, UniquePtrIteratorsTestReadOnlyHeapObjectIteratorNullPastEndTest,
    UniquePtrIteratorsTestReadOnlyHeapObjectIteratorTest, UniquePtrIteratorsTestSpaceIteratorTest, allocator,
    make_unique,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::VectorHeapObjectHandle;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_null, v8_fatal};
use crate::src::common::globals::{AllocationType, MAX_REGULAR_HEAP_OBJECT_SIZE};
use crate::src::copies::lib::vector::VectorBool;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{HandleScope, Handle_2, handle};
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::combined_heap::{CombinedHeapObjectIterator, is_valid_heap_object};
use crate::src::heap::heap::{HeapObjectIterator, HeapObjectsFiltering, PagedSpaceIterator};
use crate::src::heap::read_only_heap::{ReadOnlyHeap, ReadOnlyHeapObjectIterator};
use crate::src::heap::spaces::SpaceIterator;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::tagged::TaggedObject;
use crate::test_::unittests::copies::src::base::logging::cmp_ne_impl_object_heap_object;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_native_context;
use crate::test_::unittests::test_utils::{
    CountersMode, TestWithIsolate, TestWithNativeContext, TestWithPlatform, WithIsolateMixin,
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
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn test_iterator_combined_heap_object_iterator(it: Ptr<CombinedHeapObjectIterator>) {
    while !it.next().is_null() {}
    for _ in 0..20i32 {
        check!(it.next().is_null(), c"it.Next().is_null()");
    }
}

pub unsafe fn test_iterator_heap_object_iterator(it: Ptr<HeapObjectIterator>) {
    while !it.next().is_null() {}
    for _ in 0..20i32 {
        check!(it.next().is_null(), c"it.Next().is_null()");
    }
}

pub unsafe fn test_iterator_read_only_heap_object_iterator(it: ReadOnlyHeapObjectIterator) {
    while !it.next().is_null() {}
    for _ in 0..20i32 {
        check!(it.next().is_null(), c"it.Next().is_null()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTestHeapObjectIteratorNullPastEndTest {
    pub base: TestWithNativeContext,
}

rt::derives!(IteratorsTestHeapObjectIteratorNullPastEndTest, base: TestWithNativeContext);

impl IteratorsTestHeapObjectIteratorNullPastEndTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            t = HeapObjectIterator::construct(
                TestWithIsolate::i_isolate(self).heap_mut(),
                HeapObjectsFiltering::NoFiltering
            )
        );
        test_iterator_heap_object_iterator(t);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IteratorsTest".p(), rt::zeroed!(allocator<i8>))).0), c"HeapObjectIteratorNullPastEnd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/iterators-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 32)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/iterators-unittest.cc".p(), 32), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/iterators-unittest.cc".p(), 32), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIteratorsTestHeapObjectIteratorNullPastEndTest>(TestFactoryImpl::<IteratorsTestHeapObjectIteratorNullPastEndTest>::new_iterators_test_heap_object_iterator_null_past_end_test())).0).release().cast())
    };
}

impl IteratorsTestHeapObjectIteratorNullPastEndTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ITERATORS_TEST_HEAP_OBJECT_ITERATOR_NULL_PAST_END_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: IteratorsTestHeapObjectIteratorNullPastEndTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTestReadOnlyHeapObjectIteratorNullPastEndTest {
    pub base: TestWithNativeContext,
}

rt::derives!(IteratorsTestReadOnlyHeapObjectIteratorNullPastEndTest, base: TestWithNativeContext);

impl IteratorsTestReadOnlyHeapObjectIteratorNullPastEndTest {
    pub unsafe fn test_body(&self) {
        test_iterator_read_only_heap_object_iterator({
            rt::local!(v = ReadOnlyHeapObjectIterator::construct(TestWithIsolate::i_isolate(self).read_only_heap()));
            *v
        });
    }
}

pub static ITERATORS_TEST_READ_ONLY_HEAP_OBJECT_ITERATOR_NULL_PAST_END_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_iterators_test_read_only_heap_object_iterator_null_past_end_test_test_info() {
    *ITERATORS_TEST_READ_ONLY_HEAP_OBJECT_ITERATOR_NULL_PAST_END_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IteratorsTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReadOnlyHeapObjectIteratorNullPastEnd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/iterators-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 37)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/iterators-unittest.cc".p(), 37), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/iterators-unittest.cc".p(), 37), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIteratorsTestReadOnlyHeapObjectIteratorNullPastEndTest>(TestFactoryImpl::<IteratorsTestReadOnlyHeapObjectIteratorNullPastEndTest>::new_iterators_test_read_only_heap_object_iterator_null_past_end_test())).0).release().cast())
    };
}

impl IteratorsTestReadOnlyHeapObjectIteratorNullPastEndTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ITERATORS_TEST_READ_ONLY_HEAP_OBJECT_ITERATOR_NULL_PAST_END_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: IteratorsTestReadOnlyHeapObjectIteratorNullPastEndTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTestCombinedHeapObjectIteratorNullPastEndTest {
    pub base: TestWithNativeContext,
}

rt::derives!(IteratorsTestCombinedHeapObjectIteratorNullPastEndTest, base: TestWithNativeContext);

impl IteratorsTestCombinedHeapObjectIteratorNullPastEndTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            t = CombinedHeapObjectIterator::construct(
                TestWithIsolate::i_isolate(self).heap_mut(),
                HeapObjectsFiltering::NoFiltering
            )
        );
        test_iterator_combined_heap_object_iterator(t);
    }
}

pub static ITERATORS_TEST_COMBINED_HEAP_OBJECT_ITERATOR_NULL_PAST_END_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_iterators_test_combined_heap_object_iterator_null_past_end_test_test_info() {
    *ITERATORS_TEST_COMBINED_HEAP_OBJECT_ITERATOR_NULL_PAST_END_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IteratorsTest".p(), rt::zeroed!(allocator<i8>))).0), c"CombinedHeapObjectIteratorNullPastEnd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/iterators-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 43)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/iterators-unittest.cc".p(), 43), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/iterators-unittest.cc".p(), 43), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIteratorsTestCombinedHeapObjectIteratorNullPastEndTest>(TestFactoryImpl::<IteratorsTestCombinedHeapObjectIteratorNullPastEndTest>::new_iterators_test_combined_heap_object_iterator_null_past_end_test())).0).release().cast())
    };
}

impl IteratorsTestCombinedHeapObjectIteratorNullPastEndTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ITERATORS_TEST_COMBINED_HEAP_OBJECT_ITERATOR_NULL_PAST_END_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: IteratorsTestCombinedHeapObjectIteratorNullPastEndTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// An arbitrary object guaranteed to live on the non-read-only heap.
pub unsafe fn create_writable_object(isolate: Ptr<Isolate>) -> TaggedObject {
    TaggedObject::from_tagged_impl(Utils::open_direct_handle_object(Object::make(isolate).deref()).deref().base.base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTestReadOnlyHeapObjectIteratorTest {
    pub base: TestWithNativeContext,
}

rt::derives!(IteratorsTestReadOnlyHeapObjectIteratorTest, base: TestWithNativeContext);

impl IteratorsTestReadOnlyHeapObjectIteratorTest {
    pub unsafe fn test_body(&self) {
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
        let sample_object = create_writable_object(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self));
        rt::local!(iterator = ReadOnlyHeapObjectIterator::construct(TestWithIsolate::i_isolate(self).read_only_heap()));
        let mut obj = iterator.next();
        while !obj.is_null() {
            check!(ReadOnlyHeap::contains_heap_object(obj), c"ReadOnlyHeap::Contains(obj)");
            check!(!TestWithIsolate::i_isolate(self).heap_mut().contains(obj), c"!i_isolate()->heap()->Contains(obj)");
            let _cmp = cmp_ne_impl_object_heap_object(sample_object, obj);
            rt::check!(_cmp, v8_fatal, c"sample_object != obj");
            obj = iterator.next();
        }
    }
}

pub static ITERATORS_TEST_READ_ONLY_HEAP_OBJECT_ITERATOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_iterators_test_read_only_heap_object_iterator_test_test_info() {
    *ITERATORS_TEST_READ_ONLY_HEAP_OBJECT_ITERATOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IteratorsTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReadOnlyHeapObjectIterator".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/iterators-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 54)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/iterators-unittest.cc".p(), 54), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/iterators-unittest.cc".p(), 54), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIteratorsTestReadOnlyHeapObjectIteratorTest>(TestFactoryImpl::<IteratorsTestReadOnlyHeapObjectIteratorTest>::new_iterators_test_read_only_heap_object_iterator_test())).0).release().cast())
    };
}

impl IteratorsTestReadOnlyHeapObjectIteratorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ITERATORS_TEST_READ_ONLY_HEAP_OBJECT_ITERATOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: IteratorsTestReadOnlyHeapObjectIteratorTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTestHeapObjectIteratorTest {
    pub base: TestWithNativeContext,
}

rt::derives!(IteratorsTestHeapObjectIteratorTest, base: TestWithNativeContext);

impl IteratorsTestHeapObjectIteratorTest {
    pub unsafe fn test_body(&self) {
        let heap = TestWithIsolate::i_isolate(self).heap_mut();
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
        let sample_object = create_writable_object(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self));
        let mut seen_sample_object = false;
        rt::object!(iterator = HeapObjectIterator::construct(heap, HeapObjectsFiltering::NoFiltering));
        let mut obj = iterator.next();
        while !obj.is_null() {
            check!(!ReadOnlyHeap::contains_heap_object(obj), c"!ReadOnlyHeap::Contains(obj)");
            check!(heap.contains(obj), c"heap->Contains(obj)");
            if sample_object.safe_equals(obj.base) {
                seen_sample_object = true;
            }
            obj = iterator.next();
        }
        check!(seen_sample_object, c"seen_sample_object");
    }
}

pub static ITERATORS_TEST_HEAP_OBJECT_ITERATOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_iterators_test_heap_object_iterator_test_test_info() {
    *ITERATORS_TEST_HEAP_OBJECT_ITERATOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IteratorsTest".p(), rt::zeroed!(allocator<i8>))).0), c"HeapObjectIterator".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/iterators-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 66)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/iterators-unittest.cc".p(), 66), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/iterators-unittest.cc".p(), 66), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIteratorsTestHeapObjectIteratorTest>(TestFactoryImpl::<IteratorsTestHeapObjectIteratorTest>::new_iterators_test_heap_object_iterator_test())).0).release().cast())
    };
}

impl IteratorsTestHeapObjectIteratorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ITERATORS_TEST_HEAP_OBJECT_ITERATOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: IteratorsTestHeapObjectIteratorTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTestCombinedHeapObjectIteratorTest {
    pub base: TestWithNativeContext,
}

rt::derives!(IteratorsTestCombinedHeapObjectIteratorTest, base: TestWithNativeContext);

impl IteratorsTestCombinedHeapObjectIteratorTest {
    pub unsafe fn test_body(&self) {
        let heap = TestWithIsolate::i_isolate(self).heap_mut();
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
        let sample_object = create_writable_object(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self));
        let mut seen_sample_object = false;
        rt::object!(iterator = CombinedHeapObjectIterator::construct(heap, HeapObjectsFiltering::NoFiltering));
        let mut obj = iterator.next();
        while !obj.is_null() {
            check!(is_valid_heap_object(heap, obj), c"IsValidHeapObject(heap, obj)");
            if sample_object.safe_equals(obj.base) {
                seen_sample_object = true;
            }
            obj = iterator.next();
        }
        check!(seen_sample_object, c"seen_sample_object");
    }
}

pub static ITERATORS_TEST_COMBINED_HEAP_OBJECT_ITERATOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_iterators_test_combined_heap_object_iterator_test_test_info() {
    *ITERATORS_TEST_COMBINED_HEAP_OBJECT_ITERATOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IteratorsTest".p(), rt::zeroed!(allocator<i8>))).0), c"CombinedHeapObjectIterator".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/iterators-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 81)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/iterators-unittest.cc".p(), 81), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/iterators-unittest.cc".p(), 81), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIteratorsTestCombinedHeapObjectIteratorTest>(TestFactoryImpl::<IteratorsTestCombinedHeapObjectIteratorTest>::new_iterators_test_combined_heap_object_iterator_test())).0).release().cast())
    };
}

impl IteratorsTestCombinedHeapObjectIteratorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ITERATORS_TEST_COMBINED_HEAP_OBJECT_ITERATOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: IteratorsTestCombinedHeapObjectIteratorTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTestPagedSpaceIteratorTest {
    pub base: TestWithNativeContext,
}

rt::derives!(IteratorsTestPagedSpaceIteratorTest, base: TestWithNativeContext);

impl IteratorsTestPagedSpaceIteratorTest {
    pub unsafe fn test_body(&self) {
        let heap = TestWithIsolate::i_isolate(self).heap_mut();
        let iterator = PagedSpaceIterator::new(heap);
        let _cmp = heap.old_space().cast() == iterator.next();
        rt::check!(_cmp, v8_fatal, c"heap->old_space() == iterator.Next()");
        let _cmp = heap.code_space().cast() == iterator.next();
        rt::check!(_cmp, v8_fatal, c"heap->code_space() == iterator.Next()");
        if V8_FLAGS.shared_heap.to_value() {
            let _cmp = heap.shared_space().cast() == iterator.next();
            rt::check!(_cmp, v8_fatal, c"heap->shared_space() == iterator.Next()");
        }
        let _cmp = heap.trusted_space().cast() == iterator.next();
        rt::check!(_cmp, v8_fatal, c"heap->trusted_space() == iterator.Next()");
        if V8_FLAGS.shared_heap.to_value() {
            let _cmp = heap.shared_trusted_space().cast() == iterator.next();
            rt::check!(_cmp, v8_fatal, c"heap->shared_trusted_space() == iterator.Next()");
        }
        for _ in 0..20i32 {
            check_null!(iterator.next(), c"(iterator.Next()) == nullptr");
        }
    }
}

pub static ITERATORS_TEST_PAGED_SPACE_ITERATOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_iterators_test_paged_space_iterator_test_test_info() {
    *ITERATORS_TEST_PAGED_SPACE_ITERATOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IteratorsTest".p(), rt::zeroed!(allocator<i8>))).0), c"PagedSpaceIterator".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/iterators-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 95)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/iterators-unittest.cc".p(), 95), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/iterators-unittest.cc".p(), 95), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIteratorsTestPagedSpaceIteratorTest>(TestFactoryImpl::<IteratorsTestPagedSpaceIteratorTest>::new_iterators_test_paged_space_iterator_test())).0).release().cast())
    };
}

impl IteratorsTestPagedSpaceIteratorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ITERATORS_TEST_PAGED_SPACE_ITERATOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: IteratorsTestPagedSpaceIteratorTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTestSpaceIteratorTest {
    pub base: TestWithNativeContext,
}

rt::derives!(IteratorsTestSpaceIteratorTest, base: TestWithNativeContext);

impl IteratorsTestSpaceIteratorTest {
    pub unsafe fn test_body(&self) {
        let read_only_space = TestWithIsolate::i_isolate(self).read_only_heap().read_only_space();
        rt::object!(it = SpaceIterator::construct(TestWithIsolate::i_isolate(self).heap_mut()));
        while it.has_next() {
            // ReadOnlySpace is not actually a Space but is instead a BaseSpace, but
            // ensure it's not been inserted incorrectly.
            let _cmp = it.next().cast::<BaseSpace>() != read_only_space.cast();
            rt::check!(_cmp, v8_fatal, c"it.Next() != reinterpret_cast<BaseSpace*>(read_only_space)");
        }
    }
}

pub static ITERATORS_TEST_SPACE_ITERATOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_iterators_test_space_iterator_test_test_info() {
    *ITERATORS_TEST_SPACE_ITERATOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"IteratorsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SpaceIterator".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/iterators-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    112,
                ))
                .0,
            ),
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/iterators-unittest.cc".p(),
                112,
            ),
            SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/iterators-unittest.cc".p(),
                112,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrIteratorsTestSpaceIteratorTest>(
                    TestFactoryImpl::<IteratorsTestSpaceIteratorTest>::new_iterators_test_space_iterator_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl IteratorsTestSpaceIteratorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ITERATORS_TEST_SPACE_ITERATOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
        type_info: ptr::null(),
        slots: IteratorsTestSpaceIteratorTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsTestHeapObjectIteratorMultipleSpacesTest {
    pub base: TestWithNativeContext,
}

rt::derives!(IteratorsTestHeapObjectIteratorMultipleSpacesTest, base: TestWithNativeContext);

impl IteratorsTestHeapObjectIteratorMultipleSpacesTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let heap = TestWithIsolate::i_isolate(self).heap_mut();
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
        rt::scoped!(VectorHeapObjectHandle, objs = VectorHeapObjectHandle::new());
        // Allocate a JS array in Young Space and Old Space.
        objs.push_back_move(Handle_2::<HeapObject>::from_handle(factory.new_js_array(
            10,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        )));
        objs.push_back_move(Handle_2::<HeapObject>::from_handle(factory.new_js_array(
            10,
            ElementsKind::HOLEY_ELEMENTS,
            AllocationType::Old,
        )));
        // Allocate a small string in Young Space and Old Space.
        objs.push_back_move(Handle_2::<HeapObject>::from_handle(
            factory.new_string_from_static_chars::<11>(Ptr::new(rt::literal(b"abcdefghij\0")), AllocationType::Young),
        ));
        objs.push_back_move(Handle_2::<HeapObject>::from_handle(
            factory.new_string_from_static_chars::<11>(Ptr::new(rt::literal(b"abcdefghij\0")), AllocationType::Old),
        ));
        // Allocate a large string in Large Object Space.
        let large_size = MAX_REGULAR_HEAP_OBJECT_SIZE + 1;
        rt::scoped!(
            string,
            large_str = string::with_n((large_size - 1) as usize, b'a' as i8, rt::zeroed!(allocator<i8>))
        );
        objs.push_back_move(Handle_2::<HeapObject>::from_handle(
            factory.new_string_from_ascii_checked(large_str.c_str(), AllocationType::Old),
        ));
        // Add a Map object to check.
        objs.push_back_move(Handle_2::<HeapObject>::from_handle(handle::<_, Handle_2<Map>>(
            objs.index_mut(0).map(),
            TestWithIsolate::i_isolate(self),
        )));
        rt::object!(found = VectorBool::construct_with_bool(objs.size(), Ptr::to(&mut false)));
        rt::object!(iterator = HeapObjectIterator::construct(heap, HeapObjectsFiltering::NoFiltering));
        let mut obj = iterator.next();
        while !obj.is_null() {
            let mut i: usize = 0;
            while i < objs.size() {
                if objs.index_mut(i).ptr() == obj.base.ptr() {
                    Ptr::to(&mut found.index_mut(i)).assign(true);
                }
                i += 1;
            }
            obj = iterator.next();
        }
        let mut i: usize = 0;
        while i < found.size() {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool_vector(found.index_mut(i)),
                        expected_result: true
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a_2 = string_view::of(c"../../test/unittests/heap/iterators-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"found[i]".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a_2,
                            160,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            i += 1;
        }
    }
}

pub static ITERATORS_TEST_HEAP_OBJECT_ITERATOR_MULTIPLE_SPACES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_iterators_test_heap_object_iterator_multiple_spaces_test_test_info() {
    *ITERATORS_TEST_HEAP_OBJECT_ITERATOR_MULTIPLE_SPACES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"IteratorsTest".p(), rt::zeroed!(allocator<i8>))).0), c"HeapObjectIteratorMultipleSpaces".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/iterators-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 122)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/iterators-unittest.cc".p(), 122), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/iterators-unittest.cc".p(), 122), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrIteratorsTestHeapObjectIteratorMultipleSpacesTest>(TestFactoryImpl::<IteratorsTestHeapObjectIteratorMultipleSpacesTest>::new_iterators_test_heap_object_iterator_multiple_spaces_test())).0).release().cast())
    };
}

impl IteratorsTestHeapObjectIteratorMultipleSpacesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ITERATORS_TEST_HEAP_OBJECT_ITERATOR_MULTIPLE_SPACES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: IteratorsTestHeapObjectIteratorMultipleSpacesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
