// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::lib::functional::function_3;
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::string::string;
use crate::lib::tuple::{TupleBoolLoopLabel, TupleImplUsize, TupleParamGenerator, make_tuple};
use crate::lib::utility::swap_mut;
use crate::src::base::logging::unreachable;
use crate::src::base::template_meta_programming::list::List1_3;
use crate::src::compiler::operator::OpShl;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceVariableReducer, EmitProjectionReducer, ScopedVar,
};
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{ConstOrV, V, Word32};
use crate::src::compiler::turboshaft::loop_unrolling_reducer::LoopUnrollingAnalyzer;
use crate::src::compiler::turboshaft::operations::JSStackCheckOpKind;
use crate::src::zone::zone_containers::ZoneAbslFlatHashSetU32;
use crate::test_::unittests::compiler::turboshaft::reducer_test::{ReducerTest, TestInstance};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerVariableReducer;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::RawHashSetU32U32FlatHashSetPolicy;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestSetupShouldBeSpelledSetUp, UnitTest, WithParamInterface, WithParamInterfaceVtable, assert_eq,
    assert_true, expect_eq, expect_eq_2, expect_false, expect_false_2, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::values_in;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, always_false,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, TestMetaFactory, TestParamInfo, default_param_name,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerTest {
    pub base: ReducerTest,
}

rt::derives!(LoopUnrollingAnalyzerTest, base: ReducerTest);

impl LoopUnrollingAnalyzerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_UNROLLING_ANALYZER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerTestVtable {
    pub destroy: unsafe fn(*mut LoopUnrollingAnalyzerTest),
    pub delete: unsafe fn(*mut LoopUnrollingAnalyzerTest),
    pub set_up: unsafe fn(*mut LoopUnrollingAnalyzerTest),
    pub tear_down: unsafe fn(*mut LoopUnrollingAnalyzerTest),
    pub test_body: unsafe fn(*mut LoopUnrollingAnalyzerTest),
    pub setup: unsafe fn(*mut LoopUnrollingAnalyzerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_UNROLLING_ANALYZER_TEST_VTABLE: rt::Const<(rt::VTable<LoopUnrollingAnalyzerTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LoopUnrollingAnalyzerTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerTestWithParam<T> {
    pub base_loop_unrolling_analyzer_test: LoopUnrollingAnalyzerTest,
    pub base_with_param_interface: WithParamInterface<T>,
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy] LoopUnrollingAnalyzerTestWithParam<T>, base_loop_unrolling_analyzer_test: LoopUnrollingAnalyzerTest);

pub type LoopUnrollingAnalyzerSmallLoopTest = LoopUnrollingAnalyzerTestWithParam<BoundedLoop>;

impl LoopUnrollingAnalyzerSmallLoopTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopUnrollingAnalyzerTest::construct(self);
        *rt::base_after!(self.p(), LoopUnrollingAnalyzerTest, WithParamInterface<BoundedLoop>).m() =
            WithParamInterface::<BoundedLoop>::new();
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOOP_UNROLLING_ANALYZER_TEST_WITH_PARAM_BOUNDED_LOOP_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(LOOP_UNROLLING_ANALYZER_TEST_WITH_PARAM_BOUNDED_LOOP_VTABLE, 1));
    }
}

impl<T: Copy> LoopUnrollingAnalyzerTestWithParam<T> {
    #[inline]
    pub unsafe fn destroy(&self) {
        rt::base_after!(self.p(), LoopUnrollingAnalyzerTest, WithParamInterface<T>).destroy();
        LoopUnrollingAnalyzerTest::destroy(self);
    }
}

pub type LoopUnrollingAnalyzerPartialUnrollTest = LoopUnrollingAnalyzerTestWithParam<BoundedPartialLoop>;

impl LoopUnrollingAnalyzerPartialUnrollTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopUnrollingAnalyzerTest::construct(self);
        *rt::base_after!(self.p(), LoopUnrollingAnalyzerTest, WithParamInterface<BoundedPartialLoop>).m() =
            WithParamInterface::<BoundedPartialLoop>::new();
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOOP_UNROLLING_ANALYZER_TEST_WITH_PARAM_BOUNDED_PARTIAL_LOOP_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(LOOP_UNROLLING_ANALYZER_TEST_WITH_PARAM_BOUNDED_PARTIAL_LOOP_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerTestWithParamVtable<T> {
    pub destroy: unsafe fn(*mut LoopUnrollingAnalyzerTestWithParam<T>),
    pub delete: unsafe fn(*mut LoopUnrollingAnalyzerTestWithParam<T>),
    pub set_up: unsafe fn(*mut LoopUnrollingAnalyzerTestWithParam<T>),
    pub tear_down: unsafe fn(*mut LoopUnrollingAnalyzerTestWithParam<T>),
    pub test_body: unsafe fn(*mut LoopUnrollingAnalyzerTestWithParam<T>),
    pub setup: unsafe fn(*mut LoopUnrollingAnalyzerTestWithParam<T>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<T>,
}

pub type LoopUnrollingAnalyzerSmallLoopTestVtable = LoopUnrollingAnalyzerTestWithParamVtable<BoundedLoop>;

pub static LOOP_UNROLLING_ANALYZER_TEST_WITH_PARAM_BOUNDED_LOOP_VTABLE: rt::Const<(
    rt::VTable<LoopUnrollingAnalyzerSmallLoopTestVtable>,
    rt::VTable<WithParamInterfaceVtable<BoundedLoop>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LoopUnrollingAnalyzerSmallLoopTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
            _of: PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(LoopUnrollingAnalyzerSmallLoopTest, base_with_param_interface) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<BoundedLoop> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(LoopUnrollingAnalyzerSmallLoopTest, base_with_param_interface))
                    .cast::<LoopUnrollingAnalyzerSmallLoopTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(LoopUnrollingAnalyzerSmallLoopTest, base_with_param_interface))
                    .cast::<LoopUnrollingAnalyzerSmallLoopTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(LoopUnrollingAnalyzerSmallLoopTest, base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub type LoopUnrollingAnalyzerPartialUnrollTestVtable = LoopUnrollingAnalyzerTestWithParamVtable<BoundedPartialLoop>;

pub static LOOP_UNROLLING_ANALYZER_TEST_WITH_PARAM_BOUNDED_PARTIAL_LOOP_VTABLE: rt::Const<(
    rt::VTable<LoopUnrollingAnalyzerPartialUnrollTestVtable>,
    rt::VTable<WithParamInterfaceVtable<BoundedPartialLoop>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LoopUnrollingAnalyzerPartialUnrollTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
            _of: PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(LoopUnrollingAnalyzerPartialUnrollTest, base_with_param_interface) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<BoundedPartialLoop> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(LoopUnrollingAnalyzerPartialUnrollTest, base_with_param_interface))
                    .cast::<LoopUnrollingAnalyzerPartialUnrollTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(LoopUnrollingAnalyzerPartialUnrollTest, base_with_param_interface))
                    .cast::<LoopUnrollingAnalyzerPartialUnrollTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(LoopUnrollingAnalyzerPartialUnrollTest, base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub unsafe fn count_loops(graph: Ptr<Graph>) -> usize {
    let mut count: usize = 0;
    let range = graph.blocks();
    let begin = range.begin_2();
    let end = range.end_2();
    while !begin.eq(end) {
        let block = begin.deref();
        if block.is_loop() {
            count = count.wrapping_add(1);
        }
        begin.inc();
    }
    count
}

pub unsafe fn get_first_loop(graph: Ptr<Graph>) -> Ptr<Block> {
    rt::dcheck!(count_loops(graph) >= 1);
    let range = graph.blocks();
    let begin = range.begin_2();
    let end = range.end_2();
    while !begin.eq(end) {
        let block = begin.deref();
        if block.is_loop() {
            return block;
        }
        begin.inc();
    }
    unreachable!()
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Cmp {
    Uint32LessThan,
    Uint32LessThanOrEqual,
    Int32LessThan,
    Int32LessThanOrEqual,
    Word32Equal,
    Uint32GreaterThan,
    Uint32GreaterThanOrEqual,
    Int32GreaterThan,
    Int32GreaterThanOrEqual,
}

pub unsafe fn print_cmp(os: Ptr<ostream>, cmp: Ptr<Cmp>) -> Ptr<ostream> {
    match *cmp {
        Cmp::Uint32LessThan => print_str(os, c"<ᵘ".p()),
        Cmp::Uint32LessThanOrEqual => print_str(os, c"<=ᵘ".p()),
        Cmp::Int32LessThan => print_str(os, c"<ˢ".p()),
        Cmp::Int32LessThanOrEqual => print_str(os, c"<=ˢ".p()),
        Cmp::Uint32GreaterThan => print_str(os, c">ᵘ".p()),
        Cmp::Uint32GreaterThanOrEqual => print_str(os, c">=ᵘ".p()),
        Cmp::Int32GreaterThan => print_str(os, c">ˢ".p()),
        Cmp::Int32GreaterThanOrEqual => print_str(os, c">=ᵘ".p()),
        Cmp::Word32Equal => print_str(os, c"!=".p()),
    }
}

pub unsafe fn is_greater_than(cmp: Cmp) -> bool {
    match cmp {
        Cmp::Uint32GreaterThan => true,
        Cmp::Uint32GreaterThanOrEqual => true,
        Cmp::Int32GreaterThan => true,
        Cmp::Int32GreaterThanOrEqual => true,
        _ => false,
    }
}

pub unsafe fn greater_than_to_less_than(
    cmp: Cmp,
    left: Ptr<ConstOrV<Word32, u32>>,
    right: Ptr<ConstOrV<Word32, u32>>,
) -> Cmp {
    if is_greater_than(cmp) {
        swap_mut(left, right);
    }
    match cmp {
        Cmp::Uint32GreaterThan => Cmp::Uint32LessThan,
        Cmp::Uint32GreaterThanOrEqual => Cmp::Uint32LessThanOrEqual,
        Cmp::Int32GreaterThan => Cmp::Int32LessThan,
        Cmp::Int32GreaterThanOrEqual => Cmp::Int32LessThanOrEqual,
        _ => cmp,
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Binop {
    Word32Add,
    Word32Sub,
    Word32Mul,
    Int32Div,
    Uint32Div,
    Int32AddCheckOverflow,
    Int32SubCheckOverflow,
    Int32MulCheckOverflow,
}

pub unsafe fn print_binop(os: Ptr<ostream>, binop: Ptr<Binop>) -> Ptr<ostream> {
    match *binop {
        Binop::Word32Add => print_str(os, c"+".p()),
        Binop::Word32Sub => print_str(os, c"-".p()),
        Binop::Word32Mul => print_str(os, c"*".p()),
        Binop::Int32Div => print_str(os, c"/ˢ".p()),
        Binop::Uint32Div => print_str(os, c"/ᵘ".p()),
        Binop::Int32AddCheckOverflow => print_str(os, c"+ᵒ".p()),
        Binop::Int32SubCheckOverflow => print_str(os, c"-ᵒ".p()),
        Binop::Int32MulCheckOverflow => print_str(os, c"*ᵒ".p()),
    }
}

pub unsafe fn emit_cmp(
    test_instance: Ptr<TestInstance>,
    mut cmp: Cmp,
    mut left: ConstOrV<Word32, u32>,
    mut right: ConstOrV<Word32, u32>,
) -> V<Word32> {
    cmp = greater_than_to_less_than(cmp, left.p(), right.p());
    match cmp {
        Cmp::Uint32LessThan => rt::base_after!(test_instance.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .uint32_less_than(left, right),
        Cmp::Uint32LessThanOrEqual => {
            rt::base_after!(test_instance.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .uint32_less_than_or_equal(left, right)
        }
        Cmp::Int32LessThan => rt::base_after!(test_instance.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .int32_less_than(left, right),
        Cmp::Int32LessThanOrEqual => {
            rt::base_after!(test_instance.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .int32_less_than_or_equal(left, right)
        }
        Cmp::Word32Equal => rt::base_after!(test_instance.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .word32_equal(left, right),
        _ => unreachable!(),
    }
}

pub unsafe fn emit_binop(
    test_instance: Ptr<TestInstance>,
    binop: Binop,
    left: ConstOrV<Word32, u32>,
    right: ConstOrV<Word32, u32>,
) -> V<Word32> {
    match binop {
        Binop::Word32Add => rt::base_after!(test_instance.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .word32_add(left, right),
        Binop::Word32Sub => rt::base_after!(test_instance.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .word32_sub(left, right),
        Binop::Word32Mul => rt::base_after!(test_instance.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .word32_mul(left, right),
        Binop::Int32Div => rt::base_after!(test_instance.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .int32_div(left, right),
        Binop::Uint32Div => rt::base_after!(test_instance.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .uint32_div(left, right),
        Binop::Int32AddCheckOverflow => {
            rt::base_after!(test_instance.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .projection::<0, _, 32>(
                    rt::base_after!(test_instance.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                        .int32_add_check_overflow(left, right),
                )
        }
        Binop::Int32SubCheckOverflow => {
            rt::base_after!(test_instance.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .projection::<0, _, 32>(
                    rt::base_after!(test_instance.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                        .int32_sub_check_overflow(left, right),
                )
        }
        Binop::Int32MulCheckOverflow => {
            rt::base_after!(test_instance.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .projection::<0, _, 32>(
                    rt::base_after!(test_instance.asm(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                        .int32_mul_check_overflow(left, right),
                )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BoundedLoop {
    pub init: i32,
    pub cmp: Cmp,
    pub max: i32,
    pub binop: Binop,
    pub increment: i32,
    pub expected_iter_count: u32,
    pub name: Ptr<i8>,
    pub expected_unroll_count: u32,
}

pub unsafe fn print_bounded_loop(os: Ptr<ostream>, loop_: Ptr<BoundedLoop>) -> Ptr<ostream> {
    print_str(os, loop_.name)
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<BoundedLoop>>: op_shl(os: Self, loop_: Ptr<BoundedLoop>) -> Self = print_bounded_loop);

pub static SMALL_BOUNDED_LOOPS: rt::Const<[BoundedLoop; 12]> = rt::Const::new([
    BoundedLoop {
        init: 0,
        cmp: Cmp::Int32LessThan,
        max: 3,
        binop: Binop::Word32Add,
        increment: 1,
        expected_iter_count: 3,
        name: Ptr::new(c"for (int32_t i = 0;  i < 3;  i += 1)".as_ptr()),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 0,
        cmp: Cmp::Int32LessThanOrEqual,
        max: 3,
        binop: Binop::Word32Add,
        increment: 1,
        expected_iter_count: 4,
        name: Ptr::new(c"for (int32_t i = 0;  i <= 3; i += 1)".as_ptr()),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 0,
        cmp: Cmp::Uint32LessThan,
        max: 3,
        binop: Binop::Word32Add,
        increment: 1,
        expected_iter_count: 3,
        name: Ptr::new(c"for (uint32_t i = 0; i < 3;  i += 1)".as_ptr()),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 0,
        cmp: Cmp::Uint32LessThanOrEqual,
        max: 3,
        binop: Binop::Word32Add,
        increment: 1,
        expected_iter_count: 4,
        name: Ptr::new(c"for (uint32_t i = 0; i <= 3; i += 1)".as_ptr()),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 1,
        cmp: Cmp::Int32GreaterThan,
        max: -2,
        binop: Binop::Word32Sub,
        increment: 1,
        expected_iter_count: 3,
        name: Ptr::new(c"for (int32_t i = 1; i > -2; i -= 1)".as_ptr()),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 1,
        cmp: Cmp::Int32GreaterThan,
        max: -2,
        binop: Binop::Word32Add,
        increment: -1,
        expected_iter_count: 3,
        name: Ptr::new(c"for (int32_t i = 1; i > -2; i += -1)".as_ptr()),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 1,
        cmp: Cmp::Int32GreaterThanOrEqual,
        max: -2,
        binop: Binop::Word32Sub,
        increment: 1,
        expected_iter_count: 4,
        name: Ptr::new(c"for (int32_t i = 1; i >= -2; i -= 1)".as_ptr()),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 1,
        cmp: Cmp::Int32GreaterThanOrEqual,
        max: -2,
        binop: Binop::Word32Add,
        increment: -1,
        expected_iter_count: 4,
        name: Ptr::new(c"for (int32_t i = 1; i >= -2; i += -1)".as_ptr()),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: -5,
        cmp: Cmp::Int32LessThan,
        max: -2,
        binop: Binop::Word32Add,
        increment: 1,
        expected_iter_count: 3,
        name: Ptr::new(c"for (int32_t i = -5; i < -2; i += 1)".as_ptr()),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: -5,
        cmp: Cmp::Int32LessThanOrEqual,
        max: -2,
        binop: Binop::Word32Add,
        increment: 1,
        expected_iter_count: 4,
        name: Ptr::new(c"for (int32_t i = -5; i <= -2; i += 1)".as_ptr()),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 3,
        cmp: Cmp::Int32LessThan,
        max: 13,
        binop: Binop::Word32Mul,
        increment: 2,
        expected_iter_count: 3,
        name: Ptr::new(c"for (int32_t i = 3; i < 13;  i *= 2)".as_ptr()),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 3,
        cmp: Cmp::Int32LessThanOrEqual,
        max: 13,
        binop: Binop::Word32Mul,
        increment: 2,
        expected_iter_count: 3,
        name: Ptr::new(c"for (int32_t i = 3; i <= 13; i *= 2)".as_ptr()),
        expected_unroll_count: 0,
    },
]);

pub static LARGE_BOUNDED_LOOPS: rt::Const<[BoundedLoop; 6]> = rt::Const::new([
    BoundedLoop {
        init: 0,
        cmp: Cmp::Int32LessThan,
        max: 4500,
        binop: Binop::Word32Add,
        increment: 1,
        expected_iter_count: 4500,
        name: Ptr::new(c"for (int32_t i = 0; i < 4500; i += 1)".as_ptr()),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 0,
        cmp: Cmp::Int32LessThan,
        max: 1000000,
        binop: Binop::Word32Add,
        increment: 1,
        expected_iter_count: 1000000,
        name: Ptr::new(c"for (int32_t i = 0; i < 1000000; i += 1)".as_ptr()),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 0,
        cmp: Cmp::Uint32LessThan,
        max: 4500,
        binop: Binop::Word32Add,
        increment: 1,
        expected_iter_count: 4500,
        name: Ptr::new(c"for (uint32_t i = 0; i < 4500; i += 1)".as_ptr()),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 0,
        cmp: Cmp::Uint32LessThan,
        max: 1000000,
        binop: Binop::Word32Add,
        increment: 1,
        expected_iter_count: 1000000,
        name: Ptr::new(c"for (uint32_t i = 0; i < 1000000; i += 1)".as_ptr()),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 700,
        cmp: Cmp::Int32GreaterThan,
        max: -1000,
        binop: Binop::Word32Add,
        increment: -2,
        expected_iter_count: 850,
        name: Ptr::new(c"for (int32_t i = 700; i > -1000; i += -1)".as_ptr()),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 700,
        cmp: Cmp::Int32GreaterThanOrEqual,
        max: -1000,
        binop: Binop::Word32Add,
        increment: -2,
        expected_iter_count: 851,
        name: Ptr::new(c"for (int32_t i = 700; i >= -1000; i += -1)".as_ptr()),
        expected_unroll_count: 0,
    },
]);

pub static UNDER_OVERFLOW_BOUNDED_LOOPS: rt::Const<[BoundedLoop; 10]> = rt::Const::new([
    BoundedLoop {
        init: i32::MAX - 2,
        cmp: Cmp::Int32GreaterThan,
        max: i32::MIN + 10,
        binop: Binop::Word32Add,
        increment: 1,
        expected_iter_count: 3,
        name: Ptr::new(c"for (int32_i = MAX_INT-2; i > MIN_INT+10; i += 1)".as_ptr()),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: i32::MAX - 2,
        cmp: Cmp::Int32GreaterThanOrEqual,
        max: i32::MIN + 10,
        binop: Binop::Word32Add,
        increment: 1,
        expected_iter_count: 3,
        name: Ptr::new(c"for (int32_i = MAX_INT-2; i >= MIN_INT+10; i += 1)".as_ptr()),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: i32::MAX - 100,
        cmp: Cmp::Int32GreaterThan,
        max: i32::MIN + 100,
        binop: Binop::Word32Add,
        increment: 1,
        expected_iter_count: 200,
        name: Ptr::new(c"for (int32_i = MAX_INT-100; i > MIN_INT+100; i += 1)".as_ptr()),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: i32::MAX - 100,
        cmp: Cmp::Int32GreaterThanOrEqual,
        max: i32::MIN + 100,
        binop: Binop::Word32Add,
        increment: 1,
        expected_iter_count: 201,
        name: Ptr::new(c"for (int32_i = MAX_INT-100; i >= MIN_INT+100; i += 1)".as_ptr()),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: i32::MIN + 2,
        cmp: Cmp::Int32LessThan,
        max: i32::MAX - 10,
        binop: Binop::Word32Add,
        increment: -1,
        expected_iter_count: 3,
        name: Ptr::new(c"for (int32_t i = MIN_INT+2; i < MAX_INT-10; i += -1)".as_ptr()),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: i32::MIN + 2,
        cmp: Cmp::Int32LessThan,
        max: i32::MAX - 10,
        binop: Binop::Word32Sub,
        increment: 1,
        expected_iter_count: 3,
        name: Ptr::new(c"for (int32_t i = MIN_INT+2; i < MAX_INT-10; i -= 1)".as_ptr()),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: i32::MIN + 2,
        cmp: Cmp::Int32LessThanOrEqual,
        max: i32::MAX - 10,
        binop: Binop::Word32Add,
        increment: -1,
        expected_iter_count: 3,
        name: Ptr::new(c"for (int32_t i = MIN_INT+2; i <= MAX_INT-10; i += -1)".as_ptr()),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: i32::MIN + 2,
        cmp: Cmp::Int32LessThanOrEqual,
        max: i32::MAX - 10,
        binop: Binop::Word32Sub,
        increment: 1,
        expected_iter_count: 3,
        name: Ptr::new(c"for (int32_t i = MIN_INT+2; i <= MAX_INT-10; i -= 1)".as_ptr()),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: i32::MIN + 100,
        cmp: Cmp::Int32LessThan,
        max: i32::MAX - 100,
        binop: Binop::Word32Add,
        increment: -1,
        expected_iter_count: 200,
        name: Ptr::new(c"for (int32_t i = MIN_INT+100; i < MAX_INT-100; i -= 1)".as_ptr()),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: i32::MIN + 100,
        cmp: Cmp::Int32LessThanOrEqual,
        max: i32::MAX - 100,
        binop: Binop::Word32Add,
        increment: -1,
        expected_iter_count: 201,
        name: Ptr::new(c"for (int32_t i = MIN_INT+100; i <= MAX_INT-100; i -= 1)".as_ptr()),
        expected_unroll_count: 0,
    },
]);

/// Checking that the LoopUnrollingAnalyzer correctly computes the number of
/// iterations of small loops.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest {
    pub base: LoopUnrollingAnalyzerSmallLoopTest,
}

rt::derives!(LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest, base: LoopUnrollingAnalyzerSmallLoopTest);

impl LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest {
    pub unsafe fn test_body(&self) {
        let mut params = *WithParamInterface::<BoundedLoop>::get_param();
        rt::object!(TestInstance, test => ReducerTest::create_from_graph::<LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosure>(self, test, 1, Ptr::to(&mut LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosure { params: params.p() })));
        rt::object!(analyzer = LoopUnrollingAnalyzer::construct(test.zone(), test.graph(), false));
        rt::object!(
            stack_checks_to_remove = ZoneAbslFlatHashSetU32::construct_copy(test.graph().stack_checks_to_remove_mut())
        );
        let loop_ = get_first_loop(test.graph());
        assert_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut RawHashSetU32U32FlatHashSetPolicy::size(&*stack_checks_to_remove)),
            u32,
            usize,
            c"1u",
            c"stack_checks_to_remove.size()",
            c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc",
            322
        );
        expect_true!(
            RawHashSetU32U32FlatHashSetPolicy::contains::<u32, u32>(
                &*stack_checks_to_remove,
                Ptr::to(&mut loop_.index().id())
            ),
            c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc",
            c"stack_checks_to_remove.contains(loop.index().id())",
            323
        );
        let iter_count = analyzer.get_iteration_count(loop_);
        assert_true!(
            iter_count.is_exact(),
            c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc",
            c"iter_count.IsExact()",
            326
        );
        expect_eq_2!(
            params.expected_iter_count.p(),
            Ptr::to(&mut iter_count.exact_count()),
            u32,
            usize,
            c"params.expected_iter_count",
            c"iter_count.exact_count()",
            c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc",
            327
        );
    }
}

pub static GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_registering_dummy() {
    *GTEST_REGISTERING_DUMMY.p().m() = LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest::add_to_registry();
}

impl LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest {
    #[inline]
    pub unsafe fn destroy(&self) { LoopUnrollingAnalyzerSmallLoopTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosure {
    pub params: Ptr<BoundedLoop>,
}

impl LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        rt::object!(ScopedVar<Word32, AssemblerVariableReducer>, index = ScopedVar::<Word32, AssemblerVariableReducer>::construct::<TestInstance, ConstOrV<Word32, u32>, (), EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>, List1_3>(asm, <ConstOrV<Word32, u32>>::new(self.params.init as u32)));
        {
            rt::local!(parts, TupleBoolLoopLabel);
            {
                rt::temp!(t, function_3<V<Word32>>);
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .control_flow_helper_while(parts, {
                        t.p().construct(
                            LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance {
                                asm,
                                params: self.params,
                                index,
                            },
                        );
                        t.live()
                    });
            }
            let _parts = rt::guard(parts);
            let run_loop_308 = parts.__base.__value.p();
            let loop_header_xx = parts.__base.base___tuple_leaf_.__value.p();
            let loop_exit_xx = parts.__base.base___tuple_leaf__.__value.p();
            if *run_loop_308 {
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).js_loop_stack_check(
                    rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                        .no_context_constant(),
                    V::from_op_index(asm.build_frame_state()),
                );
                // Advance the {index}.
                index.assign::<ConstOrV<Word32, u32>, EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>, List1_3>(<ConstOrV<Word32, u32>>::from_v(emit_binop(asm, self.params.binop, index.to_const_or_v::<u32, EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>>(), <ConstOrV<Word32, u32>>::new(self.params.increment as u32))));
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .control_flow_helper_end_while_loop(loop_header_xx, loop_exit_xx);
            }
        }
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .return_(index.to_op_index::<List1_3>());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance {
    pub asm: Ptr<TestInstance>,
    pub params: Ptr<BoundedLoop>,
    pub index: Ptr<ScopedVar<Word32, AssemblerVariableReducer>>,
}

impl LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance {
    #[inline]
    pub unsafe fn call(&self) -> V<Word32> {
        rt::base_after!(self.asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).resolve_word32(Ptr::to(
            &mut <ConstOrV<Word32, u32>>::from_v(emit_cmp(
                self.asm,
                self.params.cmp,
                self.index.to_const_or_v::<u32, EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>>(),
                <ConstOrV<Word32, u32>>::new(self.params.max as u32),
            )),
        ))
    }
}

impl LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest {
    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        // Checking that the LoopUnrollingAnalyzer correctly computes the number of
        // iterations of small loops.
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_loop_unrolling_analyzer_small_loop_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"LoopUnrollingAnalyzerSmallLoopTest".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        300,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"LoopUnrollingAnalyzerSmallLoopTest".p(),
                c"ExactLoopIterCount".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, BoundedLoop>>())
                        .cast::<TestMetaFactory<Self, BoundedLoop>>(),
                    TestMetaFactory::<Self, BoundedLoop>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        300,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        LoopUnrollingAnalyzerSmallLoopTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOOP_UNROLLING_ANALYZER_SMALL_LOOP_TEST_EXACT_LOOP_ITER_COUNT_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(LOOP_UNROLLING_ANALYZER_SMALL_LOOP_TEST_EXACT_LOOP_ITER_COUNT_TEST_VTABLE, 1));
        // Checking that the LoopUnrollingAnalyzer correctly computes the number of
        // iterations of small loops.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestVtable {
    pub destroy: unsafe fn(*mut LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest),
    pub delete: unsafe fn(*mut LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest),
    pub set_up: unsafe fn(*mut LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest),
    pub tear_down: unsafe fn(*mut LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest),
    pub test_body: unsafe fn(*mut LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest),
    pub setup:
        unsafe fn(*mut LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_UNROLLING_ANALYZER_SMALL_LOOP_TEST_EXACT_LOOP_ITER_COUNT_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestVtable>,
    rt::VTable<WithParamInterfaceVtable<BoundedLoop>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest,
            base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<BoundedLoop> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest,
                        base.base_with_param_interface
                    ))
                    .cast::<LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest,
                        base.base_with_param_interface
                    ))
                    .cast::<LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest,
                            base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub unsafe fn gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_small_loop_test_eval_generate_name_plain(
    p0: *mut string,
    p1: *const TestParamInfo<BoundedLoop>,
) {
    gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_small_loop_test_eval_generate_name_(
        Ptr::new(p0),
        Ptr::new(p1),
    )
}

pub unsafe fn gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_small_loop_test_eval_generate_name_(
    ret: Ptr<string>,
    info: Ptr<TestParamInfo<BoundedLoop>>,
) {
    if always_false() {
        let mut t = rt::room!(TupleParamGenerator<TupleImplUsize<ParamGenerator<BoundedLoop>>>);
        {
            rt::temp!(t_2, ParamGenerator<BoundedLoop>);
            values_in::<BoundedLoop, 12>(t_2.p(), SMALL_BOUNDED_LOOPS.p());
            make_tuple(t.p(), t_2.live());
        }
        let _t = rt::guard(t.p());
    }
    default_param_name(ret, info);
}

pub unsafe fn gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_small_loop_test_eval_generator_plain(
    p0: *mut ParamGenerator<BoundedLoop>,
) {
    gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_small_loop_test_eval_generator_(Ptr::new(p0))
}

pub unsafe fn gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_small_loop_test_eval_generator_(
    ret: Ptr<ParamGenerator<BoundedLoop>>,
) {
    values_in::<_, 12>(ret, SMALL_BOUNDED_LOOPS.p());
}

pub static GTEST_LOOP_UNROLLING_ANALYZER_TEST_LOOP_UNROLLING_ANALYZER_SMALL_LOOP_TEST_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_small_loop_test_dummy() {
    *GTEST_LOOP_UNROLLING_ANALYZER_TEST_LOOP_UNROLLING_ANALYZER_SMALL_LOOP_TEST_DUMMY.p().m() = {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_loop_unrolling_analyzer_small_loop_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"LoopUnrollingAnalyzerSmallLoopTest".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        332,
                    ))
                    .0,
                ),
            )
            .add_test_suite_instantiation(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"LoopUnrollingAnalyzerTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Some(gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_small_loop_test_eval_generator_plain),
                Some(
                    gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_small_loop_test_eval_generate_name_plain,
                ),
                c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".p(),
                332,
            )
    };
}

/// Checking that the LoopUnrollingAnalyzer correctly computes the number of
/// iterations of small loops.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest {
    pub base: LoopUnrollingAnalyzerSmallLoopTest,
}

rt::derives!(LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest, base: LoopUnrollingAnalyzerSmallLoopTest);

impl LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest {
    pub unsafe fn test_body(&self) {
        let mut params = *WithParamInterface::<BoundedLoop>::get_param();
        rt::object!(TestInstance, test => ReducerTest::create_from_graph::<LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosure>(self, test, 1, Ptr::to(&mut LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosure { params: params.p() })));
        rt::object!(analyzer = LoopUnrollingAnalyzer::construct(test.zone(), test.graph(), false));
        rt::object!(
            stack_checks_to_remove = ZoneAbslFlatHashSetU32::construct_copy(test.graph().stack_checks_to_remove_mut())
        );
        let loop_ = get_first_loop(test.graph());
        if params.expected_iter_count as usize <= LoopUnrollingAnalyzer::MAX_ITER_FOR_STACK_CHECK_REMOVAL {
            expect_eq!(
                Ptr::to(&mut 1),
                Ptr::to(&mut RawHashSetU32U32FlatHashSetPolicy::size(&*stack_checks_to_remove)),
                u32,
                usize,
                c"1u",
                c"stack_checks_to_remove.size()",
                c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc",
                364
            );
            expect_true!(
                RawHashSetU32U32FlatHashSetPolicy::contains::<u32, u32>(
                    &*stack_checks_to_remove,
                    Ptr::to(&mut loop_.index().id())
                ),
                c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc",
                c"stack_checks_to_remove.contains(loop.index().id())",
                365
            );
            let iter_count = analyzer.get_iteration_count(loop_);
            assert_true!(
                iter_count.is_approx(),
                c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc",
                c"iter_count.IsApprox()",
                368
            );
            expect_true_2!(
                iter_count.is_smaller_than(LoopUnrollingAnalyzer::MAX_ITER_FOR_STACK_CHECK_REMOVAL),
                c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc",
                c"iter_count.IsSmallerThan( LoopUnrollingAnalyzer::kMaxIterForStackCheckRemoval)",
                370
            );
        } else {
            expect_eq!(
                Ptr::to(&mut 0),
                Ptr::to(&mut RawHashSetU32U32FlatHashSetPolicy::size(&*stack_checks_to_remove)),
                u32,
                usize,
                c"0u",
                c"stack_checks_to_remove.size()",
                c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc",
                372
            );
            expect_false!(
                RawHashSetU32U32FlatHashSetPolicy::contains::<u32, u32>(
                    &*stack_checks_to_remove,
                    Ptr::to(&mut loop_.index().id())
                ),
                c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc",
                c"stack_checks_to_remove.contains(loop.index().id())",
                373
            );
            let iter_count = analyzer.get_iteration_count(loop_);
            assert_true!(
                iter_count.is_approx(),
                c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc",
                c"iter_count.IsApprox()",
                376
            );
            expect_false_2!(
                iter_count.is_smaller_than(LoopUnrollingAnalyzer::MAX_ITER_FOR_STACK_CHECK_REMOVAL),
                c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc",
                c"iter_count.IsSmallerThan( LoopUnrollingAnalyzer::kMaxIterForStackCheckRemoval)",
                378
            );
        }
    }
}

pub static LOOP_UNROLLING_ANALYZER_LARGE_LOOP_TEST_LARGE_LOOP_ITER_COUNT_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_loop_unrolling_analyzer_large_loop_test_large_loop_iter_count_test_gtest_registering_dummy() {
    *LOOP_UNROLLING_ANALYZER_LARGE_LOOP_TEST_LARGE_LOOP_ITER_COUNT_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest::add_to_registry();
}

impl LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest {
    #[inline]
    pub unsafe fn destroy(&self) { LoopUnrollingAnalyzerSmallLoopTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosure {
    pub params: Ptr<BoundedLoop>,
}

impl LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        rt::object!(ScopedVar<Word32, AssemblerVariableReducer>, index = ScopedVar::<Word32, AssemblerVariableReducer>::construct::<TestInstance, ConstOrV<Word32, u32>, (), EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>, List1_3>(asm, <ConstOrV<Word32, u32>>::new(self.params.init as u32)));
        {
            rt::local!(parts, TupleBoolLoopLabel);
            {
                rt::temp!(t, function_3<V<Word32>>);
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .control_flow_helper_while(parts, {
                        t.p().construct(
                            LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance {
                                asm,
                                params: self.params,
                                index,
                            },
                        );
                        t.live()
                    });
            }
            let _parts = rt::guard(parts);
            let run_loop_347 = parts.__base.__value.p();
            let loop_header_xx = parts.__base.base___tuple_leaf_.__value.p();
            let loop_exit_xx = parts.__base.base___tuple_leaf__.__value.p();
            if *run_loop_347 {
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).js_loop_stack_check(
                    rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                        .no_context_constant(),
                    V::from_op_index(asm.build_frame_state()),
                );
                // Advance the {index}.
                index.assign::<ConstOrV<Word32, u32>, EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>, List1_3>(<ConstOrV<Word32, u32>>::from_v(emit_binop(asm, self.params.binop, index.to_const_or_v::<u32, EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>>(), <ConstOrV<Word32, u32>>::new(self.params.increment as u32))));
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .control_flow_helper_end_while_loop(loop_header_xx, loop_exit_xx);
            }
        }
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .return_(index.to_op_index::<List1_3>());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance {
    pub asm: Ptr<TestInstance>,
    pub params: Ptr<BoundedLoop>,
    pub index: Ptr<ScopedVar<Word32, AssemblerVariableReducer>>,
}

impl LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance {
    #[inline]
    pub unsafe fn call(&self) -> V<Word32> {
        rt::base_after!(self.asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).resolve_word32(Ptr::to(
            &mut <ConstOrV<Word32, u32>>::from_v(emit_cmp(
                self.asm,
                self.params.cmp,
                self.index.to_const_or_v::<u32, EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>>(),
                <ConstOrV<Word32, u32>>::new(self.params.max as u32),
            )),
        ))
    }
}

impl LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest {
    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        // Checking that the LoopUnrollingAnalyzer correctly computes the number of
        // iterations of small loops.
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_loop_unrolling_analyzer_small_loop_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"LoopUnrollingAnalyzerLargeLoopTest".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        339,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"LoopUnrollingAnalyzerLargeLoopTest".p(),
                c"LargeLoopIterCount".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, BoundedLoop>>())
                        .cast::<TestMetaFactory<Self, BoundedLoop>>(),
                    TestMetaFactory::<Self, BoundedLoop>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        339,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        LoopUnrollingAnalyzerSmallLoopTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOOP_UNROLLING_ANALYZER_LARGE_LOOP_TEST_LARGE_LOOP_ITER_COUNT_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(LOOP_UNROLLING_ANALYZER_LARGE_LOOP_TEST_LARGE_LOOP_ITER_COUNT_TEST_VTABLE, 1));
        // Checking that the LoopUnrollingAnalyzer correctly computes the number of
        // iterations of small loops.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestVtable {
    pub destroy: unsafe fn(*mut LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest),
    pub delete: unsafe fn(*mut LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest),
    pub set_up: unsafe fn(*mut LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest),
    pub tear_down: unsafe fn(*mut LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest),
    pub test_body: unsafe fn(*mut LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest),
    pub setup:
        unsafe fn(*mut LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_UNROLLING_ANALYZER_LARGE_LOOP_TEST_LARGE_LOOP_ITER_COUNT_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestVtable>,
    rt::VTable<WithParamInterfaceVtable<BoundedLoop>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest,
            base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<BoundedLoop> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest,
                        base.base_with_param_interface
                    ))
                    .cast::<LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest,
                        base.base_with_param_interface
                    ))
                    .cast::<LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest,
                            base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub unsafe fn gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_large_loop_test_eval_generate_name_plain(
    p0: *mut string,
    p1: *const TestParamInfo<BoundedLoop>,
) {
    gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_large_loop_test_eval_generate_name_(
        Ptr::new(p0),
        Ptr::new(p1),
    )
}

pub unsafe fn gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_large_loop_test_eval_generate_name_(
    ret: Ptr<string>,
    info: Ptr<TestParamInfo<BoundedLoop>>,
) {
    if always_false() {
        let mut t = rt::room!(TupleParamGenerator<TupleImplUsize<ParamGenerator<BoundedLoop>>>);
        {
            rt::temp!(t_2, ParamGenerator<BoundedLoop>);
            values_in::<BoundedLoop, 6>(t_2.p(), LARGE_BOUNDED_LOOPS.p());
            make_tuple(t.p(), t_2.live());
        }
        let _t = rt::guard(t.p());
    }
    default_param_name(ret, info);
}

pub unsafe fn gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_large_loop_test_eval_generator_plain(
    p0: *mut ParamGenerator<BoundedLoop>,
) {
    gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_large_loop_test_eval_generator_(Ptr::new(p0))
}

pub unsafe fn gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_large_loop_test_eval_generator_(
    ret: Ptr<ParamGenerator<BoundedLoop>>,
) {
    values_in::<_, 6>(ret, LARGE_BOUNDED_LOOPS.p());
}

pub static GTEST_LOOP_UNROLLING_ANALYZER_TEST_LOOP_UNROLLING_ANALYZER_LARGE_LOOP_TEST_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_large_loop_test_dummy() {
    *GTEST_LOOP_UNROLLING_ANALYZER_TEST_LOOP_UNROLLING_ANALYZER_LARGE_LOOP_TEST_DUMMY.p().m() = {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_loop_unrolling_analyzer_small_loop_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"LoopUnrollingAnalyzerLargeLoopTest".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        384,
                    ))
                    .0,
                ),
            )
            .add_test_suite_instantiation(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"LoopUnrollingAnalyzerTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Some(gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_large_loop_test_eval_generator_plain),
                Some(
                    gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_large_loop_test_eval_generate_name_plain,
                ),
                c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".p(),
                384,
            )
    };
}

/// Checking that the LoopUnrollingAnalyzer correctly computes the number of
/// iterations of small loops.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest {
    pub base: LoopUnrollingAnalyzerSmallLoopTest,
}

rt::derives!(LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest, base: LoopUnrollingAnalyzerSmallLoopTest);

impl LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest {
    pub unsafe fn test_body(&self) {
        let mut params = *WithParamInterface::<BoundedLoop>::get_param();
        rt::object!(TestInstance, test => ReducerTest::create_from_graph::<LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosure>(self, test, 1, Ptr::to(&mut LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosure { params: params.p() })));
        rt::object!(analyzer = LoopUnrollingAnalyzer::construct(test.zone(), test.graph(), false));
        rt::object!(
            stack_checks_to_remove = ZoneAbslFlatHashSetU32::construct_copy(test.graph().stack_checks_to_remove_mut())
        );
        let loop_ = get_first_loop(test.graph());
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut RawHashSetU32U32FlatHashSetPolicy::size(&*stack_checks_to_remove)),
            u32,
            usize,
            c"0u",
            c"stack_checks_to_remove.size()",
            c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc",
            413
        );
        expect_false!(
            RawHashSetU32U32FlatHashSetPolicy::contains::<u32, u32>(
                &*stack_checks_to_remove,
                Ptr::to(&mut loop_.index().id())
            ),
            c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc",
            c"stack_checks_to_remove.contains(loop.index().id())",
            414
        );
        let iter_count = analyzer.get_iteration_count(loop_);
        expect_true_2!(
            iter_count.is_unknown(),
            c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc",
            c"iter_count.IsUnknown()",
            417
        );
    }
}

pub static LOOP_UNROLLING_ANALYZER_OVERFLOW_TEST_LARGE_LOOP_ITER_COUNT_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_loop_unrolling_analyzer_overflow_test_large_loop_iter_count_test_gtest_registering_dummy() {
    *LOOP_UNROLLING_ANALYZER_OVERFLOW_TEST_LARGE_LOOP_ITER_COUNT_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest::add_to_registry();
}

impl LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest {
    #[inline]
    pub unsafe fn destroy(&self) { LoopUnrollingAnalyzerSmallLoopTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosure {
    pub params: Ptr<BoundedLoop>,
}

impl LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        rt::object!(ScopedVar<Word32, AssemblerVariableReducer>, index = ScopedVar::<Word32, AssemblerVariableReducer>::construct::<TestInstance, ConstOrV<Word32, u32>, (), EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>, List1_3>(asm, <ConstOrV<Word32, u32>>::new(self.params.init as u32)));
        {
            rt::local!(parts, TupleBoolLoopLabel);
            {
                rt::temp!(t, function_3<V<Word32>>);
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .control_flow_helper_while(parts, {
                        t.p().construct(
                            LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance {
                                asm,
                                params: self.params,
                                index,
                            },
                        );
                        t.live()
                    });
            }
            let _parts = rt::guard(parts);
            let run_loop_399 = parts.__base.__value.p();
            let loop_header_xx = parts.__base.base___tuple_leaf_.__value.p();
            let loop_exit_xx = parts.__base.base___tuple_leaf__.__value.p();
            if *run_loop_399 {
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).js_loop_stack_check(
                    rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                        .no_context_constant(),
                    V::from_op_index(asm.build_frame_state()),
                );
                // Advance the {index}.
                index.assign::<ConstOrV<Word32, u32>, EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>, List1_3>(<ConstOrV<Word32, u32>>::from_v(emit_binop(asm, self.params.binop, index.to_const_or_v::<u32, EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>>(), <ConstOrV<Word32, u32>>::new(self.params.increment as u32))));
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .control_flow_helper_end_while_loop(loop_header_xx, loop_exit_xx);
            }
        }
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .return_(index.to_op_index::<List1_3>());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance {
    pub asm: Ptr<TestInstance>,
    pub params: Ptr<BoundedLoop>,
    pub index: Ptr<ScopedVar<Word32, AssemblerVariableReducer>>,
}

impl LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance {
    #[inline]
    pub unsafe fn call(&self) -> V<Word32> {
        rt::base_after!(self.asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).resolve_word32(Ptr::to(
            &mut <ConstOrV<Word32, u32>>::from_v(emit_cmp(
                self.asm,
                self.params.cmp,
                self.index.to_const_or_v::<u32, EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>>(),
                <ConstOrV<Word32, u32>>::new(self.params.max as u32),
            )),
        ))
    }
}

impl LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest {
    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        // Checking that the LoopUnrollingAnalyzer correctly computes the number of
        // iterations of small loops.
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_loop_unrolling_analyzer_small_loop_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"LoopUnrollingAnalyzerOverflowTest".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        391,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"LoopUnrollingAnalyzerOverflowTest".p(),
                c"LargeLoopIterCount".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, BoundedLoop>>())
                        .cast::<TestMetaFactory<Self, BoundedLoop>>(),
                    TestMetaFactory::<Self, BoundedLoop>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        391,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        LoopUnrollingAnalyzerSmallLoopTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOOP_UNROLLING_ANALYZER_OVERFLOW_TEST_LARGE_LOOP_ITER_COUNT_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(LOOP_UNROLLING_ANALYZER_OVERFLOW_TEST_LARGE_LOOP_ITER_COUNT_TEST_VTABLE, 1));
        // Checking that the LoopUnrollingAnalyzer correctly computes the number of
        // iterations of small loops.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestVtable {
    pub destroy: unsafe fn(*mut LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest),
    pub delete: unsafe fn(*mut LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest),
    pub set_up: unsafe fn(*mut LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest),
    pub tear_down: unsafe fn(*mut LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest),
    pub test_body: unsafe fn(*mut LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest),
    pub setup:
        unsafe fn(*mut LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_UNROLLING_ANALYZER_OVERFLOW_TEST_LARGE_LOOP_ITER_COUNT_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestVtable>,
    rt::VTable<WithParamInterfaceVtable<BoundedLoop>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest,
            base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<BoundedLoop> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest,
                        base.base_with_param_interface
                    ))
                    .cast::<LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest,
                        base.base_with_param_interface
                    ))
                    .cast::<LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest,
                            base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub unsafe fn gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_overflow_test_eval_generate_name_plain(
    p0: *mut string,
    p1: *const TestParamInfo<BoundedLoop>,
) {
    gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_overflow_test_eval_generate_name_(
        Ptr::new(p0),
        Ptr::new(p1),
    )
}

pub unsafe fn gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_overflow_test_eval_generate_name_(
    ret: Ptr<string>,
    info: Ptr<TestParamInfo<BoundedLoop>>,
) {
    if always_false() {
        let mut t = rt::room!(TupleParamGenerator<TupleImplUsize<ParamGenerator<BoundedLoop>>>);
        {
            rt::temp!(t_2, ParamGenerator<BoundedLoop>);
            values_in::<BoundedLoop, 10>(t_2.p(), UNDER_OVERFLOW_BOUNDED_LOOPS.p());
            make_tuple(t.p(), t_2.live());
        }
        let _t = rt::guard(t.p());
    }
    default_param_name(ret, info);
}

pub unsafe fn gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_overflow_test_eval_generator_plain(
    p0: *mut ParamGenerator<BoundedLoop>,
) {
    gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_overflow_test_eval_generator_(Ptr::new(p0))
}

pub unsafe fn gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_overflow_test_eval_generator_(
    ret: Ptr<ParamGenerator<BoundedLoop>>,
) {
    values_in::<_, 10>(ret, UNDER_OVERFLOW_BOUNDED_LOOPS.p());
}

pub static GTEST_LOOP_UNROLLING_ANALYZER_TEST_LOOP_UNROLLING_ANALYZER_OVERFLOW_TEST_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_overflow_test_dummy() {
    *GTEST_LOOP_UNROLLING_ANALYZER_TEST_LOOP_UNROLLING_ANALYZER_OVERFLOW_TEST_DUMMY.p().m() = {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_loop_unrolling_analyzer_small_loop_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"LoopUnrollingAnalyzerOverflowTest".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        422,
                    ))
                    .0,
                ),
            )
            .add_test_suite_instantiation(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"LoopUnrollingAnalyzerTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Some(gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_overflow_test_eval_generator_plain),
                Some(gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_overflow_test_eval_generate_name_plain),
                c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".p(),
                422,
            )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BoundedPartialLoop {
    pub init: i32,
    pub cmp: Cmp,
    pub binop: Binop,
    pub max: i32,
    pub loop_body_size: u32,
    pub expected_unroll_count: u32,
    pub name: Ptr<i8>,
}

pub unsafe fn print_bounded_partial_loop(os: Ptr<ostream>, loop_: Ptr<BoundedPartialLoop>) -> Ptr<ostream> {
    print_str(os, loop_.name)
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<BoundedPartialLoop>>: op_shl(os: Self, loop_: Ptr<BoundedPartialLoop>) -> Self = print_bounded_partial_loop);

pub static PARTIALLY_UNROLLED_LOOPS: rt::Const<[BoundedPartialLoop; 5]> = rt::Const::new([
    BoundedPartialLoop {
        init: 0,
        cmp: Cmp::Int32LessThan,
        binop: Binop::Word32Add,
        max: 80,
        loop_body_size: 8,
        expected_unroll_count: 4,
        name: Ptr::new(c"for (int32_t i = 0;  i < 80;  i += 8)".as_ptr()),
    },
    BoundedPartialLoop {
        init: 0,
        cmp: Cmp::Int32LessThan,
        binop: Binop::Word32Add,
        max: 160,
        loop_body_size: 16,
        expected_unroll_count: 4,
        name: Ptr::new(c"for (int32_t i = 0;  i < 160;  i += 16)".as_ptr()),
    },
    BoundedPartialLoop {
        init: 0,
        cmp: Cmp::Int32LessThan,
        binop: Binop::Word32Add,
        max: 240,
        loop_body_size: 24,
        expected_unroll_count: 4,
        name: Ptr::new(c"for (int32_t i = 0;  i < 240;  i += 24)".as_ptr()),
    },
    BoundedPartialLoop {
        init: 0,
        cmp: Cmp::Int32LessThan,
        binop: Binop::Word32Add,
        max: 320,
        loop_body_size: 32,
        expected_unroll_count: 3,
        name: Ptr::new(c"for (int32_t i = 0;  i < 320;  i += 32)".as_ptr()),
    },
    BoundedPartialLoop {
        init: 0,
        cmp: Cmp::Int32LessThan,
        binop: Binop::Word32Add,
        max: 400,
        loop_body_size: 40,
        expected_unroll_count: 0,
        name: Ptr::new(c"for (int32_t i = 0;  i < 400;  i += 40)".as_ptr()),
    },
]);

/// Checking that the LoopUnrollingAnalyzer determines the partial unroll count
/// base upon the size of the loop.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest {
    pub base: LoopUnrollingAnalyzerPartialUnrollTest,
}

rt::derives!(LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest, base: LoopUnrollingAnalyzerPartialUnrollTest);

impl LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest {
    pub unsafe fn test_body(&self) {
        let mut params = *WithParamInterface::<BoundedPartialLoop>::get_param();
        rt::object!(TestInstance, test => ReducerTest::create_from_graph::<LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosure>(self, test, 1, Ptr::to(&mut LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosure { params: params.p() })));
        let is_wasm = true;
        rt::object!(analyzer = LoopUnrollingAnalyzer::construct(test.zone(), test.graph(), is_wasm));
        let loop_ = get_first_loop(test.graph());
        expect_eq!(
            Ptr::to(&mut analyzer.should_partially_unroll_loop(loop_)),
            Ptr::to(&mut (params.expected_unroll_count != 0)),
            bool,
            bool,
            c"analyzer.ShouldPartiallyUnrollLoop(&loop)",
            c"params.expected_unroll_count != 0",
            c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc",
            481
        );
        if analyzer.should_partially_unroll_loop(loop_) {
            expect_eq_2!(
                params.expected_unroll_count.p(),
                Ptr::to(&mut analyzer.get_partial_unroll_count(loop_)),
                u32,
                usize,
                c"params.expected_unroll_count",
                c"analyzer.GetPartialUnrollCount(&loop)",
                c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc",
                484
            );
        }
    }
}

pub static LOOP_UNROLLING_ANALYZER_PARTIAL_UNROLL_TEST_PARTIAL_UNROLL_COUNT_TEST_GTEST_REGISTERING_DUMMY: rt::Global<
    i32,
> = rt::Global::zeroed();

pub unsafe fn start_loop_unrolling_analyzer_partial_unroll_test_partial_unroll_count_test_gtest_registering_dummy() {
    *LOOP_UNROLLING_ANALYZER_PARTIAL_UNROLL_TEST_PARTIAL_UNROLL_COUNT_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest::add_to_registry();
}

impl LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest {
    #[inline]
    pub unsafe fn destroy(&self) { LoopUnrollingAnalyzerPartialUnrollTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosure {
    pub params: Ptr<BoundedPartialLoop>,
}

impl LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        rt::object!(ScopedVar<Word32, AssemblerVariableReducer>, index = ScopedVar::<Word32, AssemblerVariableReducer>::construct::<TestInstance, ConstOrV<Word32, u32>, (), EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>, List1_3>(asm, <ConstOrV<Word32, u32>>::new(self.params.init as u32)));
        {
            rt::local!(parts, TupleBoolLoopLabel);
            {
                rt::temp!(t, function_3<V<Word32>>);
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .control_flow_helper_while(parts, {
                        t.p().construct(
                            LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance {
                                asm,
                                params: self.params,
                                index,
                            },
                        );
                        t.live()
                    });
            }
            let _parts = rt::guard(parts);
            let run_loop_464 = parts.__base.__value.p();
            let loop_header_xx = parts.__base.base___tuple_leaf_.__value.p();
            let loop_exit_xx = parts.__base.base___tuple_leaf__.__value.p();
            if *run_loop_464 {
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .wasm_stack_check(JSStackCheckOpKind::Loop);
                // Advance the {index} a number of times.
                let mut i: u32 = 0;
                while i < self.params.loop_body_size {
                    index.assign::<ConstOrV<Word32, u32>, EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>, List1_3>(<ConstOrV<Word32, u32>>::from_v(emit_binop(asm, self.params.binop, index.to_const_or_v::<u32, EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>>(), <ConstOrV<Word32, u32>>::new(1))));
                    i += 1;
                }
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .control_flow_helper_end_while_loop(loop_header_xx, loop_exit_xx);
            }
        }
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .return_(index.to_op_index::<List1_3>());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance {
    pub asm: Ptr<TestInstance>,
    pub params: Ptr<BoundedPartialLoop>,
    pub index: Ptr<ScopedVar<Word32, AssemblerVariableReducer>>,
}

impl LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance {
    #[inline]
    pub unsafe fn call(&self) -> V<Word32> {
        rt::base_after!(self.asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).resolve_word32(Ptr::to(
            &mut <ConstOrV<Word32, u32>>::from_v(emit_cmp(
                self.asm,
                self.params.cmp,
                self.index.to_const_or_v::<u32, EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>>(),
                <ConstOrV<Word32, u32>>::new(self.params.max as u32),
            )),
        ))
    }
}

impl LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest {
    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        // Checking that the LoopUnrollingAnalyzer determines the partial unroll count
        // base upon the size of the loop.
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_loop_unrolling_analyzer_partial_unroll_test(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"LoopUnrollingAnalyzerPartialUnrollTest".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        456,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"LoopUnrollingAnalyzerPartialUnrollTest".p(),
                c"PartialUnrollCount".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, BoundedPartialLoop>>())
                        .cast::<TestMetaFactory<Self, BoundedPartialLoop>>(),
                    TestMetaFactory::<Self, BoundedPartialLoop>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        456,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        LoopUnrollingAnalyzerPartialUnrollTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOOP_UNROLLING_ANALYZER_PARTIAL_UNROLL_TEST_PARTIAL_UNROLL_COUNT_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(LOOP_UNROLLING_ANALYZER_PARTIAL_UNROLL_TEST_PARTIAL_UNROLL_COUNT_TEST_VTABLE, 1));
        // Checking that the LoopUnrollingAnalyzer determines the partial unroll count
        // base upon the size of the loop.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestVtable {
    pub destroy: unsafe fn(*mut LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest),
    pub delete: unsafe fn(*mut LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest),
    pub set_up: unsafe fn(*mut LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest),
    pub tear_down: unsafe fn(*mut LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest),
    pub test_body: unsafe fn(*mut LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest),
    pub setup: unsafe fn(
        *mut LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_UNROLLING_ANALYZER_PARTIAL_UNROLL_TEST_PARTIAL_UNROLL_COUNT_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestVtable>,
    rt::VTable<WithParamInterfaceVtable<BoundedPartialLoop>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest,
            base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<BoundedPartialLoop> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest,
                        base.base_with_param_interface
                    ))
                    .cast::<LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest,
                        base.base_with_param_interface
                    ))
                    .cast::<LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest,
                            base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub unsafe fn gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_partial_unroll_test_eval_generate_name_plain(
    p0: *mut string,
    p1: *const TestParamInfo<BoundedPartialLoop>,
) {
    gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_partial_unroll_test_eval_generate_name_(
        Ptr::new(p0),
        Ptr::new(p1),
    )
}

pub unsafe fn gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_partial_unroll_test_eval_generate_name_(
    ret: Ptr<string>,
    info: Ptr<TestParamInfo<BoundedPartialLoop>>,
) {
    if always_false() {
        let mut t = rt::room!(TupleParamGenerator<TupleImplUsize<ParamGenerator<BoundedPartialLoop>>>);
        {
            rt::temp!(t_2, ParamGenerator<BoundedPartialLoop>);
            values_in::<BoundedPartialLoop, 5>(t_2.p(), PARTIALLY_UNROLLED_LOOPS.p());
            make_tuple(t.p(), t_2.live());
        }
        let _t = rt::guard(t.p());
    }
    default_param_name(ret, info);
}

pub unsafe fn gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_partial_unroll_test_eval_generator_plain(
    p0: *mut ParamGenerator<BoundedPartialLoop>,
) {
    gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_partial_unroll_test_eval_generator_(Ptr::new(p0))
}

pub unsafe fn gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_partial_unroll_test_eval_generator_(
    ret: Ptr<ParamGenerator<BoundedPartialLoop>>,
) {
    values_in::<_, 5>(ret, PARTIALLY_UNROLLED_LOOPS.p());
}

pub static GTEST_LOOP_UNROLLING_ANALYZER_TEST_LOOP_UNROLLING_ANALYZER_PARTIAL_UNROLL_TEST_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_partial_unroll_test_dummy() {
    *GTEST_LOOP_UNROLLING_ANALYZER_TEST_LOOP_UNROLLING_ANALYZER_PARTIAL_UNROLL_TEST_DUMMY.p().m() = {
        UnitTest::get_instance().parameterized_test_registry().get_test_suite_pattern_holder_loop_unrolling_analyzer_partial_unroll_test(Ptr::to(&mut rt::scoped(string::with_value(c"LoopUnrollingAnalyzerPartialUnrollTest".p(), rt::zeroed!(allocator<i8>))).0), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 490)).0)).add_test_suite_instantiation(Ptr::to(&mut rt::scoped(string::with_value(c"LoopUnrollingAnalyzerTest".p(), rt::zeroed!(allocator<i8>))).0), Some(gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_partial_unroll_test_eval_generator_plain), Some(gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_partial_unroll_test_eval_generate_name_plain), c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".p(), 490)
    };
}
