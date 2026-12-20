// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/common/ptr-compr-cage-unittest.cc

use crate::include::v8_array_buffer::ArrayBuffer_Allocator;
use crate::include::v8_isolate::{Isolate, Isolate_CreateParams, Isolate_Scope};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_d8f6_bd8f6, make_unique_T_712, unique_ptr_8cae, unique_ptr_906b, unique_ptr_Allocator,
    unique_ptr_a70b, unique_ptr_ed48,
};
use crate::lib::__vector::vector::{__Cr_vector_Isolate_ptr_94e11, vector_2a20};
use crate::lib::string::basic_string;
use crate::src::base::logging::{CmpEQImpl_usize_usize, CmpNEImpl_usize_usize, V8_Fatal};
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::src::common::globals::{AllocationHint, PtrComprCageBase, allocation_type};
use crate::src::common::ptr_compr::GetPtrComprCageBase_Tagged_HeapObject;
use crate::src::copies::base::logging::CmpEQImpl_d0a9;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::utils::allocation::{VirtualMemory, VirtualMemoryCage};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::make_unique_IsolateAllocatingThread_0;
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_6bed;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_PtrComprCageTest;
use crate::test_::unittests::test_utils::WithDefaultPlatformMixin;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PtrComprCageTest {
    pub base: WithDefaultPlatformMixin<Test>,
    pub array_buffer_allocator_: unique_ptr_Allocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PtrComprCageTest_vtable {
    pub destroy: unsafe fn(*mut PtrComprCageTest),
    pub delete: unsafe fn(*mut PtrComprCageTest),
    pub SetUp: unsafe fn(*mut PtrComprCageTest),
    pub TearDown: unsafe fn(*mut PtrComprCageTest),
    pub TestBody: unsafe fn(*mut PtrComprCageTest),
    pub Setup: unsafe fn(*mut PtrComprCageTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PtrComprCageTest_VTABLE: rt::Const<(rt::VTable<PtrComprCageTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PtrComprCageTest_vtable {
        destroy: PtrComprCageTest::dtor,
        delete: |p0| unsafe {
            PtrComprCageTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PtrComprCageTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const PtrComprCageTest_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_Allocator::__Cr_dtor_9c596(&raw mut (*this).array_buffer_allocator_);
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr = &raw const PtrComprCageTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).array_buffer_allocator_ = unique_ptr_Allocator::new_165(ArrayBuffer_Allocator::NewDefaultAllocator());
    }

    #[inline]
    pub unsafe fn array_buffer_allocator(this: *const Self) -> *mut ArrayBuffer_Allocator {
        (*this).array_buffer_allocator_.get()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PtrComprCageTest_PtrComprCageAndIsolateRoot_Test {
    pub base: PtrComprCageTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PtrComprCageTest_PtrComprCageAndIsolateRoot_Test_vtable {
    pub destroy: unsafe fn(*mut PtrComprCageTest_PtrComprCageAndIsolateRoot_Test),
    pub delete: unsafe fn(*mut PtrComprCageTest_PtrComprCageAndIsolateRoot_Test),
    pub SetUp: unsafe fn(*mut PtrComprCageTest_PtrComprCageAndIsolateRoot_Test),
    pub TearDown: unsafe fn(*mut PtrComprCageTest_PtrComprCageAndIsolateRoot_Test),
    pub TestBody: unsafe fn(*mut PtrComprCageTest_PtrComprCageAndIsolateRoot_Test),
    pub Setup:
        unsafe fn(*mut PtrComprCageTest_PtrComprCageAndIsolateRoot_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PtrComprCageTest_PtrComprCageAndIsolateRoot_Test_VTABLE: rt::Const<(
    rt::VTable<PtrComprCageTest_PtrComprCageAndIsolateRoot_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PtrComprCageTest_PtrComprCageAndIsolateRoot_Test_vtable {
        destroy: PtrComprCageTest_PtrComprCageAndIsolateRoot_Test::dtor,
        delete: |p0| unsafe {
            PtrComprCageTest_PtrComprCageAndIsolateRoot_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PtrComprCageTest_PtrComprCageAndIsolateRoot_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PtrComprCageTest_PtrComprCageAndIsolateRoot_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PtrComprCageTest::ctor(this as *mut PtrComprCageTest);
        *(this as *mut *const rt::Table) =
            &raw const PtrComprCageTest_PtrComprCageAndIsolateRoot_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        (*create_params).array_buffer_allocator =
            PtrComprCageTest::array_buffer_allocator(this as *const PtrComprCageTest);
        let isolate1 = Isolate::New(create_params);
        let i_isolate1 = isolate1 as *mut crate::src::execution::isolate::Isolate;
        let isolate2 = Isolate::New(create_params);
        let i_isolate2 = isolate2 as *mut crate::src::execution::isolate::Isolate;
        let _cmp = CmpNEImpl_usize_usize(
            crate::src::execution::isolate::Isolate::isolate_root(i_isolate1),
            crate::src::execution::isolate::Isolate::isolate_root(i_isolate2),
        );
        rt::check!(_cmp, V8_Fatal, c"i_isolate1->isolate_root() != i_isolate2->isolate_root()");
        let _cmp = CmpEQImpl_usize_usize(
            crate::src::execution::isolate::Isolate::cage_base(i_isolate1),
            crate::src::execution::isolate::Isolate::cage_base(i_isolate2),
        );
        rt::check!(_cmp, V8_Fatal, c"i_isolate1->cage_base() == i_isolate2->cage_base()");
        Isolate::Dispose(isolate2);
        Isolate::Dispose(isolate1);
    }
}

pub static PtrComprCageTest_PtrComprCageAndIsolateRoot_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PtrComprCageTest_PtrComprCageAndIsolateRoot_Test_test_info_() {
    *PtrComprCageTest_PtrComprCageAndIsolateRoot_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d8f6_bd8f6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PtrComprCageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PtrComprCageAndIsolateRoot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_PtrComprCageTest(),
            SuiteApiResolver::<PtrComprCageTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/common/ptr-compr-cage-unittest.cc".as_ptr(),
                31,
            ),
            SuiteApiResolver::<PtrComprCageTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/common/ptr-compr-cage-unittest.cc".as_ptr(),
                31,
            ),
            __Cr_unique_ptr_d8f6_bd8f6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PtrComprCageTest_PtrComprCageAndIsolateRoot_Test>>(
                    TestFactoryImpl::<PtrComprCageTest_PtrComprCageAndIsolateRoot_Test>::internal_new_8f883(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PtrComprCageTest_PtrComprCageAndIsolateRoot_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PtrComprCageTest::dtor(this as *mut PtrComprCageTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PtrComprCageTest_PtrComprCageCodeRange_Test {
    pub base: PtrComprCageTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PtrComprCageTest_PtrComprCageCodeRange_Test_vtable {
    pub destroy: unsafe fn(*mut PtrComprCageTest_PtrComprCageCodeRange_Test),
    pub delete: unsafe fn(*mut PtrComprCageTest_PtrComprCageCodeRange_Test),
    pub SetUp: unsafe fn(*mut PtrComprCageTest_PtrComprCageCodeRange_Test),
    pub TearDown: unsafe fn(*mut PtrComprCageTest_PtrComprCageCodeRange_Test),
    pub TestBody: unsafe fn(*mut PtrComprCageTest_PtrComprCageCodeRange_Test),
    pub Setup: unsafe fn(*mut PtrComprCageTest_PtrComprCageCodeRange_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PtrComprCageTest_PtrComprCageCodeRange_Test_VTABLE: rt::Const<(
    rt::VTable<PtrComprCageTest_PtrComprCageCodeRange_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PtrComprCageTest_PtrComprCageCodeRange_Test_vtable {
        destroy: PtrComprCageTest_PtrComprCageCodeRange_Test::dtor,
        delete: |p0| unsafe {
            PtrComprCageTest_PtrComprCageCodeRange_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PtrComprCageTest_PtrComprCageCodeRange_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PtrComprCageTest_PtrComprCageCodeRange_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PtrComprCageTest::ctor(this as *mut PtrComprCageTest);
        *(this as *mut *const rt::Table) =
            &raw const PtrComprCageTest_PtrComprCageCodeRange_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        (*create_params).array_buffer_allocator =
            PtrComprCageTest::array_buffer_allocator(this as *const PtrComprCageTest);
        let isolate = Isolate::New(create_params);
        let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
        let cage = crate::src::execution::isolate::Isolate::GetPtrComprCodeCageForTesting(i_isolate);
        if crate::src::execution::isolate::Isolate::RequiresCodeRange(i_isolate) {
            rt::check!(
                !(*Heap::code_region(crate::src::execution::isolate::Isolate::heap(i_isolate))).is_empty(),
                V8_Fatal,
                c"!i_isolate->heap()->code_region().is_empty()"
            );
            rt::check!(VirtualMemory::InVM(VirtualMemoryCage::reservation(cage), (*Heap::code_region(crate::src::execution::isolate::Isolate::heap(i_isolate))).begin(), (*Heap::code_region(crate::src::execution::isolate::Isolate::heap(i_isolate))).size()), V8_Fatal, c"cage->reservation()->InVM(i_isolate->heap()->code_region().begin(), i_isolate->heap()->code_region().size())");
        }
        Isolate::Dispose(isolate);
    }
}

pub static PtrComprCageTest_PtrComprCageCodeRange_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PtrComprCageTest_PtrComprCageCodeRange_Test_test_info_() {
    *PtrComprCageTest_PtrComprCageCodeRange_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ed48);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PtrComprCageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PtrComprCageCodeRange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_PtrComprCageTest(),
            SuiteApiResolver::<PtrComprCageTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/common/ptr-compr-cage-unittest.cc".as_ptr(),
                49,
            ),
            SuiteApiResolver::<PtrComprCageTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/common/ptr-compr-cage-unittest.cc".as_ptr(),
                49,
            ),
            unique_ptr_ed48::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PtrComprCageTest_PtrComprCageCodeRange_Test>>(
                    TestFactoryImpl::<PtrComprCageTest_PtrComprCageCodeRange_Test>::internal_new_bae37(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PtrComprCageTest_PtrComprCageCodeRange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PtrComprCageTest::dtor(this as *mut PtrComprCageTest); }
}

pub unsafe fn GetPtrComprCageBase(isolate: *mut Isolate) -> PtrComprCageBase {
    let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
    let factory = crate::src::execution::isolate::Isolate::factory(i_isolate);
    let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
    let _scope = rt::scoped(HandleScope::new(i_isolate));
    let isolate_object = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            factory as *mut FactoryBase<Factory>,
            100,
            allocation_type::kYoung,
            AllocationHint::new(),
        ),
    );
    GetPtrComprCageBase_Tagged_HeapObject(isolate_object.internal_op_deref_const_6bcd5().base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PtrComprCageTest_SharedPtrComprCage_Test {
    pub base: PtrComprCageTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PtrComprCageTest_SharedPtrComprCage_Test_vtable {
    pub destroy: unsafe fn(*mut PtrComprCageTest_SharedPtrComprCage_Test),
    pub delete: unsafe fn(*mut PtrComprCageTest_SharedPtrComprCage_Test),
    pub SetUp: unsafe fn(*mut PtrComprCageTest_SharedPtrComprCage_Test),
    pub TearDown: unsafe fn(*mut PtrComprCageTest_SharedPtrComprCage_Test),
    pub TestBody: unsafe fn(*mut PtrComprCageTest_SharedPtrComprCage_Test),
    pub Setup: unsafe fn(*mut PtrComprCageTest_SharedPtrComprCage_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PtrComprCageTest_SharedPtrComprCage_Test_VTABLE: rt::Const<(
    rt::VTable<PtrComprCageTest_SharedPtrComprCage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PtrComprCageTest_SharedPtrComprCage_Test_vtable {
        destroy: PtrComprCageTest_SharedPtrComprCage_Test::dtor,
        delete: |p0| unsafe {
            PtrComprCageTest_SharedPtrComprCage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PtrComprCageTest_SharedPtrComprCage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PtrComprCageTest_SharedPtrComprCage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PtrComprCageTest::ctor(this as *mut PtrComprCageTest);
        *(this as *mut *const rt::Table) =
            &raw const PtrComprCageTest_SharedPtrComprCage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        (*create_params).array_buffer_allocator =
            PtrComprCageTest::array_buffer_allocator(this as *const PtrComprCageTest);
        let isolate1 = Isolate::New(create_params);
        let isolate2 = Isolate::New(create_params);
        let _cmp = CmpEQImpl_6bed(GetPtrComprCageBase(isolate1), GetPtrComprCageBase(isolate2));
        rt::check!(_cmp, V8_Fatal, c"GetPtrComprCageBase(isolate1) == GetPtrComprCageBase(isolate2)");
        Isolate::Dispose(isolate2);
        Isolate::Dispose(isolate1);
    }
}

pub static PtrComprCageTest_SharedPtrComprCage_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PtrComprCageTest_SharedPtrComprCage_Test_test_info_() {
    *PtrComprCageTest_SharedPtrComprCage_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_8cae);
            <basic_string<i8>>::ctor_0(t_1.p(), c"PtrComprCageTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"SharedPtrComprCage".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_PtrComprCageTest(),
                SuiteApiResolver::<PtrComprCageTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/common/ptr-compr-cage-unittest.cc".as_ptr(),
                    79,
                ),
                SuiteApiResolver::<PtrComprCageTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/common/ptr-compr-cage-unittest.cc".as_ptr(),
                    79,
                ),
                unique_ptr_8cae::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<PtrComprCageTest_SharedPtrComprCage_Test>>(
                        TestFactoryImpl::<PtrComprCageTest_SharedPtrComprCage_Test>::internal_new_c2a2a(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl PtrComprCageTest_SharedPtrComprCage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PtrComprCageTest::dtor(this as *mut PtrComprCageTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PtrComprCageTest_SharedPtrComprCageCodeRange_Test {
    pub base: PtrComprCageTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PtrComprCageTest_SharedPtrComprCageCodeRange_Test_vtable {
    pub destroy: unsafe fn(*mut PtrComprCageTest_SharedPtrComprCageCodeRange_Test),
    pub delete: unsafe fn(*mut PtrComprCageTest_SharedPtrComprCageCodeRange_Test),
    pub SetUp: unsafe fn(*mut PtrComprCageTest_SharedPtrComprCageCodeRange_Test),
    pub TearDown: unsafe fn(*mut PtrComprCageTest_SharedPtrComprCageCodeRange_Test),
    pub TestBody: unsafe fn(*mut PtrComprCageTest_SharedPtrComprCageCodeRange_Test),
    pub Setup:
        unsafe fn(*mut PtrComprCageTest_SharedPtrComprCageCodeRange_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PtrComprCageTest_SharedPtrComprCageCodeRange_Test_VTABLE: rt::Const<(
    rt::VTable<PtrComprCageTest_SharedPtrComprCageCodeRange_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PtrComprCageTest_SharedPtrComprCageCodeRange_Test_vtable {
        destroy: PtrComprCageTest_SharedPtrComprCageCodeRange_Test::dtor,
        delete: |p0| unsafe {
            PtrComprCageTest_SharedPtrComprCageCodeRange_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PtrComprCageTest_SharedPtrComprCageCodeRange_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PtrComprCageTest_SharedPtrComprCageCodeRange_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PtrComprCageTest::ctor(this as *mut PtrComprCageTest);
        *(this as *mut *const rt::Table) =
            &raw const PtrComprCageTest_SharedPtrComprCageCodeRange_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        (*create_params).array_buffer_allocator =
            PtrComprCageTest::array_buffer_allocator(this as *const PtrComprCageTest);
        let isolate1 = Isolate::New(create_params);
        let i_isolate1 = isolate1 as *mut crate::src::execution::isolate::Isolate;
        let isolate2 = Isolate::New(create_params);
        let i_isolate2 = isolate2 as *mut crate::src::execution::isolate::Isolate;
        if crate::src::execution::isolate::Isolate::RequiresCodeRange(i_isolate1)
            || crate::src::execution::isolate::Isolate::RequiresCodeRange(i_isolate2)
        {
            let _cmp = CmpEQImpl_d0a9(
                *Heap::code_region(crate::src::execution::isolate::Isolate::heap(i_isolate1)),
                *Heap::code_region(crate::src::execution::isolate::Isolate::heap(i_isolate2)),
            );
            rt::check!(_cmp, V8_Fatal, c"i_isolate1->heap()->code_region() == i_isolate2->heap()->code_region()");
        }
        Isolate::Dispose(isolate2);
        Isolate::Dispose(isolate1);
    }
}

pub static PtrComprCageTest_SharedPtrComprCageCodeRange_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PtrComprCageTest_SharedPtrComprCageCodeRange_Test_test_info_() {
    *PtrComprCageTest_SharedPtrComprCageCodeRange_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a70b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PtrComprCageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SharedPtrComprCageCodeRange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_PtrComprCageTest(),
            SuiteApiResolver::<PtrComprCageTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/common/ptr-compr-cage-unittest.cc".as_ptr(),
                92,
            ),
            SuiteApiResolver::<PtrComprCageTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/common/ptr-compr-cage-unittest.cc".as_ptr(),
                92,
            ),
            unique_ptr_a70b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PtrComprCageTest_SharedPtrComprCageCodeRange_Test>>(
                    TestFactoryImpl::<PtrComprCageTest_SharedPtrComprCageCodeRange_Test>::internal_new_4e476(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PtrComprCageTest_SharedPtrComprCageCodeRange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PtrComprCageTest::dtor(this as *mut PtrComprCageTest); }
}

pub const kIsolatesToAllocate: i32 = 25;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateAllocatingThread {
    pub base: Thread,
    pub array_buffer_allocator_: *mut ArrayBuffer_Allocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateAllocatingThread_vtable {
    pub destroy: unsafe fn(*mut IsolateAllocatingThread),
    pub delete: unsafe fn(*mut IsolateAllocatingThread),
    pub Run: unsafe fn(*mut IsolateAllocatingThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut IsolateAllocatingThread),
    pub Dispatch: unsafe fn(*mut IsolateAllocatingThread),
}

pub static IsolateAllocatingThread_VTABLE: rt::Const<(rt::VTable<IsolateAllocatingThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsolateAllocatingThread_vtable {
            destroy: IsolateAllocatingThread::dtor,
            delete: |p0| unsafe {
                IsolateAllocatingThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: IsolateAllocatingThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl IsolateAllocatingThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, array_buffer_allocator: *mut ArrayBuffer_Allocator) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"IsolateAllocatingThread".as_ptr(), 0));
        (*this).base.vptr = &raw const IsolateAllocatingThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).array_buffer_allocator_ = array_buffer_allocator;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let mut isolates = __Cr_vector_Isolate_ptr_94e11::new();
        let _isolates = rt::guard(&raw mut isolates);
        rt::local!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        (*create_params).array_buffer_allocator = (*this).array_buffer_allocator_;
        for _ in 0..kIsolatesToAllocate {
            __Cr_vector_Isolate_ptr_94e11::__Cr_push_back_T_780bf(&raw mut isolates, Isolate::New(create_params));
        }
        for isolate in rt::values(
            __Cr_vector_Isolate_ptr_94e11::begin(&raw mut isolates).__i_,
            __Cr_vector_Isolate_ptr_94e11::end(&raw mut isolates).__i_,
        ) {
            Isolate::Dispose(isolate);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PtrComprCageTest_SharedPtrComprCageRace_Test {
    pub base: PtrComprCageTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PtrComprCageTest_SharedPtrComprCageRace_Test_vtable {
    pub destroy: unsafe fn(*mut PtrComprCageTest_SharedPtrComprCageRace_Test),
    pub delete: unsafe fn(*mut PtrComprCageTest_SharedPtrComprCageRace_Test),
    pub SetUp: unsafe fn(*mut PtrComprCageTest_SharedPtrComprCageRace_Test),
    pub TearDown: unsafe fn(*mut PtrComprCageTest_SharedPtrComprCageRace_Test),
    pub TestBody: unsafe fn(*mut PtrComprCageTest_SharedPtrComprCageRace_Test),
    pub Setup: unsafe fn(*mut PtrComprCageTest_SharedPtrComprCageRace_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PtrComprCageTest_SharedPtrComprCageRace_Test_VTABLE: rt::Const<(
    rt::VTable<PtrComprCageTest_SharedPtrComprCageRace_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PtrComprCageTest_SharedPtrComprCageRace_Test_vtable {
        destroy: PtrComprCageTest_SharedPtrComprCageRace_Test::dtor,
        delete: |p0| unsafe {
            PtrComprCageTest_SharedPtrComprCageRace_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PtrComprCageTest_SharedPtrComprCageRace_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PtrComprCageTest_SharedPtrComprCageRace_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PtrComprCageTest::ctor(this as *mut PtrComprCageTest);
        *(this as *mut *const rt::Table) =
            &raw const PtrComprCageTest_SharedPtrComprCageRace_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Make a bunch of Isolates concurrently as a smoke test against races during
        // initialization and de-initialization.

        // Repeat twice to enforce multiple initializations of CodeRange instances.
        let kRepeats: i32 = 2;
        for _ in 0..kRepeats {
            rt::local!(create_params, Isolate_CreateParams);
            Isolate_CreateParams::ctor(create_params);
            let _create_params = rt::guard(create_params);
            (*create_params).array_buffer_allocator =
                PtrComprCageTest::array_buffer_allocator(this as *const PtrComprCageTest);
            let main_isolate = Isolate::New(create_params);
            let mut threads = vector_2a20::new();
            let _threads = rt::guard(&raw mut threads);
            let kThreads: i32 = 10;
            for _ in 0..kThreads {
                let mut thread = make_unique_IsolateAllocatingThread_0(PtrComprCageTest::array_buffer_allocator(
                    this as *const PtrComprCageTest,
                ));
                let _thread = rt::guard(&raw mut thread);
                rt::check!(Thread::Start(thread.op_arrow() as *mut Thread), V8_Fatal, c"thread->Start()");
                vector_2a20::__Cr_push_back_T_73067(&raw mut threads, &raw mut thread);
            }
            for thread in rt::each(vector_2a20::begin(&raw mut threads).__i_, vector_2a20::end(&raw mut threads).__i_) {
                Thread::Join((*thread).op_arrow() as *mut Thread);
            }
            Isolate::Dispose(main_isolate);
        }
    }
}

pub static PtrComprCageTest_SharedPtrComprCageRace_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PtrComprCageTest_SharedPtrComprCageRace_Test_test_info_() {
    *PtrComprCageTest_SharedPtrComprCageRace_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_906b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PtrComprCageTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SharedPtrComprCageRace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_PtrComprCageTest(),
            SuiteApiResolver::<PtrComprCageTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/common/ptr-compr-cage-unittest.cc".as_ptr(),
                139,
            ),
            SuiteApiResolver::<PtrComprCageTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/common/ptr-compr-cage-unittest.cc".as_ptr(),
                139,
            ),
            unique_ptr_906b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PtrComprCageTest_SharedPtrComprCageRace_Test>>(
                    TestFactoryImpl::<PtrComprCageTest_SharedPtrComprCageRace_Test>::internal_new_76576(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PtrComprCageTest_SharedPtrComprCageRace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PtrComprCageTest::dtor(this as *mut PtrComprCageTest); }
}
