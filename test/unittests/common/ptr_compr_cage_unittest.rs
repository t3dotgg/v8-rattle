// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/common/ptr-compr-cage-unittest.cc

use std::ptr;
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_isolate::{CreateParams, Isolate, IsolateScope};
use crate::lib::memory::{
    UniquePtrPtrComprCageTestPtrComprCageAndIsolateRootTest, UniquePtrPtrComprCageTestPtrComprCageCodeRangeTest,
    UniquePtrPtrComprCageTestSharedPtrComprCageCodeRangeTest, UniquePtrPtrComprCageTestSharedPtrComprCageRaceTest,
    UniquePtrPtrComprCageTestSharedPtrComprCageTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::vector::{VectorIsolateAllocatingThread, vector};
use crate::src::base::logging::{check, check_eq, check_ne, v8_fatal};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::common::globals::{AllocationHint, AllocationType, PtrComprCageBase};
use crate::src::common::ptr_compr::get_ptr_compr_cage_base_with_object;
use crate::src::copies::base::logging::cmp_eq_impl_lhs_address_region;
use crate::src::execution::isolate;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::objects::fixed_array::FixedArray;
use crate::test_::unittests::copies::lib::memory::make_unique_isolate_allocating_thread;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_ptr_compr_cage_base;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_ptr_compr_cage_test;
use crate::test_::unittests::test_utils::TestWithPlatform;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PtrComprCageTest {
    pub base: TestWithPlatform,
    pub array_buffer_allocator: unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>,
}

rt::derives!(PtrComprCageTest, base: TestWithPlatform);

impl PtrComprCageTest {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(PTR_COMPR_CAGE_TEST_VTABLE));
        self.array_buffer_allocator.destroy::<(), (), (), ()>();
        TestWithPlatform::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PTR_COMPR_CAGE_TEST_VTABLE));
        self.m().array_buffer_allocator =
            unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::with_ptr(
                ArrayBufferAllocator::new_default_allocator(),
            );
    }

    #[inline]
    pub unsafe fn array_buffer_allocator(&self) -> Ptr<ArrayBufferAllocator> { self.array_buffer_allocator.get() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PtrComprCageTestVtable {
    pub destroy: unsafe fn(*mut PtrComprCageTest),
    pub delete: unsafe fn(*mut PtrComprCageTest),
    pub set_up: unsafe fn(*mut PtrComprCageTest),
    pub tear_down: unsafe fn(*mut PtrComprCageTest),
    pub test_body: unsafe fn(*mut PtrComprCageTest),
    pub setup: unsafe fn(*mut PtrComprCageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PTR_COMPR_CAGE_TEST_VTABLE: rt::Const<(rt::VTable<PtrComprCageTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PtrComprCageTestVtable {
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
pub struct PtrComprCageTestPtrComprCageAndIsolateRootTest {
    pub base: PtrComprCageTest,
}

rt::derives!(PtrComprCageTestPtrComprCageAndIsolateRootTest, base: PtrComprCageTest);

impl PtrComprCageTestPtrComprCageAndIsolateRootTest {
    pub unsafe fn test_body(&self) {
        rt::object!(create_params = CreateParams::construct());
        create_params.m().array_buffer_allocator = self.array_buffer_allocator();
        let isolate1 = Isolate::make(create_params);
        let i_isolate1 = isolate1.cast::<isolate::Isolate>();
        let isolate2 = Isolate::make(create_params);
        let i_isolate2 = isolate2.cast::<isolate::Isolate>();
        check_ne!(
            i_isolate1.isolate_root(),
            i_isolate2.isolate_root(),
            c"i_isolate1->isolate_root() != i_isolate2->isolate_root()"
        );
        check_eq!(
            i_isolate1.cage_base(),
            i_isolate2.cage_base(),
            c"i_isolate1->cage_base() == i_isolate2->cage_base()"
        );
        isolate2.dispose();
        isolate1.dispose();
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PtrComprCageTest".p(), rt::zeroed!(allocator<i8>))).0), c"PtrComprCageAndIsolateRoot".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/common/ptr-compr-cage-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 31)).0), get_type_id_ptr_compr_cage_test(), SuiteApiResolver::<PtrComprCageTest>::get_set_up_case_or_suite(c"../../test/unittests/common/ptr-compr-cage-unittest.cc".p(), 31), SuiteApiResolver::<PtrComprCageTest>::get_tear_down_case_or_suite(c"../../test/unittests/common/ptr-compr-cage-unittest.cc".p(), 31), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPtrComprCageTestPtrComprCageAndIsolateRootTest>(TestFactoryImpl::<PtrComprCageTestPtrComprCageAndIsolateRootTest>::new_ptr_compr_cage_test_ptr_compr_cage_and_isolate_root_test())).0).release().cast())
    };
}

impl PtrComprCageTestPtrComprCageAndIsolateRootTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PtrComprCageTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PTR_COMPR_CAGE_TEST_PTR_COMPR_CAGE_AND_ISOLATE_ROOT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PtrComprCageTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PtrComprCageTestPtrComprCageAndIsolateRootTestVtable {
    pub destroy: unsafe fn(*mut PtrComprCageTestPtrComprCageAndIsolateRootTest),
    pub delete: unsafe fn(*mut PtrComprCageTestPtrComprCageAndIsolateRootTest),
    pub set_up: unsafe fn(*mut PtrComprCageTestPtrComprCageAndIsolateRootTest),
    pub tear_down: unsafe fn(*mut PtrComprCageTestPtrComprCageAndIsolateRootTest),
    pub test_body: unsafe fn(*mut PtrComprCageTestPtrComprCageAndIsolateRootTest),
    pub setup: unsafe fn(*mut PtrComprCageTestPtrComprCageAndIsolateRootTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PTR_COMPR_CAGE_TEST_PTR_COMPR_CAGE_AND_ISOLATE_ROOT_TEST_VTABLE: rt::Const<(
    rt::VTable<PtrComprCageTestPtrComprCageAndIsolateRootTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PtrComprCageTestPtrComprCageAndIsolateRootTestVtable {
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
pub struct PtrComprCageTestPtrComprCageCodeRangeTest {
    pub base: PtrComprCageTest,
}

rt::derives!(PtrComprCageTestPtrComprCageCodeRangeTest, base: PtrComprCageTest);

impl PtrComprCageTestPtrComprCageCodeRangeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(create_params = CreateParams::construct());
        create_params.m().array_buffer_allocator = self.array_buffer_allocator();
        let isolate = Isolate::make(create_params);
        let i_isolate = isolate.cast::<isolate::Isolate>();
        let cage = i_isolate.get_ptr_compr_code_cage_for_testing();
        if i_isolate.requires_code_range() {
            check!(!i_isolate.heap_mut().code_region().is_empty(), c"!i_isolate->heap()->code_region().is_empty()");
            check!(cage.reservation().in_vm(i_isolate.heap_mut().code_region().begin(), i_isolate.heap_mut().code_region().size()), c"cage->reservation()->InVM(i_isolate->heap()->code_region().begin(), i_isolate->heap()->code_region().size())");
        }
        isolate.dispose();
    }
}

pub static PTR_COMPR_CAGE_TEST_PTR_COMPR_CAGE_CODE_RANGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_ptr_compr_cage_test_ptr_compr_cage_code_range_test_test_info() {
    *PTR_COMPR_CAGE_TEST_PTR_COMPR_CAGE_CODE_RANGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PtrComprCageTest".p(), rt::zeroed!(allocator<i8>))).0), c"PtrComprCageCodeRange".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/common/ptr-compr-cage-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 49)).0), get_type_id_ptr_compr_cage_test(), SuiteApiResolver::<PtrComprCageTest>::get_set_up_case_or_suite(c"../../test/unittests/common/ptr-compr-cage-unittest.cc".p(), 49), SuiteApiResolver::<PtrComprCageTest>::get_tear_down_case_or_suite(c"../../test/unittests/common/ptr-compr-cage-unittest.cc".p(), 49), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPtrComprCageTestPtrComprCageCodeRangeTest>(TestFactoryImpl::<PtrComprCageTestPtrComprCageCodeRangeTest>::new_ptr_compr_cage_test_ptr_compr_cage_code_range_test())).0).release().cast())
    };
}

impl PtrComprCageTestPtrComprCageCodeRangeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PtrComprCageTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PTR_COMPR_CAGE_TEST_PTR_COMPR_CAGE_CODE_RANGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PtrComprCageTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PtrComprCageTestPtrComprCageCodeRangeTestVtable {
    pub destroy: unsafe fn(*mut PtrComprCageTestPtrComprCageCodeRangeTest),
    pub delete: unsafe fn(*mut PtrComprCageTestPtrComprCageCodeRangeTest),
    pub set_up: unsafe fn(*mut PtrComprCageTestPtrComprCageCodeRangeTest),
    pub tear_down: unsafe fn(*mut PtrComprCageTestPtrComprCageCodeRangeTest),
    pub test_body: unsafe fn(*mut PtrComprCageTestPtrComprCageCodeRangeTest),
    pub setup: unsafe fn(*mut PtrComprCageTestPtrComprCageCodeRangeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PTR_COMPR_CAGE_TEST_PTR_COMPR_CAGE_CODE_RANGE_TEST_VTABLE: rt::Const<(
    rt::VTable<PtrComprCageTestPtrComprCageCodeRangeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PtrComprCageTestPtrComprCageCodeRangeTestVtable {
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

pub unsafe fn get_ptr_compr_cage_base(isolate: Ptr<Isolate>) -> PtrComprCageBase {
    let i_isolate = isolate.cast::<isolate::Isolate>();
    let factory = i_isolate.factory();
    let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
    let _scope = rt::scoped(HandleScope::new(i_isolate));
    let isolate_object = <DirectHandle<FixedArray>>::from_handle(factory.new_fixed_array(
        100,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    get_ptr_compr_cage_base_with_object(isolate_object.deref().base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PtrComprCageTestSharedPtrComprCageTest {
    pub base: PtrComprCageTest,
}

rt::derives!(PtrComprCageTestSharedPtrComprCageTest, base: PtrComprCageTest);

impl PtrComprCageTestSharedPtrComprCageTest {
    pub unsafe fn test_body(&self) {
        rt::object!(create_params = CreateParams::construct());
        create_params.m().array_buffer_allocator = self.array_buffer_allocator();
        let isolate1 = Isolate::make(create_params);
        let isolate2 = Isolate::make(create_params);
        let _cmp =
            cmp_eq_impl_ptr_compr_cage_base(get_ptr_compr_cage_base(isolate1), get_ptr_compr_cage_base(isolate2));
        rt::check!(_cmp, v8_fatal, c"GetPtrComprCageBase(isolate1) == GetPtrComprCageBase(isolate2)");
        isolate2.dispose();
        isolate1.dispose();
    }
}

pub static PTR_COMPR_CAGE_TEST_SHARED_PTR_COMPR_CAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_ptr_compr_cage_test_shared_ptr_compr_cage_test_test_info() {
    *PTR_COMPR_CAGE_TEST_SHARED_PTR_COMPR_CAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PtrComprCageTest".p(), rt::zeroed!(allocator<i8>))).0), c"SharedPtrComprCage".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/common/ptr-compr-cage-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 79)).0), get_type_id_ptr_compr_cage_test(), SuiteApiResolver::<PtrComprCageTest>::get_set_up_case_or_suite(c"../../test/unittests/common/ptr-compr-cage-unittest.cc".p(), 79), SuiteApiResolver::<PtrComprCageTest>::get_tear_down_case_or_suite(c"../../test/unittests/common/ptr-compr-cage-unittest.cc".p(), 79), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPtrComprCageTestSharedPtrComprCageTest>(TestFactoryImpl::<PtrComprCageTestSharedPtrComprCageTest>::new_ptr_compr_cage_test_shared_ptr_compr_cage_test())).0).release().cast())
    };
}

impl PtrComprCageTestSharedPtrComprCageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PtrComprCageTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PTR_COMPR_CAGE_TEST_SHARED_PTR_COMPR_CAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PtrComprCageTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PtrComprCageTestSharedPtrComprCageTestVtable {
    pub destroy: unsafe fn(*mut PtrComprCageTestSharedPtrComprCageTest),
    pub delete: unsafe fn(*mut PtrComprCageTestSharedPtrComprCageTest),
    pub set_up: unsafe fn(*mut PtrComprCageTestSharedPtrComprCageTest),
    pub tear_down: unsafe fn(*mut PtrComprCageTestSharedPtrComprCageTest),
    pub test_body: unsafe fn(*mut PtrComprCageTestSharedPtrComprCageTest),
    pub setup: unsafe fn(*mut PtrComprCageTestSharedPtrComprCageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PTR_COMPR_CAGE_TEST_SHARED_PTR_COMPR_CAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<PtrComprCageTestSharedPtrComprCageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PtrComprCageTestSharedPtrComprCageTestVtable {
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
pub struct PtrComprCageTestSharedPtrComprCageCodeRangeTest {
    pub base: PtrComprCageTest,
}

rt::derives!(PtrComprCageTestSharedPtrComprCageCodeRangeTest, base: PtrComprCageTest);

impl PtrComprCageTestSharedPtrComprCageCodeRangeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(create_params = CreateParams::construct());
        create_params.m().array_buffer_allocator = self.array_buffer_allocator();
        let isolate1 = Isolate::make(create_params);
        let i_isolate1 = isolate1.cast::<isolate::Isolate>();
        let isolate2 = Isolate::make(create_params);
        let i_isolate2 = isolate2.cast::<isolate::Isolate>();
        if i_isolate1.requires_code_range() || i_isolate2.requires_code_range() {
            let _cmp = cmp_eq_impl_lhs_address_region(
                *i_isolate1.heap_mut().code_region(),
                *i_isolate2.heap_mut().code_region(),
            );
            rt::check!(_cmp, v8_fatal, c"i_isolate1->heap()->code_region() == i_isolate2->heap()->code_region()");
        }
        isolate2.dispose();
        isolate1.dispose();
    }
}

pub static PTR_COMPR_CAGE_TEST_SHARED_PTR_COMPR_CAGE_CODE_RANGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_ptr_compr_cage_test_shared_ptr_compr_cage_code_range_test_test_info() {
    *PTR_COMPR_CAGE_TEST_SHARED_PTR_COMPR_CAGE_CODE_RANGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PtrComprCageTest".p(), rt::zeroed!(allocator<i8>))).0), c"SharedPtrComprCageCodeRange".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/common/ptr-compr-cage-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 92)).0), get_type_id_ptr_compr_cage_test(), SuiteApiResolver::<PtrComprCageTest>::get_set_up_case_or_suite(c"../../test/unittests/common/ptr-compr-cage-unittest.cc".p(), 92), SuiteApiResolver::<PtrComprCageTest>::get_tear_down_case_or_suite(c"../../test/unittests/common/ptr-compr-cage-unittest.cc".p(), 92), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPtrComprCageTestSharedPtrComprCageCodeRangeTest>(TestFactoryImpl::<PtrComprCageTestSharedPtrComprCageCodeRangeTest>::new_ptr_compr_cage_test_shared_ptr_compr_cage_code_range_test())).0).release().cast())
    };
}

impl PtrComprCageTestSharedPtrComprCageCodeRangeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PtrComprCageTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PTR_COMPR_CAGE_TEST_SHARED_PTR_COMPR_CAGE_CODE_RANGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PtrComprCageTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PtrComprCageTestSharedPtrComprCageCodeRangeTestVtable {
    pub destroy: unsafe fn(*mut PtrComprCageTestSharedPtrComprCageCodeRangeTest),
    pub delete: unsafe fn(*mut PtrComprCageTestSharedPtrComprCageCodeRangeTest),
    pub set_up: unsafe fn(*mut PtrComprCageTestSharedPtrComprCageCodeRangeTest),
    pub tear_down: unsafe fn(*mut PtrComprCageTestSharedPtrComprCageCodeRangeTest),
    pub test_body: unsafe fn(*mut PtrComprCageTestSharedPtrComprCageCodeRangeTest),
    pub setup: unsafe fn(*mut PtrComprCageTestSharedPtrComprCageCodeRangeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PTR_COMPR_CAGE_TEST_SHARED_PTR_COMPR_CAGE_CODE_RANGE_TEST_VTABLE: rt::Const<(
    rt::VTable<PtrComprCageTestSharedPtrComprCageCodeRangeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PtrComprCageTestSharedPtrComprCageCodeRangeTestVtable {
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

pub const ISOLATES_TO_ALLOCATE: i32 = 25;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateAllocatingThread {
    pub base: Thread,
    pub array_buffer_allocator: Ptr<ArrayBufferAllocator>,
}

rt::derives!(IsolateAllocatingThread, base: Thread);

impl IsolateAllocatingThread {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<IsolateAllocatingThreadVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, array_buffer_allocator: Ptr<ArrayBufferAllocator>) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"IsolateAllocatingThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(ISOLATE_ALLOCATING_THREAD_VTABLE));
        self.m().array_buffer_allocator = array_buffer_allocator;
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::scoped!(
            vector<Ptr<Isolate>, allocator<Ptr<Isolate>>>,
            isolates = vector::<Ptr<Isolate>, allocator<Ptr<Isolate>>>::new()
        );
        rt::object!(create_params = CreateParams::construct());
        create_params.m().array_buffer_allocator = self.array_buffer_allocator;
        for _ in 0..ISOLATES_TO_ALLOCATE {
            isolates.push_back_move(Isolate::make(create_params));
        }
        for isolate in rt::values(isolates.begin_mut().__i, isolates.end_mut().__i) {
            isolate.dispose();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateAllocatingThreadVtable {
    pub destroy: unsafe fn(*mut IsolateAllocatingThread),
    pub delete: unsafe fn(*mut IsolateAllocatingThread),
    pub run: unsafe fn(*mut IsolateAllocatingThread),
    pub notify_started_and_dispatch: unsafe fn(*mut IsolateAllocatingThread),
    pub dispatch: unsafe fn(*mut IsolateAllocatingThread),
}

pub static ISOLATE_ALLOCATING_THREAD_VTABLE: rt::Const<(rt::VTable<IsolateAllocatingThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsolateAllocatingThreadVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PtrComprCageTestSharedPtrComprCageRaceTest {
    pub base: PtrComprCageTest,
}

rt::derives!(PtrComprCageTestSharedPtrComprCageRaceTest, base: PtrComprCageTest);

impl PtrComprCageTestSharedPtrComprCageRaceTest {
    pub unsafe fn test_body(&self) {
        // Make a bunch of Isolates concurrently as a smoke test against races during
        // initialization and de-initialization.

        // Repeat twice to enforce multiple initializations of CodeRange instances.
        let repeats: i32 = 2;
        for _ in 0..repeats {
            rt::object!(create_params = CreateParams::construct());
            create_params.m().array_buffer_allocator = self.array_buffer_allocator();
            let main_isolate = Isolate::make(create_params);
            rt::scoped!(VectorIsolateAllocatingThread, threads = VectorIsolateAllocatingThread::new());
            let threads_2: i32 = 10;
            for _ in 0..threads_2 {
                rt::scoped!(unique_ptr<IsolateAllocatingThread, default_delete<IsolateAllocatingThread>>, thread = make_unique_isolate_allocating_thread(self.array_buffer_allocator()));
                check!(thread.start(), c"thread->Start()");
                threads.push_back(thread.p());
            }
            for thread in rt::each(threads.begin_mut().__i, threads.end_mut().__i) {
                thread.join();
            }
            main_isolate.dispose();
        }
    }
}

pub static PTR_COMPR_CAGE_TEST_SHARED_PTR_COMPR_CAGE_RACE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_ptr_compr_cage_test_shared_ptr_compr_cage_race_test_test_info() {
    *PTR_COMPR_CAGE_TEST_SHARED_PTR_COMPR_CAGE_RACE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PtrComprCageTest".p(), rt::zeroed!(allocator<i8>))).0), c"SharedPtrComprCageRace".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/common/ptr-compr-cage-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 139)).0), get_type_id_ptr_compr_cage_test(), SuiteApiResolver::<PtrComprCageTest>::get_set_up_case_or_suite(c"../../test/unittests/common/ptr-compr-cage-unittest.cc".p(), 139), SuiteApiResolver::<PtrComprCageTest>::get_tear_down_case_or_suite(c"../../test/unittests/common/ptr-compr-cage-unittest.cc".p(), 139), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPtrComprCageTestSharedPtrComprCageRaceTest>(TestFactoryImpl::<PtrComprCageTestSharedPtrComprCageRaceTest>::new_ptr_compr_cage_test_shared_ptr_compr_cage_race_test())).0).release().cast())
    };
}

impl PtrComprCageTestSharedPtrComprCageRaceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PtrComprCageTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PTR_COMPR_CAGE_TEST_SHARED_PTR_COMPR_CAGE_RACE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PtrComprCageTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PtrComprCageTestSharedPtrComprCageRaceTestVtable {
    pub destroy: unsafe fn(*mut PtrComprCageTestSharedPtrComprCageRaceTest),
    pub delete: unsafe fn(*mut PtrComprCageTestSharedPtrComprCageRaceTest),
    pub set_up: unsafe fn(*mut PtrComprCageTestSharedPtrComprCageRaceTest),
    pub tear_down: unsafe fn(*mut PtrComprCageTestSharedPtrComprCageRaceTest),
    pub test_body: unsafe fn(*mut PtrComprCageTestSharedPtrComprCageRaceTest),
    pub setup: unsafe fn(*mut PtrComprCageTestSharedPtrComprCageRaceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PTR_COMPR_CAGE_TEST_SHARED_PTR_COMPR_CAGE_RACE_TEST_VTABLE: rt::Const<(
    rt::VTable<PtrComprCageTestSharedPtrComprCageRaceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PtrComprCageTestSharedPtrComprCageRaceTestVtable {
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
