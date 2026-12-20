// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/finalizer-trait-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_17f5, unique_ptr_191c, unique_ptr_3dfb, unique_ptr_b0b9, unique_ptr_b4ec,
    unique_ptr_e698,
};
use crate::lib::string::basic_string;
use crate::test_::unittests::copies::include::cppgc::internal::finalizer_trait::{
    FinalizerTrait_TypeWithCustomFinalizationMethod_kCallback, FinalizerTrait_TypeWithDestructor_kCallback,
    FinalizerTrait_TypeWithVirtualDestructorBase_kCallback, FinalizerTrait_f0c4_kCallback, FinalizerTrait_kCallback,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperNE_mutrtcvoid_fn;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetTestTypeId, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InvokeCounter {
    pub _empty: u8,
}

impl InvokeCounter {
    #[inline]
    pub unsafe fn Reset() { *InvokeCounter_kCallcount.p() = 0; }

    #[inline]
    pub unsafe fn Invoke() { *InvokeCounter_kCallcount.p() = (*InvokeCounter_kCallcount.p()).wrapping_add(1); }
}

pub static InvokeCounter_kCallcount: rt::Global<usize> = rt::Global::new(0);

// Regular C++ use cases.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeWithDestructor {
    pub _empty: u8,
}

impl TypeWithDestructor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InvokeCounter::Invoke(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeWithVirtualDestructorBase_vtable {
    pub destroy: unsafe fn(*mut TypeWithVirtualDestructorBase),
    pub delete: unsafe fn(*mut TypeWithVirtualDestructorBase),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeWithVirtualDestructorBase {
    pub vptr: *const rt::Table,
}

pub static TypeWithVirtualDestructorBase_VTABLE: rt::Const<(rt::VTable<TypeWithVirtualDestructorBase_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypeWithVirtualDestructorBase_vtable {
            destroy: TypeWithVirtualDestructorBase::dtor,
            delete: |p0| unsafe {
                TypeWithVirtualDestructorBase::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl TypeWithVirtualDestructorBase {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const TypeWithVirtualDestructorBase_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeWithVirtualDestructorChild {
    pub base: TypeWithVirtualDestructorBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeWithVirtualDestructorChild_vtable {
    pub destroy: unsafe fn(*mut TypeWithVirtualDestructorChild),
    pub delete: unsafe fn(*mut TypeWithVirtualDestructorChild),
}

pub static TypeWithVirtualDestructorChild_VTABLE: rt::Const<(rt::VTable<TypeWithVirtualDestructorChild_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypeWithVirtualDestructorChild_vtable {
            destroy: TypeWithVirtualDestructorChild::dtor,
            delete: |p0| unsafe {
                TypeWithVirtualDestructorChild::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl TypeWithVirtualDestructorChild {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TypeWithVirtualDestructorBase::new() };
        this.base.vptr = &raw const TypeWithVirtualDestructorChild_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InvokeCounter::Invoke();
        TypeWithVirtualDestructorBase::dtor(this as *mut TypeWithVirtualDestructorBase);
    }
}

// Manual dispatch to avoid vtables.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeWithCustomFinalizationMethod {
    pub _empty: u8,
}

impl TypeWithCustomFinalizationMethod {
    #[inline]
    pub unsafe fn FinalizeGarbageCollectedObject(this: *mut Self) { InvokeCounter::Invoke(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeWithCustomFinalizationMethodAtBase {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeWithCustomFinalizationMethodAtBaseChild {
    pub _empty: u8,
}

impl TypeWithCustomFinalizationMethodAtBaseChild {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InvokeCounter::Invoke(); }
}

impl TypeWithCustomFinalizationMethodAtBase {
    pub unsafe fn FinalizeGarbageCollectedObject(this: *mut Self) {
        // The test knows that base is only inherited by a single child. In practice
        // users can maintain a map of valid types in already existing storage.
        TypeWithCustomFinalizationMethodAtBaseChild::dtor(this as *mut TypeWithCustomFinalizationMethodAtBaseChild);
    }
}

pub unsafe fn ExpectFinalizerIsInvoked_TypeWithCustomFinalizationMethod(object: *mut TypeWithCustomFinalizationMethod) {
    InvokeCounter::Reset();
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        CmpHelperNE_mutrtcvoid_fn(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"FinalizerTrait<Type>::kCallback".as_ptr(),
            &std::ptr::null_mut::<rt::c_void>(),
            FinalizerTrait_TypeWithCustomFinalizationMethod_kCallback.p(),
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
                    c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                    80,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    rt::known(*FinalizerTrait_TypeWithCustomFinalizationMethod_kCallback.p())(object as *mut rt::c_void);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_u32_usize(
            &raw mut gtest_ar,
            c"1u".as_ptr(),
            c"InvokeCounter::kCallcount".as_ptr(),
            &1,
            InvokeCounter_kCallcount.p(),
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
                    c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                    82,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_6.live(), a_5);
            }
        }
    }
    rt::operator_delete(object as *mut rt::c_void);
}

pub unsafe fn ExpectFinalizerIsInvoked_e61e(object: *mut TypeWithCustomFinalizationMethodAtBase) {
    InvokeCounter::Reset();
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        CmpHelperNE_mutrtcvoid_fn(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"FinalizerTrait<Type>::kCallback".as_ptr(),
            &std::ptr::null_mut::<rt::c_void>(),
            FinalizerTrait_f0c4_kCallback.p(),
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
                    c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                    80,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    rt::known(*FinalizerTrait_f0c4_kCallback.p())(object as *mut rt::c_void);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_u32_usize(
            &raw mut gtest_ar,
            c"1u".as_ptr(),
            c"InvokeCounter::kCallcount".as_ptr(),
            &1,
            InvokeCounter_kCallcount.p(),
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
                    c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                    82,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_6.live(), a_5);
            }
        }
    }
    rt::operator_delete(object as *mut rt::c_void);
}

pub unsafe fn ExpectFinalizerIsInvoked_TypeWithDestructor(object: *mut TypeWithDestructor) {
    InvokeCounter::Reset();
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        CmpHelperNE_mutrtcvoid_fn(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"FinalizerTrait<Type>::kCallback".as_ptr(),
            &std::ptr::null_mut::<rt::c_void>(),
            FinalizerTrait_TypeWithDestructor_kCallback.p(),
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
                    c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                    80,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    rt::known(*FinalizerTrait_TypeWithDestructor_kCallback.p())(object as *mut rt::c_void);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_u32_usize(
            &raw mut gtest_ar,
            c"1u".as_ptr(),
            c"InvokeCounter::kCallcount".as_ptr(),
            &1,
            InvokeCounter_kCallcount.p(),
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
                    c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                    82,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_6.live(), a_5);
            }
        }
    }
    rt::operator_delete(object as *mut rt::c_void);
}

pub unsafe fn ExpectFinalizerIsInvoked_TypeWithVirtualDestructorBase(object: *mut TypeWithVirtualDestructorBase) {
    InvokeCounter::Reset();
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        CmpHelperNE_mutrtcvoid_fn(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"FinalizerTrait<Type>::kCallback".as_ptr(),
            &std::ptr::null_mut::<rt::c_void>(),
            FinalizerTrait_TypeWithVirtualDestructorBase_kCallback.p(),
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
                    c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                    80,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    rt::known(*FinalizerTrait_TypeWithVirtualDestructorBase_kCallback.p())(object as *mut rt::c_void);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_u32_usize(
            &raw mut gtest_ar,
            c"1u".as_ptr(),
            c"InvokeCounter::kCallcount".as_ptr(),
            &1,
            InvokeCounter_kCallcount.p(),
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
                    c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                    82,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_6.live(), a_5);
            }
        }
    }
    rt::operator_delete(object as *mut rt::c_void);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_TypeWithoutDestructorHasNoFinalizer_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_TypeWithoutDestructorHasNoFinalizer_Test_vtable {
    pub destroy: unsafe fn(*mut FinalizerTrait_TypeWithoutDestructorHasNoFinalizer_Test),
    pub delete: unsafe fn(*mut FinalizerTrait_TypeWithoutDestructorHasNoFinalizer_Test),
    pub SetUp: unsafe fn(*mut FinalizerTrait_TypeWithoutDestructorHasNoFinalizer_Test),
    pub TearDown: unsafe fn(*mut FinalizerTrait_TypeWithoutDestructorHasNoFinalizer_Test),
    pub TestBody: unsafe fn(*mut FinalizerTrait_TypeWithoutDestructorHasNoFinalizer_Test),
    pub Setup: unsafe fn(
        *mut FinalizerTrait_TypeWithoutDestructorHasNoFinalizer_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FinalizerTrait_TypeWithoutDestructorHasNoFinalizer_Test_VTABLE: rt::Const<(
    rt::VTable<FinalizerTrait_TypeWithoutDestructorHasNoFinalizer_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FinalizerTrait_TypeWithoutDestructorHasNoFinalizer_Test_vtable {
        destroy: FinalizerTrait_TypeWithoutDestructorHasNoFinalizer_Test::dtor,
        delete: |p0| unsafe {
            FinalizerTrait_TypeWithoutDestructorHasNoFinalizer_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FinalizerTrait_TypeWithoutDestructorHasNoFinalizer_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FinalizerTrait_TypeWithoutDestructorHasNoFinalizer_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const FinalizerTrait_TypeWithoutDestructorHasNoFinalizer_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_fn(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"FinalizerTrait<TypeWithoutDestructor>::kCallback".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                *FinalizerTrait_kCallback.p(),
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
                        c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static FinalizerTrait_TypeWithoutDestructorHasNoFinalizer_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FinalizerTrait_TypeWithoutDestructorHasNoFinalizer_Test_test_info_() {
    *FinalizerTrait_TypeWithoutDestructorHasNoFinalizer_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b0b9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FinalizerTrait".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TypeWithoutDestructorHasNoFinalizer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    88,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                88,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                88,
            ),
            unique_ptr_b0b9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FinalizerTrait_TypeWithoutDestructorHasNoFinalizer_Test>>(
                    TestFactoryImpl::<FinalizerTrait_TypeWithoutDestructorHasNoFinalizer_Test>::internal_new_feb05(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FinalizerTrait_TypeWithoutDestructorHasNoFinalizer_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_TypeWithPrimitiveHasNoFinalizer_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_TypeWithPrimitiveHasNoFinalizer_Test_vtable {
    pub destroy: unsafe fn(*mut FinalizerTrait_TypeWithPrimitiveHasNoFinalizer_Test),
    pub delete: unsafe fn(*mut FinalizerTrait_TypeWithPrimitiveHasNoFinalizer_Test),
    pub SetUp: unsafe fn(*mut FinalizerTrait_TypeWithPrimitiveHasNoFinalizer_Test),
    pub TearDown: unsafe fn(*mut FinalizerTrait_TypeWithPrimitiveHasNoFinalizer_Test),
    pub TestBody: unsafe fn(*mut FinalizerTrait_TypeWithPrimitiveHasNoFinalizer_Test),
    pub Setup:
        unsafe fn(*mut FinalizerTrait_TypeWithPrimitiveHasNoFinalizer_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FinalizerTrait_TypeWithPrimitiveHasNoFinalizer_Test_VTABLE: rt::Const<(
    rt::VTable<FinalizerTrait_TypeWithPrimitiveHasNoFinalizer_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FinalizerTrait_TypeWithPrimitiveHasNoFinalizer_Test_vtable {
        destroy: FinalizerTrait_TypeWithPrimitiveHasNoFinalizer_Test::dtor,
        delete: |p0| unsafe {
            FinalizerTrait_TypeWithPrimitiveHasNoFinalizer_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FinalizerTrait_TypeWithPrimitiveHasNoFinalizer_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FinalizerTrait_TypeWithPrimitiveHasNoFinalizer_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const FinalizerTrait_TypeWithPrimitiveHasNoFinalizer_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_fn(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"FinalizerTrait<TypeWithPrimitive>::kCallback".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                *FinalizerTrait_kCallback.p(),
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
                        c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static FinalizerTrait_TypeWithPrimitiveHasNoFinalizer_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FinalizerTrait_TypeWithPrimitiveHasNoFinalizer_Test_test_info_() {
    *FinalizerTrait_TypeWithPrimitiveHasNoFinalizer_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_17f5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FinalizerTrait".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TypeWithPrimitiveHasNoFinalizer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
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
                c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                94,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                94,
            ),
            unique_ptr_17f5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FinalizerTrait_TypeWithPrimitiveHasNoFinalizer_Test>>(
                    TestFactoryImpl::<FinalizerTrait_TypeWithPrimitiveHasNoFinalizer_Test>::internal_new_24c09(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FinalizerTrait_TypeWithPrimitiveHasNoFinalizer_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_FinalizerForTypeWithDestructor_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_FinalizerForTypeWithDestructor_Test_vtable {
    pub destroy: unsafe fn(*mut FinalizerTrait_FinalizerForTypeWithDestructor_Test),
    pub delete: unsafe fn(*mut FinalizerTrait_FinalizerForTypeWithDestructor_Test),
    pub SetUp: unsafe fn(*mut FinalizerTrait_FinalizerForTypeWithDestructor_Test),
    pub TearDown: unsafe fn(*mut FinalizerTrait_FinalizerForTypeWithDestructor_Test),
    pub TestBody: unsafe fn(*mut FinalizerTrait_FinalizerForTypeWithDestructor_Test),
    pub Setup:
        unsafe fn(*mut FinalizerTrait_FinalizerForTypeWithDestructor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FinalizerTrait_FinalizerForTypeWithDestructor_Test_VTABLE: rt::Const<(
    rt::VTable<FinalizerTrait_FinalizerForTypeWithDestructor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FinalizerTrait_FinalizerForTypeWithDestructor_Test_vtable {
        destroy: FinalizerTrait_FinalizerForTypeWithDestructor_Test::dtor,
        delete: |p0| unsafe {
            FinalizerTrait_FinalizerForTypeWithDestructor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FinalizerTrait_FinalizerForTypeWithDestructor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FinalizerTrait_FinalizerForTypeWithDestructor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const FinalizerTrait_FinalizerForTypeWithDestructor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ExpectFinalizerIsInvoked_TypeWithDestructor(
            rt::operator_new(size_of::<TypeWithDestructor>()) as *mut TypeWithDestructor
        );
    }
}

pub static FinalizerTrait_FinalizerForTypeWithDestructor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FinalizerTrait_FinalizerForTypeWithDestructor_Test_test_info_() {
    *FinalizerTrait_FinalizerForTypeWithDestructor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b4ec);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FinalizerTrait".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FinalizerForTypeWithDestructor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    100,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                100,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                100,
            ),
            unique_ptr_b4ec::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FinalizerTrait_FinalizerForTypeWithDestructor_Test>>(
                    TestFactoryImpl::<FinalizerTrait_FinalizerForTypeWithDestructor_Test>::internal_new_303be(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FinalizerTrait_FinalizerForTypeWithDestructor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_FinalizerForTypeWithVirtualBaseDtor_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_FinalizerForTypeWithVirtualBaseDtor_Test_vtable {
    pub destroy: unsafe fn(*mut FinalizerTrait_FinalizerForTypeWithVirtualBaseDtor_Test),
    pub delete: unsafe fn(*mut FinalizerTrait_FinalizerForTypeWithVirtualBaseDtor_Test),
    pub SetUp: unsafe fn(*mut FinalizerTrait_FinalizerForTypeWithVirtualBaseDtor_Test),
    pub TearDown: unsafe fn(*mut FinalizerTrait_FinalizerForTypeWithVirtualBaseDtor_Test),
    pub TestBody: unsafe fn(*mut FinalizerTrait_FinalizerForTypeWithVirtualBaseDtor_Test),
    pub Setup: unsafe fn(
        *mut FinalizerTrait_FinalizerForTypeWithVirtualBaseDtor_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FinalizerTrait_FinalizerForTypeWithVirtualBaseDtor_Test_VTABLE: rt::Const<(
    rt::VTable<FinalizerTrait_FinalizerForTypeWithVirtualBaseDtor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FinalizerTrait_FinalizerForTypeWithVirtualBaseDtor_Test_vtable {
        destroy: FinalizerTrait_FinalizerForTypeWithVirtualBaseDtor_Test::dtor,
        delete: |p0| unsafe {
            FinalizerTrait_FinalizerForTypeWithVirtualBaseDtor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FinalizerTrait_FinalizerForTypeWithVirtualBaseDtor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FinalizerTrait_FinalizerForTypeWithVirtualBaseDtor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const FinalizerTrait_FinalizerForTypeWithVirtualBaseDtor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let base = rt::new_at(
            rt::operator_new(size_of::<TypeWithVirtualDestructorChild>()) as *mut TypeWithVirtualDestructorChild,
            TypeWithVirtualDestructorChild::new(),
        ) as *mut TypeWithVirtualDestructorBase;
        ExpectFinalizerIsInvoked_TypeWithVirtualDestructorBase(base);
    }
}

pub static FinalizerTrait_FinalizerForTypeWithVirtualBaseDtor_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FinalizerTrait_FinalizerForTypeWithVirtualBaseDtor_Test_test_info_() {
    *FinalizerTrait_FinalizerForTypeWithVirtualBaseDtor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3dfb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FinalizerTrait".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FinalizerForTypeWithVirtualBaseDtor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    104,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                104,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                104,
            ),
            unique_ptr_3dfb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FinalizerTrait_FinalizerForTypeWithVirtualBaseDtor_Test>>(
                    TestFactoryImpl::<FinalizerTrait_FinalizerForTypeWithVirtualBaseDtor_Test>::internal_new_d5bda(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FinalizerTrait_FinalizerForTypeWithVirtualBaseDtor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_FinalizerForCustomFinalizationMethod_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_FinalizerForCustomFinalizationMethod_Test_vtable {
    pub destroy: unsafe fn(*mut FinalizerTrait_FinalizerForCustomFinalizationMethod_Test),
    pub delete: unsafe fn(*mut FinalizerTrait_FinalizerForCustomFinalizationMethod_Test),
    pub SetUp: unsafe fn(*mut FinalizerTrait_FinalizerForCustomFinalizationMethod_Test),
    pub TearDown: unsafe fn(*mut FinalizerTrait_FinalizerForCustomFinalizationMethod_Test),
    pub TestBody: unsafe fn(*mut FinalizerTrait_FinalizerForCustomFinalizationMethod_Test),
    pub Setup: unsafe fn(
        *mut FinalizerTrait_FinalizerForCustomFinalizationMethod_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FinalizerTrait_FinalizerForCustomFinalizationMethod_Test_VTABLE: rt::Const<(
    rt::VTable<FinalizerTrait_FinalizerForCustomFinalizationMethod_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FinalizerTrait_FinalizerForCustomFinalizationMethod_Test_vtable {
        destroy: FinalizerTrait_FinalizerForCustomFinalizationMethod_Test::dtor,
        delete: |p0| unsafe {
            FinalizerTrait_FinalizerForCustomFinalizationMethod_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FinalizerTrait_FinalizerForCustomFinalizationMethod_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FinalizerTrait_FinalizerForCustomFinalizationMethod_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const FinalizerTrait_FinalizerForCustomFinalizationMethod_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ExpectFinalizerIsInvoked_TypeWithCustomFinalizationMethod(rt::operator_new(size_of::<
            TypeWithCustomFinalizationMethod,
        >())
            as *mut TypeWithCustomFinalizationMethod);
    }
}

pub static FinalizerTrait_FinalizerForCustomFinalizationMethod_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FinalizerTrait_FinalizerForCustomFinalizationMethod_Test_test_info_() {
    *FinalizerTrait_FinalizerForCustomFinalizationMethod_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e698);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FinalizerTrait".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FinalizerForCustomFinalizationMethod".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    109,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                109,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                109,
            ),
            unique_ptr_e698::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FinalizerTrait_FinalizerForCustomFinalizationMethod_Test>>(
                    TestFactoryImpl::<FinalizerTrait_FinalizerForCustomFinalizationMethod_Test>::internal_new_54b0f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FinalizerTrait_FinalizerForCustomFinalizationMethod_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_FinalizerForCustomFinalizationMethodInBase_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_FinalizerForCustomFinalizationMethodInBase_Test_vtable {
    pub destroy: unsafe fn(*mut FinalizerTrait_FinalizerForCustomFinalizationMethodInBase_Test),
    pub delete: unsafe fn(*mut FinalizerTrait_FinalizerForCustomFinalizationMethodInBase_Test),
    pub SetUp: unsafe fn(*mut FinalizerTrait_FinalizerForCustomFinalizationMethodInBase_Test),
    pub TearDown: unsafe fn(*mut FinalizerTrait_FinalizerForCustomFinalizationMethodInBase_Test),
    pub TestBody: unsafe fn(*mut FinalizerTrait_FinalizerForCustomFinalizationMethodInBase_Test),
    pub Setup: unsafe fn(
        *mut FinalizerTrait_FinalizerForCustomFinalizationMethodInBase_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FinalizerTrait_FinalizerForCustomFinalizationMethodInBase_Test_VTABLE: rt::Const<(
    rt::VTable<FinalizerTrait_FinalizerForCustomFinalizationMethodInBase_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FinalizerTrait_FinalizerForCustomFinalizationMethodInBase_Test_vtable {
        destroy: FinalizerTrait_FinalizerForCustomFinalizationMethodInBase_Test::dtor,
        delete: |p0| unsafe {
            FinalizerTrait_FinalizerForCustomFinalizationMethodInBase_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FinalizerTrait_FinalizerForCustomFinalizationMethodInBase_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FinalizerTrait_FinalizerForCustomFinalizationMethodInBase_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const FinalizerTrait_FinalizerForCustomFinalizationMethodInBase_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let base = rt::operator_new(size_of::<TypeWithCustomFinalizationMethodAtBaseChild>())
            as *mut TypeWithCustomFinalizationMethodAtBase;
        ExpectFinalizerIsInvoked_e61e(base);
    }
}

pub static FinalizerTrait_FinalizerForCustomFinalizationMethodInBase_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FinalizerTrait_FinalizerForCustomFinalizationMethodInBase_Test_test_info_() {
    *FinalizerTrait_FinalizerForCustomFinalizationMethodInBase_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_191c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FinalizerTrait".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FinalizerForCustomFinalizationMethodInBase".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    113,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                113,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/finalizer-trait-unittest.cc".as_ptr(),
                113,
            ),
            unique_ptr_191c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FinalizerTrait_FinalizerForCustomFinalizationMethodInBase_Test>,
                >(TestFactoryImpl::<
                    FinalizerTrait_FinalizerForCustomFinalizationMethodInBase_Test,
                >::internal_new_c011a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FinalizerTrait_FinalizerForCustomFinalizationMethodInBase_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
