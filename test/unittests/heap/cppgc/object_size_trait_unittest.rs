// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/object-size-trait-unittest.cc

use crate::include::cppgc::garbage_collected::GarbageCollectedMixin;
use crate::include::cppgc::visitor::Visitor;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_9da3, unique_ptr_fcb7};
use crate::lib::string::basic_string;
use crate::test_::unittests::copies::include::cppgc::allocation::{
    cppgc_MakeGarbageCollected_GCedWithMixin_AllocationHandle_ref_336_6e35a,
    cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_30a96,
};
use crate::test_::unittests::copies::include::cppgc::object_size_trait::{ObjectSizeTrait_GCed_0, ObjectSizeTrait_Mixin_1};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperGE_usize_usize;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_ObjectSizeTraitTest;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, CmpHelperNE_void_ptr_ref, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectSizeTraitTest {
    pub base: TestWithHeap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectSizeTraitTest_vtable {
    pub destroy: unsafe fn(*mut ObjectSizeTraitTest),
    pub delete: unsafe fn(*mut ObjectSizeTraitTest),
    pub SetUp: unsafe fn(*mut ObjectSizeTraitTest),
    pub TearDown: unsafe fn(*mut ObjectSizeTraitTest),
    pub TestBody: unsafe fn(*mut ObjectSizeTraitTest),
    pub Setup: unsafe fn(*mut ObjectSizeTraitTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectSizeTraitTest_VTABLE: rt::Const<(rt::VTable<ObjectSizeTraitTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ObjectSizeTraitTest_vtable {
            destroy: ObjectSizeTraitTest::dtor,
            delete: |p0| unsafe {
                ObjectSizeTraitTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ObjectSizeTraitTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeap::ctor(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const ObjectSizeTraitTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeap::dtor(this as *mut TestWithHeap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub _empty: u8,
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
pub struct UnmanagedMixinWithDouble_vtable {
    pub ForceVTable: unsafe fn(*mut UnmanagedMixinWithDouble),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedMixinWithDouble {
    pub vptr: *const rt::Table,
}

pub static UnmanagedMixinWithDouble_VTABLE: rt::Const<(rt::VTable<UnmanagedMixinWithDouble_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnmanagedMixinWithDouble_vtable { ForceVTable: UnmanagedMixinWithDouble::ForceVTable },
    },));

impl UnmanagedMixinWithDouble {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const UnmanagedMixinWithDouble_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn ForceVTable(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixin_vtable {
    pub ForceVTable: unsafe fn(*mut GCedWithMixin),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixin {
    pub base_UnmanagedMixinWithDouble: UnmanagedMixinWithDouble,
    pub base_Mixin: Mixin,
}

pub static GCedWithMixin_VTABLE: rt::Const<(rt::VTable<GCedWithMixin_vtable>, rt::VTable<Mixin_vtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: GCedWithMixin_vtable {
                ForceVTable: |p0| unsafe { UnmanagedMixinWithDouble::ForceVTable(p0 as *mut UnmanagedMixinWithDouble) },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(GCedWithMixin, base_Mixin) as isize),
            type_info: std::ptr::null(),
            slots: Mixin_vtable {
                Trace: |p0, p1| unsafe { GarbageCollectedMixin::Trace(p0 as *const GarbageCollectedMixin, p1) },
            },
        },
    ));

impl GCedWithMixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base_UnmanagedMixinWithDouble: UnmanagedMixinWithDouble::new(), base_Mixin: Mixin::new() };
        this.base_UnmanagedMixinWithDouble.vptr = &raw const GCedWithMixin_VTABLE.0.0.slots as *const rt::Table;
        this.base_Mixin.base.vptr = &raw const GCedWithMixin_VTABLE.0.1.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectSizeTraitTest_GarbageCollected_Test {
    pub base: ObjectSizeTraitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectSizeTraitTest_GarbageCollected_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectSizeTraitTest_GarbageCollected_Test),
    pub delete: unsafe fn(*mut ObjectSizeTraitTest_GarbageCollected_Test),
    pub SetUp: unsafe fn(*mut ObjectSizeTraitTest_GarbageCollected_Test),
    pub TearDown: unsafe fn(*mut ObjectSizeTraitTest_GarbageCollected_Test),
    pub TestBody: unsafe fn(*mut ObjectSizeTraitTest_GarbageCollected_Test),
    pub Setup: unsafe fn(*mut ObjectSizeTraitTest_GarbageCollected_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectSizeTraitTest_GarbageCollected_Test_VTABLE: rt::Const<(
    rt::VTable<ObjectSizeTraitTest_GarbageCollected_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectSizeTraitTest_GarbageCollected_Test_vtable {
        destroy: ObjectSizeTraitTest_GarbageCollected_Test::dtor,
        delete: |p0| unsafe {
            ObjectSizeTraitTest_GarbageCollected_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ObjectSizeTraitTest_GarbageCollected_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ObjectSizeTraitTest_GarbageCollected_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ObjectSizeTraitTest::ctor(this as *mut ObjectSizeTraitTest);
        *(this as *mut *const rt::Table) =
            &raw const ObjectSizeTraitTest_GarbageCollected_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let obj = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_30a96(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_usize_usize(
                &raw mut gtest_ar,
                c"subtle::ObjectSizeTrait<GCed>::GetSize(*obj)".as_ptr(),
                c"sizeof(GCed)".as_ptr(),
                &ObjectSizeTrait_GCed_0::GetSize(obj),
                &size_of::<GCed>(),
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
                        c"../../test/unittests/heap/cppgc/object-size-trait-unittest.cc".as_ptr(),
                        39,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static ObjectSizeTraitTest_GarbageCollected_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ObjectSizeTraitTest_GarbageCollected_Test_test_info_() {
    *ObjectSizeTraitTest_GarbageCollected_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fcb7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ObjectSizeTraitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GarbageCollected".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/object-size-trait-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    37,
                );
                t_2.live()
            },
            GetTypeId_ObjectSizeTraitTest(),
            SuiteApiResolver::<ObjectSizeTraitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/object-size-trait-unittest.cc".as_ptr(),
                37,
            ),
            SuiteApiResolver::<ObjectSizeTraitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/object-size-trait-unittest.cc".as_ptr(),
                37,
            ),
            unique_ptr_fcb7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ObjectSizeTraitTest_GarbageCollected_Test>>(
                    TestFactoryImpl::<ObjectSizeTraitTest_GarbageCollected_Test>::internal_new_fc4048b362c5eb2e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectSizeTraitTest_GarbageCollected_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectSizeTraitTest::dtor(this as *mut ObjectSizeTraitTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectSizeTraitTest_GarbageCollectedMixin_Test {
    pub base: ObjectSizeTraitTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectSizeTraitTest_GarbageCollectedMixin_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectSizeTraitTest_GarbageCollectedMixin_Test),
    pub delete: unsafe fn(*mut ObjectSizeTraitTest_GarbageCollectedMixin_Test),
    pub SetUp: unsafe fn(*mut ObjectSizeTraitTest_GarbageCollectedMixin_Test),
    pub TearDown: unsafe fn(*mut ObjectSizeTraitTest_GarbageCollectedMixin_Test),
    pub TestBody: unsafe fn(*mut ObjectSizeTraitTest_GarbageCollectedMixin_Test),
    pub Setup:
        unsafe fn(*mut ObjectSizeTraitTest_GarbageCollectedMixin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectSizeTraitTest_GarbageCollectedMixin_Test_VTABLE: rt::Const<(
    rt::VTable<ObjectSizeTraitTest_GarbageCollectedMixin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectSizeTraitTest_GarbageCollectedMixin_Test_vtable {
        destroy: ObjectSizeTraitTest_GarbageCollectedMixin_Test::dtor,
        delete: |p0| unsafe {
            ObjectSizeTraitTest_GarbageCollectedMixin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ObjectSizeTraitTest_GarbageCollectedMixin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ObjectSizeTraitTest_GarbageCollectedMixin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ObjectSizeTraitTest::ctor(this as *mut ObjectSizeTraitTest);
        *(this as *mut *const rt::Table) =
            &raw const ObjectSizeTraitTest_GarbageCollectedMixin_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let obj = cppgc_MakeGarbageCollected_GCedWithMixin_AllocationHandle_ref_336_6e35a(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
        );
        let mixin = &raw mut (*obj).base_Mixin;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_void_ptr_ref::<GCedWithMixin>(
                &raw mut gtest_ar,
                c"static_cast<void*>(&mixin)".as_ptr(),
                c"obj".as_ptr(),
                &(mixin as *mut rt::c_void),
                &raw const obj,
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
                        c"../../test/unittests/heap/cppgc/object-size-trait-unittest.cc".as_ptr(),
                        45,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_usize_usize(
                &raw mut gtest_ar,
                c"subtle::ObjectSizeTrait<Mixin>::GetSize(mixin)".as_ptr(),
                c"sizeof(GCedWithMixin)".as_ptr(),
                &ObjectSizeTrait_Mixin_1::GetSize(mixin),
                &size_of::<GCedWithMixin>(),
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
                        c"../../test/unittests/heap/cppgc/object-size-trait-unittest.cc".as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static ObjectSizeTraitTest_GarbageCollectedMixin_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ObjectSizeTraitTest_GarbageCollectedMixin_Test_test_info_() {
    *ObjectSizeTraitTest_GarbageCollectedMixin_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9da3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ObjectSizeTraitTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GarbageCollectedMixin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/object-size-trait-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    42,
                );
                t_2.live()
            },
            GetTypeId_ObjectSizeTraitTest(),
            SuiteApiResolver::<ObjectSizeTraitTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/object-size-trait-unittest.cc".as_ptr(),
                42,
            ),
            SuiteApiResolver::<ObjectSizeTraitTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/object-size-trait-unittest.cc".as_ptr(),
                42,
            ),
            unique_ptr_9da3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ObjectSizeTraitTest_GarbageCollectedMixin_Test>>(
                    TestFactoryImpl::<ObjectSizeTraitTest_GarbageCollectedMixin_Test>::internal_new_581b8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectSizeTraitTest_GarbageCollectedMixin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectSizeTraitTest::dtor(this as *mut ObjectSizeTraitTest); }
}
