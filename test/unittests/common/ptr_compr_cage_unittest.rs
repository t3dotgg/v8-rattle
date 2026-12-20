// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/common/ptr-compr-cage-unittest.cc

use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_isolate::{CreateParams, Isolate, IsolateScope};
use crate::lib::memory::{
    UniquePtrArrayBufferAllocator, UniquePtrIsolateAllocatingThread,
    UniquePtrPtrComprCageTestPtrComprCageAndIsolateRootTest, UniquePtrPtrComprCageTestPtrComprCageCodeRangeTest,
    UniquePtrPtrComprCageTestSharedPtrComprCageCodeRangeTest, UniquePtrPtrComprCageTestSharedPtrComprCageRaceTest,
    UniquePtrPtrComprCageTestSharedPtrComprCageTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::lib::vector::{VectorIsolate, VectorIsolateAllocatingThread};
use crate::src::base::logging::{check, check_eq_3, cmp_ne_impl_usize, v8_fatal};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::common::globals::{AllocationHint, AllocationType, PtrComprCageBase};
use crate::src::common::ptr_compr::get_ptr_compr_cage_base_with_object;
use crate::src::copies::base::logging::cmp_eq_impl_address_region;
use crate::src::execution::isolate;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::utils::allocation::{VirtualMemory, VirtualMemoryCage};
use crate::test_::unittests::copies::lib::memory::make_unique_0_isolate_allocating_thread;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_ptr_compr_cage_base;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_ptr_compr_cage_test;
use crate::test_::unittests::test_utils::WithDefaultPlatformMixinVtable;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PtrComprCageTest {
    pub base: WithDefaultPlatformMixinVtable<Test>,
    pub array_buffer_allocator: UniquePtrArrayBufferAllocator,
}

impl PtrComprCageTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const PTR_COMPR_CAGE_TEST_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrArrayBufferAllocator::destroy::<(), (), ()>(&raw mut (*this).array_buffer_allocator);
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr = &raw const PTR_COMPR_CAGE_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).array_buffer_allocator =
            UniquePtrArrayBufferAllocator::with_p(ArrayBufferAllocator::new_default_allocator());
    }

    #[inline]
    pub unsafe fn array_buffer_allocator(this: *const Self) -> *mut ArrayBufferAllocator {
        (*this).array_buffer_allocator.get()
    }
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
        type_info: std::ptr::null(),
        slots: PtrComprCageTestVtable {
            destroy: PtrComprCageTest::destroy,
            delete: |p0| unsafe {
                PtrComprCageTest::destroy(p0);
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
pub struct PtrComprCageTestPtrComprCageAndIsolateRootTest {
    pub base: PtrComprCageTest,
}

impl PtrComprCageTestPtrComprCageAndIsolateRootTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(create_params = CreateParams::construct());
        (*create_params).array_buffer_allocator =
            PtrComprCageTest::array_buffer_allocator(this as *const PtrComprCageTest);
        let isolate1 = Isolate::make(create_params);
        let i_isolate1 = isolate1 as *mut isolate::Isolate;
        let isolate2 = Isolate::make(create_params);
        let i_isolate2 = isolate2 as *mut isolate::Isolate;
        let _cmp =
            cmp_ne_impl_usize(isolate::Isolate::isolate_root(i_isolate1), isolate::Isolate::isolate_root(i_isolate2));
        rt::check!(_cmp, v8_fatal, c"i_isolate1->isolate_root() != i_isolate2->isolate_root()");
        check_eq_3!(
            isolate::Isolate::cage_base(i_isolate1),
            isolate::Isolate::cage_base(i_isolate2),
            c"i_isolate1->cage_base() == i_isolate2->cage_base()"
        );
        Isolate::dispose(isolate2);
        Isolate::dispose(isolate1);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPtrComprCageTestPtrComprCageAndIsolateRootTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PtrComprCageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PtrComprCageAndIsolateRoot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/common/ptr-compr-cage-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    31,
                );
                t_2.live()
            },
            get_type_id_ptr_compr_cage_test(),
            SuiteApiResolver::<PtrComprCageTest>::get_set_up_case_or_suite(
                c"../../test/unittests/common/ptr-compr-cage-unittest.cc".as_ptr(),
                31,
            ),
            SuiteApiResolver::<PtrComprCageTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/common/ptr-compr-cage-unittest.cc".as_ptr(),
                31,
            ),
            UniquePtrPtrComprCageTestPtrComprCageAndIsolateRootTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PtrComprCageTestPtrComprCageAndIsolateRootTest>>(TestFactoryImplVtable::<PtrComprCageTestPtrComprCageAndIsolateRootTest>::new_ptr_compr_cage_test_ptr_compr_cage_and_isolate_root_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PtrComprCageTestPtrComprCageAndIsolateRootTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PtrComprCageTest::construct(this as *mut PtrComprCageTest);
        *(this as *mut *const rt::Table) =
            &raw const PTR_COMPR_CAGE_TEST_PTR_COMPR_CAGE_AND_ISOLATE_ROOT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PtrComprCageTest::destroy(this as *mut PtrComprCageTest); }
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
    type_info: std::ptr::null(),
    slots: PtrComprCageTestPtrComprCageAndIsolateRootTestVtable {
        destroy: PtrComprCageTestPtrComprCageAndIsolateRootTest::destroy,
        delete: |p0| unsafe {
            PtrComprCageTestPtrComprCageAndIsolateRootTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PtrComprCageTestPtrComprCageAndIsolateRootTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PtrComprCageTestPtrComprCageCodeRangeTest {
    pub base: PtrComprCageTest,
}

impl PtrComprCageTestPtrComprCageCodeRangeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(create_params = CreateParams::construct());
        (*create_params).array_buffer_allocator =
            PtrComprCageTest::array_buffer_allocator(this as *const PtrComprCageTest);
        let isolate = Isolate::make(create_params);
        let i_isolate = isolate as *mut isolate::Isolate;
        let cage = isolate::Isolate::get_ptr_compr_code_cage_for_testing(i_isolate);
        if isolate::Isolate::requires_code_range(i_isolate) {
            check!(
                !(*Heap::code_region(isolate::Isolate::heap(i_isolate))).is_empty(),
                c"!i_isolate->heap()->code_region().is_empty()"
            );
            check!(VirtualMemory::in_vm(VirtualMemoryCage::reservation(cage), (*Heap::code_region(isolate::Isolate::heap(i_isolate))).begin(), (*Heap::code_region(isolate::Isolate::heap(i_isolate))).size()), c"cage->reservation()->InVM(i_isolate->heap()->code_region().begin(), i_isolate->heap()->code_region().size())");
        }
        Isolate::dispose(isolate);
    }
}

pub static PTR_COMPR_CAGE_TEST_PTR_COMPR_CAGE_CODE_RANGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ptr_compr_cage_test_ptr_compr_cage_code_range_test_test_info() {
    *PTR_COMPR_CAGE_TEST_PTR_COMPR_CAGE_CODE_RANGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPtrComprCageTestPtrComprCageCodeRangeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PtrComprCageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PtrComprCageCodeRange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/common/ptr-compr-cage-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    49,
                );
                t_2.live()
            },
            get_type_id_ptr_compr_cage_test(),
            SuiteApiResolver::<PtrComprCageTest>::get_set_up_case_or_suite(
                c"../../test/unittests/common/ptr-compr-cage-unittest.cc".as_ptr(),
                49,
            ),
            SuiteApiResolver::<PtrComprCageTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/common/ptr-compr-cage-unittest.cc".as_ptr(),
                49,
            ),
            UniquePtrPtrComprCageTestPtrComprCageCodeRangeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PtrComprCageTestPtrComprCageCodeRangeTest>>(TestFactoryImplVtable::<PtrComprCageTestPtrComprCageCodeRangeTest>::new_ptr_compr_cage_test_ptr_compr_cage_code_range_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PtrComprCageTestPtrComprCageCodeRangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PtrComprCageTest::construct(this as *mut PtrComprCageTest);
        *(this as *mut *const rt::Table) =
            &raw const PTR_COMPR_CAGE_TEST_PTR_COMPR_CAGE_CODE_RANGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PtrComprCageTest::destroy(this as *mut PtrComprCageTest); }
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
    type_info: std::ptr::null(),
    slots: PtrComprCageTestPtrComprCageCodeRangeTestVtable {
        destroy: PtrComprCageTestPtrComprCageCodeRangeTest::destroy,
        delete: |p0| unsafe {
            PtrComprCageTestPtrComprCageCodeRangeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PtrComprCageTestPtrComprCageCodeRangeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn get_ptr_compr_cage_base(isolate: *mut Isolate) -> PtrComprCageBase {
    let i_isolate = isolate as *mut isolate::Isolate;
    let factory = isolate::Isolate::factory(i_isolate);
    let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
    let _scope = rt::scoped(HandleScope::new(i_isolate));
    let isolate_object = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
        factory as *mut FactoryBase<Factory>,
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

impl PtrComprCageTestSharedPtrComprCageTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(create_params = CreateParams::construct());
        (*create_params).array_buffer_allocator =
            PtrComprCageTest::array_buffer_allocator(this as *const PtrComprCageTest);
        let isolate1 = Isolate::make(create_params);
        let isolate2 = Isolate::make(create_params);
        let _cmp =
            cmp_eq_impl_ptr_compr_cage_base(get_ptr_compr_cage_base(isolate1), get_ptr_compr_cage_base(isolate2));
        rt::check!(_cmp, v8_fatal, c"GetPtrComprCageBase(isolate1) == GetPtrComprCageBase(isolate2)");
        Isolate::dispose(isolate2);
        Isolate::dispose(isolate1);
    }
}

pub static PTR_COMPR_CAGE_TEST_SHARED_PTR_COMPR_CAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ptr_compr_cage_test_shared_ptr_compr_cage_test_test_info() {
    *PTR_COMPR_CAGE_TEST_SHARED_PTR_COMPR_CAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPtrComprCageTestSharedPtrComprCageTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PtrComprCageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SharedPtrComprCage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/common/ptr-compr-cage-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    79,
                );
                t_2.live()
            },
            get_type_id_ptr_compr_cage_test(),
            SuiteApiResolver::<PtrComprCageTest>::get_set_up_case_or_suite(
                c"../../test/unittests/common/ptr-compr-cage-unittest.cc".as_ptr(),
                79,
            ),
            SuiteApiResolver::<PtrComprCageTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/common/ptr-compr-cage-unittest.cc".as_ptr(),
                79,
            ),
            UniquePtrPtrComprCageTestSharedPtrComprCageTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PtrComprCageTestSharedPtrComprCageTest>>(TestFactoryImplVtable::<PtrComprCageTestSharedPtrComprCageTest>::new_ptr_compr_cage_test_shared_ptr_compr_cage_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PtrComprCageTestSharedPtrComprCageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PtrComprCageTest::construct(this as *mut PtrComprCageTest);
        *(this as *mut *const rt::Table) =
            &raw const PTR_COMPR_CAGE_TEST_SHARED_PTR_COMPR_CAGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PtrComprCageTest::destroy(this as *mut PtrComprCageTest); }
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
    type_info: std::ptr::null(),
    slots: PtrComprCageTestSharedPtrComprCageTestVtable {
        destroy: PtrComprCageTestSharedPtrComprCageTest::destroy,
        delete: |p0| unsafe {
            PtrComprCageTestSharedPtrComprCageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PtrComprCageTestSharedPtrComprCageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PtrComprCageTestSharedPtrComprCageCodeRangeTest {
    pub base: PtrComprCageTest,
}

impl PtrComprCageTestSharedPtrComprCageCodeRangeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(create_params = CreateParams::construct());
        (*create_params).array_buffer_allocator =
            PtrComprCageTest::array_buffer_allocator(this as *const PtrComprCageTest);
        let isolate1 = Isolate::make(create_params);
        let i_isolate1 = isolate1 as *mut isolate::Isolate;
        let isolate2 = Isolate::make(create_params);
        let i_isolate2 = isolate2 as *mut isolate::Isolate;
        if isolate::Isolate::requires_code_range(i_isolate1) || isolate::Isolate::requires_code_range(i_isolate2) {
            let _cmp = cmp_eq_impl_address_region(
                *Heap::code_region(isolate::Isolate::heap(i_isolate1)),
                *Heap::code_region(isolate::Isolate::heap(i_isolate2)),
            );
            rt::check!(_cmp, v8_fatal, c"i_isolate1->heap()->code_region() == i_isolate2->heap()->code_region()");
        }
        Isolate::dispose(isolate2);
        Isolate::dispose(isolate1);
    }
}

pub static PTR_COMPR_CAGE_TEST_SHARED_PTR_COMPR_CAGE_CODE_RANGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ptr_compr_cage_test_shared_ptr_compr_cage_code_range_test_test_info() {
    *PTR_COMPR_CAGE_TEST_SHARED_PTR_COMPR_CAGE_CODE_RANGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPtrComprCageTestSharedPtrComprCageCodeRangeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PtrComprCageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SharedPtrComprCageCodeRange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/common/ptr-compr-cage-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    92,
                );
                t_2.live()
            },
            get_type_id_ptr_compr_cage_test(),
            SuiteApiResolver::<PtrComprCageTest>::get_set_up_case_or_suite(
                c"../../test/unittests/common/ptr-compr-cage-unittest.cc".as_ptr(),
                92,
            ),
            SuiteApiResolver::<PtrComprCageTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/common/ptr-compr-cage-unittest.cc".as_ptr(),
                92,
            ),
            UniquePtrPtrComprCageTestSharedPtrComprCageCodeRangeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PtrComprCageTestSharedPtrComprCageCodeRangeTest>>(TestFactoryImplVtable::<PtrComprCageTestSharedPtrComprCageCodeRangeTest>::new_ptr_compr_cage_test_shared_ptr_compr_cage_code_range_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PtrComprCageTestSharedPtrComprCageCodeRangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PtrComprCageTest::construct(this as *mut PtrComprCageTest);
        *(this as *mut *const rt::Table) =
            &raw const PTR_COMPR_CAGE_TEST_SHARED_PTR_COMPR_CAGE_CODE_RANGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PtrComprCageTest::destroy(this as *mut PtrComprCageTest); }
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
    type_info: std::ptr::null(),
    slots: PtrComprCageTestSharedPtrComprCageCodeRangeTestVtable {
        destroy: PtrComprCageTestSharedPtrComprCageCodeRangeTest::destroy,
        delete: |p0| unsafe {
            PtrComprCageTestSharedPtrComprCageCodeRangeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PtrComprCageTestSharedPtrComprCageCodeRangeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub const ISOLATES_TO_ALLOCATE: i32 = 25;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateAllocatingThread {
    pub base: Thread,
    pub array_buffer_allocator: *mut ArrayBufferAllocator,
}

impl IsolateAllocatingThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, array_buffer_allocator: *mut ArrayBufferAllocator) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"IsolateAllocatingThread".as_ptr(), 0));
        (*this).base.vptr = &raw const ISOLATE_ALLOCATING_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).array_buffer_allocator = array_buffer_allocator;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::scoped!(VectorIsolate, isolates = VectorIsolate::new());
        rt::object!(create_params = CreateParams::construct());
        (*create_params).array_buffer_allocator = (*this).array_buffer_allocator;
        for _ in 0..ISOLATES_TO_ALLOCATE {
            VectorIsolate::push_back_move_move(&raw mut isolates, Isolate::make(create_params));
        }
        for isolate in
            rt::values(VectorIsolate::begin(&raw mut isolates).__i, VectorIsolate::end(&raw mut isolates).__i)
        {
            Isolate::dispose(isolate);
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
        type_info: std::ptr::null(),
        slots: IsolateAllocatingThreadVtable {
            destroy: IsolateAllocatingThread::destroy,
            delete: |p0| unsafe {
                IsolateAllocatingThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: IsolateAllocatingThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PtrComprCageTestSharedPtrComprCageRaceTest {
    pub base: PtrComprCageTest,
}

impl PtrComprCageTestSharedPtrComprCageRaceTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Make a bunch of Isolates concurrently as a smoke test against races during
        // initialization and de-initialization.

        // Repeat twice to enforce multiple initializations of CodeRange instances.
        let repeats: i32 = 2;
        for _ in 0..repeats {
            rt::object!(create_params = CreateParams::construct());
            (*create_params).array_buffer_allocator =
                PtrComprCageTest::array_buffer_allocator(this as *const PtrComprCageTest);
            let main_isolate = Isolate::make(create_params);
            rt::scoped!(VectorIsolateAllocatingThread, threads = VectorIsolateAllocatingThread::new());
            let threads_2: i32 = 10;
            for _ in 0..threads_2 {
                rt::scoped!(
                    UniquePtrIsolateAllocatingThread,
                    thread = make_unique_0_isolate_allocating_thread(PtrComprCageTest::array_buffer_allocator(
                        this as *const PtrComprCageTest
                    ))
                );
                check!(Thread::start(thread.arrow() as *mut Thread), c"thread->Start()");
                VectorIsolateAllocatingThread::push_back_move(&raw mut threads, &raw mut thread);
            }
            for thread in rt::each(
                VectorIsolateAllocatingThread::begin(&raw mut threads).__i,
                VectorIsolateAllocatingThread::end(&raw mut threads).__i,
            ) {
                Thread::join((*thread).arrow() as *mut Thread);
            }
            Isolate::dispose(main_isolate);
        }
    }
}

pub static PTR_COMPR_CAGE_TEST_SHARED_PTR_COMPR_CAGE_RACE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ptr_compr_cage_test_shared_ptr_compr_cage_race_test_test_info() {
    *PTR_COMPR_CAGE_TEST_SHARED_PTR_COMPR_CAGE_RACE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPtrComprCageTestSharedPtrComprCageRaceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PtrComprCageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SharedPtrComprCageRace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/common/ptr-compr-cage-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    139,
                );
                t_2.live()
            },
            get_type_id_ptr_compr_cage_test(),
            SuiteApiResolver::<PtrComprCageTest>::get_set_up_case_or_suite(
                c"../../test/unittests/common/ptr-compr-cage-unittest.cc".as_ptr(),
                139,
            ),
            SuiteApiResolver::<PtrComprCageTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/common/ptr-compr-cage-unittest.cc".as_ptr(),
                139,
            ),
            UniquePtrPtrComprCageTestSharedPtrComprCageRaceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PtrComprCageTestSharedPtrComprCageRaceTest>>(TestFactoryImplVtable::<PtrComprCageTestSharedPtrComprCageRaceTest>::new_ptr_compr_cage_test_shared_ptr_compr_cage_race_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PtrComprCageTestSharedPtrComprCageRaceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PtrComprCageTest::construct(this as *mut PtrComprCageTest);
        *(this as *mut *const rt::Table) =
            &raw const PTR_COMPR_CAGE_TEST_SHARED_PTR_COMPR_CAGE_RACE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PtrComprCageTest::destroy(this as *mut PtrComprCageTest); }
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
    type_info: std::ptr::null(),
    slots: PtrComprCageTestSharedPtrComprCageRaceTestVtable {
        destroy: PtrComprCageTestSharedPtrComprCageRaceTest::destroy,
        delete: |p0| unsafe {
            PtrComprCageTestSharedPtrComprCageRaceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PtrComprCageTestSharedPtrComprCageRaceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
