// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/managed-unittest.cc

use crate::include::v8_array_buffer::{ArrayBuffer_Allocator, ArrayBuffer_Allocator_vtable};
use crate::include::v8_internal::{ManagedTypeId, managed_type_id};
use crate::include::v8_isolate::Isolate_CreateParams;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::base::logging::{CmpEQImpl_i32_i32, V8_Fatal};
use crate::src::base::macros::Use;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::allocation_type;
use crate::src::copies::base::logging::CmpEQImpl_i32_isize;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::HandleScope;
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
use crate::src::objects::managed::ManagedPtrDestructor;
use crate::src::utils::allocation::Malloced;
use crate::test_::common::flag_utils::FlagScope_bool;
use crate::test_::unittests::copies::lib::__memory::shared_ptr::{
    make_shared_DeleteCounter_i32_ptr_0, make_shared_WithSharedManagedTag_i32_0, shared_ptr_DeleteCounter,
    shared_ptr_WithSharedManagedTag,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_263a_712_8263a, __Cr_make_unique_f763_712_f27b5e2ebcf6f763, make_unique_659c, make_unique_7983,
    make_unique_7dc6, make_unique_7e7a, make_unique_DeleteCounter_i32_ptr_0, make_unique_bc04, make_unique_c7a5,
    make_unique_f878, unique_ptr_2231, unique_ptr_5ac3, unique_ptr_6eb6, unique_ptr_70b1, unique_ptr_78ff,
    unique_ptr_8331, unique_ptr_97ec, unique_ptr_DeleteCounter, unique_ptr_af96, unique_ptr_e827,
};
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_0f90;
use crate::test_::unittests::copies::src::handles::handles::DirectHandle_Managed_WithSharedManagedTag;
use crate::test_::unittests::copies::src::objects::managed::{
    CppGCManaged_DeleteCounter, Managed_WithSharedManagedTag, Managed_WithSharedManagedTag_Ptr,
    TrustedManaged_DeleteCounter,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithZone, SuiteApiResolver_TestWithZone, internal_GetTypeId_TestWithIsolate_417_06a64,
    internal_SuiteApiResolver_TestWithIsolate_ac8b2,
};
use crate::test_::unittests::heap::heap_utils::InvokeMemoryReducingMajorGCs;
use crate::test_::unittests::test_utils::{TestWithZone, internal_TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeleteCounter {
    pub deleted_: *mut i32,
}

impl DeleteCounter {
    pub const kTypeID: ManagedTypeId = managed_type_id::kTestDeleteCounter;

    #[inline]
    pub unsafe fn new(deleted: *mut i32) -> Self {
        let this = Self { deleted_: deleted };
        *this.deleted_ = 0;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { *(*this).deleted_ = (*(*this).deleted_).wrapping_add(1); }

    #[inline]
    pub unsafe fn Deleter(arg: *mut rt::c_void) {
        if !(arg as *mut Self).is_null() {
            Self::dtor(arg as *mut Self);
            rt::operator_delete(arg);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithSharedManagedTag {
    pub dummy_: i32,
}

impl WithSharedManagedTag {
    #[inline]
    pub unsafe fn new(dummy: i32) -> Self { Self { dummy_: dummy } }

    #[inline]
    pub unsafe fn dummy(this: *mut Self) -> i32 { (*this).dummy_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedTest_GCCausesDestruction_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedTest_GCCausesDestruction_Test_vtable {
    pub destroy: unsafe fn(*mut ManagedTest_GCCausesDestruction_Test),
    pub delete: unsafe fn(*mut ManagedTest_GCCausesDestruction_Test),
    pub SetUp: unsafe fn(*mut ManagedTest_GCCausesDestruction_Test),
    pub TearDown: unsafe fn(*mut ManagedTest_GCCausesDestruction_Test),
    pub TestBody: unsafe fn(*mut ManagedTest_GCCausesDestruction_Test),
    pub Setup: unsafe fn(*mut ManagedTest_GCCausesDestruction_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ManagedTest_GCCausesDestruction_Test_VTABLE: rt::Const<(
    rt::VTable<ManagedTest_GCCausesDestruction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ManagedTest_GCCausesDestruction_Test_vtable {
        destroy: ManagedTest_GCCausesDestruction_Test::dtor,
        delete: |p0| unsafe {
            ManagedTest_GCCausesDestruction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ManagedTest_GCCausesDestruction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ManagedTest_GCCausesDestruction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ManagedTest_GCCausesDestruction_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut deleted1: i32 = 0;
        let mut deleted2: i32 = 0;
        let mut d2 = make_unique_DeleteCounter_i32_ptr_0(&raw mut deleted2);
        let _d2 = rt::guard(&raw mut d2);
        {
            let _scope = rt::scoped(HandleScope::new(internal_TestWithIsolate::isolate(
                this as *const internal_TestWithIsolate,
            )));
            let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_96bc(&mut CppGCManaged_DeleteCounter::Create(
                internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
                0,
                make_shared_DeleteCounter_i32_ptr_0(&mut &raw mut deleted1),
                allocation_type::kYoung,
            ))];
        }
        // We need to invoke GC without stack, otherwise the objects may survive.
        let mut scope = rt::room!(DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            &raw mut scope,
            Isolate::heap(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate)),
        );
        let _scope_2 = rt::guard(&raw mut scope);
        InvokeMemoryReducingMajorGCs(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate));
        let _cmp = CmpEQImpl_i32_i32(1, deleted1);
        rt::check!(_cmp, V8_Fatal, c"1 == deleted1");
        let _cmp = CmpEQImpl_i32_i32(0, deleted2);
        rt::check!(_cmp, V8_Fatal, c"0 == deleted2");
        unique_ptr_DeleteCounter::reset(&raw mut d2, std::ptr::null_mut::<DeleteCounter>());
        let _cmp = CmpEQImpl_i32_i32(1, deleted2);
        rt::check!(_cmp, V8_Fatal, c"1 == deleted2");
    }
}

pub static ManagedTest_GCCausesDestruction_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ManagedTest_GCCausesDestruction_Test_test_info_() {
    *ManagedTest_GCCausesDestruction_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2231);
        string::ctor_0(t_1.p(), c"ManagedTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GCCausesDestruction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    44,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                44,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                44,
            ),
            unique_ptr_2231::release({
                *t_4.p() = make_unique_f878();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ManagedTest_GCCausesDestruction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedTest_CppGCManagedGCCausesDestruction_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedTest_CppGCManagedGCCausesDestruction_Test_vtable {
    pub destroy: unsafe fn(*mut ManagedTest_CppGCManagedGCCausesDestruction_Test),
    pub delete: unsafe fn(*mut ManagedTest_CppGCManagedGCCausesDestruction_Test),
    pub SetUp: unsafe fn(*mut ManagedTest_CppGCManagedGCCausesDestruction_Test),
    pub TearDown: unsafe fn(*mut ManagedTest_CppGCManagedGCCausesDestruction_Test),
    pub TestBody: unsafe fn(*mut ManagedTest_CppGCManagedGCCausesDestruction_Test),
    pub Setup:
        unsafe fn(*mut ManagedTest_CppGCManagedGCCausesDestruction_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ManagedTest_CppGCManagedGCCausesDestruction_Test_VTABLE: rt::Const<(
    rt::VTable<ManagedTest_CppGCManagedGCCausesDestruction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ManagedTest_CppGCManagedGCCausesDestruction_Test_vtable {
        destroy: ManagedTest_CppGCManagedGCCausesDestruction_Test::dtor,
        delete: |p0| unsafe {
            ManagedTest_CppGCManagedGCCausesDestruction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ManagedTest_CppGCManagedGCCausesDestruction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ManagedTest_CppGCManagedGCCausesDestruction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ManagedTest_CppGCManagedGCCausesDestruction_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut deleted: i32 = 0;
        {
            let _scope = rt::scoped(HandleScope::new(internal_TestWithIsolate::isolate(
                this as *const internal_TestWithIsolate,
            )));
            let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_96bc(&mut CppGCManaged_DeleteCounter::Create(
                internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
                0,
                make_shared_DeleteCounter_i32_ptr_0(&mut &raw mut deleted),
                allocation_type::kYoung,
            ))];
        }
        let mut scope = rt::room!(DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            &raw mut scope,
            Isolate::heap(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate)),
        );
        let _scope_2 = rt::guard(&raw mut scope);
        InvokeMemoryReducingMajorGCs(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate));
        let _cmp = CmpEQImpl_i32_i32(1, deleted);
        rt::check!(_cmp, V8_Fatal, c"1 == deleted");
    }
}

pub static ManagedTest_CppGCManagedGCCausesDestruction_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ManagedTest_CppGCManagedGCCausesDestruction_Test_test_info_() {
    *ManagedTest_CppGCManagedGCCausesDestruction_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_af96);
        string::ctor_0(t_1.p(), c"ManagedTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CppGCManagedGCCausesDestruction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    64,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                64,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                64,
            ),
            unique_ptr_af96::release({
                *t_4.p() = __Cr_make_unique_263a_712_8263a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ManagedTest_CppGCManagedGCCausesDestruction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedTest_DisposeCausesDestruction1_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedTest_DisposeCausesDestruction1_Test_vtable {
    pub destroy: unsafe fn(*mut ManagedTest_DisposeCausesDestruction1_Test),
    pub delete: unsafe fn(*mut ManagedTest_DisposeCausesDestruction1_Test),
    pub SetUp: unsafe fn(*mut ManagedTest_DisposeCausesDestruction1_Test),
    pub TearDown: unsafe fn(*mut ManagedTest_DisposeCausesDestruction1_Test),
    pub TestBody: unsafe fn(*mut ManagedTest_DisposeCausesDestruction1_Test),
    pub Setup: unsafe fn(*mut ManagedTest_DisposeCausesDestruction1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ManagedTest_DisposeCausesDestruction1_Test_VTABLE: rt::Const<(
    rt::VTable<ManagedTest_DisposeCausesDestruction1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ManagedTest_DisposeCausesDestruction1_Test_vtable {
        destroy: ManagedTest_DisposeCausesDestruction1_Test::dtor,
        delete: |p0| unsafe {
            ManagedTest_DisposeCausesDestruction1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ManagedTest_DisposeCausesDestruction1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ManagedTest_DisposeCausesDestruction1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ManagedTest_DisposeCausesDestruction1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        (*create_params).array_buffer_allocator =
            Isolate::array_buffer_allocator(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate));
        let isolate = crate::include::v8_isolate::Isolate::New(create_params);
        let i_isolate = isolate as *mut Isolate;
        crate::include::v8_isolate::Isolate::Enter(isolate);
        let mut deleted1: i32 = 0;
        {
            let _scope = rt::scoped(HandleScope::new(i_isolate));
            let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_96bc(&mut CppGCManaged_DeleteCounter::Create(
                i_isolate,
                0,
                make_shared_DeleteCounter_i32_ptr_0(&mut &raw mut deleted1),
                allocation_type::kYoung,
            ))];
        }
        crate::include::v8_isolate::Isolate::Exit(isolate);
        crate::include::v8_isolate::Isolate::Dispose(isolate);
        let _cmp = CmpEQImpl_i32_i32(1, deleted1);
        rt::check!(_cmp, V8_Fatal, c"1 == deleted1");
    }
}

pub static ManagedTest_DisposeCausesDestruction1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ManagedTest_DisposeCausesDestruction1_Test_test_info_() {
    *ManagedTest_DisposeCausesDestruction1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8331);
        string::ctor_0(t_1.p(), c"ManagedTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DisposeCausesDestruction1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    78,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                78,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                78,
            ),
            unique_ptr_8331::release({
                *t_4.p() = make_unique_bc04();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ManagedTest_DisposeCausesDestruction1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedTest_DisposeCausesDestruction2_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedTest_DisposeCausesDestruction2_Test_vtable {
    pub destroy: unsafe fn(*mut ManagedTest_DisposeCausesDestruction2_Test),
    pub delete: unsafe fn(*mut ManagedTest_DisposeCausesDestruction2_Test),
    pub SetUp: unsafe fn(*mut ManagedTest_DisposeCausesDestruction2_Test),
    pub TearDown: unsafe fn(*mut ManagedTest_DisposeCausesDestruction2_Test),
    pub TestBody: unsafe fn(*mut ManagedTest_DisposeCausesDestruction2_Test),
    pub Setup: unsafe fn(*mut ManagedTest_DisposeCausesDestruction2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ManagedTest_DisposeCausesDestruction2_Test_VTABLE: rt::Const<(
    rt::VTable<ManagedTest_DisposeCausesDestruction2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ManagedTest_DisposeCausesDestruction2_Test_vtable {
        destroy: ManagedTest_DisposeCausesDestruction2_Test::dtor,
        delete: |p0| unsafe {
            ManagedTest_DisposeCausesDestruction2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ManagedTest_DisposeCausesDestruction2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ManagedTest_DisposeCausesDestruction2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ManagedTest_DisposeCausesDestruction2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        (*create_params).array_buffer_allocator =
            Isolate::array_buffer_allocator(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate));
        let isolate = crate::include::v8_isolate::Isolate::New(create_params);
        let i_isolate = isolate as *mut Isolate;
        crate::include::v8_isolate::Isolate::Enter(isolate);
        let mut deleted1: i32 = 0;
        let mut deleted2: i32 = 0;
        {
            let _scope = rt::scoped(HandleScope::new(i_isolate));
            let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_96bc(&mut CppGCManaged_DeleteCounter::Create(
                i_isolate,
                0,
                make_shared_DeleteCounter_i32_ptr_0(&mut &raw mut deleted1),
                allocation_type::kYoung,
            ))];
        }
        let d2: *mut DeleteCounter = rt::new_at(
            rt::operator_new(size_of::<DeleteCounter>()) as *mut DeleteCounter,
            DeleteCounter::new(&raw mut deleted2),
        );
        let destructor: *mut ManagedPtrDestructor = rt::new_at(
            Malloced::op_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                0,
                d2 as *mut rt::c_void,
                Some(DeleteCounter::Deleter),
                SharedFlag::base_new_bool_ref_758fd(false),
            ),
        );
        Isolate::RegisterManagedPtrDestructor(i_isolate, destructor);
        crate::include::v8_isolate::Isolate::Exit(isolate);
        crate::include::v8_isolate::Isolate::Dispose(isolate);
        let _cmp = CmpEQImpl_i32_i32(1, deleted1);
        rt::check!(_cmp, V8_Fatal, c"1 == deleted1");
        let _cmp = CmpEQImpl_i32_i32(1, deleted2);
        rt::check!(_cmp, V8_Fatal, c"1 == deleted2");
    }
}

pub static ManagedTest_DisposeCausesDestruction2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ManagedTest_DisposeCausesDestruction2_Test_test_info_() {
    *ManagedTest_DisposeCausesDestruction2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e827);
        string::ctor_0(t_1.p(), c"ManagedTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DisposeCausesDestruction2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    96,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                96,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                96,
            ),
            unique_ptr_e827::release({
                *t_4.p() = make_unique_659c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ManagedTest_DisposeCausesDestruction2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedTest_DisposeWithAnotherSharedPtr_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedTest_DisposeWithAnotherSharedPtr_Test_vtable {
    pub destroy: unsafe fn(*mut ManagedTest_DisposeWithAnotherSharedPtr_Test),
    pub delete: unsafe fn(*mut ManagedTest_DisposeWithAnotherSharedPtr_Test),
    pub SetUp: unsafe fn(*mut ManagedTest_DisposeWithAnotherSharedPtr_Test),
    pub TearDown: unsafe fn(*mut ManagedTest_DisposeWithAnotherSharedPtr_Test),
    pub TestBody: unsafe fn(*mut ManagedTest_DisposeWithAnotherSharedPtr_Test),
    pub Setup: unsafe fn(*mut ManagedTest_DisposeWithAnotherSharedPtr_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ManagedTest_DisposeWithAnotherSharedPtr_Test_VTABLE: rt::Const<(
    rt::VTable<ManagedTest_DisposeWithAnotherSharedPtr_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ManagedTest_DisposeWithAnotherSharedPtr_Test_vtable {
        destroy: ManagedTest_DisposeWithAnotherSharedPtr_Test::dtor,
        delete: |p0| unsafe {
            ManagedTest_DisposeWithAnotherSharedPtr_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ManagedTest_DisposeWithAnotherSharedPtr_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ManagedTest_DisposeWithAnotherSharedPtr_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ManagedTest_DisposeWithAnotherSharedPtr_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        (*create_params).array_buffer_allocator =
            Isolate::array_buffer_allocator(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate));
        let isolate = crate::include::v8_isolate::Isolate::New(create_params);
        let i_isolate = isolate as *mut Isolate;
        crate::include::v8_isolate::Isolate::Enter(isolate);
        let mut deleted1: i32 = 0;
        {
            let mut shared = make_shared_DeleteCounter_i32_ptr_0(&mut &raw mut deleted1);
            let _shared = rt::guard(&raw mut shared);
            {
                let _scope = rt::scoped(HandleScope::new(i_isolate));
                let unused_tmp_array_for_use_macro: [Use; 1] =
                    [Use::new_96bc(&mut CppGCManaged_DeleteCounter::Create(
                        i_isolate,
                        0,
                        shared_ptr_DeleteCounter::__Cr_new_shared_ptr_DeleteCounter_ref_b9a83(shared),
                        allocation_type::kYoung,
                    ))];
            }
            crate::include::v8_isolate::Isolate::Exit(isolate);
            crate::include::v8_isolate::Isolate::Dispose(isolate);
            let _cmp = CmpEQImpl_i32_i32(0, deleted1);
            rt::check!(_cmp, V8_Fatal, c"0 == deleted1");
        }
        let _cmp = CmpEQImpl_i32_i32(1, deleted1);
        rt::check!(_cmp, V8_Fatal, c"1 == deleted1");
    }
}

pub static ManagedTest_DisposeWithAnotherSharedPtr_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ManagedTest_DisposeWithAnotherSharedPtr_Test_test_info_() {
    *ManagedTest_DisposeWithAnotherSharedPtr_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6eb6);
        string::ctor_0(t_1.p(), c"ManagedTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DisposeWithAnotherSharedPtr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    121,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                121,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                121,
            ),
            unique_ptr_6eb6::release({
                *t_4.p() = make_unique_7983();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ManagedTest_DisposeWithAnotherSharedPtr_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithZone_DisposeAcrossIsolatesShared_Test {
    pub base: TestWithZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithZone_DisposeAcrossIsolatesShared_Test_vtable {
    pub destroy: unsafe fn(*mut TestWithZone_DisposeAcrossIsolatesShared_Test),
    pub delete: unsafe fn(*mut TestWithZone_DisposeAcrossIsolatesShared_Test),
    pub SetUp: unsafe fn(*mut TestWithZone_DisposeAcrossIsolatesShared_Test),
    pub TearDown: unsafe fn(*mut TestWithZone_DisposeAcrossIsolatesShared_Test),
    pub TestBody: unsafe fn(*mut TestWithZone_DisposeAcrossIsolatesShared_Test),
    pub Setup: unsafe fn(*mut TestWithZone_DisposeAcrossIsolatesShared_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestWithZone_DisposeAcrossIsolatesShared_Test_VTABLE: rt::Const<(
    rt::VTable<TestWithZone_DisposeAcrossIsolatesShared_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithZone_DisposeAcrossIsolatesShared_Test_vtable {
        destroy: TestWithZone_DisposeAcrossIsolatesShared_Test::dtor,
        delete: |p0| unsafe {
            TestWithZone_DisposeAcrossIsolatesShared_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TestWithZone_DisposeAcrossIsolatesShared_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TestWithZone_DisposeAcrossIsolatesShared_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut shared_heap_flag_scope = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut shared_heap_flag_scope, &raw mut (*v8_flags.p()).shared_heap, true);
        let _shared_heap_flag_scope = rt::guard(&raw mut shared_heap_flag_scope);
        rt::large!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        (*create_params).array_buffer_allocator = ArrayBuffer_Allocator::NewDefaultAllocator();
        let isolate1 = crate::include::v8_isolate::Isolate::New(create_params);
        let i_isolate1 = isolate1 as *mut Isolate;
        crate::include::v8_isolate::Isolate::Enter(isolate1);
        {
            let _scope1 = rt::scoped(HandleScope::new(i_isolate1));
            let mut managed1 = DirectHandle_Managed_WithSharedManagedTag::new();
            let isolate2 = crate::include::v8_isolate::Isolate::New(create_params);
            let i_isolate2 = isolate2 as *mut Isolate;
            crate::include::v8_isolate::Isolate::Enter(isolate2);
            {
                let _scope2 = rt::scoped(HandleScope::new(i_isolate2));
                let mut shared = make_shared_WithSharedManagedTag_i32_0(&mut 42);
                let _shared = rt::guard(&raw mut shared);
                let managed2 = Managed_WithSharedManagedTag::From(
                    i_isolate2,
                    size_of::<WithSharedManagedTag>(),
                    shared_ptr_WithSharedManagedTag::__Cr_new_shared_ptr_WithSharedManagedTag_ref_81e6c(shared),
                    allocation_type::kSharedOld,
                );
                let _cmp = CmpEQImpl_i32_i32(
                    WithSharedManagedTag::dummy(Managed_WithSharedManagedTag_Ptr::op_arrow(
                        &mut rt::scoped(Managed_WithSharedManagedTag::ptr(managed2.op_arrow().op_arrow().op_arrow())).0,
                    )),
                    42,
                );
                rt::check!(_cmp, V8_Fatal, c"managed2->ptr()->dummy() == 42");
                crate::include::v8_isolate::Isolate::Exit(isolate2);
                let _cmp = CmpEQImpl_i32_i32(
                    WithSharedManagedTag::dummy(Managed_WithSharedManagedTag_Ptr::op_arrow(
                        &mut rt::scoped(Managed_WithSharedManagedTag::ptr(managed2.op_arrow().op_arrow().op_arrow())).0,
                    )),
                    42,
                );
                rt::check!(_cmp, V8_Fatal, c"managed2->ptr()->dummy() == 42");
                managed1 = DirectHandle_Managed_WithSharedManagedTag::new_Tagged_Managed_WithSharedManagedTag(
                    managed2.op_deref(),
                    i_isolate1,
                );
            }
            crate::include::v8_isolate::Isolate::Dispose(isolate2);
            let _cmp = CmpEQImpl_i32_i32(
                WithSharedManagedTag::dummy(Managed_WithSharedManagedTag_Ptr::op_arrow(
                    &mut rt::scoped(Managed_WithSharedManagedTag::ptr(managed1.op_arrow().op_arrow().op_arrow())).0,
                )),
                42,
            );
            rt::check!(_cmp, V8_Fatal, c"managed1->ptr()->dummy() == 42");
        }
        crate::include::v8_isolate::Isolate::Exit(isolate1);
        crate::include::v8_isolate::Isolate::Dispose(isolate1);
        if !(*create_params).array_buffer_allocator.is_null() {
            ((**((*create_params).array_buffer_allocator as *const *const ArrayBuffer_Allocator_vtable)).delete)(
                (*create_params).array_buffer_allocator,
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithZone::ctor(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) =
            &raw const TestWithZone_DisposeAcrossIsolatesShared_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TestWithZone_DisposeAcrossIsolatesShared_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TestWithZone_DisposeAcrossIsolatesShared_Test_test_info_() {
    *TestWithZone_DisposeAcrossIsolatesShared_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_70b1);
        string::ctor_0(t_1.p(), c"TestWithZone".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DisposeAcrossIsolatesShared".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    144,
                );
                t_2.live()
            },
            GetTypeId_TestWithZone(),
            SuiteApiResolver_TestWithZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                144,
            ),
            SuiteApiResolver_TestWithZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                144,
            ),
            unique_ptr_70b1::release({
                *t_4.p() = make_unique_c7a5();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TestWithZone_DisposeAcrossIsolatesShared_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithZone::dtor(this as *mut TestWithZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedTest_DisposeAcrossIsolates_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedTest_DisposeAcrossIsolates_Test_vtable {
    pub destroy: unsafe fn(*mut ManagedTest_DisposeAcrossIsolates_Test),
    pub delete: unsafe fn(*mut ManagedTest_DisposeAcrossIsolates_Test),
    pub SetUp: unsafe fn(*mut ManagedTest_DisposeAcrossIsolates_Test),
    pub TearDown: unsafe fn(*mut ManagedTest_DisposeAcrossIsolates_Test),
    pub TestBody: unsafe fn(*mut ManagedTest_DisposeAcrossIsolates_Test),
    pub Setup: unsafe fn(*mut ManagedTest_DisposeAcrossIsolates_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ManagedTest_DisposeAcrossIsolates_Test_VTABLE: rt::Const<(
    rt::VTable<ManagedTest_DisposeAcrossIsolates_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ManagedTest_DisposeAcrossIsolates_Test_vtable {
        destroy: ManagedTest_DisposeAcrossIsolates_Test::dtor,
        delete: |p0| unsafe {
            ManagedTest_DisposeAcrossIsolates_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ManagedTest_DisposeAcrossIsolates_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ManagedTest_DisposeAcrossIsolates_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ManagedTest_DisposeAcrossIsolates_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        (*create_params).array_buffer_allocator =
            Isolate::array_buffer_allocator(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate));
        let mut deleted: i32 = 0;
        let isolate1 = crate::include::v8_isolate::Isolate::New(create_params);
        let i_isolate1 = isolate1 as *mut Isolate;
        crate::include::v8_isolate::Isolate::Enter(isolate1);
        {
            let _scope1 = rt::scoped(HandleScope::new(i_isolate1));
            let mut shared = make_shared_DeleteCounter_i32_ptr_0(&mut &raw mut deleted);
            let _shared = rt::guard(&raw mut shared);
            {
                let unused_tmp_array_for_use_macro: [Use; 1] =
                    [Use::new_96bc(&mut CppGCManaged_DeleteCounter::Create(
                        i_isolate1,
                        0,
                        shared_ptr_DeleteCounter::__Cr_new_shared_ptr_DeleteCounter_ref_b9a83(shared),
                        allocation_type::kYoung,
                    ))];
            }
            let isolate2 = crate::include::v8_isolate::Isolate::New(create_params);
            let i_isolate2 = isolate2 as *mut Isolate;
            crate::include::v8_isolate::Isolate::Enter(isolate2);
            {
                let _scope = rt::scoped(HandleScope::new(i_isolate2));
                {
                    let unused_tmp_array_for_use_macro: [Use; 1] =
                        [Use::new_96bc(&mut CppGCManaged_DeleteCounter::Create(
                            i_isolate2,
                            0,
                            shared_ptr_DeleteCounter::__Cr_new_shared_ptr_DeleteCounter_ref_b9a83(shared),
                            allocation_type::kYoung,
                        ))];
                }
                shared_ptr_DeleteCounter::reset(&raw mut shared);
            }
            crate::include::v8_isolate::Isolate::Exit(isolate2);
            crate::include::v8_isolate::Isolate::Dispose(isolate2);
            let _cmp = CmpEQImpl_i32_i32(0, deleted);
            rt::check!(_cmp, V8_Fatal, c"0 == deleted");
        }
        // Should be deleted after the first isolate is destroyed.
        crate::include::v8_isolate::Isolate::Exit(isolate1);
        crate::include::v8_isolate::Isolate::Dispose(isolate1);
        let _cmp = CmpEQImpl_i32_i32(1, deleted);
        rt::check!(_cmp, V8_Fatal, c"1 == deleted");
    }
}

pub static ManagedTest_DisposeAcrossIsolates_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ManagedTest_DisposeAcrossIsolates_Test_test_info_() {
    *ManagedTest_DisposeAcrossIsolates_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_97ec);
        string::ctor_0(t_1.p(), c"ManagedTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DisposeAcrossIsolates".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    186,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                186,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                186,
            ),
            unique_ptr_97ec::release({
                *t_4.p() = __Cr_make_unique_f763_712_f27b5e2ebcf6f763();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ManagedTest_DisposeAcrossIsolates_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedTest_CollectAcrossIsolates_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedTest_CollectAcrossIsolates_Test_vtable {
    pub destroy: unsafe fn(*mut ManagedTest_CollectAcrossIsolates_Test),
    pub delete: unsafe fn(*mut ManagedTest_CollectAcrossIsolates_Test),
    pub SetUp: unsafe fn(*mut ManagedTest_CollectAcrossIsolates_Test),
    pub TearDown: unsafe fn(*mut ManagedTest_CollectAcrossIsolates_Test),
    pub TestBody: unsafe fn(*mut ManagedTest_CollectAcrossIsolates_Test),
    pub Setup: unsafe fn(*mut ManagedTest_CollectAcrossIsolates_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ManagedTest_CollectAcrossIsolates_Test_VTABLE: rt::Const<(
    rt::VTable<ManagedTest_CollectAcrossIsolates_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ManagedTest_CollectAcrossIsolates_Test_vtable {
        destroy: ManagedTest_CollectAcrossIsolates_Test::dtor,
        delete: |p0| unsafe {
            ManagedTest_CollectAcrossIsolates_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ManagedTest_CollectAcrossIsolates_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ManagedTest_CollectAcrossIsolates_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ManagedTest_CollectAcrossIsolates_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        (*create_params).array_buffer_allocator =
            Isolate::array_buffer_allocator(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate));
        let mut deleted: i32 = 0;
        let isolate1 = crate::include::v8_isolate::Isolate::New(create_params);
        let i_isolate1 = isolate1 as *mut Isolate;
        crate::include::v8_isolate::Isolate::Enter(isolate1);
        {
            let _scope1 = rt::scoped(HandleScope::new(i_isolate1));
            let mut shared = make_shared_DeleteCounter_i32_ptr_0(&mut &raw mut deleted);
            let _shared = rt::guard(&raw mut shared);
            {
                let unused_tmp_array_for_use_macro: [Use; 1] =
                    [Use::new_96bc(&mut CppGCManaged_DeleteCounter::Create(
                        i_isolate1,
                        0,
                        shared_ptr_DeleteCounter::__Cr_new_shared_ptr_DeleteCounter_ref_b9a83(shared),
                        allocation_type::kYoung,
                    ))];
            }
            let isolate2 = crate::include::v8_isolate::Isolate::New(create_params);
            let i_isolate2 = isolate2 as *mut Isolate;
            crate::include::v8_isolate::Isolate::Enter(isolate2);
            {
                let _scope = rt::scoped(HandleScope::new(i_isolate2));
                {
                    let unused_tmp_array_for_use_macro: [Use; 1] =
                        [Use::new_96bc(&mut CppGCManaged_DeleteCounter::Create(
                            i_isolate2,
                            0,
                            shared_ptr_DeleteCounter::__Cr_new_shared_ptr_DeleteCounter_ref_b9a83(shared),
                            allocation_type::kYoung,
                        ))];
                }
                shared_ptr_DeleteCounter::reset(&raw mut shared);
            }
            InvokeMemoryReducingMajorGCs(i_isolate2);
            let _cmp = CmpEQImpl_i32_i32(0, deleted);
            rt::check!(_cmp, V8_Fatal, c"0 == deleted");
            crate::include::v8_isolate::Isolate::Exit(isolate2);
            crate::include::v8_isolate::Isolate::Dispose(isolate2);
            let _cmp = CmpEQImpl_i32_i32(0, deleted);
            rt::check!(_cmp, V8_Fatal, c"0 == deleted");
        }
        // Should be deleted after the first isolate is destroyed.
        // We need to invoke GC without stack, otherwise the object may survive.
        {
            let mut scope = rt::room!(DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(&raw mut scope, Isolate::heap(i_isolate1));
            let _scope_2 = rt::guard(&raw mut scope);
            InvokeMemoryReducingMajorGCs(i_isolate1);
        }
        let _cmp = CmpEQImpl_i32_i32(1, deleted);
        rt::check!(_cmp, V8_Fatal, c"1 == deleted");
        crate::include::v8_isolate::Isolate::Exit(isolate1);
        crate::include::v8_isolate::Isolate::Dispose(isolate1);
        let _cmp = CmpEQImpl_i32_i32(1, deleted);
        rt::check!(_cmp, V8_Fatal, c"1 == deleted");
    }
}

pub static ManagedTest_CollectAcrossIsolates_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ManagedTest_CollectAcrossIsolates_Test_test_info_() {
    *ManagedTest_CollectAcrossIsolates_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5ac3);
        string::ctor_0(t_1.p(), c"ManagedTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CollectAcrossIsolates".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    219,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                219,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                219,
            ),
            unique_ptr_5ac3::release({
                *t_4.p() = make_unique_7dc6();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ManagedTest_CollectAcrossIsolates_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedTest_TrustedManaged_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedTest_TrustedManaged_Test_vtable {
    pub destroy: unsafe fn(*mut ManagedTest_TrustedManaged_Test),
    pub delete: unsafe fn(*mut ManagedTest_TrustedManaged_Test),
    pub SetUp: unsafe fn(*mut ManagedTest_TrustedManaged_Test),
    pub TearDown: unsafe fn(*mut ManagedTest_TrustedManaged_Test),
    pub TestBody: unsafe fn(*mut ManagedTest_TrustedManaged_Test),
    pub Setup: unsafe fn(*mut ManagedTest_TrustedManaged_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ManagedTest_TrustedManaged_Test_VTABLE: rt::Const<(rt::VTable<ManagedTest_TrustedManaged_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ManagedTest_TrustedManaged_Test_vtable {
            destroy: ManagedTest_TrustedManaged_Test::dtor,
            delete: |p0| unsafe {
                ManagedTest_TrustedManaged_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ManagedTest_TrustedManaged_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ManagedTest_TrustedManaged_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ManagedTest_TrustedManaged_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut deleted: i32 = 0;
        {
            let _scope = rt::scoped(HandleScope::new(internal_TestWithIsolate::isolate(
                this as *const internal_TestWithIsolate,
            )));
            let mut shared = make_shared_DeleteCounter_i32_ptr_0(&mut &raw mut deleted);
            let _shared = rt::guard(&raw mut shared);
            let expected: *mut DeleteCounter = shared.get();
            let _cmp = CmpEQImpl_i32_isize(1, shared.use_count());
            rt::check!(_cmp, V8_Fatal, c"1 == shared.use_count()");
            let trusted_managed = TrustedManaged_DeleteCounter::From(
                internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate),
                0,
                shared_ptr_DeleteCounter::__Cr_new_shared_ptr_DeleteCounter_ref_b9a83(shared),
            );
            let _cmp = CmpEQImpl_i32_isize(2, shared.use_count());
            rt::check!(_cmp, V8_Fatal, c"2 == shared.use_count()");
            let _cmp = CmpEQImpl_0f90(
                expected,
                TrustedManaged_DeleteCounter::raw(
                    trusted_managed.op_arrow().op_arrow().op_arrow(),
                    DisallowGarbageCollection::new(),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"expected == trusted_managed->raw(DisallowGarbageCollection{})");
            let _cmp = CmpEQImpl_0f90(
                expected,
                TrustedManaged_DeleteCounter::unsafe_raw(trusted_managed.op_arrow().op_arrow().op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"expected == trusted_managed->unsafe_raw()");
            let _cmp = CmpEQImpl_i32_isize(2, shared.use_count());
            rt::check!(_cmp, V8_Fatal, c"2 == shared.use_count()");
            {
                let mut copy = TrustedManaged_DeleteCounter::get(trusted_managed.op_arrow().op_arrow().op_arrow());
                let _copy = rt::guard(&raw mut copy);
                let _cmp = CmpEQImpl_0f90(expected, copy.get());
                rt::check!(_cmp, V8_Fatal, c"expected == copy.get()");
                let _cmp = CmpEQImpl_i32_isize(3, shared.use_count());
                rt::check!(_cmp, V8_Fatal, c"3 == shared.use_count()");
            }
            let _cmp = CmpEQImpl_i32_isize(2, shared.use_count());
            rt::check!(_cmp, V8_Fatal, c"2 == shared.use_count()");
            shared_ptr_DeleteCounter::reset(&raw mut shared);
            let _cmp = CmpEQImpl_i32_i32(0, deleted);
            rt::check!(_cmp, V8_Fatal, c"0 == deleted");
            InvokeMemoryReducingMajorGCs(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate));
            let _cmp = CmpEQImpl_i32_i32(0, deleted);
            rt::check!(_cmp, V8_Fatal, c"0 == deleted");
            let _cmp = CmpEQImpl_0f90(
                expected,
                TrustedManaged_DeleteCounter::raw(
                    trusted_managed.op_arrow().op_arrow().op_arrow(),
                    DisallowGarbageCollection::new(),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"expected == trusted_managed->raw(DisallowGarbageCollection{})");
            let _cmp = CmpEQImpl_0f90(
                expected,
                TrustedManaged_DeleteCounter::unsafe_raw(trusted_managed.op_arrow().op_arrow().op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"expected == trusted_managed->unsafe_raw()");
        }
        let mut scope = rt::room!(DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            &raw mut scope,
            Isolate::heap(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate)),
        );
        let _scope_2 = rt::guard(&raw mut scope);
        InvokeMemoryReducingMajorGCs(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate));
        let _cmp = CmpEQImpl_i32_i32(1, deleted);
        rt::check!(_cmp, V8_Fatal, c"1 == deleted");
    }
}

pub static ManagedTest_TrustedManaged_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ManagedTest_TrustedManaged_Test_test_info_() {
    *ManagedTest_TrustedManaged_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_78ff);
        string::ctor_0(t_1.p(), c"ManagedTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TrustedManaged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    259,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                259,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/managed-unittest.cc".as_ptr(),
                259,
            ),
            unique_ptr_78ff::release({
                *t_4.p() = make_unique_7e7a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ManagedTest_TrustedManaged_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}
