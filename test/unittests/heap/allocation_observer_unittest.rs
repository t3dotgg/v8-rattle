// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/allocation-observer-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_d94b_6d94b, make_unique_T_712, unique_ptr_25a8, unique_ptr_94b0, unique_ptr_c8c2,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::{CmpEQImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::copies::base::logging::CmpEQImpl_usize_i32;
use crate::src::heap::allocation_observer::{AllocationCounter, AllocationObserver};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetTestTypeId, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnusedObserver {
    pub base: AllocationObserver,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnusedObserver_vtable {
    pub destroy: unsafe fn(*mut UnusedObserver),
    pub delete: unsafe fn(*mut UnusedObserver),
    pub Step: unsafe fn(*mut UnusedObserver, i32, usize, usize),
    pub GetNextStepSize: unsafe fn(*mut UnusedObserver) -> isize,
}

pub static UnusedObserver_VTABLE: rt::Const<(rt::VTable<UnusedObserver_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnusedObserver_vtable {
        destroy: UnusedObserver::dtor,
        delete: |p0| unsafe {
            UnusedObserver::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Step: UnusedObserver::Step,
        GetNextStepSize: |p0| unsafe { AllocationObserver::GetNextStepSize(p0 as *mut AllocationObserver) },
    },
},));

impl UnusedObserver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AllocationObserver::dtor(this as *mut AllocationObserver); }

    #[inline]
    pub unsafe fn new(step_size: usize) -> Self {
        let mut this = Self { base: AllocationObserver::new(step_size as isize) };
        this.base.vptr = &raw const UnusedObserver_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Step(this: *mut Self, bytes_allocated: i32, soon_object: usize, size: usize) {
        V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"false".as_ptr()))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationObserverTest_AddAndRemoveUnusedObservers_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationObserverTest_AddAndRemoveUnusedObservers_Test_vtable {
    pub destroy: unsafe fn(*mut AllocationObserverTest_AddAndRemoveUnusedObservers_Test),
    pub delete: unsafe fn(*mut AllocationObserverTest_AddAndRemoveUnusedObservers_Test),
    pub SetUp: unsafe fn(*mut AllocationObserverTest_AddAndRemoveUnusedObservers_Test),
    pub TearDown: unsafe fn(*mut AllocationObserverTest_AddAndRemoveUnusedObservers_Test),
    pub TestBody: unsafe fn(*mut AllocationObserverTest_AddAndRemoveUnusedObservers_Test),
    pub Setup: unsafe fn(
        *mut AllocationObserverTest_AddAndRemoveUnusedObservers_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AllocationObserverTest_AddAndRemoveUnusedObservers_Test_VTABLE: rt::Const<(
    rt::VTable<AllocationObserverTest_AddAndRemoveUnusedObservers_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AllocationObserverTest_AddAndRemoveUnusedObservers_Test_vtable {
        destroy: AllocationObserverTest_AddAndRemoveUnusedObservers_Test::dtor,
        delete: |p0| unsafe {
            AllocationObserverTest_AddAndRemoveUnusedObservers_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AllocationObserverTest_AddAndRemoveUnusedObservers_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AllocationObserverTest_AddAndRemoveUnusedObservers_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const AllocationObserverTest_AddAndRemoveUnusedObservers_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut counter = AllocationCounter::new();
        let _counter = rt::guard(&raw mut counter);
        let _cmp = CmpEQImpl_usize_usize(usize::MAX, AllocationCounter::NextBytes(&raw const counter));
        rt::check!(_cmp, V8_Fatal, c"(18446744073709551615UL) == counter.NextBytes()");
        let mut observer100 = UnusedObserver::new(100);
        let mut observer200 = UnusedObserver::new(200);
        AllocationCounter::AddAllocationObserver(&raw mut counter, &raw mut observer200 as *mut AllocationObserver);
        let _cmp = CmpEQImpl_usize_i32(AllocationCounter::NextBytes(&raw const counter), 200);
        rt::check!(_cmp, V8_Fatal, c"counter.NextBytes() == 200");
        AllocationCounter::AddAllocationObserver(&raw mut counter, &raw mut observer100 as *mut AllocationObserver);
        let _cmp = CmpEQImpl_usize_i32(AllocationCounter::NextBytes(&raw const counter), 100);
        rt::check!(_cmp, V8_Fatal, c"counter.NextBytes() == 100");
        AllocationCounter::AdvanceAllocationObservers(&raw mut counter, 90);
        let _cmp = CmpEQImpl_usize_i32(AllocationCounter::NextBytes(&raw const counter), 10);
        rt::check!(_cmp, V8_Fatal, c"counter.NextBytes() == 10");
        AllocationCounter::RemoveAllocationObserver(&raw mut counter, &raw mut observer100 as *mut AllocationObserver);
        let _cmp = CmpEQImpl_usize_i32(AllocationCounter::NextBytes(&raw const counter), 110);
        rt::check!(_cmp, V8_Fatal, c"counter.NextBytes() == 110");
        AllocationCounter::RemoveAllocationObserver(&raw mut counter, &raw mut observer200 as *mut AllocationObserver);
        let _cmp = CmpEQImpl_usize_usize(usize::MAX, AllocationCounter::NextBytes(&raw const counter));
        rt::check!(_cmp, V8_Fatal, c"(18446744073709551615UL) == counter.NextBytes()");
    }
}

pub static AllocationObserverTest_AddAndRemoveUnusedObservers_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_AllocationObserverTest_AddAndRemoveUnusedObservers_Test_test_info_() {
    *AllocationObserverTest_AddAndRemoveUnusedObservers_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_25a8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AllocationObserverTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AddAndRemoveUnusedObservers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/allocation-observer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    24,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/allocation-observer-unittest.cc".as_ptr(),
                24,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/allocation-observer-unittest.cc".as_ptr(),
                24,
            ),
            unique_ptr_25a8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AllocationObserverTest_AddAndRemoveUnusedObservers_Test>>(TestFactoryImpl::<AllocationObserverTest_AddAndRemoveUnusedObservers_Test>::internal_new_cedd92481e50d741());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AllocationObserverTest_AddAndRemoveUnusedObservers_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VerifyStepObserver {
    pub base: AllocationObserver,
    pub do_not_invoke_: bool,
    pub invocations_: i32,
    pub expected_bytes_allocated_: i32,
    pub expected_size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VerifyStepObserver_vtable {
    pub destroy: unsafe fn(*mut VerifyStepObserver),
    pub delete: unsafe fn(*mut VerifyStepObserver),
    pub Step: unsafe fn(*mut VerifyStepObserver, i32, usize, usize),
    pub GetNextStepSize: unsafe fn(*mut VerifyStepObserver) -> isize,
}

pub static VerifyStepObserver_VTABLE: rt::Const<(rt::VTable<VerifyStepObserver_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VerifyStepObserver_vtable {
            destroy: VerifyStepObserver::dtor,
            delete: |p0| unsafe {
                VerifyStepObserver::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Step: VerifyStepObserver::Step,
            GetNextStepSize: |p0| unsafe { AllocationObserver::GetNextStepSize(p0 as *mut AllocationObserver) },
        },
    },));

impl VerifyStepObserver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AllocationObserver::dtor(this as *mut AllocationObserver); }

    #[inline]
    pub unsafe fn new(step_size: usize) -> Self {
        let mut this = Self {
            base: AllocationObserver::new(step_size as isize),
            do_not_invoke_: false,
            invocations_: 0,
            expected_bytes_allocated_: 0,
            expected_size_: 0,
        };
        this.base.vptr = &raw const VerifyStepObserver_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Step(this: *mut Self, bytes_allocated: i32, soon_object: usize, size: usize) {
        rt::check!(!(*this).do_not_invoke_, V8_Fatal, c"!do_not_invoke_");
        (*this).invocations_ = (*this).invocations_.wrapping_add(1);
        let _cmp = base_CmpEQImpl_T_T_424_52daf((*this).expected_bytes_allocated_, bytes_allocated);
        rt::check!(_cmp, V8_Fatal, c"expected_bytes_allocated_ == bytes_allocated");
        let _cmp = CmpEQImpl_usize_usize((*this).expected_size_, size);
        rt::check!(_cmp, V8_Fatal, c"expected_size_ == size");
    }

    #[inline]
    pub unsafe fn ExpectNoInvocation(this: *mut Self) { (*this).do_not_invoke_ = true; }

    #[inline]
    pub unsafe fn Expect(this: *mut Self, expected_bytes_allocated: i32, expected_size: usize) {
        (*this).do_not_invoke_ = false;
        (*this).expected_bytes_allocated_ = expected_bytes_allocated;
        (*this).expected_size_ = expected_size;
    }

    #[inline]
    pub unsafe fn Invocations(this: *mut Self) -> i32 { (*this).invocations_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationObserverTest_Step_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationObserverTest_Step_Test_vtable {
    pub destroy: unsafe fn(*mut AllocationObserverTest_Step_Test),
    pub delete: unsafe fn(*mut AllocationObserverTest_Step_Test),
    pub SetUp: unsafe fn(*mut AllocationObserverTest_Step_Test),
    pub TearDown: unsafe fn(*mut AllocationObserverTest_Step_Test),
    pub TestBody: unsafe fn(*mut AllocationObserverTest_Step_Test),
    pub Setup: unsafe fn(*mut AllocationObserverTest_Step_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AllocationObserverTest_Step_Test_VTABLE: rt::Const<(rt::VTable<AllocationObserverTest_Step_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AllocationObserverTest_Step_Test_vtable {
            destroy: AllocationObserverTest_Step_Test::dtor,
            delete: |p0| unsafe {
                AllocationObserverTest_Step_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: AllocationObserverTest_Step_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl AllocationObserverTest_Step_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const AllocationObserverTest_Step_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut counter = AllocationCounter::new();
        let _counter = rt::guard(&raw mut counter);
        let _cmp = CmpEQImpl_usize_usize(usize::MAX, AllocationCounter::NextBytes(&raw const counter));
        rt::check!(_cmp, V8_Fatal, c"(18446744073709551615UL) == counter.NextBytes()");
        let kSomeObjectAddress: usize = 8;
        let mut observer100 = VerifyStepObserver::new(100);
        let mut observer200 = VerifyStepObserver::new(200);
        AllocationCounter::AddAllocationObserver(&raw mut counter, &raw mut observer100 as *mut AllocationObserver);
        AllocationCounter::AddAllocationObserver(&raw mut counter, &raw mut observer200 as *mut AllocationObserver);
        VerifyStepObserver::Expect(&raw mut observer100, 90, 8);
        VerifyStepObserver::ExpectNoInvocation(&raw mut observer200);
        AllocationCounter::AdvanceAllocationObservers(&raw mut counter, 90);
        AllocationCounter::InvokeAllocationObservers(&raw mut counter, kSomeObjectAddress, 8, 10);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(VerifyStepObserver::Invocations(&raw mut observer100), 1);
        rt::check!(_cmp, V8_Fatal, c"observer100.Invocations() == 1");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(VerifyStepObserver::Invocations(&raw mut observer200), 0);
        rt::check!(_cmp, V8_Fatal, c"observer200.Invocations() == 0");
        // aligned_object_size
        // smallest step size
        let _cmp = CmpEQImpl_usize_i32(AllocationCounter::NextBytes(&raw const counter), 10 + 100);
        rt::check!(_cmp, V8_Fatal, c"counter.NextBytes() == 10 + 100");
        VerifyStepObserver::Expect(&raw mut observer100, 90, 16);
        VerifyStepObserver::Expect(&raw mut observer200, 180, 16);
        AllocationCounter::AdvanceAllocationObservers(&raw mut counter, 90);
        AllocationCounter::InvokeAllocationObservers(&raw mut counter, kSomeObjectAddress, 16, 20);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(VerifyStepObserver::Invocations(&raw mut observer100), 2);
        rt::check!(_cmp, V8_Fatal, c"observer100.Invocations() == 2");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(VerifyStepObserver::Invocations(&raw mut observer200), 1);
        rt::check!(_cmp, V8_Fatal, c"observer200.Invocations() == 1");
        // aligned_object_size
        // smallest step size
        let _cmp = CmpEQImpl_usize_i32(AllocationCounter::NextBytes(&raw const counter), 20 + 100);
        rt::check!(_cmp, V8_Fatal, c"counter.NextBytes() == 20 + 100");
    }
}

pub static AllocationObserverTest_Step_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AllocationObserverTest_Step_Test_test_info_() {
    *AllocationObserverTest_Step_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c8c2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AllocationObserverTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Step".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/allocation-observer-unittest.cc".as_ptr(),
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
                c"../../test/unittests/heap/allocation-observer-unittest.cc".as_ptr(),
                78,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/allocation-observer-unittest.cc".as_ptr(),
                78,
            ),
            unique_ptr_c8c2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AllocationObserverTest_Step_Test>>(TestFactoryImpl::<
                    AllocationObserverTest_Step_Test,
                >::internal_new_64875(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AllocationObserverTest_Step_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecursiveAddObserver {
    pub base: AllocationObserver,
    pub counter_: *mut AllocationCounter,
    pub observer_: *mut AllocationObserver,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecursiveAddObserver_vtable {
    pub destroy: unsafe fn(*mut RecursiveAddObserver),
    pub delete: unsafe fn(*mut RecursiveAddObserver),
    pub Step: unsafe fn(*mut RecursiveAddObserver, i32, usize, usize),
    pub GetNextStepSize: unsafe fn(*mut RecursiveAddObserver) -> isize,
}

pub static RecursiveAddObserver_VTABLE: rt::Const<(rt::VTable<RecursiveAddObserver_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RecursiveAddObserver_vtable {
            destroy: RecursiveAddObserver::dtor,
            delete: |p0| unsafe {
                RecursiveAddObserver::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Step: RecursiveAddObserver::Step,
            GetNextStepSize: |p0| unsafe { AllocationObserver::GetNextStepSize(p0 as *mut AllocationObserver) },
        },
    },));

impl RecursiveAddObserver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AllocationObserver::dtor(this as *mut AllocationObserver); }

    #[inline]
    pub unsafe fn new(step_size: usize, counter: *mut AllocationCounter, observer: *mut AllocationObserver) -> Self {
        let mut this =
            Self { base: AllocationObserver::new(step_size as isize), counter_: counter, observer_: observer };
        this.base.vptr = &raw const RecursiveAddObserver_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Step(this: *mut Self, bytes_allocated: i32, soon_object: usize, size: usize) {
        AllocationCounter::AddAllocationObserver((*this).counter_, (*this).observer_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationObserverTest_RecursiveAdd_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationObserverTest_RecursiveAdd_Test_vtable {
    pub destroy: unsafe fn(*mut AllocationObserverTest_RecursiveAdd_Test),
    pub delete: unsafe fn(*mut AllocationObserverTest_RecursiveAdd_Test),
    pub SetUp: unsafe fn(*mut AllocationObserverTest_RecursiveAdd_Test),
    pub TearDown: unsafe fn(*mut AllocationObserverTest_RecursiveAdd_Test),
    pub TestBody: unsafe fn(*mut AllocationObserverTest_RecursiveAdd_Test),
    pub Setup: unsafe fn(*mut AllocationObserverTest_RecursiveAdd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AllocationObserverTest_RecursiveAdd_Test_VTABLE: rt::Const<(
    rt::VTable<AllocationObserverTest_RecursiveAdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AllocationObserverTest_RecursiveAdd_Test_vtable {
        destroy: AllocationObserverTest_RecursiveAdd_Test::dtor,
        delete: |p0| unsafe {
            AllocationObserverTest_RecursiveAdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AllocationObserverTest_RecursiveAdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AllocationObserverTest_RecursiveAdd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const AllocationObserverTest_RecursiveAdd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut counter = AllocationCounter::new();
        let _counter = rt::guard(&raw mut counter);
        let kSomeObjectAddress: usize = 8;
        let mut observer50 = UnusedObserver::new(50);
        let mut observer100 =
            RecursiveAddObserver::new(100, &raw mut counter, &raw mut observer50 as *mut AllocationObserver);
        AllocationCounter::AddAllocationObserver(&raw mut counter, &raw mut observer100 as *mut AllocationObserver);
        let _cmp = CmpEQImpl_usize_i32(AllocationCounter::NextBytes(&raw const counter), 100);
        rt::check!(_cmp, V8_Fatal, c"counter.NextBytes() == 100");
        AllocationCounter::AdvanceAllocationObservers(&raw mut counter, 90);
        AllocationCounter::InvokeAllocationObservers(&raw mut counter, kSomeObjectAddress, 10, 10);
        // aligned_object_size
        // smallest step size
        let _cmp = CmpEQImpl_usize_i32(AllocationCounter::NextBytes(&raw const counter), 10 + 50);
        rt::check!(_cmp, V8_Fatal, c"counter.NextBytes() == 10 + 50");
    }
}

pub static AllocationObserverTest_RecursiveAdd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AllocationObserverTest_RecursiveAdd_Test_test_info_() {
    *AllocationObserverTest_RecursiveAdd_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_d94b_6d94b);
            <basic_string<i8>>::ctor_0(t_1.p(), c"AllocationObserverTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RecursiveAdd".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/allocation-observer-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        127,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/heap/allocation-observer-unittest.cc".as_ptr(),
                    127,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/heap/allocation-observer-unittest.cc".as_ptr(),
                    127,
                ),
                __Cr_unique_ptr_d94b_6d94b::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<AllocationObserverTest_RecursiveAdd_Test>>(
                        TestFactoryImpl::<AllocationObserverTest_RecursiveAdd_Test>::internal_new_37e37(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl AllocationObserverTest_RecursiveAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecursiveRemoveObserver {
    pub base: AllocationObserver,
    pub counter_: *mut AllocationCounter,
    pub observer_: *mut AllocationObserver,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecursiveRemoveObserver_vtable {
    pub destroy: unsafe fn(*mut RecursiveRemoveObserver),
    pub delete: unsafe fn(*mut RecursiveRemoveObserver),
    pub Step: unsafe fn(*mut RecursiveRemoveObserver, i32, usize, usize),
    pub GetNextStepSize: unsafe fn(*mut RecursiveRemoveObserver) -> isize,
}

pub static RecursiveRemoveObserver_VTABLE: rt::Const<(rt::VTable<RecursiveRemoveObserver_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RecursiveRemoveObserver_vtable {
            destroy: RecursiveRemoveObserver::dtor,
            delete: |p0| unsafe {
                RecursiveRemoveObserver::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Step: RecursiveRemoveObserver::Step,
            GetNextStepSize: |p0| unsafe { AllocationObserver::GetNextStepSize(p0 as *mut AllocationObserver) },
        },
    },));

impl RecursiveRemoveObserver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AllocationObserver::dtor(this as *mut AllocationObserver); }

    #[inline]
    pub unsafe fn new(step_size: usize, counter: *mut AllocationCounter, observer: *mut AllocationObserver) -> Self {
        let mut this =
            Self { base: AllocationObserver::new(step_size as isize), counter_: counter, observer_: observer };
        this.base.vptr = &raw const RecursiveRemoveObserver_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Step(this: *mut Self, bytes_allocated: i32, soon_object: usize, size: usize) {
        AllocationCounter::RemoveAllocationObserver((*this).counter_, (*this).observer_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationObserverTest_RecursiveRemove_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationObserverTest_RecursiveRemove_Test_vtable {
    pub destroy: unsafe fn(*mut AllocationObserverTest_RecursiveRemove_Test),
    pub delete: unsafe fn(*mut AllocationObserverTest_RecursiveRemove_Test),
    pub SetUp: unsafe fn(*mut AllocationObserverTest_RecursiveRemove_Test),
    pub TearDown: unsafe fn(*mut AllocationObserverTest_RecursiveRemove_Test),
    pub TestBody: unsafe fn(*mut AllocationObserverTest_RecursiveRemove_Test),
    pub Setup: unsafe fn(*mut AllocationObserverTest_RecursiveRemove_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AllocationObserverTest_RecursiveRemove_Test_VTABLE: rt::Const<(
    rt::VTable<AllocationObserverTest_RecursiveRemove_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AllocationObserverTest_RecursiveRemove_Test_vtable {
        destroy: AllocationObserverTest_RecursiveRemove_Test::dtor,
        delete: |p0| unsafe {
            AllocationObserverTest_RecursiveRemove_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AllocationObserverTest_RecursiveRemove_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AllocationObserverTest_RecursiveRemove_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const AllocationObserverTest_RecursiveRemove_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut counter = AllocationCounter::new();
        let _counter = rt::guard(&raw mut counter);
        let kSomeObjectAddress: usize = 8;
        let mut observer75 = UnusedObserver::new(75);
        let mut observer50 =
            RecursiveRemoveObserver::new(50, &raw mut counter, &raw mut observer75 as *mut AllocationObserver);
        AllocationCounter::AddAllocationObserver(&raw mut counter, &raw mut observer50 as *mut AllocationObserver);
        AllocationCounter::AddAllocationObserver(&raw mut counter, &raw mut observer75 as *mut AllocationObserver);
        let _cmp = CmpEQImpl_usize_i32(AllocationCounter::NextBytes(&raw const counter), 50);
        rt::check!(_cmp, V8_Fatal, c"counter.NextBytes() == 50");
        AllocationCounter::AdvanceAllocationObservers(&raw mut counter, 40);
        AllocationCounter::InvokeAllocationObservers(&raw mut counter, kSomeObjectAddress, 10, 10);
        // aligned_object_size
        // smallest step size
        let _cmp = CmpEQImpl_usize_i32(AllocationCounter::NextBytes(&raw const counter), 10 + 50);
        rt::check!(_cmp, V8_Fatal, c"counter.NextBytes() == 10 + 50");
    }
}

pub static AllocationObserverTest_RecursiveRemove_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AllocationObserverTest_RecursiveRemove_Test_test_info_() {
    *AllocationObserverTest_RecursiveRemove_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_94b0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AllocationObserverTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RecursiveRemove".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/allocation-observer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    161,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/allocation-observer-unittest.cc".as_ptr(),
                161,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/allocation-observer-unittest.cc".as_ptr(),
                161,
            ),
            unique_ptr_94b0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AllocationObserverTest_RecursiveRemove_Test>>(
                    TestFactoryImpl::<AllocationObserverTest_RecursiveRemove_Test>::internal_new_cfc8b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AllocationObserverTest_RecursiveRemove_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
