// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/opmask-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_5f42, unique_ptr_7c43};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__type_traits::is_same::{
    is_same_v_kA0_kA0_, is_same_v_kA0_kA11F8_, is_same_v_kA0_kA1_, is_same_v_kA0_kB0100_, is_same_v_kA0_kB0_,
    is_same_v_kA0_kB11F8_, is_same_v_kA0_kC0_, is_same_v_kA0_kC1_, is_same_v_kA0_kD0100_, is_same_v_kA0_kD0_,
    is_same_v_kA11F8_kA0_, is_same_v_kA11F8_kA11F8_, is_same_v_kA11F8_kA1_, is_same_v_kA11F8_kB0100_,
    is_same_v_kA11F8_kB0_, is_same_v_kA11F8_kB11F8_, is_same_v_kA11F8_kC0_, is_same_v_kA11F8_kC1_,
    is_same_v_kA11F8_kD0100_, is_same_v_kA11F8_kD0_, is_same_v_kB0100_kA0_, is_same_v_kB0100_kA11F8_,
    is_same_v_kB0100_kA1_, is_same_v_kB0100_kB0100_, is_same_v_kB0100_kB0_, is_same_v_kB0100_kB11F8_,
    is_same_v_kB0100_kC0_, is_same_v_kB0100_kC1_, is_same_v_kB0100_kD0100_, is_same_v_kB0100_kD0_, is_same_v_kB0_kA0_,
    is_same_v_kB0_kA11F8_, is_same_v_kB0_kA1_, is_same_v_kB0_kB0100_, is_same_v_kB0_kB0_, is_same_v_kB0_kB11F8_,
    is_same_v_kB0_kC0_, is_same_v_kB0_kC1_, is_same_v_kB0_kD0100_, is_same_v_kB0_kD0_, is_same_v_kC1_kA0_,
    is_same_v_kC1_kA11F8_, is_same_v_kC1_kA1_, is_same_v_kC1_kB0100_, is_same_v_kC1_kB0_, is_same_v_kC1_kB11F8_,
    is_same_v_kC1_kC0_, is_same_v_kC1_kC1_, is_same_v_kC1_kD0100_, is_same_v_kC1_kD0_, is_same_v_kD0100_kA0_,
    is_same_v_kD0100_kA11F8_, is_same_v_kD0100_kA1_, is_same_v_kD0100_kB0100_, is_same_v_kD0100_kB0_,
    is_same_v_kD0100_kB11F8_, is_same_v_kD0100_kC0_, is_same_v_kD0100_kC1_, is_same_v_kD0100_kD0100_,
    is_same_v_kD0100_kD0_, is_same_v_void_kA0_, is_same_v_void_kA11F8_, is_same_v_void_kA1_, is_same_v_void_kB0100_,
    is_same_v_void_kB0_, is_same_v_void_kB11F8_, is_same_v_void_kC0_, is_same_v_void_kC1_, is_same_v_void_kD0100_,
    is_same_v_void_kD0_,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::compiler::turboshaft::operations::{
    FixedArityOperationT, Operation, kA1, kA11F8, kB0100, kB11F8, kC1, kD0, kD0100, opcode_, turboshaft_mask_4d841,
    turboshaft_mask_73b94, turboshaft_value_bf85a, turboshaft_value_fdfc2,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_OpmaskTest;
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
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MyFakeOp {
    pub base: FixedArityOperationT<0, MyFakeOp>,
    pub kind: MyFakeOp_Kind,
    pub value: u16,
}

pub type MyFakeOp_Kind = u16;
pub mod my_fake_op_kind {
    pub const kA: u16 = 0;
    pub const kB: u16 = 1;
    pub const kC: u16 = 0x0100;
    pub const kD: u16 = 0x11F8;
    pub const kE: u16 = 0xFFFF;
}

impl MyFakeOp {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, kind: MyFakeOp_Kind, value: u16) {
        FixedArityOperationT::<0, Self>::ctor::<{ opcode_ }>(this as *mut FixedArityOperationT<0, Self>);
        (*this).kind = kind;
        (*this).value = value;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpmaskTest {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpmaskTest_vtable {
    pub destroy: unsafe fn(*mut OpmaskTest),
    pub delete: unsafe fn(*mut OpmaskTest),
    pub SetUp: unsafe fn(*mut OpmaskTest),
    pub TearDown: unsafe fn(*mut OpmaskTest),
    pub TestBody: unsafe fn(*mut OpmaskTest),
    pub Setup: unsafe fn(*mut OpmaskTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OpmaskTest_VTABLE: rt::Const<(rt::VTable<OpmaskTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OpmaskTest_vtable {
        destroy: OpmaskTest::dtor,
        delete: |p0| unsafe {
            OpmaskTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OpmaskTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const OpmaskTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaskList_kC0_kD0_kA1_kC1_b973 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaskList_kA11F8_kB11F8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaskList_kB11F8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaskList_kD0_kA1_kC1_e668 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaskList_kA1_kC1_kB0100_df65 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaskList_kC1_kB0100_kD0100_kA11F8_kB11F8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaskList_kB0_kC0_kD0_kA1_b192 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaskList_kB0100_kD0100_kA11F8_kB11F8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaskList_kD0100_kA11F8_kB11F8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaskList_kA0_kB0_kC0_kD0_0968 {
    pub _empty: u8,
}

impl MaskList_kC0_kD0_kA1_kC1_b973 {
    #[inline]
    pub unsafe fn Check_kA11F8(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_73b94 },
                    { crate::test_::unittests::copies::src::compiler::turboshaft::operations::value },
                >(&raw const (*op).base.base.base),
                is_same_v_kA11F8_kC0_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kD0_kA1_kC1_e668::Check_kA11F8(op);
    }

    #[inline]
    pub unsafe fn Check_kC1(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_73b94 },
                    { crate::test_::unittests::copies::src::compiler::turboshaft::operations::value },
                >(&raw const (*op).base.base.base),
                is_same_v_kC1_kC0_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kD0_kA1_kC1_e668::Check_kC1(op);
    }

    #[inline]
    pub unsafe fn Check_kB0(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_73b94 },
                    { crate::test_::unittests::copies::src::compiler::turboshaft::operations::value },
                >(&raw const (*op).base.base.base),
                is_same_v_kB0_kC0_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kD0_kA1_kC1_e668::Check_kB0(op);
    }

    #[inline]
    pub unsafe fn Check_kB0100(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_73b94 },
                    { crate::test_::unittests::copies::src::compiler::turboshaft::operations::value },
                >(&raw const (*op).base.base.base),
                is_same_v_kB0100_kC0_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kD0_kA1_kC1_e668::Check_kB0100(op);
    }

    #[inline]
    pub unsafe fn Check_kD0100(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_73b94 },
                    { crate::test_::unittests::copies::src::compiler::turboshaft::operations::value },
                >(&raw const (*op).base.base.base),
                is_same_v_kD0100_kC0_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kD0_kA1_kC1_e668::Check_kD0100(op);
    }

    #[inline]
    pub unsafe fn Check_kA0(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_73b94 },
                    { crate::test_::unittests::copies::src::compiler::turboshaft::operations::value },
                >(&raw const (*op).base.base.base),
                is_same_v_kA0_kC0_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kD0_kA1_kC1_e668::Check_kA0(op);
    }

    #[inline]
    pub unsafe fn Check_void(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_73b94 },
                    { crate::test_::unittests::copies::src::compiler::turboshaft::operations::value },
                >(&raw const (*op).base.base.base),
                is_same_v_void_kC0_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kD0_kA1_kC1_e668::Check_void(op);
    }
}

impl MaskList_kA11F8_kB11F8 {
    #[inline]
    pub unsafe fn Check_kA11F8(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_73b94 },
                    { kA11F8::turboshaft_value_24e9e },
                >(&raw const (*op).base.base.base),
                is_same_v_kA11F8_kA11F8_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kB11F8::Check_kA11F8(op);
    }

    #[inline]
    pub unsafe fn Check_kC1(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_73b94 },
                    { kA11F8::turboshaft_value_24e9e },
                >(&raw const (*op).base.base.base),
                is_same_v_kC1_kA11F8_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kB11F8::Check_kC1(op);
    }

    #[inline]
    pub unsafe fn Check_kB0(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_73b94 },
                    { kA11F8::turboshaft_value_24e9e },
                >(&raw const (*op).base.base.base),
                is_same_v_kB0_kA11F8_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kB11F8::Check_kB0(op);
    }

    #[inline]
    pub unsafe fn Check_kB0100(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_73b94 },
                    { kA11F8::turboshaft_value_24e9e },
                >(&raw const (*op).base.base.base),
                is_same_v_kB0100_kA11F8_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kB11F8::Check_kB0100(op);
    }

    #[inline]
    pub unsafe fn Check_kD0100(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_73b94 },
                    { kA11F8::turboshaft_value_24e9e },
                >(&raw const (*op).base.base.base),
                is_same_v_kD0100_kA11F8_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kB11F8::Check_kD0100(op);
    }

    #[inline]
    pub unsafe fn Check_kA0(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_73b94 },
                    { kA11F8::turboshaft_value_24e9e },
                >(&raw const (*op).base.base.base),
                is_same_v_kA0_kA11F8_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kB11F8::Check_kA0(op);
    }

    #[inline]
    pub unsafe fn Check_void(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_73b94 },
                    { kA11F8::turboshaft_value_24e9e },
                >(&raw const (*op).base.base.base),
                is_same_v_void_kA11F8_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kB11F8::Check_void(op);
    }
}

impl MaskList_kB11F8 {
    #[inline]
    pub unsafe fn Check_kA11F8(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_73b94 },
                    { kB11F8::turboshaft_value_c94ee },
                >(&raw const (*op).base.base.base),
                is_same_v_kA11F8_kB11F8_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn Check_kC1(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_73b94 },
                    { kB11F8::turboshaft_value_c94ee },
                >(&raw const (*op).base.base.base),
                is_same_v_kC1_kB11F8_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn Check_kB0(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_73b94 },
                    { kB11F8::turboshaft_value_c94ee },
                >(&raw const (*op).base.base.base),
                is_same_v_kB0_kB11F8_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn Check_kB0100(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_73b94 },
                    { kB11F8::turboshaft_value_c94ee },
                >(&raw const (*op).base.base.base),
                is_same_v_kB0100_kB11F8_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn Check_kD0100(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_73b94 },
                    { kB11F8::turboshaft_value_c94ee },
                >(&raw const (*op).base.base.base),
                is_same_v_kD0100_kB11F8_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn Check_kA0(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_73b94 },
                    { kB11F8::turboshaft_value_c94ee },
                >(&raw const (*op).base.base.base),
                is_same_v_kA0_kB11F8_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn Check_void(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_73b94 },
                    { kB11F8::turboshaft_value_c94ee },
                >(&raw const (*op).base.base.base),
                is_same_v_void_kB11F8_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
    }
}

impl MaskList_kD0_kA1_kC1_e668 {
    #[inline]
    pub unsafe fn Check_kA11F8(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_73b94 }, { kD0::turboshaft_value_a5c4a }>(
                    &raw const (*op).base.base.base,
                ),
                is_same_v_kA11F8_kD0_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kA1_kC1_kB0100_df65::Check_kA11F8(op);
    }

    #[inline]
    pub unsafe fn Check_kC1(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_73b94 }, { kD0::turboshaft_value_a5c4a }>(
                    &raw const (*op).base.base.base,
                ),
                is_same_v_kC1_kD0_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kA1_kC1_kB0100_df65::Check_kC1(op);
    }

    #[inline]
    pub unsafe fn Check_kB0(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_73b94 }, { kD0::turboshaft_value_a5c4a }>(
                    &raw const (*op).base.base.base,
                ),
                is_same_v_kB0_kD0_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kA1_kC1_kB0100_df65::Check_kB0(op);
    }

    #[inline]
    pub unsafe fn Check_kB0100(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_73b94 }, { kD0::turboshaft_value_a5c4a }>(
                    &raw const (*op).base.base.base,
                ),
                is_same_v_kB0100_kD0_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kA1_kC1_kB0100_df65::Check_kB0100(op);
    }

    #[inline]
    pub unsafe fn Check_kD0100(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_73b94 }, { kD0::turboshaft_value_a5c4a }>(
                    &raw const (*op).base.base.base,
                ),
                is_same_v_kD0100_kD0_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kA1_kC1_kB0100_df65::Check_kD0100(op);
    }

    #[inline]
    pub unsafe fn Check_kA0(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_73b94 }, { kD0::turboshaft_value_a5c4a }>(
                    &raw const (*op).base.base.base,
                ),
                is_same_v_kA0_kD0_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kA1_kC1_kB0100_df65::Check_kA0(op);
    }

    #[inline]
    pub unsafe fn Check_void(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_73b94 }, { kD0::turboshaft_value_a5c4a }>(
                    &raw const (*op).base.base.base,
                ),
                is_same_v_void_kD0_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kA1_kC1_kB0100_df65::Check_void(op);
    }
}

impl MaskList_kA1_kC1_kB0100_df65 {
    #[inline]
    pub unsafe fn Check_kA11F8(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_73b94 }, { kA1::turboshaft_value_a072c }>(
                    &raw const (*op).base.base.base,
                ),
                is_same_v_kA11F8_kA1_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kC1_kB0100_kD0100_kA11F8_kB11F8::Check_kA11F8(op);
    }

    #[inline]
    pub unsafe fn Check_kC1(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_73b94 }, { kA1::turboshaft_value_a072c }>(
                    &raw const (*op).base.base.base,
                ),
                is_same_v_kC1_kA1_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kC1_kB0100_kD0100_kA11F8_kB11F8::Check_kC1(op);
    }

    #[inline]
    pub unsafe fn Check_kB0(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_73b94 }, { kA1::turboshaft_value_a072c }>(
                    &raw const (*op).base.base.base,
                ),
                is_same_v_kB0_kA1_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kC1_kB0100_kD0100_kA11F8_kB11F8::Check_kB0(op);
    }

    #[inline]
    pub unsafe fn Check_kB0100(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_73b94 }, { kA1::turboshaft_value_a072c }>(
                    &raw const (*op).base.base.base,
                ),
                is_same_v_kB0100_kA1_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kC1_kB0100_kD0100_kA11F8_kB11F8::Check_kB0100(op);
    }

    #[inline]
    pub unsafe fn Check_kD0100(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_73b94 }, { kA1::turboshaft_value_a072c }>(
                    &raw const (*op).base.base.base,
                ),
                is_same_v_kD0100_kA1_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kC1_kB0100_kD0100_kA11F8_kB11F8::Check_kD0100(op);
    }

    #[inline]
    pub unsafe fn Check_kA0(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_73b94 }, { kA1::turboshaft_value_a072c }>(
                    &raw const (*op).base.base.base,
                ),
                is_same_v_kA0_kA1_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kC1_kB0100_kD0100_kA11F8_kB11F8::Check_kA0(op);
    }

    #[inline]
    pub unsafe fn Check_void(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_73b94 }, { kA1::turboshaft_value_a072c }>(
                    &raw const (*op).base.base.base,
                ),
                is_same_v_void_kA1_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kC1_kB0100_kD0100_kA11F8_kB11F8::Check_void(op);
    }
}

impl MaskList_kC1_kB0100_kD0100_kA11F8_kB11F8 {
    #[inline]
    pub unsafe fn Check_kA11F8(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_73b94 }, { kC1::turboshaft_value_6adcf }>(
                    &raw const (*op).base.base.base,
                ),
                is_same_v_kA11F8_kC1_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kB0100_kD0100_kA11F8_kB11F8::Check_kA11F8(op);
    }

    #[inline]
    pub unsafe fn Check_kC1(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_73b94 }, { kC1::turboshaft_value_6adcf }>(
                    &raw const (*op).base.base.base,
                ),
                is_same_v_kC1_kC1_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kB0100_kD0100_kA11F8_kB11F8::Check_kC1(op);
    }

    #[inline]
    pub unsafe fn Check_kB0(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_73b94 }, { kC1::turboshaft_value_6adcf }>(
                    &raw const (*op).base.base.base,
                ),
                is_same_v_kB0_kC1_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kB0100_kD0100_kA11F8_kB11F8::Check_kB0(op);
    }

    #[inline]
    pub unsafe fn Check_kB0100(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_73b94 }, { kC1::turboshaft_value_6adcf }>(
                    &raw const (*op).base.base.base,
                ),
                is_same_v_kB0100_kC1_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kB0100_kD0100_kA11F8_kB11F8::Check_kB0100(op);
    }

    #[inline]
    pub unsafe fn Check_kD0100(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_73b94 }, { kC1::turboshaft_value_6adcf }>(
                    &raw const (*op).base.base.base,
                ),
                is_same_v_kD0100_kC1_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kB0100_kD0100_kA11F8_kB11F8::Check_kD0100(op);
    }

    #[inline]
    pub unsafe fn Check_kA0(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_73b94 }, { kC1::turboshaft_value_6adcf }>(
                    &raw const (*op).base.base.base,
                ),
                is_same_v_kA0_kC1_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kB0100_kD0100_kA11F8_kB11F8::Check_kA0(op);
    }

    #[inline]
    pub unsafe fn Check_void(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_73b94 }, { kC1::turboshaft_value_6adcf }>(
                    &raw const (*op).base.base.base,
                ),
                is_same_v_void_kC1_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kB0100_kD0100_kA11F8_kB11F8::Check_void(op);
    }
}

impl MaskList_kB0_kC0_kD0_kA1_b192 {
    #[inline]
    pub unsafe fn Check_kA11F8(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_73b94 }, { turboshaft_value_bf85a }>(
                    &raw const (*op).base.base.base,
                ),
                is_same_v_kA11F8_kB0_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kC0_kD0_kA1_kC1_b973::Check_kA11F8(op);
    }

    #[inline]
    pub unsafe fn Check_kC1(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_73b94 }, { turboshaft_value_bf85a }>(
                    &raw const (*op).base.base.base,
                ),
                is_same_v_kC1_kB0_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kC0_kD0_kA1_kC1_b973::Check_kC1(op);
    }

    #[inline]
    pub unsafe fn Check_kB0(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_73b94 }, { turboshaft_value_bf85a }>(
                    &raw const (*op).base.base.base,
                ),
                is_same_v_kB0_kB0_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kC0_kD0_kA1_kC1_b973::Check_kB0(op);
    }

    #[inline]
    pub unsafe fn Check_kB0100(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_73b94 }, { turboshaft_value_bf85a }>(
                    &raw const (*op).base.base.base,
                ),
                is_same_v_kB0100_kB0_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kC0_kD0_kA1_kC1_b973::Check_kB0100(op);
    }

    #[inline]
    pub unsafe fn Check_kD0100(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_73b94 }, { turboshaft_value_bf85a }>(
                    &raw const (*op).base.base.base,
                ),
                is_same_v_kD0100_kB0_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kC0_kD0_kA1_kC1_b973::Check_kD0100(op);
    }

    #[inline]
    pub unsafe fn Check_kA0(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_73b94 }, { turboshaft_value_bf85a }>(
                    &raw const (*op).base.base.base,
                ),
                is_same_v_kA0_kB0_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kC0_kD0_kA1_kC1_b973::Check_kA0(op);
    }

    #[inline]
    pub unsafe fn Check_void(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_73b94 }, { turboshaft_value_bf85a }>(
                    &raw const (*op).base.base.base,
                ),
                is_same_v_void_kB0_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kC0_kD0_kA1_kC1_b973::Check_void(op);
    }
}

impl MaskList_kB0100_kD0100_kA11F8_kB11F8 {
    #[inline]
    pub unsafe fn Check_kA11F8(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_73b94 },
                    { kB0100::turboshaft_value_b0af6 },
                >(&raw const (*op).base.base.base),
                is_same_v_kA11F8_kB0100_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kD0100_kA11F8_kB11F8::Check_kA11F8(op);
    }

    #[inline]
    pub unsafe fn Check_kC1(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_73b94 },
                    { kB0100::turboshaft_value_b0af6 },
                >(&raw const (*op).base.base.base),
                is_same_v_kC1_kB0100_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kD0100_kA11F8_kB11F8::Check_kC1(op);
    }

    #[inline]
    pub unsafe fn Check_kB0(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_73b94 },
                    { kB0100::turboshaft_value_b0af6 },
                >(&raw const (*op).base.base.base),
                is_same_v_kB0_kB0100_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kD0100_kA11F8_kB11F8::Check_kB0(op);
    }

    #[inline]
    pub unsafe fn Check_kB0100(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_73b94 },
                    { kB0100::turboshaft_value_b0af6 },
                >(&raw const (*op).base.base.base),
                is_same_v_kB0100_kB0100_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kD0100_kA11F8_kB11F8::Check_kB0100(op);
    }

    #[inline]
    pub unsafe fn Check_kD0100(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_73b94 },
                    { kB0100::turboshaft_value_b0af6 },
                >(&raw const (*op).base.base.base),
                is_same_v_kD0100_kB0100_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kD0100_kA11F8_kB11F8::Check_kD0100(op);
    }

    #[inline]
    pub unsafe fn Check_kA0(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_73b94 },
                    { kB0100::turboshaft_value_b0af6 },
                >(&raw const (*op).base.base.base),
                is_same_v_kA0_kB0100_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kD0100_kA11F8_kB11F8::Check_kA0(op);
    }

    #[inline]
    pub unsafe fn Check_void(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_73b94 },
                    { kB0100::turboshaft_value_b0af6 },
                >(&raw const (*op).base.base.base),
                is_same_v_void_kB0100_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kD0100_kA11F8_kB11F8::Check_void(op);
    }
}

impl MaskList_kD0100_kA11F8_kB11F8 {
    #[inline]
    pub unsafe fn Check_kA11F8(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_73b94 },
                    { kD0100::turboshaft_value_6587e },
                >(&raw const (*op).base.base.base),
                is_same_v_kA11F8_kD0100_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kA11F8_kB11F8::Check_kA11F8(op);
    }

    #[inline]
    pub unsafe fn Check_kC1(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_73b94 },
                    { kD0100::turboshaft_value_6587e },
                >(&raw const (*op).base.base.base),
                is_same_v_kC1_kD0100_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kA11F8_kB11F8::Check_kC1(op);
    }

    #[inline]
    pub unsafe fn Check_kB0(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_73b94 },
                    { kD0100::turboshaft_value_6587e },
                >(&raw const (*op).base.base.base),
                is_same_v_kB0_kD0100_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kA11F8_kB11F8::Check_kB0(op);
    }

    #[inline]
    pub unsafe fn Check_kB0100(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_73b94 },
                    { kD0100::turboshaft_value_6587e },
                >(&raw const (*op).base.base.base),
                is_same_v_kB0100_kD0100_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kA11F8_kB11F8::Check_kB0100(op);
    }

    #[inline]
    pub unsafe fn Check_kD0100(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_73b94 },
                    { kD0100::turboshaft_value_6587e },
                >(&raw const (*op).base.base.base),
                is_same_v_kD0100_kD0100_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kA11F8_kB11F8::Check_kD0100(op);
    }

    #[inline]
    pub unsafe fn Check_kA0(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_73b94 },
                    { kD0100::turboshaft_value_6587e },
                >(&raw const (*op).base.base.base),
                is_same_v_kA0_kD0100_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kA11F8_kB11F8::Check_kA0(op);
    }

    #[inline]
    pub unsafe fn Check_void(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_73b94 },
                    { kD0100::turboshaft_value_6587e },
                >(&raw const (*op).base.base.base),
                is_same_v_void_kD0100_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kA11F8_kB11F8::Check_void(op);
    }
}

impl MaskList_kA0_kB0_kC0_kD0_0968 {
    #[inline]
    pub unsafe fn Check_kA11F8(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_73b94 }, { turboshaft_value_fdfc2 }>(
                    &raw const (*op).base.base.base,
                ),
                is_same_v_kA11F8_kA0_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kB0_kC0_kD0_kA1_b192::Check_kA11F8(op);
    }

    #[inline]
    pub unsafe fn Check_kC1(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_73b94 }, { turboshaft_value_fdfc2 }>(
                    &raw const (*op).base.base.base,
                ),
                is_same_v_kC1_kA0_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kB0_kC0_kD0_kA1_b192::Check_kC1(op);
    }

    #[inline]
    pub unsafe fn Check_kB0(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_73b94 }, { turboshaft_value_fdfc2 }>(
                    &raw const (*op).base.base.base,
                ),
                is_same_v_kB0_kA0_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kB0_kC0_kD0_kA1_b192::Check_kB0(op);
    }

    #[inline]
    pub unsafe fn Check_kB0100(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_73b94 }, { turboshaft_value_fdfc2 }>(
                    &raw const (*op).base.base.base,
                ),
                is_same_v_kB0100_kA0_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kB0_kC0_kD0_kA1_b192::Check_kB0100(op);
    }

    #[inline]
    pub unsafe fn Check_kD0100(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_73b94 }, { turboshaft_value_fdfc2 }>(
                    &raw const (*op).base.base.base,
                ),
                is_same_v_kD0100_kA0_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kB0_kC0_kD0_kA1_b192::Check_kD0100(op);
    }

    #[inline]
    pub unsafe fn Check_kA0(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_73b94 }, { turboshaft_value_fdfc2 }>(
                    &raw const (*op).base.base.base,
                ),
                is_same_v_kA0_kA0_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kB0_kC0_kD0_kA1_b192::Check_kA0(op);
    }

    #[inline]
    pub unsafe fn Check_void(op: *const MyFakeOp) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"op.template Is<Head>()".as_ptr(),
                c"(std::is_same_v<Expected, Head>)".as_ptr(),
                &Operation::turboshaft_Is_const_1005_782df::<{ turboshaft_mask_73b94 }, { turboshaft_value_fdfc2 }>(
                    &raw const (*op).base.base.base,
                ),
                is_same_v_void_kA0_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MaskList_kB0_kC0_kD0_kA1_b192::Check_void(op);
    }
}

pub unsafe fn Check_kA11F8(op: *const MyFakeOp) { MaskList_kA0_kB0_kC0_kD0_0968::Check_kA11F8(op); }

pub unsafe fn Check_kC1(op: *const MyFakeOp) { MaskList_kA0_kB0_kC0_kD0_0968::Check_kC1(op); }

pub unsafe fn Check_kB0(op: *const MyFakeOp) { MaskList_kA0_kB0_kC0_kD0_0968::Check_kB0(op); }

pub unsafe fn Check_kB0100(op: *const MyFakeOp) { MaskList_kA0_kB0_kC0_kD0_0968::Check_kB0100(op); }

pub unsafe fn Check_kD0100(op: *const MyFakeOp) { MaskList_kA0_kB0_kC0_kD0_0968::Check_kD0100(op); }

pub unsafe fn Check_kA0(op: *const MyFakeOp) { MaskList_kA0_kB0_kC0_kD0_0968::Check_kA0(op); }

pub unsafe fn Check_void(op: *const MyFakeOp) { MaskList_kA0_kB0_kC0_kD0_0968::Check_void(op); }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpmaskTest_FullMask_Test {
    pub base: OpmaskTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpmaskTest_FullMask_Test_vtable {
    pub destroy: unsafe fn(*mut OpmaskTest_FullMask_Test),
    pub delete: unsafe fn(*mut OpmaskTest_FullMask_Test),
    pub SetUp: unsafe fn(*mut OpmaskTest_FullMask_Test),
    pub TearDown: unsafe fn(*mut OpmaskTest_FullMask_Test),
    pub TestBody: unsafe fn(*mut OpmaskTest_FullMask_Test),
    pub Setup: unsafe fn(*mut OpmaskTest_FullMask_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OpmaskTest_FullMask_Test_VTABLE: rt::Const<(rt::VTable<OpmaskTest_FullMask_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OpmaskTest_FullMask_Test_vtable {
            destroy: OpmaskTest_FullMask_Test::dtor,
            delete: |p0| unsafe {
                OpmaskTest_FullMask_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: OpmaskTest_FullMask_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl OpmaskTest_FullMask_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        OpmaskTest::ctor(this as *mut OpmaskTest);
        (*this).base.base.vptr = &raw const OpmaskTest_FullMask_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(op_A0, MyFakeOp);
        MyFakeOp::ctor(op_A0, my_fake_op_kind::kA, 0);
        Check_kA0(op_A0);
        rt::local!(op_B0, MyFakeOp);
        MyFakeOp::ctor(op_B0, my_fake_op_kind::kB, 0);
        Check_kB0(op_B0);
        rt::local!(op_C1, MyFakeOp);
        MyFakeOp::ctor(op_C1, my_fake_op_kind::kC, 1);
        Check_kC1(op_C1);
        rt::local!(op_B0100, MyFakeOp);
        MyFakeOp::ctor(op_B0100, my_fake_op_kind::kB, 0x0100);
        Check_kB0100(op_B0100);
        rt::local!(op_D0100, MyFakeOp);
        MyFakeOp::ctor(op_D0100, my_fake_op_kind::kD, 0x0100);
        Check_kD0100(op_D0100);
        rt::local!(op_A11F8, MyFakeOp);
        MyFakeOp::ctor(op_A11F8, my_fake_op_kind::kA, 0x11F8);
        Check_kA11F8(op_A11F8);
        // Ops that should not match any mask.
        rt::local!(op_other1, MyFakeOp);
        MyFakeOp::ctor(op_other1, my_fake_op_kind::kE, 0);
        Check_void(op_other1);
        rt::local!(op_other2, MyFakeOp);
        MyFakeOp::ctor(op_other2, my_fake_op_kind::kE, 0x11F8);
        Check_void(op_other2);
        rt::local!(op_other3, MyFakeOp);
        MyFakeOp::ctor(op_other3, my_fake_op_kind::kA, 2);
        Check_void(op_other3);
        rt::local!(op_other4, MyFakeOp);
        MyFakeOp::ctor(op_other4, my_fake_op_kind::kD, 0xF811);
        Check_void(op_other4);
        rt::local!(op_other5, MyFakeOp);
        MyFakeOp::ctor(op_other5, my_fake_op_kind::kA, 0x0100);
        Check_void(op_other5);
    }
}

pub static OpmaskTest_FullMask_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OpmaskTest_FullMask_Test_test_info_() {
    *OpmaskTest_FullMask_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7c43);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OpmaskTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FullMask".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    80,
                );
                t_2.live()
            },
            GetTypeId_OpmaskTest(),
            SuiteApiResolver::<OpmaskTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                80,
            ),
            SuiteApiResolver::<OpmaskTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                80,
            ),
            unique_ptr_7c43::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<OpmaskTest_FullMask_Test>>(TestFactoryImpl::<
                    OpmaskTest_FullMask_Test,
                >::internal_new_b4ada(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OpmaskTest_FullMask_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { OpmaskTest::dtor(this as *mut OpmaskTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpmaskTest_PartialMask_Test {
    pub base: OpmaskTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpmaskTest_PartialMask_Test_vtable {
    pub destroy: unsafe fn(*mut OpmaskTest_PartialMask_Test),
    pub delete: unsafe fn(*mut OpmaskTest_PartialMask_Test),
    pub SetUp: unsafe fn(*mut OpmaskTest_PartialMask_Test),
    pub TearDown: unsafe fn(*mut OpmaskTest_PartialMask_Test),
    pub TestBody: unsafe fn(*mut OpmaskTest_PartialMask_Test),
    pub Setup: unsafe fn(*mut OpmaskTest_PartialMask_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OpmaskTest_PartialMask_Test_VTABLE: rt::Const<(rt::VTable<OpmaskTest_PartialMask_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OpmaskTest_PartialMask_Test_vtable {
            destroy: OpmaskTest_PartialMask_Test::dtor,
            delete: |p0| unsafe {
                OpmaskTest_PartialMask_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: OpmaskTest_PartialMask_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl OpmaskTest_PartialMask_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        OpmaskTest::ctor(this as *mut OpmaskTest);
        (*this).base.base.vptr = &raw const OpmaskTest_PartialMask_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::local!(t_1, [i32; 6]);
            *(t_1 as *mut i32) = 0;
            *(t_1 as *mut i32).add(1) = 1;
            *(t_1 as *mut i32).add(2) = 2;
            *(t_1 as *mut i32).add(3) = 0x0100;
            *(t_1 as *mut i32).add(4) = 0x0101;
            *(t_1 as *mut i32).add(5) = 0x11F8;
            let range_1 = initializer_list::<i32> { __begin_: t_1 as *const i32, __size_: 6 };
            for at_1 in rt::each(range_1.begin(), range_1.end()) {
                let v = *at_1 as u16;
                rt::local!(op, MyFakeOp);
                MyFakeOp::ctor(op, my_fake_op_kind::kA, v);
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Operation::turboshaft_Is_const_1005_782df::<
                            { turboshaft_mask_4d841 },
                            { turboshaft_value_fdfc2 },
                        >(
                            &raw const (*op).base.base.base
                        )),
                        expected_result: true,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_5, basic_string<i8>);
                            rt::temp!(t_4, AssertHelper);
                            Message::ctor(t_2.p());
                            let a_3 = t_2.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_4.p(),
                                TestPartResult::kFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                                    __size_: 59,
                                    _of: std::marker::PhantomData,
                                },
                                115,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_5.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"op.Is<kA>()".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_5.live()
                                }),
                            );
                            AssertHelper::op_assign(t_4.live(), a_3);
                        }
                        return;
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Operation::turboshaft_Is_const_1005_782df::<
                            { turboshaft_mask_4d841 },
                            { crate::test_::unittests::copies::src::compiler::turboshaft::operations::value },
                        >(
                            &raw const (*op).base.base.base
                        )),
                        expected_result: false,
                    };
                    let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_6, Message);
                            rt::temp!(t_9, basic_string<i8>);
                            rt::temp!(t_8, AssertHelper);
                            Message::ctor(t_6.p());
                            let a_7 = t_6.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_8.p(),
                                TestPartResult::kFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                                    __size_: 59,
                                    _of: std::marker::PhantomData,
                                },
                                116,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_9.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"op.Is<kC>()".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_9.live()
                                }),
                            );
                            AssertHelper::op_assign(t_8.live(), a_7);
                        }
                        return;
                    }
                }
            }
        }
        {
            rt::local!(t_10, [i32; 6]);
            *(t_10 as *mut i32) = 0;
            *(t_10 as *mut i32).add(1) = 1;
            *(t_10 as *mut i32).add(2) = 2;
            *(t_10 as *mut i32).add(3) = 0x0100;
            *(t_10 as *mut i32).add(4) = 0x0101;
            *(t_10 as *mut i32).add(5) = 0x11F8;
            let range_2 = initializer_list::<i32> { __begin_: t_10 as *const i32, __size_: 6 };
            for at_2 in rt::each(range_2.begin(), range_2.end()) {
                let v = *at_2 as u16;
                rt::local!(op, MyFakeOp);
                MyFakeOp::ctor(op, my_fake_op_kind::kC, v);
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Operation::turboshaft_Is_const_1005_782df::<
                            { turboshaft_mask_4d841 },
                            { turboshaft_value_fdfc2 },
                        >(
                            &raw const (*op).base.base.base
                        )),
                        expected_result: false,
                    };
                    let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_11, Message);
                            rt::temp!(t_14, basic_string<i8>);
                            rt::temp!(t_13, AssertHelper);
                            Message::ctor(t_11.p());
                            let a_12 = t_11.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_13.p(),
                                TestPartResult::kFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                                    __size_: 59,
                                    _of: std::marker::PhantomData,
                                },
                                121,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_14.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"op.Is<kA>()".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_14.live()
                                }),
                            );
                            AssertHelper::op_assign(t_13.live(), a_12);
                        }
                        return;
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Operation::turboshaft_Is_const_1005_782df::<
                            { turboshaft_mask_4d841 },
                            { crate::test_::unittests::copies::src::compiler::turboshaft::operations::value },
                        >(
                            &raw const (*op).base.base.base
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_15, Message);
                            rt::temp!(t_18, basic_string<i8>);
                            rt::temp!(t_17, AssertHelper);
                            Message::ctor(t_15.p());
                            let a_16 = t_15.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_17.p(),
                                TestPartResult::kFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                                    __size_: 59,
                                    _of: std::marker::PhantomData,
                                },
                                122,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_18.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"op.Is<kC>()".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_18.live()
                                }),
                            );
                            AssertHelper::op_assign(t_17.live(), a_16);
                        }
                        return;
                    }
                }
            }
        }
    }
}

pub static OpmaskTest_PartialMask_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OpmaskTest_PartialMask_Test_test_info_() {
    *OpmaskTest_PartialMask_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5f42);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OpmaskTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PartialMask".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    112,
                );
                t_2.live()
            },
            GetTypeId_OpmaskTest(),
            SuiteApiResolver::<OpmaskTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                112,
            ),
            SuiteApiResolver::<OpmaskTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                112,
            ),
            unique_ptr_5f42::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<OpmaskTest_PartialMask_Test>>(TestFactoryImpl::<
                    OpmaskTest_PartialMask_Test,
                >::internal_new_d3f11(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OpmaskTest_PartialMask_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { OpmaskTest::dtor(this as *mut OpmaskTest); }
}
