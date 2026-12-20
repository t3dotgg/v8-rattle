// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/atomic-utils-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_0fdb, unique_ptr_66e8, unique_ptr_8839, unique_ptr_abd0, unique_ptr_c4f8,
    unique_ptr_c6db, unique_ptr_cc00, unique_ptr_d0be, unique_ptr_dc65, unique_ptr_e64e, unique_ptr_fa72,
};
use crate::lib::string::basic_string;
use crate::src::base::atomic_utils::{AsAtomicImpl, AtomicValue};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::memcopy::Relaxed_Memset_u32;
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::test_::unittests::copies::src::base::memcopy::{
    Relaxed_Memset_i32, Relaxed_Memset_i8, Relaxed_Memset_u16, Relaxed_Memset_u8, Relaxed_Memset_usize,
};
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

pub type TestFlag = isize;
pub const kA: TestFlag = 0;
pub const kB: TestFlag = 1;
pub const kC: TestFlag = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicValue_Initial_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicValue_Initial_Test_vtable {
    pub destroy: unsafe fn(*mut AtomicValue_Initial_Test),
    pub delete: unsafe fn(*mut AtomicValue_Initial_Test),
    pub SetUp: unsafe fn(*mut AtomicValue_Initial_Test),
    pub TearDown: unsafe fn(*mut AtomicValue_Initial_Test),
    pub TestBody: unsafe fn(*mut AtomicValue_Initial_Test),
    pub Setup: unsafe fn(*mut AtomicValue_Initial_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AtomicValue_Initial_Test_VTABLE: rt::Const<(rt::VTable<AtomicValue_Initial_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AtomicValue_Initial_Test_vtable {
            destroy: AtomicValue_Initial_Test::dtor,
            delete: |p0| unsafe {
                AtomicValue_Initial_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: AtomicValue_Initial_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl AtomicValue_Initial_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const AtomicValue_Initial_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let a = AtomicValue::<TestFlag>::new_TestFlag(kA);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TestFlag_TestFlag(
                &raw mut gtest_ar,
                c"TestFlag::kA".as_ptr(),
                c"a.Value()".as_ptr(),
                &kA,
                &AtomicValue::<TestFlag>::base_Value_const_637cd(&raw const a),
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
                        c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                        24,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static AtomicValue_Initial_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AtomicValue_Initial_Test_test_info_() {
    *AtomicValue_Initial_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_66e8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AtomicValue".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Initial".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    22,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                22,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                22,
            ),
            unique_ptr_66e8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AtomicValue_Initial_Test>>(TestFactoryImpl::<
                    AtomicValue_Initial_Test,
                >::internal_new_2aa65(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AtomicValue_Initial_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicValue_SetValue_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicValue_SetValue_Test_vtable {
    pub destroy: unsafe fn(*mut AtomicValue_SetValue_Test),
    pub delete: unsafe fn(*mut AtomicValue_SetValue_Test),
    pub SetUp: unsafe fn(*mut AtomicValue_SetValue_Test),
    pub TearDown: unsafe fn(*mut AtomicValue_SetValue_Test),
    pub TestBody: unsafe fn(*mut AtomicValue_SetValue_Test),
    pub Setup: unsafe fn(*mut AtomicValue_SetValue_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AtomicValue_SetValue_Test_VTABLE: rt::Const<(rt::VTable<AtomicValue_SetValue_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AtomicValue_SetValue_Test_vtable {
            destroy: AtomicValue_SetValue_Test::dtor,
            delete: |p0| unsafe {
                AtomicValue_SetValue_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: AtomicValue_SetValue_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl AtomicValue_SetValue_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const AtomicValue_SetValue_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut a = AtomicValue::<TestFlag>::new_TestFlag(kB);
        AtomicValue::<TestFlag>::SetValue_TestFlag(&raw mut a, kC);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TestFlag_TestFlag(
                &raw mut gtest_ar,
                c"TestFlag::kC".as_ptr(),
                c"a.Value()".as_ptr(),
                &kC,
                &AtomicValue::<TestFlag>::base_Value_const_637cd(&raw const a),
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
                        c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                        30,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static AtomicValue_SetValue_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AtomicValue_SetValue_Test_test_info_() {
    *AtomicValue_SetValue_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cc00);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AtomicValue".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SetValue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    27,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                27,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                27,
            ),
            unique_ptr_cc00::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AtomicValue_SetValue_Test>>(TestFactoryImpl::<
                    AtomicValue_SetValue_Test,
                >::internal_new_e3a63(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AtomicValue_SetValue_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicValue_WithVoidStar_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicValue_WithVoidStar_Test_vtable {
    pub destroy: unsafe fn(*mut AtomicValue_WithVoidStar_Test),
    pub delete: unsafe fn(*mut AtomicValue_WithVoidStar_Test),
    pub SetUp: unsafe fn(*mut AtomicValue_WithVoidStar_Test),
    pub TearDown: unsafe fn(*mut AtomicValue_WithVoidStar_Test),
    pub TestBody: unsafe fn(*mut AtomicValue_WithVoidStar_Test),
    pub Setup: unsafe fn(*mut AtomicValue_WithVoidStar_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AtomicValue_WithVoidStar_Test_VTABLE: rt::Const<(rt::VTable<AtomicValue_WithVoidStar_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AtomicValue_WithVoidStar_Test_vtable {
            destroy: AtomicValue_WithVoidStar_Test::dtor,
            delete: |p0| unsafe {
                AtomicValue_WithVoidStar_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: AtomicValue_WithVoidStar_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl AtomicValue_WithVoidStar_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const AtomicValue_WithVoidStar_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut a = AtomicValue::<*mut rt::c_void>::new(std::ptr::null_mut::<rt::c_void>());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_void(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"a.Value()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                AtomicValue::<*mut rt::c_void>::base_Value_const_969a1(&raw const a),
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
                        c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                        37,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        AtomicValue::<*mut rt::c_void>::SetValue(&raw mut a, &raw mut a as *mut rt::c_void);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_void_ptr_ref_1415_3e249::<AtomicValue<*mut rt::c_void>>(
                &raw mut gtest_ar,
                c"&a".as_ptr(),
                c"a.Value()".as_ptr(),
                &&raw mut a,
                &AtomicValue::<*mut rt::c_void>::base_Value_const_969a1(&raw const a),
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
                        c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                        39,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static AtomicValue_WithVoidStar_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AtomicValue_WithVoidStar_Test_test_info_() {
    *AtomicValue_WithVoidStar_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d0be);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AtomicValue".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WithVoidStar".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    34,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                34,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                34,
            ),
            unique_ptr_d0be::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AtomicValue_WithVoidStar_Test>>(TestFactoryImpl::<
                    AtomicValue_WithVoidStar_Test,
                >::internal_new_c57d9(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AtomicValue_WithVoidStar_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomic8_CompareAndSwap_Sequential_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomic8_CompareAndSwap_Sequential_Test_vtable {
    pub destroy: unsafe fn(*mut AsAtomic8_CompareAndSwap_Sequential_Test),
    pub delete: unsafe fn(*mut AsAtomic8_CompareAndSwap_Sequential_Test),
    pub SetUp: unsafe fn(*mut AsAtomic8_CompareAndSwap_Sequential_Test),
    pub TearDown: unsafe fn(*mut AsAtomic8_CompareAndSwap_Sequential_Test),
    pub TestBody: unsafe fn(*mut AsAtomic8_CompareAndSwap_Sequential_Test),
    pub Setup: unsafe fn(*mut AsAtomic8_CompareAndSwap_Sequential_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AsAtomic8_CompareAndSwap_Sequential_Test_VTABLE: rt::Const<(
    rt::VTable<AsAtomic8_CompareAndSwap_Sequential_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AsAtomic8_CompareAndSwap_Sequential_Test_vtable {
        destroy: AsAtomic8_CompareAndSwap_Sequential_Test::dtor,
        delete: |p0| unsafe {
            AsAtomic8_CompareAndSwap_Sequential_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AsAtomic8_CompareAndSwap_Sequential_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AsAtomic8_CompareAndSwap_Sequential_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const AsAtomic8_CompareAndSwap_Sequential_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(bytes, [u8; 8]);
        for i in 0..8i32 {
            *(bytes as *mut u8).offset(i as isize) = 0xF0i32.wrapping_add(i) as u8;
        }
        for i in 0..8i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_u8(
                    &raw mut gtest_ar,
                    c"0xF0 + i".as_ptr(),
                    c"AsAtomic8::Release_CompareAndSwap(&bytes[i], i, 0xF7 + i)".as_ptr(),
                    &0xF0i32.wrapping_add(i),
                    &AsAtomicImpl::<i8>::Release_CompareAndSwap_u8(
                        (bytes as *mut u8).offset(i as isize),
                        i as u8,
                        0xF7i32.wrapping_add(i) as u8,
                    ),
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
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            49,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
        for i in 0..8i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_u8(
                    &raw mut gtest_ar,
                    c"0xF0 + i".as_ptr(),
                    c"AsAtomic8::Release_CompareAndSwap(&bytes[i], 0xF0 + i, 0xF7 + i)".as_ptr(),
                    &0xF0i32.wrapping_add(i),
                    &AsAtomicImpl::<i8>::Release_CompareAndSwap_u8(
                        (bytes as *mut u8).offset(i as isize),
                        0xF0i32.wrapping_add(i) as u8,
                        0xF7i32.wrapping_add(i) as u8,
                    ),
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
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            53,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        }
        for i in 0..8i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_u8(
                    &raw mut gtest_ar,
                    c"0xF7 + i".as_ptr(),
                    c"bytes[i]".as_ptr(),
                    &0xF7i32.wrapping_add(i),
                    (bytes as *mut u8).offset(i as isize),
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
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            56,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
    }
}

pub static AsAtomic8_CompareAndSwap_Sequential_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AsAtomic8_CompareAndSwap_Sequential_Test_test_info_() {
    *AsAtomic8_CompareAndSwap_Sequential_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_c4f8);
            <basic_string<i8>>::ctor_0(t_1.p(), c"AsAtomic8".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"CompareAndSwap_Sequential".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        42,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                    42,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                    42,
                ),
                unique_ptr_c4f8::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<AsAtomic8_CompareAndSwap_Sequential_Test>>(
                        TestFactoryImpl::<AsAtomic8_CompareAndSwap_Sequential_Test>::internal_new_3f6da(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl AsAtomic8_CompareAndSwap_Sequential_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ByteIncrementingThread {
    pub base: Thread,
    pub byte_addr_: *mut u8,
    pub increments_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ByteIncrementingThread_vtable {
    pub destroy: unsafe fn(*mut ByteIncrementingThread),
    pub delete: unsafe fn(*mut ByteIncrementingThread),
    pub Run: unsafe fn(*mut ByteIncrementingThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut ByteIncrementingThread),
    pub Dispatch: unsafe fn(*mut ByteIncrementingThread),
}

impl rt::Destroy for ByteIncrementingThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut ByteIncrementingThread) { ByteIncrementingThread::dtor(this) }
}

pub static ByteIncrementingThread_VTABLE: rt::Const<(rt::VTable<ByteIncrementingThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ByteIncrementingThread_vtable {
            destroy: ByteIncrementingThread::dtor,
            delete: |p0| unsafe {
                ByteIncrementingThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: ByteIncrementingThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl ByteIncrementingThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"ByteIncrementingThread".as_ptr(), 0));
        (*this).base.vptr = &raw const ByteIncrementingThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).byte_addr_ = std::ptr::null_mut::<u8>();
        (*this).increments_ = 0;
    }

    #[inline]
    pub unsafe fn Initialize(this: *mut Self, byte_addr: *mut u8, increments: i32) {
        (*this).byte_addr_ = byte_addr;
        (*this).increments_ = increments;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let mut i: i32 = 0;
        while i < (*this).increments_ {
            Self::Increment(this);
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn Increment(this: *mut Self) {
        let mut byte: u8 = 0;
        loop {
            byte = AsAtomicImpl::<i8>::Relaxed_Load_u8((*this).byte_addr_);
            if AsAtomicImpl::<i8>::Release_CompareAndSwap_u8((*this).byte_addr_, byte, byte.wrapping_add(1)) == byte {
                break;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomic8_CompareAndSwap_Concurrent_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomic8_CompareAndSwap_Concurrent_Test_vtable {
    pub destroy: unsafe fn(*mut AsAtomic8_CompareAndSwap_Concurrent_Test),
    pub delete: unsafe fn(*mut AsAtomic8_CompareAndSwap_Concurrent_Test),
    pub SetUp: unsafe fn(*mut AsAtomic8_CompareAndSwap_Concurrent_Test),
    pub TearDown: unsafe fn(*mut AsAtomic8_CompareAndSwap_Concurrent_Test),
    pub TestBody: unsafe fn(*mut AsAtomic8_CompareAndSwap_Concurrent_Test),
    pub Setup: unsafe fn(*mut AsAtomic8_CompareAndSwap_Concurrent_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AsAtomic8_CompareAndSwap_Concurrent_Test_VTABLE: rt::Const<(
    rt::VTable<AsAtomic8_CompareAndSwap_Concurrent_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AsAtomic8_CompareAndSwap_Concurrent_Test_vtable {
        destroy: AsAtomic8_CompareAndSwap_Concurrent_Test::dtor,
        delete: |p0| unsafe {
            AsAtomic8_CompareAndSwap_Concurrent_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AsAtomic8_CompareAndSwap_Concurrent_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AsAtomic8_CompareAndSwap_Concurrent_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const AsAtomic8_CompareAndSwap_Concurrent_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kIncrements: i32 = 10;
        let kByteCount: i32 = 8;
        rt::local!(bytes, [u8; 8]);
        let kThreadsPerByte: i32 = 4;
        let kThreadCount = kByteCount.wrapping_mul(kThreadsPerByte);
        rt::local!(threads, [ByteIncrementingThread; 32]);
        rt::construct_array(threads as *mut ByteIncrementingThread, rt::len(threads), |e_1| {
            ByteIncrementingThread::ctor(e_1)
        });
        let _threads = rt::guard(threads);
        for i in 0..kByteCount {
            AsAtomicImpl::<i8>::Relaxed_Store_u8((bytes as *mut u8).offset(i as isize), i as u8);
            for j in 0..kThreadsPerByte {
                ByteIncrementingThread::Initialize(
                    (threads as *mut ByteIncrementingThread)
                        .offset(i.wrapping_mul(kThreadsPerByte).wrapping_add(j) as isize),
                    (bytes as *mut u8).offset(i as isize),
                    kIncrements,
                );
            }
        }
        for i in 0..kThreadCount {
            rt::check!(
                Thread::Start((threads as *mut ByteIncrementingThread).offset(i as isize) as *mut Thread),
                V8_Fatal,
                c"threads[i].Start()"
            );
        }
        for i in 0..kThreadCount {
            Thread::Join((threads as *mut ByteIncrementingThread).offset(i as isize) as *mut Thread);
        }
        for i in 0..kByteCount {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_u8(
                    &raw mut gtest_ar,
                    c"i + kIncrements * kThreadsPerByte".as_ptr(),
                    c"AsAtomic8::Relaxed_Load(&bytes[i])".as_ptr(),
                    &i.wrapping_add(kIncrements.wrapping_mul(kThreadsPerByte)),
                    &AsAtomicImpl::<i8>::Relaxed_Load_u8((bytes as *mut u8).offset(i as isize)),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_2, Message);
                        rt::temp!(t_4, AssertHelper);
                        Message::ctor(t_2.p());
                        let a_3 = t_2.live() as *const Message;
                        AssertHelper::ctor(
                            t_4.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            119,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_4.live(), a_3);
                    }
                }
            }
        }
    }
}

pub static AsAtomic8_CompareAndSwap_Concurrent_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AsAtomic8_CompareAndSwap_Concurrent_Test_test_info_() {
    *AsAtomic8_CompareAndSwap_Concurrent_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_fa72);
            <basic_string<i8>>::ctor_0(t_1.p(), c"AsAtomic8".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"CompareAndSwap_Concurrent".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        95,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                    95,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                    95,
                ),
                unique_ptr_fa72::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<AsAtomic8_CompareAndSwap_Concurrent_Test>>(
                        TestFactoryImpl::<AsAtomic8_CompareAndSwap_Concurrent_Test>::internal_new_c92cd(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl AsAtomic8_CompareAndSwap_Concurrent_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomicWord_Relaxed_SetBits_Sequential_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomicWord_Relaxed_SetBits_Sequential_Test_vtable {
    pub destroy: unsafe fn(*mut AsAtomicWord_Relaxed_SetBits_Sequential_Test),
    pub delete: unsafe fn(*mut AsAtomicWord_Relaxed_SetBits_Sequential_Test),
    pub SetUp: unsafe fn(*mut AsAtomicWord_Relaxed_SetBits_Sequential_Test),
    pub TearDown: unsafe fn(*mut AsAtomicWord_Relaxed_SetBits_Sequential_Test),
    pub TestBody: unsafe fn(*mut AsAtomicWord_Relaxed_SetBits_Sequential_Test),
    pub Setup: unsafe fn(*mut AsAtomicWord_Relaxed_SetBits_Sequential_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AsAtomicWord_Relaxed_SetBits_Sequential_Test_VTABLE: rt::Const<(
    rt::VTable<AsAtomicWord_Relaxed_SetBits_Sequential_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AsAtomicWord_Relaxed_SetBits_Sequential_Test_vtable {
        destroy: AsAtomicWord_Relaxed_SetBits_Sequential_Test::dtor,
        delete: |p0| unsafe {
            AsAtomicWord_Relaxed_SetBits_Sequential_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AsAtomicWord_Relaxed_SetBits_Sequential_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AsAtomicWord_Relaxed_SetBits_Sequential_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const AsAtomicWord_Relaxed_SetBits_Sequential_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut word: usize = 0;
        // Fill the word with a repeated 0xF0 pattern.
        for _ in 0..size_of::<usize>() as u32 {
            word = (word << 8) | 0xF0;
        }
        // Check the pattern.
        for i in 0..size_of::<usize>() as u32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"0xF0u".as_ptr(),
                    c"(word >> (i * 8) & 0xFFu)".as_ptr(),
                    &0xF0,
                    &(word.wrapping_shr(i.wrapping_mul(8)) & 0xFF),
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
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            131,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
        // Set the i-th byte value to i.
        let mut mask: usize = 0xFF;
        for i in 0..size_of::<usize>() as u32 {
            let byte = (i as usize).wrapping_shl(i.wrapping_mul(8));
            AsAtomicImpl::<isize>::Relaxed_SetBits_usize_usize(&raw mut word, byte, mask);
            mask <<= 8;
        }
        let mut i: u32 = 0;
        while (i as usize) < size_of::<usize>() {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"i".as_ptr(),
                    c"(word >> (i * 8) & 0xFFu)".as_ptr(),
                    &raw const i,
                    &(word.wrapping_shr(i.wrapping_mul(8)) & 0xFF),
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
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            141,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static AsAtomicWord_Relaxed_SetBits_Sequential_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AsAtomicWord_Relaxed_SetBits_Sequential_Test_test_info_() {
    *AsAtomicWord_Relaxed_SetBits_Sequential_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dc65);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AsAtomicWord".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Relaxed_SetBits_Sequential".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    123,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                123,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                123,
            ),
            unique_ptr_dc65::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AsAtomicWord_Relaxed_SetBits_Sequential_Test>>(
                    TestFactoryImpl::<AsAtomicWord_Relaxed_SetBits_Sequential_Test>::internal_new_f55c6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AsAtomicWord_Relaxed_SetBits_Sequential_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomicWord_Relaxed_SetBitsByMask_Sequential_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomicWord_Relaxed_SetBitsByMask_Sequential_Test_vtable {
    pub destroy: unsafe fn(*mut AsAtomicWord_Relaxed_SetBitsByMask_Sequential_Test),
    pub delete: unsafe fn(*mut AsAtomicWord_Relaxed_SetBitsByMask_Sequential_Test),
    pub SetUp: unsafe fn(*mut AsAtomicWord_Relaxed_SetBitsByMask_Sequential_Test),
    pub TearDown: unsafe fn(*mut AsAtomicWord_Relaxed_SetBitsByMask_Sequential_Test),
    pub TestBody: unsafe fn(*mut AsAtomicWord_Relaxed_SetBitsByMask_Sequential_Test),
    pub Setup:
        unsafe fn(*mut AsAtomicWord_Relaxed_SetBitsByMask_Sequential_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AsAtomicWord_Relaxed_SetBitsByMask_Sequential_Test_VTABLE: rt::Const<(
    rt::VTable<AsAtomicWord_Relaxed_SetBitsByMask_Sequential_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AsAtomicWord_Relaxed_SetBitsByMask_Sequential_Test_vtable {
        destroy: AsAtomicWord_Relaxed_SetBitsByMask_Sequential_Test::dtor,
        delete: |p0| unsafe {
            AsAtomicWord_Relaxed_SetBitsByMask_Sequential_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AsAtomicWord_Relaxed_SetBitsByMask_Sequential_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AsAtomicWord_Relaxed_SetBitsByMask_Sequential_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const AsAtomicWord_Relaxed_SetBitsByMask_Sequential_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut word: usize = 0;
        // Fill the word with a repeated 0xF0 pattern.
        for _ in 0..size_of::<usize>() as u32 {
            word = (word << 8) | 0xF0;
        }
        // Check the pattern.
        for i in 0..size_of::<usize>() as u32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"0xF0u".as_ptr(),
                    c"(word >> (i * 8) & 0xFFu)".as_ptr(),
                    &0xF0,
                    &(word.wrapping_shr(i.wrapping_mul(8)) & 0xFF),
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
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            153,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
        // Set the i-th byte value to 0XF1.
        let mut mask: usize = 1;
        for _ in 0..size_of::<usize>() as u32 {
            AsAtomicImpl::<isize>::Relaxed_SetBits_usize(&raw mut word, mask);
            mask <<= 8;
        }
        for i in 0..size_of::<usize>() as u32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"0xF1u".as_ptr(),
                    c"(word >> (i * 8) & 0xFFu)".as_ptr(),
                    &0xF1,
                    &(word.wrapping_shr(i.wrapping_mul(8)) & 0xFF),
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
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            162,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        }
    }
}

pub static AsAtomicWord_Relaxed_SetBitsByMask_Sequential_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AsAtomicWord_Relaxed_SetBitsByMask_Sequential_Test_test_info_() {
    *AsAtomicWord_Relaxed_SetBitsByMask_Sequential_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0fdb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AsAtomicWord".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Relaxed_SetBitsByMask_Sequential".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    145,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                145,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                145,
            ),
            unique_ptr_0fdb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AsAtomicWord_Relaxed_SetBitsByMask_Sequential_Test>>(
                    TestFactoryImpl::<AsAtomicWord_Relaxed_SetBitsByMask_Sequential_Test>::internal_new_10636(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AsAtomicWord_Relaxed_SetBitsByMask_Sequential_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomicWord_Release_SetBits_Sequential_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomicWord_Release_SetBits_Sequential_Test_vtable {
    pub destroy: unsafe fn(*mut AsAtomicWord_Release_SetBits_Sequential_Test),
    pub delete: unsafe fn(*mut AsAtomicWord_Release_SetBits_Sequential_Test),
    pub SetUp: unsafe fn(*mut AsAtomicWord_Release_SetBits_Sequential_Test),
    pub TearDown: unsafe fn(*mut AsAtomicWord_Release_SetBits_Sequential_Test),
    pub TestBody: unsafe fn(*mut AsAtomicWord_Release_SetBits_Sequential_Test),
    pub Setup: unsafe fn(*mut AsAtomicWord_Release_SetBits_Sequential_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AsAtomicWord_Release_SetBits_Sequential_Test_VTABLE: rt::Const<(
    rt::VTable<AsAtomicWord_Release_SetBits_Sequential_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AsAtomicWord_Release_SetBits_Sequential_Test_vtable {
        destroy: AsAtomicWord_Release_SetBits_Sequential_Test::dtor,
        delete: |p0| unsafe {
            AsAtomicWord_Release_SetBits_Sequential_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AsAtomicWord_Release_SetBits_Sequential_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AsAtomicWord_Release_SetBits_Sequential_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const AsAtomicWord_Release_SetBits_Sequential_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut word: usize = 0;
        // Fill the word with a repeated 0xF0 pattern.
        for _ in 0..size_of::<usize>() as u32 {
            word = (word << 8) | 0xF0;
        }
        // Check the pattern.
        for i in 0..size_of::<usize>() as u32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"0xF0u".as_ptr(),
                    c"(word >> (i * 8) & 0xFFu)".as_ptr(),
                    &0xF0,
                    &(word.wrapping_shr(i.wrapping_mul(8)) & 0xFF),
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
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            174,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
        // Set the i-th byte value to i.
        let mut mask: usize = 0xFF;
        for i in 0..size_of::<usize>() as u32 {
            let byte = (i as usize).wrapping_shl(i.wrapping_mul(8));
            AsAtomicImpl::<isize>::Release_SetBits_usize(&raw mut word, byte, mask);
            mask <<= 8;
        }
        let mut i: u32 = 0;
        while (i as usize) < size_of::<usize>() {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"i".as_ptr(),
                    c"(word >> (i * 8) & 0xFFu)".as_ptr(),
                    &raw const i,
                    &(word.wrapping_shr(i.wrapping_mul(8)) & 0xFF),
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
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            184,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static AsAtomicWord_Release_SetBits_Sequential_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AsAtomicWord_Release_SetBits_Sequential_Test_test_info_() {
    *AsAtomicWord_Release_SetBits_Sequential_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_abd0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AsAtomicWord".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Release_SetBits_Sequential".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    166,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                166,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                166,
            ),
            unique_ptr_abd0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AsAtomicWord_Release_SetBits_Sequential_Test>>(
                    TestFactoryImpl::<AsAtomicWord_Release_SetBits_Sequential_Test>::internal_new_a88ae(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AsAtomicWord_Release_SetBits_Sequential_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitSettingThread {
    pub base: Thread,
    pub word_addr_: *mut usize,
    pub bit_index_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitSettingThread_vtable {
    pub destroy: unsafe fn(*mut BitSettingThread),
    pub delete: unsafe fn(*mut BitSettingThread),
    pub Run: unsafe fn(*mut BitSettingThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut BitSettingThread),
    pub Dispatch: unsafe fn(*mut BitSettingThread),
}

impl rt::Destroy for BitSettingThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitSettingThread) { BitSettingThread::dtor(this) }
}

pub static BitSettingThread_VTABLE: rt::Const<(rt::VTable<BitSettingThread_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BitSettingThread_vtable {
        destroy: BitSettingThread::dtor,
        delete: |p0| unsafe {
            BitSettingThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: BitSettingThread::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl BitSettingThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"BitSettingThread".as_ptr(), 0));
        (*this).base.vptr = &raw const BitSettingThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).word_addr_ = std::ptr::null_mut::<usize>();
        (*this).bit_index_ = 0;
    }

    #[inline]
    pub unsafe fn Initialize(this: *mut Self, word_addr: *mut usize, bit_index: i32) {
        (*this).word_addr_ = word_addr;
        (*this).bit_index_ = bit_index;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let mut bit: usize = 1;
        bit = bit.wrapping_shl((*this).bit_index_ as u32);
        AsAtomicImpl::<isize>::Relaxed_SetBits_usize_usize((*this).word_addr_, bit, bit);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomicWord_SetBits_Concurrent_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsAtomicWord_SetBits_Concurrent_Test_vtable {
    pub destroy: unsafe fn(*mut AsAtomicWord_SetBits_Concurrent_Test),
    pub delete: unsafe fn(*mut AsAtomicWord_SetBits_Concurrent_Test),
    pub SetUp: unsafe fn(*mut AsAtomicWord_SetBits_Concurrent_Test),
    pub TearDown: unsafe fn(*mut AsAtomicWord_SetBits_Concurrent_Test),
    pub TestBody: unsafe fn(*mut AsAtomicWord_SetBits_Concurrent_Test),
    pub Setup: unsafe fn(*mut AsAtomicWord_SetBits_Concurrent_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AsAtomicWord_SetBits_Concurrent_Test_VTABLE: rt::Const<(
    rt::VTable<AsAtomicWord_SetBits_Concurrent_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AsAtomicWord_SetBits_Concurrent_Test_vtable {
        destroy: AsAtomicWord_SetBits_Concurrent_Test::dtor,
        delete: |p0| unsafe {
            AsAtomicWord_SetBits_Concurrent_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AsAtomicWord_SetBits_Concurrent_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AsAtomicWord_SetBits_Concurrent_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const AsAtomicWord_SetBits_Concurrent_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBitCount = (size_of::<usize>() * 8) as i32;
        let kThreadCount = kBitCount / 2;
        rt::local!(threads, [BitSettingThread; 32]);
        rt::construct_array(threads as *mut BitSettingThread, rt::len(threads), |e_1| BitSettingThread::ctor(e_1));
        let _threads = rt::guard(threads);
        let mut word: usize = 0;
        AsAtomicImpl::<isize>::Relaxed_Store_usize(&raw mut word, 0);
        for i in 0..kThreadCount {
            // Thread i sets bit number i * 2.
            BitSettingThread::Initialize(
                (threads as *mut BitSettingThread).offset(i as isize),
                &raw mut word,
                i.wrapping_mul(2),
            );
        }
        for i in 0..kThreadCount {
            rt::check!(
                Thread::Start((threads as *mut BitSettingThread).offset(i as isize) as *mut Thread),
                V8_Fatal,
                c"threads[i].Start()"
            );
        }
        for i in 0..kThreadCount {
            Thread::Join((threads as *mut BitSettingThread).offset(i as isize) as *mut Thread);
        }
        let mut actual_word = AsAtomicImpl::<isize>::Relaxed_Load_usize(&raw mut word);
        for i in 0..kBitCount {
            // Every second bit must be set.
            let expected = (i % 2 == 0) as usize;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"expected".as_ptr(),
                    c"actual_word & 1u".as_ptr(),
                    &raw const expected,
                    &(actual_word & 1),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_2, Message);
                        rt::temp!(t_4, AssertHelper);
                        Message::ctor(t_2.p());
                        let a_3 = t_2.live() as *const Message;
                        AssertHelper::ctor(
                            t_4.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            236,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_4.live(), a_3);
                    }
                }
            }
            actual_word >>= 1;
        }
    }
}

pub static AsAtomicWord_SetBits_Concurrent_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AsAtomicWord_SetBits_Concurrent_Test_test_info_() {
    *AsAtomicWord_SetBits_Concurrent_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e64e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AsAtomicWord".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SetBits_Concurrent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    215,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                215,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                215,
            ),
            unique_ptr_e64e::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<AsAtomicWord_SetBits_Concurrent_Test>>(TestFactoryImpl::<
                        AsAtomicWord_SetBits_Concurrent_Test,
                    >::internal_new_0e182(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AsAtomicWord_SetBits_Concurrent_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub unsafe fn TestRelaxedMemsetHelper_i32(value: i32, sentinel: i32) {
    let kBufferSize: i32 = 64;
    let mut offset: i32 = 0;
    while offset < 8 {
        let mut count: i32 = 0;
        while count < 32 {
            'next: {
                if offset.wrapping_add(count) > kBufferSize {
                    break 'next;
                }
                rt::local!(buffer, rt::Align8<[i32; 64]>);
                for i in 0..kBufferSize {
                    *(&raw mut (*buffer).0 as *mut i32).offset(i as isize) = sentinel;
                }
                Relaxed_Memset_i32((&raw mut (*buffer).0 as *mut i32).offset(offset as isize), value, count as usize);
                let mut i: i32 = 0;
                while i < kBufferSize {
                    if i >= offset && i < offset.wrapping_add(count) {
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_i32_i32(
                                &raw mut gtest_ar,
                                c"value".as_ptr(),
                                c"buffer[i]".as_ptr(),
                                &raw const value,
                                (&raw mut (*buffer).0 as *mut i32).offset(i as isize),
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_1, Message);
                                    rt::temp!(t_3, AssertHelper);
                                    Message::ctor(t_1.p());
                                    let a_2 = Message::op_shl_i32(
                                        Message::op_shl_i8_array_ref::<4>(
                                            Message::op_shl_i32(
                                                Message::op_shl_i8_array_ref::<8>(
                                                    Message::op_shl_i32(
                                                        Message::op_shl_i8_array_ref::<8>(
                                                            t_1.live(),
                                                            c"offset=".as_ptr() as *const [i8; 8],
                                                        ),
                                                        offset,
                                                    ),
                                                    c" count=".as_ptr() as *const [i8; 8],
                                                ),
                                                count,
                                            ),
                                            c" i=".as_ptr() as *const [i8; 4],
                                        ),
                                        i,
                                    ) as *const Message;
                                    AssertHelper::ctor(
                                        t_3.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                                        254,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_3.live(), a_2);
                                }
                            }
                        }
                    } else {
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_i32_i32(
                                &raw mut gtest_ar,
                                c"sentinel".as_ptr(),
                                c"buffer[i]".as_ptr(),
                                &raw const sentinel,
                                (&raw mut (*buffer).0 as *mut i32).offset(i as isize),
                            );
                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_4, Message);
                                    rt::temp!(t_6, AssertHelper);
                                    Message::ctor(t_4.p());
                                    let a_5 = Message::op_shl_i32(
                                        Message::op_shl_i8_array_ref::<4>(
                                            Message::op_shl_i32(
                                                Message::op_shl_i8_array_ref::<8>(
                                                    Message::op_shl_i32(
                                                        Message::op_shl_i8_array_ref::<8>(
                                                            t_4.live(),
                                                            c"offset=".as_ptr() as *const [i8; 8],
                                                        ),
                                                        offset,
                                                    ),
                                                    c" count=".as_ptr() as *const [i8; 8],
                                                ),
                                                count,
                                            ),
                                            c" i=".as_ptr() as *const [i8; 4],
                                        ),
                                        i,
                                    ) as *const Message;
                                    AssertHelper::ctor(
                                        t_6.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                                        257,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_6.live(), a_5);
                                }
                            }
                        }
                    }
                    i = i.wrapping_add(1);
                }
            }
            count = count.wrapping_add(1);
        }
        offset = offset.wrapping_add(1);
    }
}

pub unsafe fn TestRelaxedMemsetHelper_i8(value: i8, sentinel: i8) {
    let kBufferSize: i32 = 64;
    let mut offset: i32 = 0;
    while offset < 8 {
        let mut count: i32 = 0;
        while count < 32 {
            'next: {
                if offset.wrapping_add(count) > kBufferSize {
                    break 'next;
                }
                rt::local!(buffer, rt::Align8<[i8; 64]>);
                for i in 0..kBufferSize {
                    *(&raw mut (*buffer).0 as *mut i8).offset(i as isize) = sentinel;
                }
                Relaxed_Memset_i8((&raw mut (*buffer).0 as *mut i8).offset(offset as isize), value, count as usize);
                let mut i: i32 = 0;
                while i < kBufferSize {
                    if i >= offset && i < offset.wrapping_add(count) {
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::internal_Compare_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1415_1811b(
                                &raw mut gtest_ar,
                                c"value".as_ptr(),
                                c"buffer[i]".as_ptr(),
                                &raw const value,
                                (&raw mut (*buffer).0 as *mut i8).offset(i as isize),
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_1, Message);
                                    rt::temp!(t_3, AssertHelper);
                                    Message::ctor(t_1.p());
                                    let a_2 = Message::op_shl_i32(
                                        Message::op_shl_i8_array_ref::<4>(
                                            Message::op_shl_i32(
                                                Message::op_shl_i8_array_ref::<8>(
                                                    Message::op_shl_i32(
                                                        Message::op_shl_i8_array_ref::<8>(
                                                            t_1.live(),
                                                            c"offset=".as_ptr() as *const [i8; 8],
                                                        ),
                                                        offset,
                                                    ),
                                                    c" count=".as_ptr() as *const [i8; 8],
                                                ),
                                                count,
                                            ),
                                            c" i=".as_ptr() as *const [i8; 4],
                                        ),
                                        i,
                                    ) as *const Message;
                                    AssertHelper::ctor(
                                        t_3.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                                        254,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_3.live(), a_2);
                                }
                            }
                        }
                    } else {
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::internal_Compare_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1415_1811b(
                                &raw mut gtest_ar,
                                c"sentinel".as_ptr(),
                                c"buffer[i]".as_ptr(),
                                &raw const sentinel,
                                (&raw mut (*buffer).0 as *mut i8).offset(i as isize),
                            );
                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_4, Message);
                                    rt::temp!(t_6, AssertHelper);
                                    Message::ctor(t_4.p());
                                    let a_5 = Message::op_shl_i32(
                                        Message::op_shl_i8_array_ref::<4>(
                                            Message::op_shl_i32(
                                                Message::op_shl_i8_array_ref::<8>(
                                                    Message::op_shl_i32(
                                                        Message::op_shl_i8_array_ref::<8>(
                                                            t_4.live(),
                                                            c"offset=".as_ptr() as *const [i8; 8],
                                                        ),
                                                        offset,
                                                    ),
                                                    c" count=".as_ptr() as *const [i8; 8],
                                                ),
                                                count,
                                            ),
                                            c" i=".as_ptr() as *const [i8; 4],
                                        ),
                                        i,
                                    ) as *const Message;
                                    AssertHelper::ctor(
                                        t_6.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                                        257,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_6.live(), a_5);
                                }
                            }
                        }
                    }
                    i = i.wrapping_add(1);
                }
            }
            count = count.wrapping_add(1);
        }
        offset = offset.wrapping_add(1);
    }
}

pub unsafe fn TestRelaxedMemsetHelper_u8(value: u8, sentinel: u8) {
    let kBufferSize: i32 = 64;
    let mut offset: i32 = 0;
    while offset < 8 {
        let mut count: i32 = 0;
        while count < 32 {
            'next: {
                if offset.wrapping_add(count) > kBufferSize {
                    break 'next;
                }
                rt::local!(buffer, rt::Align8<[u8; 64]>);
                for i in 0..kBufferSize {
                    *(&raw mut (*buffer).0 as *mut u8).offset(i as isize) = sentinel;
                }
                Relaxed_Memset_u8((&raw mut (*buffer).0 as *mut u8).offset(offset as isize), value, count as usize);
                let mut i: i32 = 0;
                while i < kBufferSize {
                    if i >= offset && i < offset.wrapping_add(count) {
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_u8_u8(
                                &raw mut gtest_ar,
                                c"value".as_ptr(),
                                c"buffer[i]".as_ptr(),
                                &raw const value,
                                (&raw mut (*buffer).0 as *mut u8).offset(i as isize),
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_1, Message);
                                    rt::temp!(t_3, AssertHelper);
                                    Message::ctor(t_1.p());
                                    let a_2 = Message::op_shl_i32(
                                        Message::op_shl_i8_array_ref::<4>(
                                            Message::op_shl_i32(
                                                Message::op_shl_i8_array_ref::<8>(
                                                    Message::op_shl_i32(
                                                        Message::op_shl_i8_array_ref::<8>(
                                                            t_1.live(),
                                                            c"offset=".as_ptr() as *const [i8; 8],
                                                        ),
                                                        offset,
                                                    ),
                                                    c" count=".as_ptr() as *const [i8; 8],
                                                ),
                                                count,
                                            ),
                                            c" i=".as_ptr() as *const [i8; 4],
                                        ),
                                        i,
                                    ) as *const Message;
                                    AssertHelper::ctor(
                                        t_3.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                                        254,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_3.live(), a_2);
                                }
                            }
                        }
                    } else {
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_u8_u8(
                                &raw mut gtest_ar,
                                c"sentinel".as_ptr(),
                                c"buffer[i]".as_ptr(),
                                &raw const sentinel,
                                (&raw mut (*buffer).0 as *mut u8).offset(i as isize),
                            );
                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_4, Message);
                                    rt::temp!(t_6, AssertHelper);
                                    Message::ctor(t_4.p());
                                    let a_5 = Message::op_shl_i32(
                                        Message::op_shl_i8_array_ref::<4>(
                                            Message::op_shl_i32(
                                                Message::op_shl_i8_array_ref::<8>(
                                                    Message::op_shl_i32(
                                                        Message::op_shl_i8_array_ref::<8>(
                                                            t_4.live(),
                                                            c"offset=".as_ptr() as *const [i8; 8],
                                                        ),
                                                        offset,
                                                    ),
                                                    c" count=".as_ptr() as *const [i8; 8],
                                                ),
                                                count,
                                            ),
                                            c" i=".as_ptr() as *const [i8; 4],
                                        ),
                                        i,
                                    ) as *const Message;
                                    AssertHelper::ctor(
                                        t_6.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                                        257,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_6.live(), a_5);
                                }
                            }
                        }
                    }
                    i = i.wrapping_add(1);
                }
            }
            count = count.wrapping_add(1);
        }
        offset = offset.wrapping_add(1);
    }
}

pub unsafe fn TestRelaxedMemsetHelper_u32(value: u32, sentinel: u32) {
    let kBufferSize: i32 = 64;
    let mut offset: i32 = 0;
    while offset < 8 {
        let mut count: i32 = 0;
        while count < 32 {
            'next: {
                if offset.wrapping_add(count) > kBufferSize {
                    break 'next;
                }
                rt::local!(buffer, rt::Align8<[u32; 64]>);
                for i in 0..kBufferSize {
                    *(&raw mut (*buffer).0 as *mut u32).offset(i as isize) = sentinel;
                }
                Relaxed_Memset_u32((&raw mut (*buffer).0 as *mut u32).offset(offset as isize), value, count as usize);
                let mut i: i32 = 0;
                while i < kBufferSize {
                    if i >= offset && i < offset.wrapping_add(count) {
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_u32_u32(
                                &raw mut gtest_ar,
                                c"value".as_ptr(),
                                c"buffer[i]".as_ptr(),
                                &raw const value,
                                (&raw mut (*buffer).0 as *mut u32).offset(i as isize),
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_1, Message);
                                    rt::temp!(t_3, AssertHelper);
                                    Message::ctor(t_1.p());
                                    let a_2 = Message::op_shl_i32(
                                        Message::op_shl_i8_array_ref::<4>(
                                            Message::op_shl_i32(
                                                Message::op_shl_i8_array_ref::<8>(
                                                    Message::op_shl_i32(
                                                        Message::op_shl_i8_array_ref::<8>(
                                                            t_1.live(),
                                                            c"offset=".as_ptr() as *const [i8; 8],
                                                        ),
                                                        offset,
                                                    ),
                                                    c" count=".as_ptr() as *const [i8; 8],
                                                ),
                                                count,
                                            ),
                                            c" i=".as_ptr() as *const [i8; 4],
                                        ),
                                        i,
                                    ) as *const Message;
                                    AssertHelper::ctor(
                                        t_3.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                                        254,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_3.live(), a_2);
                                }
                            }
                        }
                    } else {
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_u32_u32(
                                &raw mut gtest_ar,
                                c"sentinel".as_ptr(),
                                c"buffer[i]".as_ptr(),
                                &raw const sentinel,
                                (&raw mut (*buffer).0 as *mut u32).offset(i as isize),
                            );
                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_4, Message);
                                    rt::temp!(t_6, AssertHelper);
                                    Message::ctor(t_4.p());
                                    let a_5 = Message::op_shl_i32(
                                        Message::op_shl_i8_array_ref::<4>(
                                            Message::op_shl_i32(
                                                Message::op_shl_i8_array_ref::<8>(
                                                    Message::op_shl_i32(
                                                        Message::op_shl_i8_array_ref::<8>(
                                                            t_4.live(),
                                                            c"offset=".as_ptr() as *const [i8; 8],
                                                        ),
                                                        offset,
                                                    ),
                                                    c" count=".as_ptr() as *const [i8; 8],
                                                ),
                                                count,
                                            ),
                                            c" i=".as_ptr() as *const [i8; 4],
                                        ),
                                        i,
                                    ) as *const Message;
                                    AssertHelper::ctor(
                                        t_6.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                                        257,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_6.live(), a_5);
                                }
                            }
                        }
                    }
                    i = i.wrapping_add(1);
                }
            }
            count = count.wrapping_add(1);
        }
        offset = offset.wrapping_add(1);
    }
}

pub unsafe fn TestRelaxedMemsetHelper_usize(value: usize, sentinel: usize) {
    let kBufferSize: i32 = 64;
    let mut offset: i32 = 0;
    while offset < 8 {
        let mut count: i32 = 0;
        while count < 32 {
            'next: {
                if offset.wrapping_add(count) > kBufferSize {
                    break 'next;
                }
                rt::local!(buffer, [usize; 64]);
                for i in 0..kBufferSize {
                    *(buffer as *mut usize).offset(i as isize) = sentinel;
                }
                Relaxed_Memset_usize((buffer as *mut usize).offset(offset as isize), value, count as usize);
                let mut i: i32 = 0;
                while i < kBufferSize {
                    if i >= offset && i < offset.wrapping_add(count) {
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_usize_usize(
                                &raw mut gtest_ar,
                                c"value".as_ptr(),
                                c"buffer[i]".as_ptr(),
                                &raw const value,
                                (buffer as *mut usize).offset(i as isize),
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_1, Message);
                                    rt::temp!(t_3, AssertHelper);
                                    Message::ctor(t_1.p());
                                    let a_2 = Message::op_shl_i32(
                                        Message::op_shl_i8_array_ref::<4>(
                                            Message::op_shl_i32(
                                                Message::op_shl_i8_array_ref::<8>(
                                                    Message::op_shl_i32(
                                                        Message::op_shl_i8_array_ref::<8>(
                                                            t_1.live(),
                                                            c"offset=".as_ptr() as *const [i8; 8],
                                                        ),
                                                        offset,
                                                    ),
                                                    c" count=".as_ptr() as *const [i8; 8],
                                                ),
                                                count,
                                            ),
                                            c" i=".as_ptr() as *const [i8; 4],
                                        ),
                                        i,
                                    ) as *const Message;
                                    AssertHelper::ctor(
                                        t_3.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                                        254,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_3.live(), a_2);
                                }
                            }
                        }
                    } else {
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_usize_usize(
                                &raw mut gtest_ar,
                                c"sentinel".as_ptr(),
                                c"buffer[i]".as_ptr(),
                                &raw const sentinel,
                                (buffer as *mut usize).offset(i as isize),
                            );
                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_4, Message);
                                    rt::temp!(t_6, AssertHelper);
                                    Message::ctor(t_4.p());
                                    let a_5 = Message::op_shl_i32(
                                        Message::op_shl_i8_array_ref::<4>(
                                            Message::op_shl_i32(
                                                Message::op_shl_i8_array_ref::<8>(
                                                    Message::op_shl_i32(
                                                        Message::op_shl_i8_array_ref::<8>(
                                                            t_4.live(),
                                                            c"offset=".as_ptr() as *const [i8; 8],
                                                        ),
                                                        offset,
                                                    ),
                                                    c" count=".as_ptr() as *const [i8; 8],
                                                ),
                                                count,
                                            ),
                                            c" i=".as_ptr() as *const [i8; 4],
                                        ),
                                        i,
                                    ) as *const Message;
                                    AssertHelper::ctor(
                                        t_6.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                                        257,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_6.live(), a_5);
                                }
                            }
                        }
                    }
                    i = i.wrapping_add(1);
                }
            }
            count = count.wrapping_add(1);
        }
        offset = offset.wrapping_add(1);
    }
}

pub unsafe fn TestRelaxedMemsetHelper_u16(value: u16, sentinel: u16) {
    let kBufferSize: i32 = 64;
    let mut offset: i32 = 0;
    while offset < 8 {
        let mut count: i32 = 0;
        while count < 32 {
            'next: {
                if offset.wrapping_add(count) > kBufferSize {
                    break 'next;
                }
                rt::local!(buffer, rt::Align8<[u16; 64]>);
                for i in 0..kBufferSize {
                    *(&raw mut (*buffer).0 as *mut u16).offset(i as isize) = sentinel;
                }
                Relaxed_Memset_u16((&raw mut (*buffer).0 as *mut u16).offset(offset as isize), value, count as usize);
                let mut i: i32 = 0;
                while i < kBufferSize {
                    if i >= offset && i < offset.wrapping_add(count) {
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_u16_u16(
                                &raw mut gtest_ar,
                                c"value".as_ptr(),
                                c"buffer[i]".as_ptr(),
                                &raw const value,
                                (&raw mut (*buffer).0 as *mut u16).offset(i as isize),
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_1, Message);
                                    rt::temp!(t_3, AssertHelper);
                                    Message::ctor(t_1.p());
                                    let a_2 = Message::op_shl_i32(
                                        Message::op_shl_i8_array_ref::<4>(
                                            Message::op_shl_i32(
                                                Message::op_shl_i8_array_ref::<8>(
                                                    Message::op_shl_i32(
                                                        Message::op_shl_i8_array_ref::<8>(
                                                            t_1.live(),
                                                            c"offset=".as_ptr() as *const [i8; 8],
                                                        ),
                                                        offset,
                                                    ),
                                                    c" count=".as_ptr() as *const [i8; 8],
                                                ),
                                                count,
                                            ),
                                            c" i=".as_ptr() as *const [i8; 4],
                                        ),
                                        i,
                                    ) as *const Message;
                                    AssertHelper::ctor(
                                        t_3.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                                        254,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_3.live(), a_2);
                                }
                            }
                        }
                    } else {
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_u16_u16(
                                &raw mut gtest_ar,
                                c"sentinel".as_ptr(),
                                c"buffer[i]".as_ptr(),
                                &raw const sentinel,
                                (&raw mut (*buffer).0 as *mut u16).offset(i as isize),
                            );
                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_4, Message);
                                    rt::temp!(t_6, AssertHelper);
                                    Message::ctor(t_4.p());
                                    let a_5 = Message::op_shl_i32(
                                        Message::op_shl_i8_array_ref::<4>(
                                            Message::op_shl_i32(
                                                Message::op_shl_i8_array_ref::<8>(
                                                    Message::op_shl_i32(
                                                        Message::op_shl_i8_array_ref::<8>(
                                                            t_4.live(),
                                                            c"offset=".as_ptr() as *const [i8; 8],
                                                        ),
                                                        offset,
                                                    ),
                                                    c" count=".as_ptr() as *const [i8; 8],
                                                ),
                                                count,
                                            ),
                                            c" i=".as_ptr() as *const [i8; 4],
                                        ),
                                        i,
                                    ) as *const Message;
                                    AssertHelper::ctor(
                                        t_6.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                                        257,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_6.live(), a_5);
                                }
                            }
                        }
                    }
                    i = i.wrapping_add(1);
                }
            }
            count = count.wrapping_add(1);
        }
        offset = offset.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelaxedMemset_VariousTypesAndAlignments_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelaxedMemset_VariousTypesAndAlignments_Test_vtable {
    pub destroy: unsafe fn(*mut RelaxedMemset_VariousTypesAndAlignments_Test),
    pub delete: unsafe fn(*mut RelaxedMemset_VariousTypesAndAlignments_Test),
    pub SetUp: unsafe fn(*mut RelaxedMemset_VariousTypesAndAlignments_Test),
    pub TearDown: unsafe fn(*mut RelaxedMemset_VariousTypesAndAlignments_Test),
    pub TestBody: unsafe fn(*mut RelaxedMemset_VariousTypesAndAlignments_Test),
    pub Setup: unsafe fn(*mut RelaxedMemset_VariousTypesAndAlignments_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RelaxedMemset_VariousTypesAndAlignments_Test_VTABLE: rt::Const<(
    rt::VTable<RelaxedMemset_VariousTypesAndAlignments_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RelaxedMemset_VariousTypesAndAlignments_Test_vtable {
        destroy: RelaxedMemset_VariousTypesAndAlignments_Test::dtor,
        delete: |p0| unsafe {
            RelaxedMemset_VariousTypesAndAlignments_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RelaxedMemset_VariousTypesAndAlignments_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RelaxedMemset_VariousTypesAndAlignments_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const RelaxedMemset_VariousTypesAndAlignments_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        TestRelaxedMemsetHelper_u8(0xAB, 0x12);
        TestRelaxedMemsetHelper_u16(0xABCD, 0x1234);
        TestRelaxedMemsetHelper_u32(0xABCDEF01, 0x12345678);
        TestRelaxedMemsetHelper_usize(0xABCDEF0123456789, 0x1111222233334444);
        TestRelaxedMemsetHelper_i8(-1, 0);
        TestRelaxedMemsetHelper_i32(-123456, 789);
    }
}

pub static RelaxedMemset_VariousTypesAndAlignments_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RelaxedMemset_VariousTypesAndAlignments_Test_test_info_() {
    *RelaxedMemset_VariousTypesAndAlignments_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8839);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RelaxedMemset".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VariousTypesAndAlignments".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    265,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                265,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                265,
            ),
            unique_ptr_8839::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RelaxedMemset_VariousTypesAndAlignments_Test>>(
                    TestFactoryImpl::<RelaxedMemset_VariousTypesAndAlignments_Test>::internal_new_909b1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RelaxedMemset_VariousTypesAndAlignments_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelaxedMemset_ConstexprReplicatedWord_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelaxedMemset_ConstexprReplicatedWord_Test_vtable {
    pub destroy: unsafe fn(*mut RelaxedMemset_ConstexprReplicatedWord_Test),
    pub delete: unsafe fn(*mut RelaxedMemset_ConstexprReplicatedWord_Test),
    pub SetUp: unsafe fn(*mut RelaxedMemset_ConstexprReplicatedWord_Test),
    pub TearDown: unsafe fn(*mut RelaxedMemset_ConstexprReplicatedWord_Test),
    pub TestBody: unsafe fn(*mut RelaxedMemset_ConstexprReplicatedWord_Test),
    pub Setup: unsafe fn(*mut RelaxedMemset_ConstexprReplicatedWord_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RelaxedMemset_ConstexprReplicatedWord_Test_VTABLE: rt::Const<(
    rt::VTable<RelaxedMemset_ConstexprReplicatedWord_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RelaxedMemset_ConstexprReplicatedWord_Test_vtable {
        destroy: RelaxedMemset_ConstexprReplicatedWord_Test::dtor,
        delete: |p0| unsafe {
            RelaxedMemset_ConstexprReplicatedWord_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RelaxedMemset_ConstexprReplicatedWord_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RelaxedMemset_ConstexprReplicatedWord_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const RelaxedMemset_ConstexprReplicatedWord_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBufferSize: i32 = 32;
        rt::local!(buffer, rt::Align8<[u8; 32]>);
        for i in 0..kBufferSize {
            *(&raw mut (*buffer).0 as *mut u8).offset(i as isize) = 0xFF;
        }
        Relaxed_Memset_u8(&raw mut (*buffer).0[1], 0x42, 15);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"0xFF".as_ptr(),
                c"buffer[0]".as_ptr(),
                &0xFF,
                &raw const (*buffer).0[0],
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
                        c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                        297,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        for i in 1..16i32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_u8(
                    &raw mut gtest_ar,
                    c"0x42".as_ptr(),
                    c"buffer[i]".as_ptr(),
                    &0x42,
                    (&raw mut (*buffer).0 as *mut u8).offset(i as isize),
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
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            299,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        }
        for i in 16..kBufferSize {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_u8(
                    &raw mut gtest_ar,
                    c"0xFF".as_ptr(),
                    c"buffer[i]".as_ptr(),
                    &0xFF,
                    (&raw mut (*buffer).0 as *mut u8).offset(i as isize),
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
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            302,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
    }
}

pub static RelaxedMemset_ConstexprReplicatedWord_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RelaxedMemset_ConstexprReplicatedWord_Test_test_info_() {
    *RelaxedMemset_ConstexprReplicatedWord_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c6db);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RelaxedMemset".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConstexprReplicatedWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    275,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                275,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/atomic-utils-unittest.cc".as_ptr(),
                275,
            ),
            unique_ptr_c6db::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RelaxedMemset_ConstexprReplicatedWord_Test>>(
                    TestFactoryImpl::<RelaxedMemset_ConstexprReplicatedWord_Test>::internal_new_b8bf6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RelaxedMemset_ConstexprReplicatedWord_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
