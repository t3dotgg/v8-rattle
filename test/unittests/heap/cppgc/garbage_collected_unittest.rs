// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/garbage-collected-unittest.cc

use crate::include::cppgc::garbage_collected::GarbageCollectedMixin;
use crate::include::cppgc::trace_trait::TraceTraitBase;
use crate::include::cppgc::visitor::Visitor;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_421f_a421f, make_unique_T_712, unique_ptr_1268, unique_ptr_2101, unique_ptr_4392, unique_ptr_47dd,
    unique_ptr_5481, unique_ptr_5cd9, unique_ptr_7e07, unique_ptr_a0d0, unique_ptr_d345,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::test_::unittests::copies::include::cppgc::allocation::{
    MakeGarbageCollected_283c, MakeGarbageCollected_9cc4, MakeGarbageCollected_GCedWithPostConstructionCallback,
    MakeGarbageCollected_c71b, cppgc_MakeGarbageCollected_GCedWithMixin_AllocationHandle_ref_336_c7498,
    cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_a2852,
};
use crate::test_::unittests::copies::src::base::logging::CmpNEImpl_4ddf;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperNE_GCed_ptr_const_void_ptr;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_GarbageCollectedTestWithHeap;
use crate::test_::unittests::heap::cppgc::tests::{TestSupportingAllocationOnly, TestWithHeap};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    GetBoolAssertionFailureMessage, GetTestTypeId, MakeAndRegisterTestInfo,
};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed_vtable {
    pub Trace: unsafe fn(*const GCed, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub vptr: *const rt::Table,
}

pub static GCed_VTABLE: rt::Const<(rt::VTable<GCed_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCed_vtable { Trace: GCed::Trace },
},));

impl GCed {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const GCed_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn Trace(this: *const Self, p1: *mut Visitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mixin_vtable {
    pub Trace: unsafe fn(*const Mixin, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mixin {
    pub base: GarbageCollectedMixin,
}

pub static Mixin_VTABLE: rt::Const<(rt::VTable<Mixin_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Mixin_vtable {
        Trace: |p0, p1| unsafe { GarbageCollectedMixin::Trace(p0 as *const GarbageCollectedMixin, p1) },
    },
},));

impl Mixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GarbageCollectedMixin::new() };
        this.base.vptr = &raw const Mixin_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixin_vtable {
    pub Trace: unsafe fn(*const GCedWithMixin, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixin {
    pub base: Mixin,
}

pub static GCedWithMixin_VTABLE: rt::Const<(rt::VTable<GCedWithMixin_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCedWithMixin_vtable {
        Trace: |p0, p1| unsafe { GarbageCollectedMixin::Trace(p0 as *const GarbageCollectedMixin, p1) },
    },
},));

impl GCedWithMixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Mixin::new() };
        this.base.base.vptr = &raw const GCedWithMixin_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTestWithHeap {
    pub base: TestSupportingAllocationOnly,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTestWithHeap_vtable {
    pub destroy: unsafe fn(*mut GarbageCollectedTestWithHeap),
    pub delete: unsafe fn(*mut GarbageCollectedTestWithHeap),
    pub SetUp: unsafe fn(*mut GarbageCollectedTestWithHeap),
    pub TearDown: unsafe fn(*mut GarbageCollectedTestWithHeap),
    pub TestBody: unsafe fn(*mut GarbageCollectedTestWithHeap),
    pub Setup: unsafe fn(*mut GarbageCollectedTestWithHeap) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GarbageCollectedTestWithHeap_VTABLE: rt::Const<(rt::VTable<GarbageCollectedTestWithHeap_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GarbageCollectedTestWithHeap_vtable {
            destroy: GarbageCollectedTestWithHeap::dtor,
            delete: |p0| unsafe {
                GarbageCollectedTestWithHeap::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl GarbageCollectedTestWithHeap {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestSupportingAllocationOnly::ctor(this as *mut TestSupportingAllocationOnly);
        *(this as *mut *const rt::Table) = &raw const GarbageCollectedTestWithHeap_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestSupportingAllocationOnly::dtor(this as *mut TestSupportingAllocationOnly);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTest_GarbageCollectedTrait_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTest_GarbageCollectedTrait_Test_vtable {
    pub destroy: unsafe fn(*mut GarbageCollectedTest_GarbageCollectedTrait_Test),
    pub delete: unsafe fn(*mut GarbageCollectedTest_GarbageCollectedTrait_Test),
    pub SetUp: unsafe fn(*mut GarbageCollectedTest_GarbageCollectedTrait_Test),
    pub TearDown: unsafe fn(*mut GarbageCollectedTest_GarbageCollectedTrait_Test),
    pub TestBody: unsafe fn(*mut GarbageCollectedTest_GarbageCollectedTrait_Test),
    pub Setup:
        unsafe fn(*mut GarbageCollectedTest_GarbageCollectedTrait_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GarbageCollectedTest_GarbageCollectedTrait_Test_VTABLE: rt::Const<(
    rt::VTable<GarbageCollectedTest_GarbageCollectedTrait_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GarbageCollectedTest_GarbageCollectedTrait_Test_vtable {
        destroy: GarbageCollectedTest_GarbageCollectedTrait_Test::dtor,
        delete: |p0| unsafe {
            GarbageCollectedTest_GarbageCollectedTrait_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GarbageCollectedTest_GarbageCollectedTrait_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GarbageCollectedTest_GarbageCollectedTrait_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const GarbageCollectedTest_GarbageCollectedTrait_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {}
}

pub static GarbageCollectedTest_GarbageCollectedTrait_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GarbageCollectedTest_GarbageCollectedTrait_Test_test_info_() {
    *GarbageCollectedTest_GarbageCollectedTrait_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_421f_a421f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GarbageCollectedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GarbageCollectedTrait".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    48,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                48,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                48,
            ),
            __Cr_unique_ptr_421f_a421f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GarbageCollectedTest_GarbageCollectedTrait_Test>>(
                    TestFactoryImpl::<GarbageCollectedTest_GarbageCollectedTrait_Test>::internal_new_8565d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GarbageCollectedTest_GarbageCollectedTrait_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTest_GarbageCollectedMixinTrait_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTest_GarbageCollectedMixinTrait_Test_vtable {
    pub destroy: unsafe fn(*mut GarbageCollectedTest_GarbageCollectedMixinTrait_Test),
    pub delete: unsafe fn(*mut GarbageCollectedTest_GarbageCollectedMixinTrait_Test),
    pub SetUp: unsafe fn(*mut GarbageCollectedTest_GarbageCollectedMixinTrait_Test),
    pub TearDown: unsafe fn(*mut GarbageCollectedTest_GarbageCollectedMixinTrait_Test),
    pub TestBody: unsafe fn(*mut GarbageCollectedTest_GarbageCollectedMixinTrait_Test),
    pub Setup:
        unsafe fn(*mut GarbageCollectedTest_GarbageCollectedMixinTrait_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GarbageCollectedTest_GarbageCollectedMixinTrait_Test_VTABLE: rt::Const<(
    rt::VTable<GarbageCollectedTest_GarbageCollectedMixinTrait_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GarbageCollectedTest_GarbageCollectedMixinTrait_Test_vtable {
        destroy: GarbageCollectedTest_GarbageCollectedMixinTrait_Test::dtor,
        delete: |p0| unsafe {
            GarbageCollectedTest_GarbageCollectedMixinTrait_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GarbageCollectedTest_GarbageCollectedMixinTrait_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GarbageCollectedTest_GarbageCollectedMixinTrait_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const GarbageCollectedTest_GarbageCollectedMixinTrait_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {}
}

pub static GarbageCollectedTest_GarbageCollectedMixinTrait_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GarbageCollectedTest_GarbageCollectedMixinTrait_Test_test_info_() {
    *GarbageCollectedTest_GarbageCollectedMixinTrait_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2101);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GarbageCollectedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GarbageCollectedMixinTrait".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    58,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                58,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                58,
            ),
            unique_ptr_2101::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GarbageCollectedTest_GarbageCollectedMixinTrait_Test>>(
                    TestFactoryImpl::<GarbageCollectedTest_GarbageCollectedMixinTrait_Test>::internal_new_feb42(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GarbageCollectedTest_GarbageCollectedMixinTrait_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTest_GarbageCollectedOrMixinTrait_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTest_GarbageCollectedOrMixinTrait_Test_vtable {
    pub destroy: unsafe fn(*mut GarbageCollectedTest_GarbageCollectedOrMixinTrait_Test),
    pub delete: unsafe fn(*mut GarbageCollectedTest_GarbageCollectedOrMixinTrait_Test),
    pub SetUp: unsafe fn(*mut GarbageCollectedTest_GarbageCollectedOrMixinTrait_Test),
    pub TearDown: unsafe fn(*mut GarbageCollectedTest_GarbageCollectedOrMixinTrait_Test),
    pub TestBody: unsafe fn(*mut GarbageCollectedTest_GarbageCollectedOrMixinTrait_Test),
    pub Setup: unsafe fn(
        *mut GarbageCollectedTest_GarbageCollectedOrMixinTrait_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GarbageCollectedTest_GarbageCollectedOrMixinTrait_Test_VTABLE: rt::Const<(
    rt::VTable<GarbageCollectedTest_GarbageCollectedOrMixinTrait_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GarbageCollectedTest_GarbageCollectedOrMixinTrait_Test_vtable {
        destroy: GarbageCollectedTest_GarbageCollectedOrMixinTrait_Test::dtor,
        delete: |p0| unsafe {
            GarbageCollectedTest_GarbageCollectedOrMixinTrait_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GarbageCollectedTest_GarbageCollectedOrMixinTrait_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GarbageCollectedTest_GarbageCollectedOrMixinTrait_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const GarbageCollectedTest_GarbageCollectedOrMixinTrait_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {}
}

pub static GarbageCollectedTest_GarbageCollectedOrMixinTrait_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GarbageCollectedTest_GarbageCollectedOrMixinTrait_Test_test_info_() {
    *GarbageCollectedTest_GarbageCollectedOrMixinTrait_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5cd9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GarbageCollectedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GarbageCollectedOrMixinTrait".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    68,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                68,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                68,
            ),
            unique_ptr_5cd9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GarbageCollectedTest_GarbageCollectedOrMixinTrait_Test>>(
                    TestFactoryImpl::<GarbageCollectedTest_GarbageCollectedOrMixinTrait_Test>::internal_new_dbcac(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GarbageCollectedTest_GarbageCollectedOrMixinTrait_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTest_GarbageCollectedWithMixinTrait_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTest_GarbageCollectedWithMixinTrait_Test_vtable {
    pub destroy: unsafe fn(*mut GarbageCollectedTest_GarbageCollectedWithMixinTrait_Test),
    pub delete: unsafe fn(*mut GarbageCollectedTest_GarbageCollectedWithMixinTrait_Test),
    pub SetUp: unsafe fn(*mut GarbageCollectedTest_GarbageCollectedWithMixinTrait_Test),
    pub TearDown: unsafe fn(*mut GarbageCollectedTest_GarbageCollectedWithMixinTrait_Test),
    pub TestBody: unsafe fn(*mut GarbageCollectedTest_GarbageCollectedWithMixinTrait_Test),
    pub Setup: unsafe fn(
        *mut GarbageCollectedTest_GarbageCollectedWithMixinTrait_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GarbageCollectedTest_GarbageCollectedWithMixinTrait_Test_VTABLE: rt::Const<(
    rt::VTable<GarbageCollectedTest_GarbageCollectedWithMixinTrait_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GarbageCollectedTest_GarbageCollectedWithMixinTrait_Test_vtable {
        destroy: GarbageCollectedTest_GarbageCollectedWithMixinTrait_Test::dtor,
        delete: |p0| unsafe {
            GarbageCollectedTest_GarbageCollectedWithMixinTrait_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GarbageCollectedTest_GarbageCollectedWithMixinTrait_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GarbageCollectedTest_GarbageCollectedWithMixinTrait_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const GarbageCollectedTest_GarbageCollectedWithMixinTrait_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {}
}

pub static GarbageCollectedTest_GarbageCollectedWithMixinTrait_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GarbageCollectedTest_GarbageCollectedWithMixinTrait_Test_test_info_() {
    *GarbageCollectedTest_GarbageCollectedWithMixinTrait_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4392);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GarbageCollectedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GarbageCollectedWithMixinTrait".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    78,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                78,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                78,
            ),
            unique_ptr_4392::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GarbageCollectedTest_GarbageCollectedWithMixinTrait_Test>>(
                    TestFactoryImpl::<GarbageCollectedTest_GarbageCollectedWithMixinTrait_Test>::internal_new_15d23(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GarbageCollectedTest_GarbageCollectedWithMixinTrait_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTest_CompleteTypeTrait_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTest_CompleteTypeTrait_Test_vtable {
    pub destroy: unsafe fn(*mut GarbageCollectedTest_CompleteTypeTrait_Test),
    pub delete: unsafe fn(*mut GarbageCollectedTest_CompleteTypeTrait_Test),
    pub SetUp: unsafe fn(*mut GarbageCollectedTest_CompleteTypeTrait_Test),
    pub TearDown: unsafe fn(*mut GarbageCollectedTest_CompleteTypeTrait_Test),
    pub TestBody: unsafe fn(*mut GarbageCollectedTest_CompleteTypeTrait_Test),
    pub Setup: unsafe fn(*mut GarbageCollectedTest_CompleteTypeTrait_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GarbageCollectedTest_CompleteTypeTrait_Test_VTABLE: rt::Const<(
    rt::VTable<GarbageCollectedTest_CompleteTypeTrait_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GarbageCollectedTest_CompleteTypeTrait_Test_vtable {
        destroy: GarbageCollectedTest_CompleteTypeTrait_Test::dtor,
        delete: |p0| unsafe {
            GarbageCollectedTest_CompleteTypeTrait_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GarbageCollectedTest_CompleteTypeTrait_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GarbageCollectedTest_CompleteTypeTrait_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const GarbageCollectedTest_CompleteTypeTrait_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {}
}

pub static GarbageCollectedTest_CompleteTypeTrait_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GarbageCollectedTest_CompleteTypeTrait_Test_test_info_() {
    *GarbageCollectedTest_CompleteTypeTrait_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d345);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GarbageCollectedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompleteTypeTrait".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    94,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                94,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                94,
            ),
            unique_ptr_d345::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GarbageCollectedTest_CompleteTypeTrait_Test>>(
                    TestFactoryImpl::<GarbageCollectedTest_CompleteTypeTrait_Test>::internal_new_b52f5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GarbageCollectedTest_CompleteTypeTrait_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTestWithHeap_GetObjectStartReturnsCurrentAddress_Test {
    pub base: GarbageCollectedTestWithHeap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTestWithHeap_GetObjectStartReturnsCurrentAddress_Test_vtable {
    pub destroy: unsafe fn(*mut GarbageCollectedTestWithHeap_GetObjectStartReturnsCurrentAddress_Test),
    pub delete: unsafe fn(*mut GarbageCollectedTestWithHeap_GetObjectStartReturnsCurrentAddress_Test),
    pub SetUp: unsafe fn(*mut GarbageCollectedTestWithHeap_GetObjectStartReturnsCurrentAddress_Test),
    pub TearDown: unsafe fn(*mut GarbageCollectedTestWithHeap_GetObjectStartReturnsCurrentAddress_Test),
    pub TestBody: unsafe fn(*mut GarbageCollectedTestWithHeap_GetObjectStartReturnsCurrentAddress_Test),
    pub Setup: unsafe fn(
        *mut GarbageCollectedTestWithHeap_GetObjectStartReturnsCurrentAddress_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GarbageCollectedTestWithHeap_GetObjectStartReturnsCurrentAddress_Test_VTABLE: rt::Const<(
    rt::VTable<GarbageCollectedTestWithHeap_GetObjectStartReturnsCurrentAddress_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GarbageCollectedTestWithHeap_GetObjectStartReturnsCurrentAddress_Test_vtable {
        destroy: GarbageCollectedTestWithHeap_GetObjectStartReturnsCurrentAddress_Test::dtor,
        delete: |p0| unsafe {
            GarbageCollectedTestWithHeap_GetObjectStartReturnsCurrentAddress_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GarbageCollectedTestWithHeap_GetObjectStartReturnsCurrentAddress_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GarbageCollectedTestWithHeap_GetObjectStartReturnsCurrentAddress_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GarbageCollectedTestWithHeap::ctor(this as *mut GarbageCollectedTestWithHeap);
        *(this as *mut *const rt::Table) =
            &raw const GarbageCollectedTestWithHeap_GetObjectStartReturnsCurrentAddress_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let gced = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_a2852(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base.base,
        ));
        let gced_with_mixin = cppgc_MakeGarbageCollected_GCedWithMixin_AllocationHandle_ref_336_c7498(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base),
        );
        let base_object_payload =
            TraceTraitBase::<Mixin>::internal_GetTraceDescriptor_void_ptr_7fd75(gced_with_mixin as *const rt::c_void)
                .base_object_payload;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_void_ptr_ref_1415_3f9ad::<GCedWithMixin>(
                &raw mut gtest_ar,
                c"gced_with_mixin".as_ptr(),
                c"base_object_payload".as_ptr(),
                &raw const gced_with_mixin,
                &raw const base_object_payload,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_GCed_ptr_const_void_ptr(
                &raw mut gtest_ar,
                c"gced".as_ptr(),
                c"base_object_payload".as_ptr(),
                &raw const gced,
                &raw const base_object_payload,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static GarbageCollectedTestWithHeap_GetObjectStartReturnsCurrentAddress_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GarbageCollectedTestWithHeap_GetObjectStartReturnsCurrentAddress_Test_test_info_() {
    *GarbageCollectedTestWithHeap_GetObjectStartReturnsCurrentAddress_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_47dd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GarbageCollectedTestWithHeap".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetObjectStartReturnsCurrentAddress".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    99,
                );
                t_2.live()
            },
            GetTypeId_GarbageCollectedTestWithHeap(),
            SuiteApiResolver::<GarbageCollectedTestWithHeap>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                99,
            ),
            SuiteApiResolver::<GarbageCollectedTestWithHeap>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                99,
            ),
            unique_ptr_47dd::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<GarbageCollectedTestWithHeap_GetObjectStartReturnsCurrentAddress_Test>,
                >(TestFactoryImpl::<
                    GarbageCollectedTestWithHeap_GetObjectStartReturnsCurrentAddress_Test,
                >::internal_new_8afb6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GarbageCollectedTestWithHeap_GetObjectStartReturnsCurrentAddress_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        GarbageCollectedTestWithHeap::dtor(this as *mut GarbageCollectedTestWithHeap);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithPostConstructionCallback_vtable {
    pub Trace: unsafe fn(*const GCedWithPostConstructionCallback, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithPostConstructionCallback {
    pub base: GCed,
}

pub static GCedWithPostConstructionCallback_VTABLE: rt::Const<(rt::VTable<GCedWithPostConstructionCallback_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GCedWithPostConstructionCallback_vtable {
            Trace: |p0, p1| unsafe { GCed::Trace(p0 as *const GCed, p1) },
        },
    },));

impl GCedWithPostConstructionCallback {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GCed::new() };
        this.base.vptr = &raw const GCedWithPostConstructionCallback_VTABLE.0.0.slots as *const rt::Table;
        *GCedWithPostConstructionCallback_cb_callcount.p() = 0;
        this
    }
}

pub static GCedWithPostConstructionCallback_cb_callcount: rt::Global<usize> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MixinWithPostConstructionCallback {
    pub _empty: u8,
}

impl MixinWithPostConstructionCallback {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { _empty: 0 };
        *MixinWithPostConstructionCallback_cb_callcount.p() = 0;
        this
    }
}

pub static MixinWithPostConstructionCallback_cb_callcount: rt::Global<usize> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixinWithPostConstructionCallback_vtable {
    pub Trace: unsafe fn(*const GCedWithMixinWithPostConstructionCallback, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixinWithPostConstructionCallback {
    pub base: GCed,
}

pub static GCedWithMixinWithPostConstructionCallback_VTABLE: rt::Const<(
    rt::VTable<GCedWithMixinWithPostConstructionCallback_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCedWithMixinWithPostConstructionCallback_vtable {
        Trace: |p0, p1| unsafe { GCed::Trace(p0 as *const GCed, p1) },
    },
},));

impl GCedWithMixinWithPostConstructionCallback {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GCed::new() };
        _ = MixinWithPostConstructionCallback::new();
        this.base.vptr = &raw const GCedWithMixinWithPostConstructionCallback_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PostConstructionCallbackTrait_GCedWithPostConstructionCallback {
    pub _empty: u8,
}

impl PostConstructionCallbackTrait_GCedWithPostConstructionCallback {
    #[inline]
    pub unsafe fn Call(object: *mut GCedWithPostConstructionCallback) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsInConstruction_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(object as *mut rt::c_void),
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        139,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"internal::HeapObjectHeader::FromObject(object).IsInConstruction()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        *GCedWithPostConstructionCallback_cb_callcount.p() =
            (*GCedWithPostConstructionCallback_cb_callcount.p()).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PostConstructionCallbackTrait_4514 {
    pub _empty: u8,
}

impl PostConstructionCallbackTrait_4514 {
    /// The parameter could just be T*.
    #[inline]
    pub unsafe fn Call(object: *mut GCedWithMixinWithPostConstructionCallback) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsInConstruction_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(object as *mut rt::c_void),
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        151,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"internal::HeapObjectHeader::FromObject(object).IsInConstruction()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        *MixinWithPostConstructionCallback_cb_callcount.p() =
            (*MixinWithPostConstructionCallback_cb_callcount.p()).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTestWithHeap_PostConstructionCallback_Test {
    pub base: GarbageCollectedTestWithHeap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTestWithHeap_PostConstructionCallback_Test_vtable {
    pub destroy: unsafe fn(*mut GarbageCollectedTestWithHeap_PostConstructionCallback_Test),
    pub delete: unsafe fn(*mut GarbageCollectedTestWithHeap_PostConstructionCallback_Test),
    pub SetUp: unsafe fn(*mut GarbageCollectedTestWithHeap_PostConstructionCallback_Test),
    pub TearDown: unsafe fn(*mut GarbageCollectedTestWithHeap_PostConstructionCallback_Test),
    pub TestBody: unsafe fn(*mut GarbageCollectedTestWithHeap_PostConstructionCallback_Test),
    pub Setup: unsafe fn(
        *mut GarbageCollectedTestWithHeap_PostConstructionCallback_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GarbageCollectedTestWithHeap_PostConstructionCallback_Test_VTABLE: rt::Const<(
    rt::VTable<GarbageCollectedTestWithHeap_PostConstructionCallback_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GarbageCollectedTestWithHeap_PostConstructionCallback_Test_vtable {
        destroy: GarbageCollectedTestWithHeap_PostConstructionCallback_Test::dtor,
        delete: |p0| unsafe {
            GarbageCollectedTestWithHeap_PostConstructionCallback_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GarbageCollectedTestWithHeap_PostConstructionCallback_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GarbageCollectedTestWithHeap_PostConstructionCallback_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GarbageCollectedTestWithHeap::ctor(this as *mut GarbageCollectedTestWithHeap);
        *(this as *mut *const rt::Table) =
            &raw const GarbageCollectedTestWithHeap_PostConstructionCallback_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCedWithPostConstructionCallback::cb_callcount".as_ptr(),
                &0,
                GCedWithPostConstructionCallback_cb_callcount.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                        159,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        MakeGarbageCollected_GCedWithPostConstructionCallback(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base.base,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"GCedWithPostConstructionCallback::cb_callcount".as_ptr(),
                &1,
                GCedWithPostConstructionCallback_cb_callcount.p(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static GarbageCollectedTestWithHeap_PostConstructionCallback_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GarbageCollectedTestWithHeap_PostConstructionCallback_Test_test_info_() {
    *GarbageCollectedTestWithHeap_PostConstructionCallback_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7e07);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GarbageCollectedTestWithHeap".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PostConstructionCallback".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            GetTypeId_GarbageCollectedTestWithHeap(),
            SuiteApiResolver::<GarbageCollectedTestWithHeap>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<GarbageCollectedTestWithHeap>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                158,
            ),
            unique_ptr_7e07::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<GarbageCollectedTestWithHeap_PostConstructionCallback_Test>,
                >(TestFactoryImpl::<
                    GarbageCollectedTestWithHeap_PostConstructionCallback_Test,
                >::internal_new_00d22());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GarbageCollectedTestWithHeap_PostConstructionCallback_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        GarbageCollectedTestWithHeap::dtor(this as *mut GarbageCollectedTestWithHeap);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTestWithHeap_PostConstructionCallbackForMixin_Test {
    pub base: GarbageCollectedTestWithHeap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTestWithHeap_PostConstructionCallbackForMixin_Test_vtable {
    pub destroy: unsafe fn(*mut GarbageCollectedTestWithHeap_PostConstructionCallbackForMixin_Test),
    pub delete: unsafe fn(*mut GarbageCollectedTestWithHeap_PostConstructionCallbackForMixin_Test),
    pub SetUp: unsafe fn(*mut GarbageCollectedTestWithHeap_PostConstructionCallbackForMixin_Test),
    pub TearDown: unsafe fn(*mut GarbageCollectedTestWithHeap_PostConstructionCallbackForMixin_Test),
    pub TestBody: unsafe fn(*mut GarbageCollectedTestWithHeap_PostConstructionCallbackForMixin_Test),
    pub Setup: unsafe fn(
        *mut GarbageCollectedTestWithHeap_PostConstructionCallbackForMixin_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GarbageCollectedTestWithHeap_PostConstructionCallbackForMixin_Test_VTABLE: rt::Const<(
    rt::VTable<GarbageCollectedTestWithHeap_PostConstructionCallbackForMixin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GarbageCollectedTestWithHeap_PostConstructionCallbackForMixin_Test_vtable {
        destroy: GarbageCollectedTestWithHeap_PostConstructionCallbackForMixin_Test::dtor,
        delete: |p0| unsafe {
            GarbageCollectedTestWithHeap_PostConstructionCallbackForMixin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GarbageCollectedTestWithHeap_PostConstructionCallbackForMixin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GarbageCollectedTestWithHeap_PostConstructionCallbackForMixin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GarbageCollectedTestWithHeap::ctor(this as *mut GarbageCollectedTestWithHeap);
        *(this as *mut *const rt::Table) =
            &raw const GarbageCollectedTestWithHeap_PostConstructionCallbackForMixin_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"MixinWithPostConstructionCallback::cb_callcount".as_ptr(),
                &0,
                MixinWithPostConstructionCallback_cb_callcount.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                        165,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        MakeGarbageCollected_c71b(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"MixinWithPostConstructionCallback::cb_callcount".as_ptr(),
                &1,
                MixinWithPostConstructionCallback_cb_callcount.p(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static GarbageCollectedTestWithHeap_PostConstructionCallbackForMixin_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GarbageCollectedTestWithHeap_PostConstructionCallbackForMixin_Test_test_info_() {
    *GarbageCollectedTestWithHeap_PostConstructionCallbackForMixin_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a0d0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GarbageCollectedTestWithHeap".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PostConstructionCallbackForMixin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    164,
                );
                t_2.live()
            },
            GetTypeId_GarbageCollectedTestWithHeap(),
            SuiteApiResolver::<GarbageCollectedTestWithHeap>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                164,
            ),
            SuiteApiResolver::<GarbageCollectedTestWithHeap>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                164,
            ),
            unique_ptr_a0d0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<GarbageCollectedTestWithHeap_PostConstructionCallbackForMixin_Test>,
                >(TestFactoryImpl::<
                    GarbageCollectedTestWithHeap_PostConstructionCallbackForMixin_Test,
                >::internal_new_205da());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GarbageCollectedTestWithHeap_PostConstructionCallbackForMixin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        GarbageCollectedTestWithHeap::dtor(this as *mut GarbageCollectedTestWithHeap);
    }
}

pub unsafe fn GetDummyValue() -> i32 {
    if GetDummyValue_mutex_guard.begin() {
        Mutex::ctor(GetDummyValue_mutex.p());
        rt::at_exit!(GetDummyValue_mutex.p());
        GetDummyValue_mutex_guard.end();
    }
    // Global lock access to avoid reordering.
    let _guard = rt::scoped(LockGuard::<Mutex>::new(GetDummyValue_mutex.p()));
    *GetDummyValue_ret_.p()
}

pub static GetDummyValue_mutex: rt::Global<Mutex> = rt::Global::zeroed();

pub static GetDummyValue_mutex_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static GetDummyValue_ret_: rt::Global<i32> = rt::Global::new(43);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckObjectInConstructionBeforeInitializerList {
    pub in_construction_before_initializer_list_: bool,
    pub unused_int_: i32,
}

impl CheckObjectInConstructionBeforeInitializerList {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).in_construction_before_initializer_list_ = HeapObjectHeader::IsInConstruction_0(
            HeapObjectHeader::internal_FromObject_void_ptr_e86a1(this as *mut rt::c_void),
        );
        (*this).unused_int_ = GetDummyValue();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0((*this).in_construction_before_initializer_list_),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        188,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"in_construction_before_initializer_list_".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsInConstruction_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(this as *mut rt::c_void),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        189,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(this).IsInConstruction()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckMixinInConstructionBeforeInitializerList_vtable {
    pub Trace: unsafe fn(*const CheckMixinInConstructionBeforeInitializerList, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckMixinInConstructionBeforeInitializerList {
    pub base: GarbageCollectedMixin,
    pub in_construction_before_initializer_list_: bool,
    pub unused_int_: i32,
}

pub static CheckMixinInConstructionBeforeInitializerList_VTABLE: rt::Const<(
    rt::VTable<CheckMixinInConstructionBeforeInitializerList_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CheckMixinInConstructionBeforeInitializerList_vtable {
        Trace: CheckMixinInConstructionBeforeInitializerList::Trace,
    },
},));

impl CheckMixinInConstructionBeforeInitializerList {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, payload_start: *mut rt::c_void) {
        *(this as *mut GarbageCollectedMixin) = GarbageCollectedMixin::new();
        (*this).base.vptr =
            &raw const CheckMixinInConstructionBeforeInitializerList_VTABLE.0.0.slots as *const rt::Table;
        (*this).in_construction_before_initializer_list_ =
            HeapObjectHeader::IsInConstruction_0(HeapObjectHeader::internal_FromObject_void_ptr_e86a1(payload_start));
        (*this).unused_int_ = GetDummyValue();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0((*this).in_construction_before_initializer_list_),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        206,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"in_construction_before_initializer_list_".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsInConstruction_0(
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(payload_start),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        207,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(payload_start).IsInConstruction()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, p1: *mut Visitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedMixinForcingVTable_vtable {
    pub ForceVTable: unsafe fn(*mut UnmanagedMixinForcingVTable),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedMixinForcingVTable {
    pub vptr: *const rt::Table,
}

pub static UnmanagedMixinForcingVTable_VTABLE: rt::Const<(rt::VTable<UnmanagedMixinForcingVTable_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnmanagedMixinForcingVTable_vtable { ForceVTable: UnmanagedMixinForcingVTable::ForceVTable },
    },));

impl UnmanagedMixinForcingVTable {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const UnmanagedMixinForcingVTable_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn ForceVTable(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckGCedWithMixinInConstructionBeforeInitializerList_vtable {
    pub ForceVTable: unsafe fn(*mut CheckGCedWithMixinInConstructionBeforeInitializerList),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckGCedWithMixinInConstructionBeforeInitializerList {
    pub base_UnmanagedMixinForcingVTable: UnmanagedMixinForcingVTable,
    pub base_CheckMixinInConstructionBeforeInitializerList: CheckMixinInConstructionBeforeInitializerList,
}

pub static CheckGCedWithMixinInConstructionBeforeInitializerList_VTABLE: rt::Const<(
    rt::VTable<CheckGCedWithMixinInConstructionBeforeInitializerList_vtable>,
    rt::VTable<CheckMixinInConstructionBeforeInitializerList_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CheckGCedWithMixinInConstructionBeforeInitializerList_vtable {
            ForceVTable: |p0| unsafe {
                UnmanagedMixinForcingVTable::ForceVTable(p0 as *mut UnmanagedMixinForcingVTable)
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            CheckGCedWithMixinInConstructionBeforeInitializerList,
            base_CheckMixinInConstructionBeforeInitializerList
        ) as isize),
        type_info: std::ptr::null(),
        slots: CheckMixinInConstructionBeforeInitializerList_vtable {
            Trace: |p0, p1| unsafe { CheckMixinInConstructionBeforeInitializerList::Trace(p0, p1) },
        },
    },
));

impl CheckGCedWithMixinInConstructionBeforeInitializerList {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut UnmanagedMixinForcingVTable) = UnmanagedMixinForcingVTable::new();
        (*this).base_UnmanagedMixinForcingVTable.vptr =
            &raw const CheckGCedWithMixinInConstructionBeforeInitializerList_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_CheckMixinInConstructionBeforeInitializerList.base.vptr =
            &raw const CheckGCedWithMixinInConstructionBeforeInitializerList_VTABLE.0.1.slots as *const rt::Table;
        CheckMixinInConstructionBeforeInitializerList::ctor(
            &raw mut (*this).base_CheckMixinInConstructionBeforeInitializerList,
            this as *mut rt::c_void,
        );
        (*this).base_UnmanagedMixinForcingVTable.vptr =
            &raw const CheckGCedWithMixinInConstructionBeforeInitializerList_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_CheckMixinInConstructionBeforeInitializerList.base.vptr =
            &raw const CheckGCedWithMixinInConstructionBeforeInitializerList_VTABLE.0.1.slots as *const rt::Table;
        // Ensure that compiler indeed generated an inner object.
        let _cmp = CmpNEImpl_4ddf(
            this,
            &raw mut (*this).base_CheckMixinInConstructionBeforeInitializerList as *mut rt::c_void,
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"this != static_cast<void*>( static_cast<CheckMixinInConstructionBeforeInitializerList*>(this))"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTestWithHeap_GarbageCollectedInConstructionDuringCtor_Test {
    pub base: GarbageCollectedTestWithHeap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTestWithHeap_GarbageCollectedInConstructionDuringCtor_Test_vtable {
    pub destroy: unsafe fn(*mut GarbageCollectedTestWithHeap_GarbageCollectedInConstructionDuringCtor_Test),
    pub delete: unsafe fn(*mut GarbageCollectedTestWithHeap_GarbageCollectedInConstructionDuringCtor_Test),
    pub SetUp: unsafe fn(*mut GarbageCollectedTestWithHeap_GarbageCollectedInConstructionDuringCtor_Test),
    pub TearDown: unsafe fn(*mut GarbageCollectedTestWithHeap_GarbageCollectedInConstructionDuringCtor_Test),
    pub TestBody: unsafe fn(*mut GarbageCollectedTestWithHeap_GarbageCollectedInConstructionDuringCtor_Test),
    pub Setup: unsafe fn(
        *mut GarbageCollectedTestWithHeap_GarbageCollectedInConstructionDuringCtor_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GarbageCollectedTestWithHeap_GarbageCollectedInConstructionDuringCtor_Test_VTABLE: rt::Const<(
    rt::VTable<GarbageCollectedTestWithHeap_GarbageCollectedInConstructionDuringCtor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GarbageCollectedTestWithHeap_GarbageCollectedInConstructionDuringCtor_Test_vtable {
        destroy: GarbageCollectedTestWithHeap_GarbageCollectedInConstructionDuringCtor_Test::dtor,
        delete: |p0| unsafe {
            GarbageCollectedTestWithHeap_GarbageCollectedInConstructionDuringCtor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GarbageCollectedTestWithHeap_GarbageCollectedInConstructionDuringCtor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GarbageCollectedTestWithHeap_GarbageCollectedInConstructionDuringCtor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GarbageCollectedTestWithHeap::ctor(this as *mut GarbageCollectedTestWithHeap);
        *(this as *mut *const rt::Table) =
            &raw const GarbageCollectedTestWithHeap_GarbageCollectedInConstructionDuringCtor_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MakeGarbageCollected_9cc4(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base));
    }
}

pub static GarbageCollectedTestWithHeap_GarbageCollectedInConstructionDuringCtor_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_GarbageCollectedTestWithHeap_GarbageCollectedInConstructionDuringCtor_Test_test_info_() {
    *GarbageCollectedTestWithHeap_GarbageCollectedInConstructionDuringCtor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1268);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GarbageCollectedTestWithHeap".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GarbageCollectedInConstructionDuringCtor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    240,
                );
                t_2.live()
            },
            GetTypeId_GarbageCollectedTestWithHeap(),
            SuiteApiResolver::<GarbageCollectedTestWithHeap>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                240,
            ),
            SuiteApiResolver::<GarbageCollectedTestWithHeap>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                240,
            ),
            unique_ptr_1268::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<GarbageCollectedTestWithHeap_GarbageCollectedInConstructionDuringCtor_Test>,
                >(TestFactoryImpl::<
                    GarbageCollectedTestWithHeap_GarbageCollectedInConstructionDuringCtor_Test,
                >::internal_new_cf64a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GarbageCollectedTestWithHeap_GarbageCollectedInConstructionDuringCtor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        GarbageCollectedTestWithHeap::dtor(this as *mut GarbageCollectedTestWithHeap);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTestWithHeap_GarbageCollectedMixinInConstructionDuringCtor_Test {
    pub base: GarbageCollectedTestWithHeap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTestWithHeap_GarbageCollectedMixinInConstructionDuringCtor_Test_vtable {
    pub destroy: unsafe fn(*mut GarbageCollectedTestWithHeap_GarbageCollectedMixinInConstructionDuringCtor_Test),
    pub delete: unsafe fn(*mut GarbageCollectedTestWithHeap_GarbageCollectedMixinInConstructionDuringCtor_Test),
    pub SetUp: unsafe fn(*mut GarbageCollectedTestWithHeap_GarbageCollectedMixinInConstructionDuringCtor_Test),
    pub TearDown: unsafe fn(*mut GarbageCollectedTestWithHeap_GarbageCollectedMixinInConstructionDuringCtor_Test),
    pub TestBody: unsafe fn(*mut GarbageCollectedTestWithHeap_GarbageCollectedMixinInConstructionDuringCtor_Test),
    pub Setup: unsafe fn(
        *mut GarbageCollectedTestWithHeap_GarbageCollectedMixinInConstructionDuringCtor_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GarbageCollectedTestWithHeap_GarbageCollectedMixinInConstructionDuringCtor_Test_VTABLE: rt::Const<(
    rt::VTable<GarbageCollectedTestWithHeap_GarbageCollectedMixinInConstructionDuringCtor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GarbageCollectedTestWithHeap_GarbageCollectedMixinInConstructionDuringCtor_Test_vtable {
        destroy: GarbageCollectedTestWithHeap_GarbageCollectedMixinInConstructionDuringCtor_Test::dtor,
        delete: |p0| unsafe {
            GarbageCollectedTestWithHeap_GarbageCollectedMixinInConstructionDuringCtor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GarbageCollectedTestWithHeap_GarbageCollectedMixinInConstructionDuringCtor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GarbageCollectedTestWithHeap_GarbageCollectedMixinInConstructionDuringCtor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GarbageCollectedTestWithHeap::ctor(this as *mut GarbageCollectedTestWithHeap);
        *(this as *mut *const rt::Table) =
            &raw const GarbageCollectedTestWithHeap_GarbageCollectedMixinInConstructionDuringCtor_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MakeGarbageCollected_283c(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base.base));
    }
}

pub static GarbageCollectedTestWithHeap_GarbageCollectedMixinInConstructionDuringCtor_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_GarbageCollectedTestWithHeap_GarbageCollectedMixinInConstructionDuringCtor_Test_test_info_() {
    *GarbageCollectedTestWithHeap_GarbageCollectedMixinInConstructionDuringCtor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5481);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GarbageCollectedTestWithHeap".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GarbageCollectedMixinInConstructionDuringCtor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    246,
                );
                t_2.live()
            },
            GetTypeId_GarbageCollectedTestWithHeap(),
            SuiteApiResolver::<GarbageCollectedTestWithHeap>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                246,
            ),
            SuiteApiResolver::<GarbageCollectedTestWithHeap>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                246,
            ),
            unique_ptr_5481::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<GarbageCollectedTestWithHeap_GarbageCollectedMixinInConstructionDuringCtor_Test>,
                >(TestFactoryImpl::<
                    GarbageCollectedTestWithHeap_GarbageCollectedMixinInConstructionDuringCtor_Test,
                >::internal_new_d2a1b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GarbageCollectedTestWithHeap_GarbageCollectedMixinInConstructionDuringCtor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        GarbageCollectedTestWithHeap::dtor(this as *mut GarbageCollectedTestWithHeap);
    }
}
