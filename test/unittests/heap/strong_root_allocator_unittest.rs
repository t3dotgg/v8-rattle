// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/strong-root-allocator-unittest.cc

use std::ptr;
use crate::include::v8_data::FixedArray;
use crate::include::v8_internal::StrongRootAllocator;
use crate::include::v8_local_handle::{EscapableHandleScope, HandleScope, LocalVector};
use crate::include::v8_persistent_handle::Global;
use crate::lib::list::list;
use crate::lib::memory::{
    UniquePtrStrongRootAllocatorTestAddressRetainedTest, UniquePtrStrongRootAllocatorTestListNotRetainedTest,
    UniquePtrStrongRootAllocatorTestLocalVectorTest, UniquePtrStrongRootAllocatorTestSetNotRetainedTest,
    UniquePtrStrongRootAllocatorTestStructNotRetainedTest,
    UniquePtrStrongRootAllocatorTestVectorOfStructNotRetainedTest, UniquePtrStrongRootAllocatorTestVectorRetainedTest,
    allocator, make_unique,
};
use crate::lib::set::SetUsizeStrongRootAllocator;
use crate::lib::string::string;
use crate::lib::vector::{vector, vector_2};
use crate::src::api::api::Utils;
use crate::src::common::globals::{AllocationHint, AllocationType};
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, StrongRootAllocatorUsize};
use crate::src::objects::fixed_array;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_heap_internals;
use crate::test_::unittests::heap::heap_utils::{ManualGCScope, TestWithHeapInternals, WithCppHeap};
use crate::test_::unittests::test_utils::{
    CountersMode, TestWithPlatform, WithInternalIsolateMixinWithCppHeap, WithIsolateMixin, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_false, expect_false_2, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTestAddressRetainedTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(StrongRootAllocatorTestAddressRetainedTest, base: TestWithHeapInternals);

impl StrongRootAllocatorTestAddressRetainedTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        rt::scoped!(Global<FixedArray>, weak = Global::<FixedArray>::new());
        let allocator = StrongRootAllocatorUsize::new(self.heap());
        let allocated = allocator.allocate(10);
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self)));
            let h = <DirectHandle<fixed_array::FixedArray>>::from_handle(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).new_fixed_array(
                    10,
                    AllocationType::Old,
                    AllocationHint::new(),
                ),
            );
            *allocated.add(7).m() = h.ptr();
            let l = Utils::fixed_array_to_local_direct_handle(h);
            weak.reset_with_isolate(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
                l.p(),
            );
            weak.set_weak();
        }
        {
            rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(self.heap()));
            self.invoke_major_gc();
        }
        expect_false!(
            weak.is_empty(),
            c"../../test/unittests/heap/strong-root-allocator-unittest.cc",
            c"weak.IsEmpty()",
            40
        );
        allocator.deallocate(allocated, 10);
        {
            rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(self.heap()));
            self.invoke_major_gc();
        }
        expect_true_2!(
            weak.is_empty(),
            c"../../test/unittests/heap/strong-root-allocator-unittest.cc",
            c"weak.IsEmpty()",
            48
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StrongRootAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"AddressRetained".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 19)).0), get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".p(), 19), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".p(), 19), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStrongRootAllocatorTestAddressRetainedTest>(TestFactoryImpl::<StrongRootAllocatorTestAddressRetainedTest>::new_strong_root_allocator_test_address_retained_test())).0).release().cast())
    };
}

impl StrongRootAllocatorTestAddressRetainedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRONG_ROOT_ALLOCATOR_TEST_ADDRESS_RETAINED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTestAddressRetainedTestVtable {
    pub destroy: unsafe fn(*mut StrongRootAllocatorTestAddressRetainedTest),
    pub delete: unsafe fn(*mut StrongRootAllocatorTestAddressRetainedTest),
    pub set_up: unsafe fn(*mut StrongRootAllocatorTestAddressRetainedTest),
    pub tear_down: unsafe fn(*mut StrongRootAllocatorTestAddressRetainedTest),
    pub test_body: unsafe fn(*mut StrongRootAllocatorTestAddressRetainedTest),
    pub setup: unsafe fn(*mut StrongRootAllocatorTestAddressRetainedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRONG_ROOT_ALLOCATOR_TEST_ADDRESS_RETAINED_TEST_VTABLE: rt::Const<(
    rt::VTable<StrongRootAllocatorTestAddressRetainedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StrongRootAllocatorTestAddressRetainedTestVtable {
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
pub struct StrongRootAllocatorTestStructNotRetainedTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(StrongRootAllocatorTestStructNotRetainedTest, base: TestWithHeapInternals);

impl StrongRootAllocatorTestStructNotRetainedTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        rt::scoped!(Global<FixedArray>, weak = Global::<FixedArray>::new());
        let mut allocator =
            StrongRootAllocator::<StrongRootAllocatorTestStructNotRetainedTestTestBodyWrapped>::new(self.heap());
        let allocated = allocator.allocate(10);
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self)));
            let h = <DirectHandle<fixed_array::FixedArray>>::from_handle(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).new_fixed_array(
                    10,
                    AllocationType::Old,
                    AllocationHint::new(),
                ),
            );
            allocated.add(7).m().content = h.ptr();
            let l = Utils::fixed_array_to_local_direct_handle(h);
            weak.reset_with_isolate(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
                l.p(),
            );
            weak.set_weak();
        }
        {
            rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(self.heap()));
            self.invoke_major_gc();
        }
        expect_true!(
            weak.is_empty(),
            c"../../test/unittests/heap/strong-root-allocator-unittest.cc",
            c"weak.IsEmpty()",
            76
        );
        allocator.deallocate(allocated, 10);
    }
}

pub static STRONG_ROOT_ALLOCATOR_TEST_STRUCT_NOT_RETAINED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strong_root_allocator_test_struct_not_retained_test_test_info() {
    *STRONG_ROOT_ALLOCATOR_TEST_STRUCT_NOT_RETAINED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StrongRootAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"StructNotRetained".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 51)).0), get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".p(), 51), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".p(), 51), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStrongRootAllocatorTestStructNotRetainedTest>(TestFactoryImpl::<StrongRootAllocatorTestStructNotRetainedTest>::new_strong_root_allocator_test_struct_not_retained_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTestStructNotRetainedTestTestBodyWrapped {
    pub content: usize,
}

impl StrongRootAllocatorTestStructNotRetainedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRONG_ROOT_ALLOCATOR_TEST_STRUCT_NOT_RETAINED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTestStructNotRetainedTestVtable {
    pub destroy: unsafe fn(*mut StrongRootAllocatorTestStructNotRetainedTest),
    pub delete: unsafe fn(*mut StrongRootAllocatorTestStructNotRetainedTest),
    pub set_up: unsafe fn(*mut StrongRootAllocatorTestStructNotRetainedTest),
    pub tear_down: unsafe fn(*mut StrongRootAllocatorTestStructNotRetainedTest),
    pub test_body: unsafe fn(*mut StrongRootAllocatorTestStructNotRetainedTest),
    pub setup: unsafe fn(*mut StrongRootAllocatorTestStructNotRetainedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRONG_ROOT_ALLOCATOR_TEST_STRUCT_NOT_RETAINED_TEST_VTABLE: rt::Const<(
    rt::VTable<StrongRootAllocatorTestStructNotRetainedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StrongRootAllocatorTestStructNotRetainedTestVtable {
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
pub struct StrongRootAllocatorTestVectorRetainedTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(StrongRootAllocatorTestVectorRetainedTest, base: TestWithHeapInternals);

impl StrongRootAllocatorTestVectorRetainedTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        rt::scoped!(Global<FixedArray>, weak = Global::<FixedArray>::new());
        {
            let allocator = StrongRootAllocatorUsize::new(self.heap());
            rt::object!(v = vector_2::<usize, StrongRootAllocatorUsize>::construct(10, allocator));
            {
                let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
                    WithCppHeap<TestWithPlatform>,
                    { CountersMode::NoCounters as u32 },
                >::v8_isolate(self)));
                let h = <DirectHandle<fixed_array::FixedArray>>::from_handle(
                    WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).new_fixed_array(
                        10,
                        AllocationType::Old,
                        AllocationHint::new(),
                    ),
                );
                *v.index(7).m() = h.ptr();
                let l = Utils::fixed_array_to_local_direct_handle(h);
                weak.reset_with_isolate(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        self,
                    ),
                    l.p(),
                );
                weak.set_weak();
            }
            {
                rt::object!(
                    no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(self.heap())
                );
                self.invoke_major_gc();
            }
            expect_false_2!(
                weak.is_empty(),
                c"../../test/unittests/heap/strong-root-allocator-unittest.cc",
                c"weak.IsEmpty()",
                103
            );
        }
        {
            rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(self.heap()));
            self.invoke_major_gc();
        }
        expect_true_2!(
            weak.is_empty(),
            c"../../test/unittests/heap/strong-root-allocator-unittest.cc",
            c"weak.IsEmpty()",
            110
        );
    }
}

pub static STRONG_ROOT_ALLOCATOR_TEST_VECTOR_RETAINED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strong_root_allocator_test_vector_retained_test_test_info() {
    *STRONG_ROOT_ALLOCATOR_TEST_VECTOR_RETAINED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StrongRootAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"VectorRetained".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 81)).0), get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".p(), 81), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".p(), 81), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStrongRootAllocatorTestVectorRetainedTest>(TestFactoryImpl::<StrongRootAllocatorTestVectorRetainedTest>::new_strong_root_allocator_test_vector_retained_test())).0).release().cast())
    };
}

impl StrongRootAllocatorTestVectorRetainedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRONG_ROOT_ALLOCATOR_TEST_VECTOR_RETAINED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTestVectorRetainedTestVtable {
    pub destroy: unsafe fn(*mut StrongRootAllocatorTestVectorRetainedTest),
    pub delete: unsafe fn(*mut StrongRootAllocatorTestVectorRetainedTest),
    pub set_up: unsafe fn(*mut StrongRootAllocatorTestVectorRetainedTest),
    pub tear_down: unsafe fn(*mut StrongRootAllocatorTestVectorRetainedTest),
    pub test_body: unsafe fn(*mut StrongRootAllocatorTestVectorRetainedTest),
    pub setup: unsafe fn(*mut StrongRootAllocatorTestVectorRetainedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRONG_ROOT_ALLOCATOR_TEST_VECTOR_RETAINED_TEST_VTABLE: rt::Const<(
    rt::VTable<StrongRootAllocatorTestVectorRetainedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StrongRootAllocatorTestVectorRetainedTestVtable {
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
pub struct StrongRootAllocatorTestVectorOfStructNotRetainedTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(StrongRootAllocatorTestVectorOfStructNotRetainedTest, base: TestWithHeapInternals);

impl StrongRootAllocatorTestVectorOfStructNotRetainedTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        rt::scoped!(Global<FixedArray>, weak = Global::<FixedArray>::new());
        let allocator = StrongRootAllocator::<StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped>::new(
            self.heap(),
        );
        rt::scoped!(vector<StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped, StrongRootAllocator<StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped>>, v = vector::<StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped, StrongRootAllocator<StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped>>::with_n_and_value(10, allocator));
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self)));
            let h = <DirectHandle<fixed_array::FixedArray>>::from_handle(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).new_fixed_array(
                    10,
                    AllocationType::Old,
                    AllocationHint::new(),
                ),
            );
            v.index_mut(7).m().content = h.ptr();
            let l = Utils::fixed_array_to_local_direct_handle(h);
            weak.reset_with_isolate(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
                l.p(),
            );
            weak.set_weak();
        }
        {
            rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(self.heap()));
            self.invoke_major_gc();
        }
        expect_true_2!(
            weak.is_empty(),
            c"../../test/unittests/heap/strong-root-allocator-unittest.cc",
            c"weak.IsEmpty()",
            138
        );
    }
}

pub static STRONG_ROOT_ALLOCATOR_TEST_VECTOR_OF_STRUCT_NOT_RETAINED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_strong_root_allocator_test_vector_of_struct_not_retained_test_test_info() {
    *STRONG_ROOT_ALLOCATOR_TEST_VECTOR_OF_STRUCT_NOT_RETAINED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StrongRootAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"VectorOfStructNotRetained".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 113)).0), get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".p(), 113), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".p(), 113), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStrongRootAllocatorTestVectorOfStructNotRetainedTest>(TestFactoryImpl::<StrongRootAllocatorTestVectorOfStructNotRetainedTest>::new_strong_root_allocator_test_vector_of_struct_not_retained_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped {
    pub content: usize,
}

impl StrongRootAllocatorTestVectorOfStructNotRetainedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRONG_ROOT_ALLOCATOR_TEST_VECTOR_OF_STRUCT_NOT_RETAINED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTestVectorOfStructNotRetainedTestVtable {
    pub destroy: unsafe fn(*mut StrongRootAllocatorTestVectorOfStructNotRetainedTest),
    pub delete: unsafe fn(*mut StrongRootAllocatorTestVectorOfStructNotRetainedTest),
    pub set_up: unsafe fn(*mut StrongRootAllocatorTestVectorOfStructNotRetainedTest),
    pub tear_down: unsafe fn(*mut StrongRootAllocatorTestVectorOfStructNotRetainedTest),
    pub test_body: unsafe fn(*mut StrongRootAllocatorTestVectorOfStructNotRetainedTest),
    pub setup:
        unsafe fn(*mut StrongRootAllocatorTestVectorOfStructNotRetainedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRONG_ROOT_ALLOCATOR_TEST_VECTOR_OF_STRUCT_NOT_RETAINED_TEST_VTABLE: rt::Const<(
    rt::VTable<StrongRootAllocatorTestVectorOfStructNotRetainedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StrongRootAllocatorTestVectorOfStructNotRetainedTestVtable {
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
pub struct StrongRootAllocatorTestListNotRetainedTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(StrongRootAllocatorTestListNotRetainedTest, base: TestWithHeapInternals);

impl StrongRootAllocatorTestListNotRetainedTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        rt::scoped!(Global<FixedArray>, weak = Global::<FixedArray>::new());
        let allocator = StrongRootAllocatorUsize::new(self.heap());
        rt::object!(list = list::<usize, StrongRootAllocatorUsize>::construct_with_usize(allocator.p()));
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self)));
            let h = <DirectHandle<fixed_array::FixedArray>>::from_handle(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).new_fixed_array(
                    10,
                    AllocationType::Old,
                    AllocationHint::new(),
                ),
            );
            list.push_back(Ptr::to(&mut h.ptr()));
            let l = Utils::fixed_array_to_local_direct_handle(h);
            weak.reset_with_isolate(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
                l.p(),
            );
            weak.set_weak();
        }
        {
            rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(self.heap()));
            self.invoke_major_gc();
        }
        expect_true_2!(
            weak.is_empty(),
            c"../../test/unittests/heap/strong-root-allocator-unittest.cc",
            c"weak.IsEmpty()",
            162
        );
    }
}

pub static STRONG_ROOT_ALLOCATOR_TEST_LIST_NOT_RETAINED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strong_root_allocator_test_list_not_retained_test_test_info() {
    *STRONG_ROOT_ALLOCATOR_TEST_LIST_NOT_RETAINED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StrongRootAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"ListNotRetained".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 141)).0), get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".p(), 141), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".p(), 141), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStrongRootAllocatorTestListNotRetainedTest>(TestFactoryImpl::<StrongRootAllocatorTestListNotRetainedTest>::new_strong_root_allocator_test_list_not_retained_test())).0).release().cast())
    };
}

impl StrongRootAllocatorTestListNotRetainedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRONG_ROOT_ALLOCATOR_TEST_LIST_NOT_RETAINED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTestListNotRetainedTestVtable {
    pub destroy: unsafe fn(*mut StrongRootAllocatorTestListNotRetainedTest),
    pub delete: unsafe fn(*mut StrongRootAllocatorTestListNotRetainedTest),
    pub set_up: unsafe fn(*mut StrongRootAllocatorTestListNotRetainedTest),
    pub tear_down: unsafe fn(*mut StrongRootAllocatorTestListNotRetainedTest),
    pub test_body: unsafe fn(*mut StrongRootAllocatorTestListNotRetainedTest),
    pub setup: unsafe fn(*mut StrongRootAllocatorTestListNotRetainedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRONG_ROOT_ALLOCATOR_TEST_LIST_NOT_RETAINED_TEST_VTABLE: rt::Const<(
    rt::VTable<StrongRootAllocatorTestListNotRetainedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StrongRootAllocatorTestListNotRetainedTestVtable {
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
pub struct StrongRootAllocatorTestSetNotRetainedTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(StrongRootAllocatorTestSetNotRetainedTest, base: TestWithHeapInternals);

impl StrongRootAllocatorTestSetNotRetainedTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        rt::scoped!(Global<FixedArray>, weak = Global::<FixedArray>::new());
        let allocator = StrongRootAllocatorUsize::new(self.heap());
        rt::object!(s = SetUsizeStrongRootAllocator::construct_with_value(allocator.p()));
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self)));
            let h = <DirectHandle<fixed_array::FixedArray>>::from_handle(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).new_fixed_array(
                    10,
                    AllocationType::Old,
                    AllocationHint::new(),
                ),
            );
            s.insert(Ptr::to(&mut h.ptr()));
            let l = Utils::fixed_array_to_local_direct_handle(h);
            weak.reset_with_isolate(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
                l.p(),
            );
            weak.set_weak();
        }
        {
            rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(self.heap()));
            self.invoke_major_gc();
        }
        expect_true_2!(
            weak.is_empty(),
            c"../../test/unittests/heap/strong-root-allocator-unittest.cc",
            c"weak.IsEmpty()",
            187
        );
    }
}

pub static STRONG_ROOT_ALLOCATOR_TEST_SET_NOT_RETAINED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strong_root_allocator_test_set_not_retained_test_test_info() {
    *STRONG_ROOT_ALLOCATOR_TEST_SET_NOT_RETAINED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StrongRootAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"SetNotRetained".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 165)).0), get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".p(), 165), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".p(), 165), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStrongRootAllocatorTestSetNotRetainedTest>(TestFactoryImpl::<StrongRootAllocatorTestSetNotRetainedTest>::new_strong_root_allocator_test_set_not_retained_test())).0).release().cast())
    };
}

impl StrongRootAllocatorTestSetNotRetainedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRONG_ROOT_ALLOCATOR_TEST_SET_NOT_RETAINED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTestSetNotRetainedTestVtable {
    pub destroy: unsafe fn(*mut StrongRootAllocatorTestSetNotRetainedTest),
    pub delete: unsafe fn(*mut StrongRootAllocatorTestSetNotRetainedTest),
    pub set_up: unsafe fn(*mut StrongRootAllocatorTestSetNotRetainedTest),
    pub tear_down: unsafe fn(*mut StrongRootAllocatorTestSetNotRetainedTest),
    pub test_body: unsafe fn(*mut StrongRootAllocatorTestSetNotRetainedTest),
    pub setup: unsafe fn(*mut StrongRootAllocatorTestSetNotRetainedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRONG_ROOT_ALLOCATOR_TEST_SET_NOT_RETAINED_TEST_VTABLE: rt::Const<(
    rt::VTable<StrongRootAllocatorTestSetNotRetainedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StrongRootAllocatorTestSetNotRetainedTestVtable {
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
pub struct StrongRootAllocatorTestLocalVectorTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(StrongRootAllocatorTestLocalVectorTest, base: TestWithHeapInternals);

impl StrongRootAllocatorTestLocalVectorTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        rt::scoped!(Global<FixedArray>, weak = Global::<FixedArray>::new());
        {
            let _outer_scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self)));
            // LocalVector uses the StrongRootAllocator for its backing store.
            rt::scoped!(
                LocalVector<FixedArray>,
                v = LocalVector::<FixedArray>::with_n(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        self
                    ),
                    10
                )
            );
            {
                rt::object!(
                    inner_scope = EscapableHandleScope::construct(WithIsolateMixin::<
                        WithCppHeap<TestWithPlatform>,
                        { CountersMode::NoCounters as u32 },
                    >::v8_isolate(self))
                );
                let h = <DirectHandle<fixed_array::FixedArray>>::from_handle(
                    WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).new_fixed_array(
                        10,
                        AllocationType::Old,
                        AllocationHint::new(),
                    ),
                );
                let l = Utils::fixed_array_to_local_direct_handle(h);
                weak.reset_with_isolate(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        self,
                    ),
                    l.p(),
                );
                weak.set_weak();
                *v.index(7).m() = inner_scope.escape(l);
            }
            {
                rt::object!(
                    no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(self.heap())
                );
                self.invoke_major_gc();
            }
            expect_false_2!(
                weak.is_empty(),
                c"../../test/unittests/heap/strong-root-allocator-unittest.cc",
                c"weak.IsEmpty()",
                213
            );
        }
        {
            rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(self.heap()));
            self.invoke_major_gc();
        }
        expect_true_2!(
            weak.is_empty(),
            c"../../test/unittests/heap/strong-root-allocator-unittest.cc",
            c"weak.IsEmpty()",
            220
        );
    }
}

pub static STRONG_ROOT_ALLOCATOR_TEST_LOCAL_VECTOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_strong_root_allocator_test_local_vector_test_test_info() {
    *STRONG_ROOT_ALLOCATOR_TEST_LOCAL_VECTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"StrongRootAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"LocalVector".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 190)).0), get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".p(), 190), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".p(), 190), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrStrongRootAllocatorTestLocalVectorTest>(TestFactoryImpl::<StrongRootAllocatorTestLocalVectorTest>::new_strong_root_allocator_test_local_vector_test())).0).release().cast())
    };
}

impl StrongRootAllocatorTestLocalVectorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(STRONG_ROOT_ALLOCATOR_TEST_LOCAL_VECTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTestLocalVectorTestVtable {
    pub destroy: unsafe fn(*mut StrongRootAllocatorTestLocalVectorTest),
    pub delete: unsafe fn(*mut StrongRootAllocatorTestLocalVectorTest),
    pub set_up: unsafe fn(*mut StrongRootAllocatorTestLocalVectorTest),
    pub tear_down: unsafe fn(*mut StrongRootAllocatorTestLocalVectorTest),
    pub test_body: unsafe fn(*mut StrongRootAllocatorTestLocalVectorTest),
    pub setup: unsafe fn(*mut StrongRootAllocatorTestLocalVectorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRONG_ROOT_ALLOCATOR_TEST_LOCAL_VECTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<StrongRootAllocatorTestLocalVectorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StrongRootAllocatorTestLocalVectorTestVtable {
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
