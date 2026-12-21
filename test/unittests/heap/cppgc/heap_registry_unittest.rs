// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/heap-registry-unittest.cc

use std::ptr;
use crate::include::cppgc::allocation::make_garbage_collected;
use crate::include::cppgc::heap::{Heap, HeapOptions};
use crate::include::cppgc::platform::Platform;
use crate::lib::algorithm::find_ptr_ptr;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::memory::{
    UniquePtrHeapRegistryTestDoesNotFindNullptrTest, UniquePtrHeapRegistryTestDoesNotFindOffHeapTest,
    UniquePtrHeapRegistryTestDoesNotFindStackAddressTest, UniquePtrHeapRegistryTestEmptyTest,
    UniquePtrHeapRegistryTestFindsRightHeapForOnHeapAddressTest, UniquePtrHeapRegistryTestRegisterUnregisterHeapsTest,
    allocator, default_delete, make_unique, shared_ptr, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::heap::cppgc_internal::heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::process_heap::HeapRegistry;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_heap_registry_test;
use crate::test_::unittests::heap::cppgc::tests::{TEST_WITH_PLATFORM_PLATFORM, TestWithPlatform};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_ptr, expect_eq, expect_eq_2,
    expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTest {
    pub base: TestWithPlatform,
}

rt::derives!(HeapRegistryTest, base: TestWithPlatform);

impl HeapRegistryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HEAP_REGISTRY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTestVtable {
    pub destroy: unsafe fn(*mut HeapRegistryTest),
    pub delete: unsafe fn(*mut HeapRegistryTest),
    pub set_up: unsafe fn(*mut HeapRegistryTest),
    pub tear_down: unsafe fn(*mut HeapRegistryTest),
    pub test_body: unsafe fn(*mut HeapRegistryTest),
    pub setup: unsafe fn(*mut HeapRegistryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_REGISTRY_TEST_VTABLE: rt::Const<(rt::VTable<HeapRegistryTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HeapRegistryTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTestEmptyTest {
    pub base: HeapRegistryTest,
}

rt::derives!(HeapRegistryTestEmptyTest, base: HeapRegistryTest);

impl HeapRegistryTestEmptyTest {
    pub unsafe fn test_body(&self) {
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut HeapRegistry::get_registered_heaps_for_testing().size()),
            u32,
            usize,
            c"0u",
            c"HeapRegistry::GetRegisteredHeapsForTesting().size()",
            c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc",
            20
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"HeapRegistryTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Empty".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    19,
                ))
                .0,
            ),
            get_type_id_heap_registry_test(),
            SuiteApiResolver::<HeapRegistryTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".p(),
                19,
            ),
            SuiteApiResolver::<HeapRegistryTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".p(),
                19,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrHeapRegistryTestEmptyTest>(
                    TestFactoryImpl::<HeapRegistryTestEmptyTest>::new_heap_registry_test_empty_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl HeapRegistryTestEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapRegistryTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(HEAP_REGISTRY_TEST_EMPTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapRegistryTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTestEmptyTestVtable {
    pub destroy: unsafe fn(*mut HeapRegistryTestEmptyTest),
    pub delete: unsafe fn(*mut HeapRegistryTestEmptyTest),
    pub set_up: unsafe fn(*mut HeapRegistryTestEmptyTest),
    pub tear_down: unsafe fn(*mut HeapRegistryTestEmptyTest),
    pub test_body: unsafe fn(*mut HeapRegistryTestEmptyTest),
    pub setup: unsafe fn(*mut HeapRegistryTestEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_REGISTRY_TEST_EMPTY_TEST_VTABLE: rt::Const<(rt::VTable<HeapRegistryTestEmptyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HeapRegistryTestEmptyTestVtable {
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

pub unsafe fn contains(storage: Ptr<vector<Ptr<HeapBase>, allocator<Ptr<HeapBase>>>>, needle: Ptr<Heap>) -> bool {
    !eq_wrap_iter(
        storage.end(),
        find_ptr_ptr::<_, *mut HeapBase>(
            storage.begin(),
            storage.end(),
            Ptr::to(&mut heap::Heap::from(needle).as_base()),
        ),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTestRegisterUnregisterHeapsTest {
    pub base: HeapRegistryTest,
}

rt::derives!(HeapRegistryTestRegisterUnregisterHeapsTest, base: HeapRegistryTest);

impl HeapRegistryTestRegisterUnregisterHeapsTest {
    pub unsafe fn test_body(&self) {
        let storage = HeapRegistry::get_registered_heaps_for_testing();
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut storage.size()),
            u32,
            usize,
            c"0u",
            c"storage.size()",
            c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc",
            35
        );
        {
            rt::scoped!(unique_ptr<Heap, default_delete<Heap>>, heap1 = {
                let a = <shared_ptr<Platform>>::from_shared_ptr_copy(*TEST_WITH_PLATFORM_PLATFORM.p());
                rt::object!(t = HeapOptions::default());
                Heap::create(a, t)
            });
            expect_true!(
                contains(storage, heap1.get()),
                c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc",
                c"Contains(storage, heap1.get())",
                38
            );
            expect_eq!(
                Ptr::to(&mut 1),
                Ptr::to(&mut storage.size()),
                u32,
                usize,
                c"1u",
                c"storage.size()",
                c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc",
                39
            );
            {
                rt::scoped!(unique_ptr<Heap, default_delete<Heap>>, heap2 = {
                    let a = <shared_ptr<Platform>>::from_shared_ptr_copy(*TEST_WITH_PLATFORM_PLATFORM.p());
                    rt::object!(t = HeapOptions::default());
                    Heap::create(a, t)
                });
                expect_true!(
                    contains(storage, heap1.get()),
                    c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc",
                    c"Contains(storage, heap1.get())",
                    42
                );
                expect_true!(
                    contains(storage, heap2.get()),
                    c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc",
                    c"Contains(storage, heap2.get())",
                    43
                );
                expect_eq_2!(
                    Ptr::to(&mut 2),
                    Ptr::to(&mut storage.size()),
                    u32,
                    usize,
                    c"2u",
                    c"storage.size()",
                    c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc",
                    44
                );
            }
            expect_true!(
                contains(storage, heap1.get()),
                c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc",
                c"Contains(storage, heap1.get())",
                46
            );
            expect_eq_2!(
                Ptr::to(&mut 1),
                Ptr::to(&mut storage.size()),
                u32,
                usize,
                c"1u",
                c"storage.size()",
                c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc",
                47
            );
        }
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut storage.size()),
            u32,
            usize,
            c"0u",
            c"storage.size()",
            c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc",
            49
        );
    }
}

pub static HEAP_REGISTRY_TEST_REGISTER_UNREGISTER_HEAPS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_registry_test_register_unregister_heaps_test_test_info() {
    *HEAP_REGISTRY_TEST_REGISTER_UNREGISTER_HEAPS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapRegistryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RegisterUnregisterHeaps".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 33)).0), get_type_id_heap_registry_test(), SuiteApiResolver::<HeapRegistryTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".p(), 33), SuiteApiResolver::<HeapRegistryTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".p(), 33), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapRegistryTestRegisterUnregisterHeapsTest>(TestFactoryImpl::<HeapRegistryTestRegisterUnregisterHeapsTest>::new_heap_registry_test_register_unregister_heaps_test())).0).release().cast())
    };
}

impl HeapRegistryTestRegisterUnregisterHeapsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapRegistryTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_REGISTRY_TEST_REGISTER_UNREGISTER_HEAPS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapRegistryTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTestRegisterUnregisterHeapsTestVtable {
    pub destroy: unsafe fn(*mut HeapRegistryTestRegisterUnregisterHeapsTest),
    pub delete: unsafe fn(*mut HeapRegistryTestRegisterUnregisterHeapsTest),
    pub set_up: unsafe fn(*mut HeapRegistryTestRegisterUnregisterHeapsTest),
    pub tear_down: unsafe fn(*mut HeapRegistryTestRegisterUnregisterHeapsTest),
    pub test_body: unsafe fn(*mut HeapRegistryTestRegisterUnregisterHeapsTest),
    pub setup: unsafe fn(*mut HeapRegistryTestRegisterUnregisterHeapsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_REGISTRY_TEST_REGISTER_UNREGISTER_HEAPS_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapRegistryTestRegisterUnregisterHeapsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HeapRegistryTestRegisterUnregisterHeapsTestVtable {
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
pub struct HeapRegistryTestDoesNotFindNullptrTest {
    pub base: HeapRegistryTest,
}

rt::derives!(HeapRegistryTestDoesNotFindNullptrTest, base: HeapRegistryTest);

impl HeapRegistryTestDoesNotFindNullptrTest {
    pub unsafe fn test_body(&self) {
        let _heap = rt::scoped({
            let a = <shared_ptr<Platform>>::from_shared_ptr_copy(*TEST_WITH_PLATFORM_PLATFORM.p());
            rt::object!(t = HeapOptions::default());
            Heap::create(a, t)
        });
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<HeapBase>(c"nullptr".p(), c"HeapRegistry::TryFromManagedPointer(nullptr)".p(), Ptr::null(), HeapRegistry::try_from_managed_pointer(Ptr::null())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".p(),
                    54,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static HEAP_REGISTRY_TEST_DOES_NOT_FIND_NULLPTR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_registry_test_does_not_find_nullptr_test_test_info() {
    *HEAP_REGISTRY_TEST_DOES_NOT_FIND_NULLPTR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapRegistryTest".p(), rt::zeroed!(allocator<i8>))).0), c"DoesNotFindNullptr".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 52)).0), get_type_id_heap_registry_test(), SuiteApiResolver::<HeapRegistryTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".p(), 52), SuiteApiResolver::<HeapRegistryTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".p(), 52), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapRegistryTestDoesNotFindNullptrTest>(TestFactoryImpl::<HeapRegistryTestDoesNotFindNullptrTest>::new_heap_registry_test_does_not_find_nullptr_test())).0).release().cast())
    };
}

impl HeapRegistryTestDoesNotFindNullptrTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapRegistryTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_REGISTRY_TEST_DOES_NOT_FIND_NULLPTR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapRegistryTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTestDoesNotFindNullptrTestVtable {
    pub destroy: unsafe fn(*mut HeapRegistryTestDoesNotFindNullptrTest),
    pub delete: unsafe fn(*mut HeapRegistryTestDoesNotFindNullptrTest),
    pub set_up: unsafe fn(*mut HeapRegistryTestDoesNotFindNullptrTest),
    pub tear_down: unsafe fn(*mut HeapRegistryTestDoesNotFindNullptrTest),
    pub test_body: unsafe fn(*mut HeapRegistryTestDoesNotFindNullptrTest),
    pub setup: unsafe fn(*mut HeapRegistryTestDoesNotFindNullptrTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_REGISTRY_TEST_DOES_NOT_FIND_NULLPTR_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapRegistryTestDoesNotFindNullptrTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HeapRegistryTestDoesNotFindNullptrTestVtable {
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
pub struct HeapRegistryTestDoesNotFindStackAddressTest {
    pub base: HeapRegistryTest,
}

rt::derives!(HeapRegistryTestDoesNotFindStackAddressTest, base: HeapRegistryTest);

impl HeapRegistryTestDoesNotFindStackAddressTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<Heap, default_delete<Heap>>, heap = {
            let a = <shared_ptr<Platform>>::from_shared_ptr_copy(*TEST_WITH_PLATFORM_PLATFORM.p());
            rt::object!(t = HeapOptions::default());
            Heap::create(a, t)
        });
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<HeapBase>(c"nullptr".p(), c"HeapRegistry::TryFromManagedPointer(&heap)".p(), Ptr::null(), HeapRegistry::try_from_managed_pointer(heap.p().cast())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".p(),
                    59,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static HEAP_REGISTRY_TEST_DOES_NOT_FIND_STACK_ADDRESS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_registry_test_does_not_find_stack_address_test_test_info() {
    *HEAP_REGISTRY_TEST_DOES_NOT_FIND_STACK_ADDRESS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapRegistryTest".p(), rt::zeroed!(allocator<i8>))).0), c"DoesNotFindStackAddress".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 57)).0), get_type_id_heap_registry_test(), SuiteApiResolver::<HeapRegistryTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".p(), 57), SuiteApiResolver::<HeapRegistryTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".p(), 57), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapRegistryTestDoesNotFindStackAddressTest>(TestFactoryImpl::<HeapRegistryTestDoesNotFindStackAddressTest>::new_heap_registry_test_does_not_find_stack_address_test())).0).release().cast())
    };
}

impl HeapRegistryTestDoesNotFindStackAddressTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapRegistryTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_REGISTRY_TEST_DOES_NOT_FIND_STACK_ADDRESS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapRegistryTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTestDoesNotFindStackAddressTestVtable {
    pub destroy: unsafe fn(*mut HeapRegistryTestDoesNotFindStackAddressTest),
    pub delete: unsafe fn(*mut HeapRegistryTestDoesNotFindStackAddressTest),
    pub set_up: unsafe fn(*mut HeapRegistryTestDoesNotFindStackAddressTest),
    pub tear_down: unsafe fn(*mut HeapRegistryTestDoesNotFindStackAddressTest),
    pub test_body: unsafe fn(*mut HeapRegistryTestDoesNotFindStackAddressTest),
    pub setup: unsafe fn(*mut HeapRegistryTestDoesNotFindStackAddressTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_REGISTRY_TEST_DOES_NOT_FIND_STACK_ADDRESS_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapRegistryTestDoesNotFindStackAddressTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HeapRegistryTestDoesNotFindStackAddressTestVtable {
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
pub struct HeapRegistryTestDoesNotFindOffHeapTest {
    pub base: HeapRegistryTest,
}

rt::derives!(HeapRegistryTestDoesNotFindOffHeapTest, base: HeapRegistryTest);

impl HeapRegistryTestDoesNotFindOffHeapTest {
    pub unsafe fn test_body(&self) {
        let _heap = rt::scoped({
            let a = <shared_ptr<Platform>>::from_shared_ptr_copy(*TEST_WITH_PLATFORM_PLATFORM.p());
            rt::object!(t = HeapOptions::default());
            Heap::create(a, t)
        });
        rt::scoped!(unique_ptr<i8, default_delete<i8>>, dummy = make_unique::<i8, unique_ptr<i8, default_delete<i8>>>(0));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<HeapBase>(c"nullptr".p(), c"HeapRegistry::TryFromManagedPointer(dummy.get())".p(), Ptr::null(), HeapRegistry::try_from_managed_pointer(dummy.get().cast())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".p(),
                    65,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static HEAP_REGISTRY_TEST_DOES_NOT_FIND_OFF_HEAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_registry_test_does_not_find_off_heap_test_test_info() {
    *HEAP_REGISTRY_TEST_DOES_NOT_FIND_OFF_HEAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapRegistryTest".p(), rt::zeroed!(allocator<i8>))).0), c"DoesNotFindOffHeap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 62)).0), get_type_id_heap_registry_test(), SuiteApiResolver::<HeapRegistryTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".p(), 62), SuiteApiResolver::<HeapRegistryTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".p(), 62), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapRegistryTestDoesNotFindOffHeapTest>(TestFactoryImpl::<HeapRegistryTestDoesNotFindOffHeapTest>::new_heap_registry_test_does_not_find_off_heap_test())).0).release().cast())
    };
}

impl HeapRegistryTestDoesNotFindOffHeapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapRegistryTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_REGISTRY_TEST_DOES_NOT_FIND_OFF_HEAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapRegistryTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTestDoesNotFindOffHeapTestVtable {
    pub destroy: unsafe fn(*mut HeapRegistryTestDoesNotFindOffHeapTest),
    pub delete: unsafe fn(*mut HeapRegistryTestDoesNotFindOffHeapTest),
    pub set_up: unsafe fn(*mut HeapRegistryTestDoesNotFindOffHeapTest),
    pub tear_down: unsafe fn(*mut HeapRegistryTestDoesNotFindOffHeapTest),
    pub test_body: unsafe fn(*mut HeapRegistryTestDoesNotFindOffHeapTest),
    pub setup: unsafe fn(*mut HeapRegistryTestDoesNotFindOffHeapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_REGISTRY_TEST_DOES_NOT_FIND_OFF_HEAP_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapRegistryTestDoesNotFindOffHeapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HeapRegistryTestDoesNotFindOffHeapTestVtable {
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
pub struct GCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTestFindsRightHeapForOnHeapAddressTest {
    pub base: HeapRegistryTest,
}

rt::derives!(HeapRegistryTestFindsRightHeapForOnHeapAddressTest, base: HeapRegistryTest);

impl HeapRegistryTestFindsRightHeapForOnHeapAddressTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<Heap, default_delete<Heap>>, heap1 = {
            let a = <shared_ptr<Platform>>::from_shared_ptr_copy(*TEST_WITH_PLATFORM_PLATFORM.p());
            rt::object!(t = HeapOptions::default());
            Heap::create(a, t)
        });
        rt::scoped!(unique_ptr<Heap, default_delete<Heap>>, heap2 = {
            let a = <shared_ptr<Platform>>::from_shared_ptr_copy(*TEST_WITH_PLATFORM_PLATFORM.p());
            rt::object!(t = HeapOptions::default());
            Heap::create(a, t)
        });
        let o = make_garbage_collected::<GCed>(heap1.get_allocation_handle());
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<HeapBase>, Ptr<HeapBase>, ()>(c"&cppgc::internal::Heap::From(heap1.get())->AsBase()".p(), c"HeapRegistry::TryFromManagedPointer(o)".p(), Ptr::to(&mut heap::Heap::from_mut(heap1.get()).as_base_mut()), Ptr::to(&mut HeapRegistry::try_from_managed_pointer(o.cast()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".p(),
                        82,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_ptr::<HeapBase>(c"&cppgc::internal::Heap::From(heap2.get())->AsBase()".p(), c"HeapRegistry::TryFromManagedPointer(o)".p(), Ptr::to(&mut heap::Heap::from_mut(heap2.get()).as_base_mut()), Ptr::to(&mut HeapRegistry::try_from_managed_pointer(o.cast()))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".p(),
                    84,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static HEAP_REGISTRY_TEST_FINDS_RIGHT_HEAP_FOR_ON_HEAP_ADDRESS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_heap_registry_test_finds_right_heap_for_on_heap_address_test_test_info() {
    *HEAP_REGISTRY_TEST_FINDS_RIGHT_HEAP_FOR_ON_HEAP_ADDRESS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapRegistryTest".p(), rt::zeroed!(allocator<i8>))).0), c"FindsRightHeapForOnHeapAddress".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 77)).0), get_type_id_heap_registry_test(), SuiteApiResolver::<HeapRegistryTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".p(), 77), SuiteApiResolver::<HeapRegistryTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".p(), 77), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapRegistryTestFindsRightHeapForOnHeapAddressTest>(TestFactoryImpl::<HeapRegistryTestFindsRightHeapForOnHeapAddressTest>::new_heap_registry_test_finds_right_heap_for_on_heap_address_test())).0).release().cast())
    };
}

impl HeapRegistryTestFindsRightHeapForOnHeapAddressTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HeapRegistryTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_REGISTRY_TEST_FINDS_RIGHT_HEAP_FOR_ON_HEAP_ADDRESS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HeapRegistryTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTestFindsRightHeapForOnHeapAddressTestVtable {
    pub destroy: unsafe fn(*mut HeapRegistryTestFindsRightHeapForOnHeapAddressTest),
    pub delete: unsafe fn(*mut HeapRegistryTestFindsRightHeapForOnHeapAddressTest),
    pub set_up: unsafe fn(*mut HeapRegistryTestFindsRightHeapForOnHeapAddressTest),
    pub tear_down: unsafe fn(*mut HeapRegistryTestFindsRightHeapForOnHeapAddressTest),
    pub test_body: unsafe fn(*mut HeapRegistryTestFindsRightHeapForOnHeapAddressTest),
    pub setup: unsafe fn(*mut HeapRegistryTestFindsRightHeapForOnHeapAddressTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_REGISTRY_TEST_FINDS_RIGHT_HEAP_FOR_ON_HEAP_ADDRESS_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapRegistryTestFindsRightHeapForOnHeapAddressTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HeapRegistryTestFindsRightHeapForOnHeapAddressTestVtable {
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
