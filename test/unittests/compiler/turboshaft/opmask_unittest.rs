// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/opmask-unittest.cc

use std::ptr;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{UniquePtrOpmaskTestFullMaskTest, UniquePtrOpmaskTestPartialMaskTest, allocator, make_unique};
use crate::lib::string::string;
use crate::src::compiler::turboshaft::operations::{
    A0, A1, A11F8, B0, B0100, B11F8, C1, D0, D0100, FixedArityOperationT, OPERATION_T_OPCODE,
    OP_MASK_T_MASK_18446744069414584575, OP_MASK_T_MASK_281470681743615, OP_MASK_T_VALUE_4294967379,
    OP_MASK_T_VALUE_83,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::operations::OP_MASK_T_VALUE;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_opmask_test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_eq, assert_eq_2, assert_false, assert_false_2, assert_true,
    assert_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MyFakeOp {
    pub base: FixedArityOperationT<0, MyFakeOp>,
    pub kind: MyFakeOpKind,
    pub value: u16,
}

rt::derives!(MyFakeOp, base: FixedArityOperationT<0, MyFakeOp>);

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
    pub unsafe fn construct(&self, kind: MyFakeOpKind, value: u16) {
        FixedArityOperationT::<0, Self>::construct::<{ OPERATION_T_OPCODE as u8 }>(self);
        self.m().kind = kind;
        self.m().value = value;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpmaskTest {
    pub base: Test,
}

rt::derives!(OpmaskTest, base: Test);

impl OpmaskTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OPMASK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: OpmaskTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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
    pub unsafe fn check<Expected: Copy>(op: Ptr<MyFakeOp>)
    where
        Expected: IsSameV_8 + IsSameV_7 + IsSameV_6 + IsSameV_5 + IsSameV_4 + IsSameV_3 + IsSameV_2 + IsSameV,
    {
        assert_eq!(
            Ptr::to(&mut op.is_op_mask_t::<{ OP_MASK_T_MASK_18446744069414584575 }, { OP_MASK_T_VALUE }>()),
            <Expected as IsSameV_8>::value().p(),
            bool,
            bool,
            c"op.template Is<Head>()",
            c"(std::is_same_v<Expected, Head>)",
            c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc",
            63
        );
        MaskListD0::check::<Expected>(op);
    }
}

impl MaskListA11F8 {
    #[inline]
    pub unsafe fn check<Expected: Copy>(op: Ptr<MyFakeOp>)
    where
        Expected: IsSameV_2 + IsSameV,
    {
        assert_eq!(
            Ptr::to(&mut op.is_op_mask_t::<{ OP_MASK_T_MASK_18446744069414584575 }, { A11F8::VALUE }>()),
            <Expected as IsSameV_2>::value().p(),
            bool,
            bool,
            c"op.template Is<Head>()",
            c"(std::is_same_v<Expected, Head>)",
            c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc",
            63
        );
        MaskListB11F8::check::<Expected>(op);
    }
}

impl MaskListB11F8 {
    #[inline]
    pub unsafe fn check<Expected: Copy>(op: Ptr<MyFakeOp>)
    where
        Expected: IsSameV,
    {
        assert_eq_2!(
            Ptr::to(&mut op.is_op_mask_t::<{ OP_MASK_T_MASK_18446744069414584575 }, { B11F8::VALUE }>()),
            <Expected as IsSameV>::value().p(),
            bool,
            bool,
            c"op.template Is<Head>()",
            c"(std::is_same_v<Expected, Head>)",
            c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc",
            63
        );
    }
}

impl MaskListD0 {
    #[inline]
    pub unsafe fn check<Expected: Copy>(op: Ptr<MyFakeOp>)
    where
        Expected: IsSameV_7 + IsSameV_6 + IsSameV_5 + IsSameV_4 + IsSameV_3 + IsSameV_2 + IsSameV,
    {
        assert_eq!(
            Ptr::to(&mut op.is_op_mask_t::<{ OP_MASK_T_MASK_18446744069414584575 }, { D0::VALUE }>()),
            <Expected as IsSameV_7>::value().p(),
            bool,
            bool,
            c"op.template Is<Head>()",
            c"(std::is_same_v<Expected, Head>)",
            c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc",
            63
        );
        MaskListA1::check::<Expected>(op);
    }
}

impl MaskListA1 {
    #[inline]
    pub unsafe fn check<Expected: Copy>(op: Ptr<MyFakeOp>)
    where
        Expected: IsSameV_6 + IsSameV_5 + IsSameV_4 + IsSameV_3 + IsSameV_2 + IsSameV,
    {
        assert_eq!(
            Ptr::to(&mut op.is_op_mask_t::<{ OP_MASK_T_MASK_18446744069414584575 }, { A1::VALUE }>()),
            <Expected as IsSameV_6>::value().p(),
            bool,
            bool,
            c"op.template Is<Head>()",
            c"(std::is_same_v<Expected, Head>)",
            c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc",
            63
        );
        MaskListC1::check::<Expected>(op);
    }
}

impl MaskListC1 {
    #[inline]
    pub unsafe fn check<Expected: Copy>(op: Ptr<MyFakeOp>)
    where
        Expected: IsSameV_5 + IsSameV_4 + IsSameV_3 + IsSameV_2 + IsSameV,
    {
        assert_eq!(
            Ptr::to(&mut op.is_op_mask_t::<{ OP_MASK_T_MASK_18446744069414584575 }, { C1::VALUE }>()),
            <Expected as IsSameV_5>::value().p(),
            bool,
            bool,
            c"op.template Is<Head>()",
            c"(std::is_same_v<Expected, Head>)",
            c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc",
            63
        );
        MaskListB0100::check::<Expected>(op);
    }
}

impl MaskListB0 {
    #[inline]
    pub unsafe fn check<Expected: Copy>(op: Ptr<MyFakeOp>)
    where
        Expected:
            IsSameV_9 + IsSameV_8 + IsSameV_7 + IsSameV_6 + IsSameV_5 + IsSameV_4 + IsSameV_3 + IsSameV_2 + IsSameV,
    {
        assert_eq!(
            Ptr::to(&mut op.is_op_mask_t::<{ OP_MASK_T_MASK_18446744069414584575 }, { OP_MASK_T_VALUE_4294967379 }>()),
            <Expected as IsSameV_9>::value().p(),
            bool,
            bool,
            c"op.template Is<Head>()",
            c"(std::is_same_v<Expected, Head>)",
            c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc",
            63
        );
        MaskListC0::check::<Expected>(op);
    }
}

impl MaskListB0100 {
    #[inline]
    pub unsafe fn check<Expected: Copy>(op: Ptr<MyFakeOp>)
    where
        Expected: IsSameV_4 + IsSameV_3 + IsSameV_2 + IsSameV,
    {
        assert_eq!(
            Ptr::to(&mut op.is_op_mask_t::<{ OP_MASK_T_MASK_18446744069414584575 }, { B0100::VALUE }>()),
            <Expected as IsSameV_4>::value().p(),
            bool,
            bool,
            c"op.template Is<Head>()",
            c"(std::is_same_v<Expected, Head>)",
            c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc",
            63
        );
        MaskListD0100::check::<Expected>(op);
    }
}

impl MaskListD0100 {
    #[inline]
    pub unsafe fn check<Expected: Copy>(op: Ptr<MyFakeOp>)
    where
        Expected: IsSameV_3 + IsSameV_2 + IsSameV,
    {
        assert_eq!(
            Ptr::to(&mut op.is_op_mask_t::<{ OP_MASK_T_MASK_18446744069414584575 }, { D0100::VALUE }>()),
            <Expected as IsSameV_3>::value().p(),
            bool,
            bool,
            c"op.template Is<Head>()",
            c"(std::is_same_v<Expected, Head>)",
            c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc",
            63
        );
        MaskListA11F8::check::<Expected>(op);
    }
}

impl MaskListA0 {
    #[inline]
    pub unsafe fn check<Expected: Copy>(op: Ptr<MyFakeOp>)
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
        assert_eq!(
            Ptr::to(&mut op.is_op_mask_t::<{ OP_MASK_T_MASK_18446744069414584575 }, { OP_MASK_T_VALUE_83 }>()),
            <Expected as IsSameV_10>::value().p(),
            bool,
            bool,
            c"op.template Is<Head>()",
            c"(std::is_same_v<Expected, Head>)",
            c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc",
            63
        );
        MaskListB0::check::<Expected>(op);
    }
}

pub trait IsSameV_8: Sized {
    unsafe fn value() -> &'static rt::Const<bool>;
}

pub trait IsSameV_2: Sized {
    unsafe fn value() -> &'static rt::Const<bool>;
}

pub trait IsSameV: Sized {
    unsafe fn value() -> &'static rt::Const<bool>;
}

pub trait IsSameV_7: Sized {
    unsafe fn value() -> &'static rt::Const<bool>;
}

pub trait IsSameV_6: Sized {
    unsafe fn value() -> &'static rt::Const<bool>;
}

pub trait IsSameV_5: Sized {
    unsafe fn value() -> &'static rt::Const<bool>;
}

pub trait IsSameV_9: Sized {
    unsafe fn value() -> &'static rt::Const<bool>;
}

pub trait IsSameV_4: Sized {
    unsafe fn value() -> &'static rt::Const<bool>;
}

pub trait IsSameV_3: Sized {
    unsafe fn value() -> &'static rt::Const<bool>;
}

pub trait IsSameV_10: Sized {
    unsafe fn value() -> &'static rt::Const<bool>;
}

pub unsafe fn check<Expected: Copy>(op: Ptr<MyFakeOp>)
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

rt::derives!(OpmaskTestFullMaskTest, base: OpmaskTest);

impl OpmaskTestFullMaskTest {
    pub unsafe fn test_body(&self) {
        rt::local!(op_a0 = MyFakeOp::construct(MyFakeOpKind::A, 0));
        check::<A0>(op_a0);
        rt::local!(op_b0 = MyFakeOp::construct(MyFakeOpKind::B, 0));
        check::<B0>(op_b0);
        rt::local!(op_c1 = MyFakeOp::construct(MyFakeOpKind::C, 1));
        check::<C1>(op_c1);
        rt::local!(op_b0100 = MyFakeOp::construct(MyFakeOpKind::B, 0x0100));
        check::<B0100>(op_b0100);
        rt::local!(op_d0100 = MyFakeOp::construct(MyFakeOpKind::D, 0x0100));
        check::<D0100>(op_d0100);
        rt::local!(op_a11_f8 = MyFakeOp::construct(MyFakeOpKind::A, 0x11F8));
        check::<A11F8>(op_a11_f8);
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

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"OpmaskTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FullMask".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    80,
                ))
                .0,
            ),
            get_type_id_opmask_test(),
            SuiteApiResolver::<OpmaskTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".p(),
                80,
            ),
            SuiteApiResolver::<OpmaskTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".p(),
                80,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrOpmaskTestFullMaskTest>(TestFactoryImpl::<
                    OpmaskTestFullMaskTest,
                >::new_opmask_test_full_mask_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl OpmaskTestFullMaskTest {
    #[inline]
    pub unsafe fn construct(&self) {
        OpmaskTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OPMASK_TEST_FULL_MASK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { OpmaskTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: OpmaskTestFullMaskTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OpmaskTestPartialMaskTest {
    pub base: OpmaskTest,
}

rt::derives!(OpmaskTestPartialMaskTest, base: OpmaskTest);

impl OpmaskTestPartialMaskTest {
    pub unsafe fn test_body(&self) {
        {
            rt::local!(t, [i32; 6]);
            *t.cast::<i32>().m() = 0;
            *t.cast::<i32>().add(1).m() = 1;
            *t.cast::<i32>().add(2).m() = 2;
            *t.cast::<i32>().add(3).m() = 0x0100;
            *t.cast::<i32>().add(4).m() = 0x0101;
            *t.cast::<i32>().add(5).m() = 0x11F8;
            let range = initializer_list::<i32>::of(t.raw());
            for at_1 in rt::each(range.begin(), range.end()) {
                let v = *at_1 as u16;
                rt::local!(op = MyFakeOp::construct(MyFakeOpKind::A, v));
                assert_true!(
                    op.is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OP_MASK_T_VALUE_83 }>(),
                    c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc",
                    c"op.Is<kA>()",
                    115
                );
                assert_false_2!(
                    op.is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OP_MASK_T_VALUE }>(),
                    c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc",
                    c"op.Is<kC>()",
                    116
                );
            }
        }
        rt::local!(t, [i32; 6]);
        *t.cast::<i32>().m() = 0;
        *t.cast::<i32>().add(1).m() = 1;
        *t.cast::<i32>().add(2).m() = 2;
        *t.cast::<i32>().add(3).m() = 0x0100;
        *t.cast::<i32>().add(4).m() = 0x0101;
        *t.cast::<i32>().add(5).m() = 0x11F8;
        let range = initializer_list::<i32>::of(t.raw());
        for at_2 in rt::each(range.begin(), range.end()) {
            let v = *at_2 as u16;
            rt::local!(op = MyFakeOp::construct(MyFakeOpKind::C, v));
            assert_false!(
                op.is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OP_MASK_T_VALUE_83 }>(),
                c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc",
                c"op.Is<kA>()",
                121
            );
            assert_true_2!(
                op.is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OP_MASK_T_VALUE }>(),
                c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc",
                c"op.Is<kC>()",
                122
            );
        }
    }
}

pub static OPMASK_TEST_PARTIAL_MASK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_opmask_test_partial_mask_test_test_info() {
    *OPMASK_TEST_PARTIAL_MASK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"OpmaskTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"PartialMask".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    112,
                ))
                .0,
            ),
            get_type_id_opmask_test(),
            SuiteApiResolver::<OpmaskTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".p(),
                112,
            ),
            SuiteApiResolver::<OpmaskTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/opmask-unittest.cc".p(),
                112,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrOpmaskTestPartialMaskTest>(
                    TestFactoryImpl::<OpmaskTestPartialMaskTest>::new_opmask_test_partial_mask_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl OpmaskTestPartialMaskTest {
    #[inline]
    pub unsafe fn construct(&self) {
        OpmaskTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OPMASK_TEST_PARTIAL_MASK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { OpmaskTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: OpmaskTestPartialMaskTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));
