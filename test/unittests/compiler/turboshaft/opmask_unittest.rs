// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/opmask-unittest.cc

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{UniquePtrOpmaskTestFullMaskTest, UniquePtrOpmaskTestPartialMaskTest, allocator, make_unique};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::type_traits::{
    IsSameV, IsSameV_10, IsSameV_2, IsSameV_3, IsSameV_4, IsSameV_5, IsSameV_6, IsSameV_7, IsSameV_8, IsSameV_9,
};
use crate::src::compiler::turboshaft::operations::{
    FixedArityOperationT, OPERATION_T_OPCODE, OP_MASK_T_MASK_18446744069414584575, OP_MASK_T_MASK_281470681743615,
    OP_MASK_T_VALUE_4294967378, OP_MASK_T_VALUE_82, OpMaskT1294784892869017682, OpMaskT1294784897163984978,
    OpMaskT19756849561682, OpMaskT281474976710738, OpMaskT282574488338514, OpMaskT4294967378MyFakeOp,
    OpMaskT72057598332895314, OpMaskT72077350887489618, OpMaskT82_18446744069414584575, Operation,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::operations::OP_MASK_T_VALUE;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_opmask_test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MyFakeOp {
    pub base: FixedArityOperationT<0, MyFakeOp>,
    pub kind: MyFakeOpKind,
    pub value: u16,
}

#[repr(u16)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MyFakeOpKind {
    A = 0,
    B = 1,
    C = 0x0100,
    D = 0x11F8,
    E = 0xFFFF,
}

impl MyFakeOp {
    #[inline]
    pub unsafe fn construct(this: *mut Self, kind: MyFakeOpKind, value: u16) {
        FixedArityOperationT::<0, Self>::construct::<{ OPERATION_T_OPCODE as u8 }>(
            this as *mut FixedArityOperationT<0, Self>,
        );
        (*this).kind = kind;
        (*this).value = value;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpmaskTest {
    pub base: Test,
}

impl OpmaskTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const OPMASK_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpmaskTestVtable {
    pub destroy: unsafe fn(*mut OpmaskTest),
    pub delete: unsafe fn(*mut OpmaskTest),
    pub set_up: unsafe fn(*mut OpmaskTest),
    pub tear_down: unsafe fn(*mut OpmaskTest),
    pub test_body: unsafe fn(*mut OpmaskTest),
    pub setup: unsafe fn(*mut OpmaskTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OPMASK_TEST_VTABLE: rt::Const<(rt::VTable<OpmaskTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OpmaskTestVtable {
        destroy: OpmaskTest::destroy,
        delete: |p0| unsafe {
            OpmaskTest::destroy(p0);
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
pub struct MaskListC0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaskListA11F8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaskListB11F8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaskListD0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaskListA1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaskListC1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaskListB0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaskListB0100 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaskListD0100 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaskListA0 {
    pub _empty: u8,
}

impl MaskListC0 {
    #[inline]
    pub unsafe fn check<Expected: Copy>(op: *const MyFakeOp)
    where
        Expected: IsSameV_8 + IsSameV_7 + IsSameV_6 + IsSameV_5 + IsSameV_4 + IsSameV_3 + IsSameV_2 + IsSameV,
    {
        assert_eq_2!(
            &Operation::is_op_mask_t::<{ OP_MASK_T_MASK_18446744069414584575 }, { OP_MASK_T_VALUE }>(
                &raw const (*op).base.base.base
            ),
            <Expected as IsSameV_8>::value().p()
        );
        MaskListD0::check::<Expected>(op);
    }
}

impl MaskListA11F8 {
    #[inline]
    pub unsafe fn check<Expected: Copy>(op: *const MyFakeOp)
    where
        Expected: IsSameV_2 + IsSameV,
    {
        assert_eq_2!(
            &Operation::is_op_mask_t::<{ OP_MASK_T_MASK_18446744069414584575 }, { OpMaskT1294784892869017682::VALUE }>(
                &raw const (*op).base.base.base
            ),
            <Expected as IsSameV_2>::value().p()
        );
        MaskListB11F8::check::<Expected>(op);
    }
}

impl MaskListB11F8 {
    #[inline]
    pub unsafe fn check<Expected: Copy>(op: *const MyFakeOp)
    where
        Expected: IsSameV,
    {
        assert_eq_2!(
            &Operation::is_op_mask_t::<{ OP_MASK_T_MASK_18446744069414584575 }, { OpMaskT1294784897163984978::VALUE }>(
                &raw const (*op).base.base.base
            ),
            <Expected as IsSameV>::value().p()
        );
    }
}

impl MaskListD0 {
    #[inline]
    pub unsafe fn check<Expected: Copy>(op: *const MyFakeOp)
    where
        Expected: IsSameV_7 + IsSameV_6 + IsSameV_5 + IsSameV_4 + IsSameV_3 + IsSameV_2 + IsSameV,
    {
        assert_eq_2!(
            &Operation::is_op_mask_t::<{ OP_MASK_T_MASK_18446744069414584575 }, { OpMaskT19756849561682::VALUE }>(
                &raw const (*op).base.base.base
            ),
            <Expected as IsSameV_7>::value().p()
        );
        MaskListA1::check::<Expected>(op);
    }
}

impl MaskListA1 {
    #[inline]
    pub unsafe fn check<Expected: Copy>(op: *const MyFakeOp)
    where
        Expected: IsSameV_6 + IsSameV_5 + IsSameV_4 + IsSameV_3 + IsSameV_2 + IsSameV,
    {
        assert_eq_2!(
            &Operation::is_op_mask_t::<{ OP_MASK_T_MASK_18446744069414584575 }, { OpMaskT281474976710738::VALUE }>(
                &raw const (*op).base.base.base
            ),
            <Expected as IsSameV_6>::value().p()
        );
        MaskListC1::check::<Expected>(op);
    }
}

impl MaskListC1 {
    #[inline]
    pub unsafe fn check<Expected: Copy>(op: *const MyFakeOp)
    where
        Expected: IsSameV_5 + IsSameV_4 + IsSameV_3 + IsSameV_2 + IsSameV,
    {
        assert_eq_2!(
            &Operation::is_op_mask_t::<{ OP_MASK_T_MASK_18446744069414584575 }, { OpMaskT282574488338514::VALUE }>(
                &raw const (*op).base.base.base
            ),
            <Expected as IsSameV_5>::value().p()
        );
        MaskListB0100::check::<Expected>(op);
    }
}

impl MaskListB0 {
    #[inline]
    pub unsafe fn check<Expected: Copy>(op: *const MyFakeOp)
    where
        Expected:
            IsSameV_9 + IsSameV_8 + IsSameV_7 + IsSameV_6 + IsSameV_5 + IsSameV_4 + IsSameV_3 + IsSameV_2 + IsSameV,
    {
        assert_eq_2!(
            &Operation::is_op_mask_t::<{ OP_MASK_T_MASK_18446744069414584575 }, { OP_MASK_T_VALUE_4294967378 }>(
                &raw const (*op).base.base.base
            ),
            <Expected as IsSameV_9>::value().p()
        );
        MaskListC0::check::<Expected>(op);
    }
}

impl MaskListB0100 {
    #[inline]
    pub unsafe fn check<Expected: Copy>(op: *const MyFakeOp)
    where
        Expected: IsSameV_4 + IsSameV_3 + IsSameV_2 + IsSameV,
    {
        assert_eq_2!(
            &Operation::is_op_mask_t::<{ OP_MASK_T_MASK_18446744069414584575 }, { OpMaskT72057598332895314::VALUE }>(
                &raw const (*op).base.base.base
            ),
            <Expected as IsSameV_4>::value().p()
        );
        MaskListD0100::check::<Expected>(op);
    }
}

impl MaskListD0100 {
    #[inline]
    pub unsafe fn check<Expected: Copy>(op: *const MyFakeOp)
    where
        Expected: IsSameV_3 + IsSameV_2 + IsSameV,
    {
        assert_eq_2!(
            &Operation::is_op_mask_t::<{ OP_MASK_T_MASK_18446744069414584575 }, { OpMaskT72077350887489618::VALUE }>(
                &raw const (*op).base.base.base
            ),
            <Expected as IsSameV_3>::value().p()
        );
        MaskListA11F8::check::<Expected>(op);
    }
}

impl MaskListA0 {
    #[inline]
    pub unsafe fn check<Expected: Copy>(op: *const MyFakeOp)
    where
        Expected: IsSameV_10
            + IsSameV_9
            + IsSameV_8
            + IsSameV_7
            + IsSameV_6
            + IsSameV_5
            + IsSameV_4
            + IsSameV_3
            + IsSameV_2
            + IsSameV,
    {
        assert_eq_2!(
            &Operation::is_op_mask_t::<{ OP_MASK_T_MASK_18446744069414584575 }, { OP_MASK_T_VALUE_82 }>(
                &raw const (*op).base.base.base
            ),
            <Expected as IsSameV_10>::value().p()
        );
        MaskListB0::check::<Expected>(op);
    }
}

pub unsafe fn check<Expected: Copy>(op: *const MyFakeOp)
where
    Expected: IsSameV_10
        + IsSameV_9
        + IsSameV_8
        + IsSameV_7
        + IsSameV_6
        + IsSameV_5
        + IsSameV_4
        + IsSameV_3
        + IsSameV_2
        + IsSameV,
{
    MaskListA0::check::<Expected>(op);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpmaskTestFullMaskTest {
    pub base: OpmaskTest,
}

impl OpmaskTestFullMaskTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(op_a0 = MyFakeOp::construct(MyFakeOpKind::A, 0));
        check::<OpMaskT82_18446744069414584575>(op_a0);
        rt::local!(op_b0 = MyFakeOp::construct(MyFakeOpKind::B, 0));
        check::<OpMaskT4294967378MyFakeOp>(op_b0);
        rt::local!(op_c1 = MyFakeOp::construct(MyFakeOpKind::C, 1));
        check::<OpMaskT282574488338514>(op_c1);
        rt::local!(op_b0100 = MyFakeOp::construct(MyFakeOpKind::B, 0x0100));
        check::<OpMaskT72057598332895314>(op_b0100);
        rt::local!(op_d0100 = MyFakeOp::construct(MyFakeOpKind::D, 0x0100));
        check::<OpMaskT72077350887489618>(op_d0100);
        rt::local!(op_a11_f8 = MyFakeOp::construct(MyFakeOpKind::A, 0x11F8));
        check::<OpMaskT1294784892869017682>(op_a11_f8);
        // Ops that should not match any mask.
        rt::local!(op_other1 = MyFakeOp::construct(MyFakeOpKind::E, 0));
        check::<()>(op_other1);
        rt::local!(op_other2 = MyFakeOp::construct(MyFakeOpKind::E, 0x11F8));
        check::<()>(op_other2);
        rt::local!(op_other3 = MyFakeOp::construct(MyFakeOpKind::A, 2));
        check::<()>(op_other3);
        rt::local!(op_other4 = MyFakeOp::construct(MyFakeOpKind::D, 0xF811));
        check::<()>(op_other4);
        rt::local!(op_other5 = MyFakeOp::construct(MyFakeOpKind::A, 0x0100));
        check::<()>(op_other5);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOpmaskTestFullMaskTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OpmaskTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FullMask".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_opmask_test(),
            SuiteApiResolver::<OpmaskTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                80,
            ),
            SuiteApiResolver::<OpmaskTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                80,
            ),
            UniquePtrOpmaskTestFullMaskTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OpmaskTestFullMaskTest>>(TestFactoryImplVtable::<
                    OpmaskTestFullMaskTest,
                >::new_opmask_test_full_mask_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OpmaskTestFullMaskTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        OpmaskTest::construct(this as *mut OpmaskTest);
        (*this).base.base.vptr = &raw const OPMASK_TEST_FULL_MASK_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { OpmaskTest::destroy(this as *mut OpmaskTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpmaskTestFullMaskTestVtable {
    pub destroy: unsafe fn(*mut OpmaskTestFullMaskTest),
    pub delete: unsafe fn(*mut OpmaskTestFullMaskTest),
    pub set_up: unsafe fn(*mut OpmaskTestFullMaskTest),
    pub tear_down: unsafe fn(*mut OpmaskTestFullMaskTest),
    pub test_body: unsafe fn(*mut OpmaskTestFullMaskTest),
    pub setup: unsafe fn(*mut OpmaskTestFullMaskTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OPMASK_TEST_FULL_MASK_TEST_VTABLE: rt::Const<(rt::VTable<OpmaskTestFullMaskTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OpmaskTestFullMaskTestVtable {
            destroy: OpmaskTestFullMaskTest::destroy,
            delete: |p0| unsafe {
                OpmaskTestFullMaskTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: OpmaskTestFullMaskTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpmaskTestPartialMaskTest {
    pub base: OpmaskTest,
}

impl OpmaskTestPartialMaskTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::local!(t, [i32; 6]);
            *(t as *mut i32) = 0;
            *(t as *mut i32).add(1) = 1;
            *(t as *mut i32).add(2) = 2;
            *(t as *mut i32).add(3) = 0x0100;
            *(t as *mut i32).add(4) = 0x0101;
            *(t as *mut i32).add(5) = 0x11F8;
            let range = initializer_list::<i32> { __begin: t as *const i32, __size: 6 };
            for at_1 in rt::each(range.begin(), range.end()) {
                let v = *at_1 as u16;
                rt::local!(op = MyFakeOp::construct(MyFakeOpKind::A, v));
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(Operation::is_op_mask_t::<
                                { OP_MASK_T_MASK_281470681743615 },
                                { OP_MASK_T_VALUE_82 },
                            >(
                                &raw const (*op).base.base.base
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_3, basic_string<i8>);
                            rt::temp!(t_4, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_4.p(),
                                TestPartResultType::FatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                                    __size: 59,
                                    _of: std::marker::PhantomData,
                                },
                                115,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_3.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"op.Is<kA>()".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_3.live()
                                }),
                            );
                            AssertHelper::assign(t_4.live(), a);
                        }
                        return;
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(Operation::is_op_mask_t::<
                                { OP_MASK_T_MASK_281470681743615 },
                                { OP_MASK_T_VALUE },
                            >(
                                &raw const (*op).base.base.base
                            )),
                            expected_result: false
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_3, basic_string<i8>);
                            rt::temp!(t_4, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_4.p(),
                                TestPartResultType::FatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                                    __size: 59,
                                    _of: std::marker::PhantomData,
                                },
                                116,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_3.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"op.Is<kC>()".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_3.live()
                                }),
                            );
                            AssertHelper::assign(t_4.live(), a);
                        }
                        return;
                    }
                }
            }
        }
        {
            rt::local!(t, [i32; 6]);
            *(t as *mut i32) = 0;
            *(t as *mut i32).add(1) = 1;
            *(t as *mut i32).add(2) = 2;
            *(t as *mut i32).add(3) = 0x0100;
            *(t as *mut i32).add(4) = 0x0101;
            *(t as *mut i32).add(5) = 0x11F8;
            let range = initializer_list::<i32> { __begin: t as *const i32, __size: 6 };
            for at_2 in rt::each(range.begin(), range.end()) {
                let v = *at_2 as u16;
                rt::local!(op = MyFakeOp::construct(MyFakeOpKind::C, v));
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(Operation::is_op_mask_t::<
                                { OP_MASK_T_MASK_281470681743615 },
                                { OP_MASK_T_VALUE_82 },
                            >(
                                &raw const (*op).base.base.base
                            )),
                            expected_result: false
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_3, basic_string<i8>);
                            rt::temp!(t_4, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_4.p(),
                                TestPartResultType::FatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                                    __size: 59,
                                    _of: std::marker::PhantomData,
                                },
                                121,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_3.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"op.Is<kA>()".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_3.live()
                                }),
                            );
                            AssertHelper::assign(t_4.live(), a);
                        }
                        return;
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(Operation::is_op_mask_t::<
                                { OP_MASK_T_MASK_281470681743615 },
                                { OP_MASK_T_VALUE },
                            >(
                                &raw const (*op).base.base.base
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_3, basic_string<i8>);
                            rt::temp!(t_4, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_4.p(),
                                TestPartResultType::FatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                                    __size: 59,
                                    _of: std::marker::PhantomData,
                                },
                                122,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_3.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"op.Is<kC>()".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_3.live()
                                }),
                            );
                            AssertHelper::assign(t_4.live(), a);
                        }
                        return;
                    }
                }
            }
        }
    }
}

pub static OPMASK_TEST_PARTIAL_MASK_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_opmask_test_partial_mask_test_test_info() {
    *OPMASK_TEST_PARTIAL_MASK_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrOpmaskTestPartialMaskTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"OpmaskTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"PartialMask".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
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
                get_type_id_opmask_test(),
                SuiteApiResolver::<OpmaskTest>::get_set_up_case_or_suite(
                    c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                    112,
                ),
                SuiteApiResolver::<OpmaskTest>::get_tear_down_case_or_suite(
                    c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".as_ptr(),
                    112,
                ),
                UniquePtrOpmaskTestPartialMaskTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<OpmaskTestPartialMaskTest>>(
                        TestFactoryImplVtable::<OpmaskTestPartialMaskTest>::new_opmask_test_partial_mask_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl OpmaskTestPartialMaskTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        OpmaskTest::construct(this as *mut OpmaskTest);
        (*this).base.base.vptr = &raw const OPMASK_TEST_PARTIAL_MASK_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { OpmaskTest::destroy(this as *mut OpmaskTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpmaskTestPartialMaskTestVtable {
    pub destroy: unsafe fn(*mut OpmaskTestPartialMaskTest),
    pub delete: unsafe fn(*mut OpmaskTestPartialMaskTest),
    pub set_up: unsafe fn(*mut OpmaskTestPartialMaskTest),
    pub tear_down: unsafe fn(*mut OpmaskTestPartialMaskTest),
    pub test_body: unsafe fn(*mut OpmaskTestPartialMaskTest),
    pub setup: unsafe fn(*mut OpmaskTestPartialMaskTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OPMASK_TEST_PARTIAL_MASK_TEST_VTABLE: rt::Const<(rt::VTable<OpmaskTestPartialMaskTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OpmaskTestPartialMaskTestVtable {
            destroy: OpmaskTestPartialMaskTest::destroy,
            delete: |p0| unsafe {
                OpmaskTestPartialMaskTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: OpmaskTestPartialMaskTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
