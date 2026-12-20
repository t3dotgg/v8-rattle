// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/prefinalizer-unittest.cc

use crate::include::cppgc::garbage_collected::GarbageCollectedMixin;
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::member::BasicMember_LinkedNode_fd3e;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::prefinalizer::PrefinalizerRegistration;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_83b9_d83b9, make_unique_T_712, unique_ptr_115b, unique_ptr_3747, unique_ptr_3e96, unique_ptr_5b50,
    unique_ptr_769b, unique_ptr_ce35,
};
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::src::base::logging::V8_Fatal;
use crate::test_::unittests::copies::include::cppgc::allocation::{
    MakeGarbageCollected_GCedInherited, MakeGarbageCollected_GCedWithMixins,
    MakeGarbageCollected_LinkedNode_LinkedNode_ptr, MakeGarbageCollected_LinkedNode_mutrtcvoid,
    MakeGarbageCollected_f1a5, cppgc_MakeGarbageCollected_GCedWithMixin_AllocationHandle_ref_336_1323f,
    cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_d36bd,
};
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_1c341, __Cr_source_location___impl_value_eb294,
    __Cr_source_location___impl_value_f2be5,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperLT_u32_usize;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_PrefinalizerTest;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTest {
    pub base: TestWithHeap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTest_vtable {
    pub destroy: unsafe fn(*mut PrefinalizerTest),
    pub delete: unsafe fn(*mut PrefinalizerTest),
    pub SetUp: unsafe fn(*mut PrefinalizerTest),
    pub TearDown: unsafe fn(*mut PrefinalizerTest),
    pub TestBody: unsafe fn(*mut PrefinalizerTest),
    pub Setup: unsafe fn(*mut PrefinalizerTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PrefinalizerTest_VTABLE: rt::Const<(rt::VTable<PrefinalizerTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PrefinalizerTest_vtable {
        destroy: PrefinalizerTest::dtor,
        delete: |p0| unsafe {
            PrefinalizerTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PrefinalizerTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeap::ctor(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const PrefinalizerTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeap::dtor(this as *mut TestWithHeap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub _empty: u8,
}

impl GCed {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PrefinalizerRegistration::ctor(
            this as *mut PrefinalizerRegistration,
            this as *mut rt::c_void,
            Some(Self::InvokePreFinalizer),
        );
    }

    #[inline]
    pub unsafe fn InvokePreFinalizer(liveness_broker: *const LivenessBroker, object: *mut rt::c_void) -> bool {
        let self_ = object as *mut Self;
        if LivenessBroker::cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_593e2(liveness_broker, self_) {
            return false;
        }
        Self::PreFinalizer(self_);
        true
    }

    #[inline]
    pub unsafe fn PreFinalizer(this: *mut Self) {
        *GCed_prefinalizer_callcount.p() = (*GCed_prefinalizer_callcount.p()).wrapping_add(1);
    }
}

pub static GCed_prefinalizer_callcount: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTest_PrefinalizerCalledOnDeadObject_Test {
    pub base: PrefinalizerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTest_PrefinalizerCalledOnDeadObject_Test_vtable {
    pub destroy: unsafe fn(*mut PrefinalizerTest_PrefinalizerCalledOnDeadObject_Test),
    pub delete: unsafe fn(*mut PrefinalizerTest_PrefinalizerCalledOnDeadObject_Test),
    pub SetUp: unsafe fn(*mut PrefinalizerTest_PrefinalizerCalledOnDeadObject_Test),
    pub TearDown: unsafe fn(*mut PrefinalizerTest_PrefinalizerCalledOnDeadObject_Test),
    pub TestBody: unsafe fn(*mut PrefinalizerTest_PrefinalizerCalledOnDeadObject_Test),
    pub Setup:
        unsafe fn(*mut PrefinalizerTest_PrefinalizerCalledOnDeadObject_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PrefinalizerTest_PrefinalizerCalledOnDeadObject_Test_VTABLE: rt::Const<(
    rt::VTable<PrefinalizerTest_PrefinalizerCalledOnDeadObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PrefinalizerTest_PrefinalizerCalledOnDeadObject_Test_vtable {
        destroy: PrefinalizerTest_PrefinalizerCalledOnDeadObject_Test::dtor,
        delete: |p0| unsafe {
            PrefinalizerTest_PrefinalizerCalledOnDeadObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PrefinalizerTest_PrefinalizerCalledOnDeadObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PrefinalizerTest_PrefinalizerCalledOnDeadObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PrefinalizerTest::ctor(this as *mut PrefinalizerTest);
        *(this as *mut *const rt::Table) =
            &raw const PrefinalizerTest_PrefinalizerCalledOnDeadObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        *GCed_prefinalizer_callcount.p() = 0;
        cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_d36bd(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCed::prefinalizer_callcount".as_ptr(),
                &0,
                GCed_prefinalizer_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        39,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        TestWithHeap::PreciseGC(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"GCed::prefinalizer_callcount".as_ptr(),
                &1,
                GCed_prefinalizer_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        41,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        TestWithHeap::PreciseGC(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"GCed::prefinalizer_callcount".as_ptr(),
                &1,
                GCed_prefinalizer_callcount.p(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static PrefinalizerTest_PrefinalizerCalledOnDeadObject_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_PrefinalizerTest_PrefinalizerCalledOnDeadObject_Test_test_info_() {
    *PrefinalizerTest_PrefinalizerCalledOnDeadObject_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_83b9_d83b9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PrefinalizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PrefinalizerCalledOnDeadObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    35,
                );
                t_2.live()
            },
            GetTypeId_PrefinalizerTest(),
            SuiteApiResolver::<PrefinalizerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver::<PrefinalizerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                35,
            ),
            __Cr_unique_ptr_83b9_d83b9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PrefinalizerTest_PrefinalizerCalledOnDeadObject_Test>>(
                    TestFactoryImpl::<PrefinalizerTest_PrefinalizerCalledOnDeadObject_Test>::internal_new_61156(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PrefinalizerTest_PrefinalizerCalledOnDeadObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PrefinalizerTest::dtor(this as *mut PrefinalizerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTest_PrefinalizerNotCalledOnLiveObject_Test {
    pub base: PrefinalizerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTest_PrefinalizerNotCalledOnLiveObject_Test_vtable {
    pub destroy: unsafe fn(*mut PrefinalizerTest_PrefinalizerNotCalledOnLiveObject_Test),
    pub delete: unsafe fn(*mut PrefinalizerTest_PrefinalizerNotCalledOnLiveObject_Test),
    pub SetUp: unsafe fn(*mut PrefinalizerTest_PrefinalizerNotCalledOnLiveObject_Test),
    pub TearDown: unsafe fn(*mut PrefinalizerTest_PrefinalizerNotCalledOnLiveObject_Test),
    pub TestBody: unsafe fn(*mut PrefinalizerTest_PrefinalizerNotCalledOnLiveObject_Test),
    pub Setup: unsafe fn(
        *mut PrefinalizerTest_PrefinalizerNotCalledOnLiveObject_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PrefinalizerTest_PrefinalizerNotCalledOnLiveObject_Test_VTABLE: rt::Const<(
    rt::VTable<PrefinalizerTest_PrefinalizerNotCalledOnLiveObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PrefinalizerTest_PrefinalizerNotCalledOnLiveObject_Test_vtable {
        destroy: PrefinalizerTest_PrefinalizerNotCalledOnLiveObject_Test::dtor,
        delete: |p0| unsafe {
            PrefinalizerTest_PrefinalizerNotCalledOnLiveObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PrefinalizerTest_PrefinalizerNotCalledOnLiveObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PrefinalizerTest_PrefinalizerNotCalledOnLiveObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PrefinalizerTest::ctor(this as *mut PrefinalizerTest);
        *(this as *mut *const rt::Table) =
            &raw const PrefinalizerTest_PrefinalizerNotCalledOnLiveObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        *GCed_prefinalizer_callcount.p() = 0;
        {
            rt::local!(object, BasicPersistent<GCed, StrongPersistentPolicy>);
            BasicPersistent::<GCed, StrongPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_98e51(
                object,
                cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_d36bd(TestWithHeap::GetAllocationHandle(
                    &raw const (*this).base.base,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1c341.p() }),
            );
            let _object = rt::guard(object);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"GCed::prefinalizer_callcount".as_ptr(),
                    &0,
                    GCed_prefinalizer_callcount.p(),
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
                            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                            50,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            TestWithHeap::PreciseGC(&raw mut (*this).base.base);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"GCed::prefinalizer_callcount".as_ptr(),
                    &0,
                    GCed_prefinalizer_callcount.p(),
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
                            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                            52,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        }
        TestWithHeap::PreciseGC(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"GCed::prefinalizer_callcount".as_ptr(),
                &1,
                GCed_prefinalizer_callcount.p(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        55,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static PrefinalizerTest_PrefinalizerNotCalledOnLiveObject_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_PrefinalizerTest_PrefinalizerNotCalledOnLiveObject_Test_test_info_() {
    *PrefinalizerTest_PrefinalizerNotCalledOnLiveObject_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_115b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PrefinalizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PrefinalizerNotCalledOnLiveObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    46,
                );
                t_2.live()
            },
            GetTypeId_PrefinalizerTest(),
            SuiteApiResolver::<PrefinalizerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                46,
            ),
            SuiteApiResolver::<PrefinalizerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                46,
            ),
            unique_ptr_115b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PrefinalizerTest_PrefinalizerNotCalledOnLiveObject_Test>>(
                    TestFactoryImpl::<PrefinalizerTest_PrefinalizerNotCalledOnLiveObject_Test>::internal_new_6d8a4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PrefinalizerTest_PrefinalizerNotCalledOnLiveObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PrefinalizerTest::dtor(this as *mut PrefinalizerTest); }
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
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut GarbageCollectedMixin) = GarbageCollectedMixin::new();
        (*this).base.vptr = &raw const Mixin_VTABLE.0.0.slots as *const rt::Table;
        PrefinalizerRegistration::ctor(
            &raw mut (*this).base as *mut PrefinalizerRegistration,
            this as *mut rt::c_void,
            Some(Self::InvokePreFinalizer),
        );
    }

    #[inline]
    pub unsafe fn InvokePreFinalizer(liveness_broker: *const LivenessBroker, object: *mut rt::c_void) -> bool {
        let self_ = object as *mut Self;
        if LivenessBroker::IsHeapObjectAlive::<Self>(liveness_broker, self_) {
            return false;
        }
        Self::PreFinalizer(self_);
        true
    }

    #[inline]
    pub unsafe fn PreFinalizer(this: *mut Self) {
        *Mixin_prefinalizer_callcount.p() = (*Mixin_prefinalizer_callcount.p()).wrapping_add(1);
    }
}

pub static Mixin_prefinalizer_callcount: rt::Global<usize> = rt::Global::new(0);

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
    pub unsafe fn ctor(this: *mut Self) {
        Mixin::ctor(this as *mut Mixin);
        (*this).base.base.vptr = &raw const GCedWithMixin_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTest_PrefinalizerCalledOnDeadMixinObject_Test {
    pub base: PrefinalizerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTest_PrefinalizerCalledOnDeadMixinObject_Test_vtable {
    pub destroy: unsafe fn(*mut PrefinalizerTest_PrefinalizerCalledOnDeadMixinObject_Test),
    pub delete: unsafe fn(*mut PrefinalizerTest_PrefinalizerCalledOnDeadMixinObject_Test),
    pub SetUp: unsafe fn(*mut PrefinalizerTest_PrefinalizerCalledOnDeadMixinObject_Test),
    pub TearDown: unsafe fn(*mut PrefinalizerTest_PrefinalizerCalledOnDeadMixinObject_Test),
    pub TestBody: unsafe fn(*mut PrefinalizerTest_PrefinalizerCalledOnDeadMixinObject_Test),
    pub Setup: unsafe fn(
        *mut PrefinalizerTest_PrefinalizerCalledOnDeadMixinObject_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PrefinalizerTest_PrefinalizerCalledOnDeadMixinObject_Test_VTABLE: rt::Const<(
    rt::VTable<PrefinalizerTest_PrefinalizerCalledOnDeadMixinObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PrefinalizerTest_PrefinalizerCalledOnDeadMixinObject_Test_vtable {
        destroy: PrefinalizerTest_PrefinalizerCalledOnDeadMixinObject_Test::dtor,
        delete: |p0| unsafe {
            PrefinalizerTest_PrefinalizerCalledOnDeadMixinObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PrefinalizerTest_PrefinalizerCalledOnDeadMixinObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PrefinalizerTest_PrefinalizerCalledOnDeadMixinObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PrefinalizerTest::ctor(this as *mut PrefinalizerTest);
        *(this as *mut *const rt::Table) =
            &raw const PrefinalizerTest_PrefinalizerCalledOnDeadMixinObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        *Mixin_prefinalizer_callcount.p() = 0;
        cppgc_MakeGarbageCollected_GCedWithMixin_AllocationHandle_ref_336_1323f(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"Mixin::prefinalizer_callcount".as_ptr(),
                &0,
                Mixin_prefinalizer_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        78,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        TestWithHeap::PreciseGC(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"Mixin::prefinalizer_callcount".as_ptr(),
                &1,
                Mixin_prefinalizer_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        TestWithHeap::PreciseGC(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"Mixin::prefinalizer_callcount".as_ptr(),
                &1,
                Mixin_prefinalizer_callcount.p(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static PrefinalizerTest_PrefinalizerCalledOnDeadMixinObject_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_PrefinalizerTest_PrefinalizerCalledOnDeadMixinObject_Test_test_info_() {
    *PrefinalizerTest_PrefinalizerCalledOnDeadMixinObject_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_769b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PrefinalizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PrefinalizerCalledOnDeadMixinObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    74,
                );
                t_2.live()
            },
            GetTypeId_PrefinalizerTest(),
            SuiteApiResolver::<PrefinalizerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                74,
            ),
            SuiteApiResolver::<PrefinalizerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                74,
            ),
            unique_ptr_769b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<PrefinalizerTest_PrefinalizerCalledOnDeadMixinObject_Test>,
                >(TestFactoryImpl::<
                    PrefinalizerTest_PrefinalizerCalledOnDeadMixinObject_Test,
                >::internal_new_d698c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PrefinalizerTest_PrefinalizerCalledOnDeadMixinObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PrefinalizerTest::dtor(this as *mut PrefinalizerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTest_PrefinalizerNotCalledOnLiveMixinObject_Test {
    pub base: PrefinalizerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTest_PrefinalizerNotCalledOnLiveMixinObject_Test_vtable {
    pub destroy: unsafe fn(*mut PrefinalizerTest_PrefinalizerNotCalledOnLiveMixinObject_Test),
    pub delete: unsafe fn(*mut PrefinalizerTest_PrefinalizerNotCalledOnLiveMixinObject_Test),
    pub SetUp: unsafe fn(*mut PrefinalizerTest_PrefinalizerNotCalledOnLiveMixinObject_Test),
    pub TearDown: unsafe fn(*mut PrefinalizerTest_PrefinalizerNotCalledOnLiveMixinObject_Test),
    pub TestBody: unsafe fn(*mut PrefinalizerTest_PrefinalizerNotCalledOnLiveMixinObject_Test),
    pub Setup: unsafe fn(
        *mut PrefinalizerTest_PrefinalizerNotCalledOnLiveMixinObject_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PrefinalizerTest_PrefinalizerNotCalledOnLiveMixinObject_Test_VTABLE: rt::Const<(
    rt::VTable<PrefinalizerTest_PrefinalizerNotCalledOnLiveMixinObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PrefinalizerTest_PrefinalizerNotCalledOnLiveMixinObject_Test_vtable {
        destroy: PrefinalizerTest_PrefinalizerNotCalledOnLiveMixinObject_Test::dtor,
        delete: |p0| unsafe {
            PrefinalizerTest_PrefinalizerNotCalledOnLiveMixinObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PrefinalizerTest_PrefinalizerNotCalledOnLiveMixinObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PrefinalizerTest_PrefinalizerNotCalledOnLiveMixinObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PrefinalizerTest::ctor(this as *mut PrefinalizerTest);
        *(this as *mut *const rt::Table) =
            &raw const PrefinalizerTest_PrefinalizerNotCalledOnLiveMixinObject_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        *Mixin_prefinalizer_callcount.p() = 0;
        {
            rt::local!(object, BasicPersistent<GCedWithMixin, StrongPersistentPolicy>);
            BasicPersistent::<GCedWithMixin, StrongPersistentPolicy>::ctor_GCedWithMixin_ptr(
                object,
                cppgc_MakeGarbageCollected_GCedWithMixin_AllocationHandle_ref_336_1323f(
                    TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
                ),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_eb294.p() }),
            );
            let _object = rt::guard(object);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"Mixin::prefinalizer_callcount".as_ptr(),
                    &0,
                    Mixin_prefinalizer_callcount.p(),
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
                            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                            90,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            TestWithHeap::PreciseGC(&raw mut (*this).base.base);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"Mixin::prefinalizer_callcount".as_ptr(),
                    &0,
                    Mixin_prefinalizer_callcount.p(),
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
                            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                            92,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        }
        TestWithHeap::PreciseGC(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"Mixin::prefinalizer_callcount".as_ptr(),
                &1,
                Mixin_prefinalizer_callcount.p(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        95,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static PrefinalizerTest_PrefinalizerNotCalledOnLiveMixinObject_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_PrefinalizerTest_PrefinalizerNotCalledOnLiveMixinObject_Test_test_info_() {
    *PrefinalizerTest_PrefinalizerNotCalledOnLiveMixinObject_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3e96);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PrefinalizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PrefinalizerNotCalledOnLiveMixinObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    85,
                );
                t_2.live()
            },
            GetTypeId_PrefinalizerTest(),
            SuiteApiResolver::<PrefinalizerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                85,
            ),
            SuiteApiResolver::<PrefinalizerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                85,
            ),
            unique_ptr_3e96::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<PrefinalizerTest_PrefinalizerNotCalledOnLiveMixinObject_Test>,
                >(TestFactoryImpl::<
                    PrefinalizerTest_PrefinalizerNotCalledOnLiveMixinObject_Test,
                >::internal_new_c93f2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PrefinalizerTest_PrefinalizerNotCalledOnLiveMixinObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PrefinalizerTest::dtor(this as *mut PrefinalizerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseMixin_vtable {
    pub Trace: unsafe fn(*const BaseMixin, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseMixin {
    pub base: GarbageCollectedMixin,
}

pub static BaseMixin_VTABLE: rt::Const<(rt::VTable<BaseMixin_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BaseMixin_vtable {
        Trace: |p0, p1| unsafe { GarbageCollectedMixin::Trace(p0 as *const GarbageCollectedMixin, p1) },
    },
},));

impl BaseMixin {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut GarbageCollectedMixin) = GarbageCollectedMixin::new();
        (*this).base.vptr = &raw const BaseMixin_VTABLE.0.0.slots as *const rt::Table;
        PrefinalizerRegistration::ctor(
            &raw mut (*this).base as *mut PrefinalizerRegistration,
            this as *mut rt::c_void,
            Some(Self::InvokePreFinalizer),
        );
    }

    #[inline]
    pub unsafe fn InvokePreFinalizer(liveness_broker: *const LivenessBroker, object: *mut rt::c_void) -> bool {
        let self_ = object as *mut Self;
        if LivenessBroker::IsHeapObjectAlive_BaseMixin(liveness_broker, self_) {
            return false;
        }
        Self::PreFinalizer(self_);
        true
    }
}

pub static BaseMixin_prefinalizer_callcount: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InheritingMixin_vtable {
    pub Trace: unsafe fn(*const InheritingMixin, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InheritingMixin {
    pub base: BaseMixin,
    pub pad_8: [u8; 8],
}

pub static InheritingMixin_VTABLE: rt::Const<(rt::VTable<InheritingMixin_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InheritingMixin_vtable {
        Trace: |p0, p1| unsafe { GarbageCollectedMixin::Trace(p0 as *const GarbageCollectedMixin, p1) },
    },
},));

impl InheritingMixin {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BaseMixin::ctor(this as *mut BaseMixin);
        (*this).base.base.vptr = &raw const InheritingMixin_VTABLE.0.0.slots as *const rt::Table;
        PrefinalizerRegistration::ctor(
            (this as *mut u8).add(8) as *mut PrefinalizerRegistration,
            this as *mut rt::c_void,
            Some(Self::InvokePreFinalizer),
        );
    }

    #[inline]
    pub unsafe fn InvokePreFinalizer(liveness_broker: *const LivenessBroker, object: *mut rt::c_void) -> bool {
        let self_ = object as *mut Self;
        if LivenessBroker::IsHeapObjectAlive_InheritingMixin(liveness_broker, self_) {
            return false;
        }
        Self::PreFinalizer(self_);
        true
    }
}

pub static InheritingMixin_prefinalizer_callcount: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixins_vtable {
    pub Trace: unsafe fn(*const GCedWithMixins, *mut Visitor),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixins {
    pub base: InheritingMixin,
}

pub static GCedWithMixins_VTABLE: rt::Const<(rt::VTable<GCedWithMixins_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCedWithMixins_vtable {
        Trace: |p0, p1| unsafe { GarbageCollectedMixin::Trace(p0 as *const GarbageCollectedMixin, p1) },
    },
},));

impl GCedWithMixins {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InheritingMixin::ctor(this as *mut InheritingMixin);
        *(this as *mut *const rt::Table) = &raw const GCedWithMixins_VTABLE.0.0.slots as *const rt::Table;
        PrefinalizerRegistration::ctor(
            (&raw mut (*this).base as *mut u8).add(9) as *mut PrefinalizerRegistration,
            this as *mut rt::c_void,
            Some(Self::InvokePreFinalizer),
        );
    }

    #[inline]
    pub unsafe fn InvokePreFinalizer(liveness_broker: *const LivenessBroker, object: *mut rt::c_void) -> bool {
        let self_ = object as *mut Self;
        if LivenessBroker::IsHeapObjectAlive_GCedWithMixins(liveness_broker, self_) {
            return false;
        }
        Self::PreFinalizer(self_);
        true
    }
}

pub static GCedWithMixins_prefinalizer_callcount: rt::Global<usize> = rt::Global::new(0);

impl BaseMixin {
    pub unsafe fn PreFinalizer(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"GCedWithMixins::prefinalizer_callcount".as_ptr(),
                &1,
                GCedWithMixins_prefinalizer_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"InheritingMixin::prefinalizer_callcount".as_ptr(),
                &1,
                InheritingMixin_prefinalizer_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"BaseMixin::prefinalizer_callcount".as_ptr(),
                &0,
                BaseMixin_prefinalizer_callcount.p(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        *BaseMixin_prefinalizer_callcount.p() = (*BaseMixin_prefinalizer_callcount.p()).wrapping_add(1);
    }
}

impl InheritingMixin {
    pub unsafe fn PreFinalizer(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"GCedWithMixins::prefinalizer_callcount".as_ptr(),
                &1,
                GCedWithMixins_prefinalizer_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        139,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"InheritingMixin::prefinalizer_callcount".as_ptr(),
                &0,
                InheritingMixin_prefinalizer_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        140,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"BaseMixin::prefinalizer_callcount".as_ptr(),
                &0,
                BaseMixin_prefinalizer_callcount.p(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        *InheritingMixin_prefinalizer_callcount.p() = true as usize;
    }
}

impl GCedWithMixins {
    pub unsafe fn PreFinalizer(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCedWithMixins::prefinalizer_callcount".as_ptr(),
                &0,
                GCedWithMixins_prefinalizer_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"InheritingMixin::prefinalizer_callcount".as_ptr(),
                &0,
                InheritingMixin_prefinalizer_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"BaseMixin::prefinalizer_callcount".as_ptr(),
                &0,
                BaseMixin_prefinalizer_callcount.p(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        148,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        *GCedWithMixins_prefinalizer_callcount.p() = true as usize;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTest_PrefinalizerInvocationPreservesOrder_Test {
    pub base: PrefinalizerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTest_PrefinalizerInvocationPreservesOrder_Test_vtable {
    pub destroy: unsafe fn(*mut PrefinalizerTest_PrefinalizerInvocationPreservesOrder_Test),
    pub delete: unsafe fn(*mut PrefinalizerTest_PrefinalizerInvocationPreservesOrder_Test),
    pub SetUp: unsafe fn(*mut PrefinalizerTest_PrefinalizerInvocationPreservesOrder_Test),
    pub TearDown: unsafe fn(*mut PrefinalizerTest_PrefinalizerInvocationPreservesOrder_Test),
    pub TestBody: unsafe fn(*mut PrefinalizerTest_PrefinalizerInvocationPreservesOrder_Test),
    pub Setup: unsafe fn(
        *mut PrefinalizerTest_PrefinalizerInvocationPreservesOrder_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PrefinalizerTest_PrefinalizerInvocationPreservesOrder_Test_VTABLE: rt::Const<(
    rt::VTable<PrefinalizerTest_PrefinalizerInvocationPreservesOrder_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PrefinalizerTest_PrefinalizerInvocationPreservesOrder_Test_vtable {
        destroy: PrefinalizerTest_PrefinalizerInvocationPreservesOrder_Test::dtor,
        delete: |p0| unsafe {
            PrefinalizerTest_PrefinalizerInvocationPreservesOrder_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PrefinalizerTest_PrefinalizerInvocationPreservesOrder_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PrefinalizerTest_PrefinalizerInvocationPreservesOrder_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PrefinalizerTest::ctor(this as *mut PrefinalizerTest);
        *(this as *mut *const rt::Table) =
            &raw const PrefinalizerTest_PrefinalizerInvocationPreservesOrder_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        *BaseMixin_prefinalizer_callcount.p() = 0;
        *InheritingMixin_prefinalizer_callcount.p() = 0;
        *GCedWithMixins_prefinalizer_callcount.p() = 0;
        MakeGarbageCollected_GCedWithMixins(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCedWithMixins::prefinalizer_callcount".as_ptr(),
                &0,
                GCedWithMixins_prefinalizer_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        159,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"InheritingMixin::prefinalizer_callcount".as_ptr(),
                &0,
                InheritingMixin_prefinalizer_callcount.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"BaseMixin::prefinalizer_callcount".as_ptr(),
                &0,
                BaseMixin_prefinalizer_callcount.p(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        TestWithHeap::PreciseGC(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"GCedWithMixins::prefinalizer_callcount".as_ptr(),
                &1,
                GCedWithMixins_prefinalizer_callcount.p(),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        163,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"InheritingMixin::prefinalizer_callcount".as_ptr(),
                &1,
                InheritingMixin_prefinalizer_callcount.p(),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        164,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"BaseMixin::prefinalizer_callcount".as_ptr(),
                &1,
                BaseMixin_prefinalizer_callcount.p(),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        165,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        TestWithHeap::PreciseGC(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"GCedWithMixins::prefinalizer_callcount".as_ptr(),
                &1,
                GCedWithMixins_prefinalizer_callcount.p(),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        167,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"InheritingMixin::prefinalizer_callcount".as_ptr(),
                &1,
                InheritingMixin_prefinalizer_callcount.p(),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"BaseMixin::prefinalizer_callcount".as_ptr(),
                &1,
                BaseMixin_prefinalizer_callcount.p(),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        169,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
    }
}

pub static PrefinalizerTest_PrefinalizerInvocationPreservesOrder_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_PrefinalizerTest_PrefinalizerInvocationPreservesOrder_Test_test_info_() {
    *PrefinalizerTest_PrefinalizerInvocationPreservesOrder_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5b50);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PrefinalizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PrefinalizerInvocationPreservesOrder".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    153,
                );
                t_2.live()
            },
            GetTypeId_PrefinalizerTest(),
            SuiteApiResolver::<PrefinalizerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                153,
            ),
            SuiteApiResolver::<PrefinalizerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                153,
            ),
            unique_ptr_5b50::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<PrefinalizerTest_PrefinalizerInvocationPreservesOrder_Test>,
                >(TestFactoryImpl::<
                    PrefinalizerTest_PrefinalizerInvocationPreservesOrder_Test,
                >::internal_new_e2fb2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PrefinalizerTest_PrefinalizerInvocationPreservesOrder_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PrefinalizerTest::dtor(this as *mut PrefinalizerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkedNode {
    pub next_: BasicMember_LinkedNode_fd3e,
}

impl LinkedNode {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, next: *mut Self) {
        BasicMember_LinkedNode_fd3e::internal_ctor_T_5f805(&raw mut (*this).next_, next);
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_LinkedNode(visitor, &raw const (*this).next_);
    }

    #[inline]
    pub unsafe fn next(this: *const Self) -> *mut Self {
        BasicMember_LinkedNode_fd3e::to_LinkedNode_ptr(&raw const (*this).next_)
    }

    #[inline]
    pub unsafe fn RemoveNext(this: *mut Self) {
        rt::check!(BasicMember_LinkedNode_fd3e::to_bool(&raw const (*this).next_), V8_Fatal, c"next_");
        BasicMember_LinkedNode_fd3e::internal_op_assign_T_585b9(
            &raw mut (*this).next_,
            &raw const (*BasicMember_LinkedNode_fd3e::internal_op_arrow_const_48e79(&raw const (*this).next_)).next_,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutatingPrefinalizer {
    pub parent_node_: BasicMember_LinkedNode_fd3e,
}

impl MutatingPrefinalizer {
    #[inline]
    pub unsafe fn InvokePreFinalizer(liveness_broker: *const LivenessBroker, object: *mut rt::c_void) -> bool {
        let self_ = object as *mut Self;
        if LivenessBroker::IsHeapObjectAlive_MutatingPrefinalizer(liveness_broker, self_) {
            return false;
        }
        Self::PreFinalizer(self_);
        true
    }

    #[inline]
    pub unsafe fn PreFinalizer(this: *mut Self) {
        // Pre-finalizers are generally used to mutate the object graph. The API
        // does not allow distinguishing between live and dead objects. It is
        // generally safe to re-write the dead *or* the live object graph. Adding
        // a dead object to the live graph must not happen.
        //
        // RemoveNext() must not trigger a write barrier. In the case all LinkedNode
        // objects die at the same time, the graph is mutated with a dead object.
        // This is only safe when the dead object is added to a dead subgraph.
        LinkedNode::RemoveNext(BasicMember_LinkedNode_fd3e::internal_op_arrow_const_48e79(
            &raw const (*this).parent_node_,
        ));
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, parent: *mut LinkedNode) {
        PrefinalizerRegistration::ctor(
            &raw mut (*this).parent_node_ as *mut PrefinalizerRegistration,
            this as *mut rt::c_void,
            Some(Self::InvokePreFinalizer),
        );
        BasicMember_LinkedNode_fd3e::internal_ctor_T_5f805(&raw mut (*this).parent_node_, parent);
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_LinkedNode(visitor, &raw const (*this).parent_node_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTest_PrefinalizerCanRewireGraphWithLiveObjects_Test {
    pub base: PrefinalizerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTest_PrefinalizerCanRewireGraphWithLiveObjects_Test_vtable {
    pub destroy: unsafe fn(*mut PrefinalizerTest_PrefinalizerCanRewireGraphWithLiveObjects_Test),
    pub delete: unsafe fn(*mut PrefinalizerTest_PrefinalizerCanRewireGraphWithLiveObjects_Test),
    pub SetUp: unsafe fn(*mut PrefinalizerTest_PrefinalizerCanRewireGraphWithLiveObjects_Test),
    pub TearDown: unsafe fn(*mut PrefinalizerTest_PrefinalizerCanRewireGraphWithLiveObjects_Test),
    pub TestBody: unsafe fn(*mut PrefinalizerTest_PrefinalizerCanRewireGraphWithLiveObjects_Test),
    pub Setup: unsafe fn(
        *mut PrefinalizerTest_PrefinalizerCanRewireGraphWithLiveObjects_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PrefinalizerTest_PrefinalizerCanRewireGraphWithLiveObjects_Test_VTABLE: rt::Const<(
    rt::VTable<PrefinalizerTest_PrefinalizerCanRewireGraphWithLiveObjects_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PrefinalizerTest_PrefinalizerCanRewireGraphWithLiveObjects_Test_vtable {
        destroy: PrefinalizerTest_PrefinalizerCanRewireGraphWithLiveObjects_Test::dtor,
        delete: |p0| unsafe {
            PrefinalizerTest_PrefinalizerCanRewireGraphWithLiveObjects_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PrefinalizerTest_PrefinalizerCanRewireGraphWithLiveObjects_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PrefinalizerTest_PrefinalizerCanRewireGraphWithLiveObjects_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PrefinalizerTest::ctor(this as *mut PrefinalizerTest);
        *(this as *mut *const rt::Table) =
            &raw const PrefinalizerTest_PrefinalizerCanRewireGraphWithLiveObjects_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(root, BasicPersistent<LinkedNode, StrongPersistentPolicy>);
        BasicPersistent::<LinkedNode, StrongPersistentPolicy>::ctor_LinkedNode_ptr(
            root,
            MakeGarbageCollected_LinkedNode_LinkedNode_ptr(
                TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
                &mut MakeGarbageCollected_LinkedNode_LinkedNode_ptr(
                    TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
                    &mut MakeGarbageCollected_LinkedNode_mutrtcvoid(
                        TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
                        &mut std::ptr::null_mut::<rt::c_void>(),
                    ),
                ),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f2be5.p() }),
        );
        let _root = rt::guard(root);
        rt::check!(
            !LinkedNode::next(BasicPersistent::<LinkedNode, StrongPersistentPolicy>::op_arrow(root)).is_null(),
            V8_Fatal,
            c"root->next()"
        );
        MakeGarbageCollected_f1a5(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            &mut BasicPersistent::<LinkedNode, StrongPersistentPolicy>::internal_Get_const_4bcfd(root),
        );
        TestWithHeap::PreciseGC(&raw mut (*this).base.base);
    }
}

pub static PrefinalizerTest_PrefinalizerCanRewireGraphWithLiveObjects_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_PrefinalizerTest_PrefinalizerCanRewireGraphWithLiveObjects_Test_test_info_() {
    *PrefinalizerTest_PrefinalizerCanRewireGraphWithLiveObjects_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3747);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PrefinalizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PrefinalizerCanRewireGraphWithLiveObjects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    218,
                );
                t_2.live()
            },
            GetTypeId_PrefinalizerTest(),
            SuiteApiResolver::<PrefinalizerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                218,
            ),
            SuiteApiResolver::<PrefinalizerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                218,
            ),
            unique_ptr_3747::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<PrefinalizerTest_PrefinalizerCanRewireGraphWithLiveObjects_Test>,
                >(TestFactoryImpl::<
                    PrefinalizerTest_PrefinalizerCanRewireGraphWithLiveObjects_Test,
                >::internal_new_3235f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PrefinalizerTest_PrefinalizerCanRewireGraphWithLiveObjects_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PrefinalizerTest::dtor(this as *mut PrefinalizerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedBase_vtable {
    pub PreFinalize: unsafe fn(*mut GCedBase),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedBase {
    pub vptr: *const rt::Table,
}

pub static GCedBase_VTABLE: rt::Const<(rt::VTable<GCedBase_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCedBase_vtable { PreFinalize: GCedBase::PreFinalize },
},));

impl GCedBase {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).vptr = &raw const GCedBase_VTABLE.0.0.slots as *const rt::Table;
        PrefinalizerRegistration::ctor(
            &raw mut (*this).vptr as *mut PrefinalizerRegistration,
            this as *mut rt::c_void,
            Some(Self::InvokePreFinalizer),
        );
    }

    #[inline]
    pub unsafe fn InvokePreFinalizer(liveness_broker: *const LivenessBroker, object: *mut rt::c_void) -> bool {
        let self_ = object as *mut Self;
        if LivenessBroker::IsHeapObjectAlive_GCedBase(liveness_broker, self_) {
            return false;
        }
        ((**(self_ as *const *const GCedBase_vtable)).PreFinalize)(self_);
        true
    }

    #[inline]
    pub unsafe fn PreFinalize(this: *mut Self) {
        *GCedBase_prefinalizer_count_.p() = (*GCedBase_prefinalizer_count_.p()).wrapping_add(1);
    }
}

pub static GCedBase_prefinalizer_count_: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedInherited_vtable {
    pub PreFinalize: unsafe fn(*mut GCedInherited),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedInherited {
    pub base: GCedBase,
}

pub static GCedInherited_VTABLE: rt::Const<(rt::VTable<GCedInherited_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCedInherited_vtable { PreFinalize: GCedInherited::PreFinalize },
},));

impl GCedInherited {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCedBase::ctor(this as *mut GCedBase);
        (*this).base.vptr = &raw const GCedInherited_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn PreFinalize(this: *mut Self) {
        *GCedInherited_prefinalizer_count_.p() = (*GCedInherited_prefinalizer_count_.p()).wrapping_add(1);
    }
}

pub static GCedInherited_prefinalizer_count_: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTest_VirtualPrefinalizer_Test {
    pub base: PrefinalizerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTest_VirtualPrefinalizer_Test_vtable {
    pub destroy: unsafe fn(*mut PrefinalizerTest_VirtualPrefinalizer_Test),
    pub delete: unsafe fn(*mut PrefinalizerTest_VirtualPrefinalizer_Test),
    pub SetUp: unsafe fn(*mut PrefinalizerTest_VirtualPrefinalizer_Test),
    pub TearDown: unsafe fn(*mut PrefinalizerTest_VirtualPrefinalizer_Test),
    pub TestBody: unsafe fn(*mut PrefinalizerTest_VirtualPrefinalizer_Test),
    pub Setup: unsafe fn(*mut PrefinalizerTest_VirtualPrefinalizer_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PrefinalizerTest_VirtualPrefinalizer_Test_VTABLE: rt::Const<(
    rt::VTable<PrefinalizerTest_VirtualPrefinalizer_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PrefinalizerTest_VirtualPrefinalizer_Test_vtable {
        destroy: PrefinalizerTest_VirtualPrefinalizer_Test::dtor,
        delete: |p0| unsafe {
            PrefinalizerTest_VirtualPrefinalizer_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PrefinalizerTest_VirtualPrefinalizer_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PrefinalizerTest_VirtualPrefinalizer_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PrefinalizerTest::ctor(this as *mut PrefinalizerTest);
        *(this as *mut *const rt::Table) =
            &raw const PrefinalizerTest_VirtualPrefinalizer_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MakeGarbageCollected_GCedInherited(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base));
        *GCedBase_prefinalizer_count_.p() = 0;
        *GCedInherited_prefinalizer_count_.p() = 0;
        TestWithHeap::PreciseGC(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCedBase::prefinalizer_count_".as_ptr(),
                &0,
                GCedBase_prefinalizer_count_.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        372,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCedInherited::prefinalizer_count_".as_ptr(),
                &0,
                GCedInherited_prefinalizer_count_.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        373,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static PrefinalizerTest_VirtualPrefinalizer_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PrefinalizerTest_VirtualPrefinalizer_Test_test_info_() {
    *PrefinalizerTest_VirtualPrefinalizer_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_ce35);
            <basic_string<i8>>::ctor_0(t_1.p(), c"PrefinalizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"VirtualPrefinalizer".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        367,
                    );
                    t_2.live()
                },
                GetTypeId_PrefinalizerTest(),
                SuiteApiResolver::<PrefinalizerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                    c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                    367,
                ),
                SuiteApiResolver::<PrefinalizerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                    c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                    367,
                ),
                unique_ptr_ce35::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<PrefinalizerTest_VirtualPrefinalizer_Test>>(
                        TestFactoryImpl::<PrefinalizerTest_VirtualPrefinalizer_Test>::internal_new_cf02b(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl PrefinalizerTest_VirtualPrefinalizer_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PrefinalizerTest::dtor(this as *mut PrefinalizerTest); }
}
