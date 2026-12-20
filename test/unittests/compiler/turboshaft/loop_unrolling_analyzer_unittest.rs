// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc

use crate::lib::type_traits;
use crate::lib::functional::function_2;
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{TupleBoolLoopLabel, TupleImplUsize, TupleParamGenerator, make_tuple_move};
use crate::lib::utility::swap_mut;
use crate::src::base::iterator::DerefPtrIterator;
use crate::src::base::logging::unreachable;
use crate::src::base::template_meta_programming::list::List1_3;
use crate::src::compiler::operator::PrintOpcode;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceVariableReducer, EmitProjectionReducer, ScopedVar, Var,
};
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{ConstOrV, LazyFrameState, V, Word32};
use crate::src::compiler::turboshaft::loop_unrolling_reducer::{IterationCount, LoopUnrollingAnalyzer};
use crate::src::compiler::turboshaft::operations::JSStackCheckOpKind;
use crate::src::zone::zone_containers::ZoneAbslFlatHashSetU32;
use crate::test_::unittests::compiler::turboshaft::reducer_test::{Call, ReducerTest, TestInstance};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerVariableReducer;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::RawHashSetU32U32FlatHashSetPolicy;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestSetupShouldBeSpelledSetUp, UnitTest, WithParamInterface, WithParamInterfaceVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::values_in;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, always_false,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, ParameterizedTestSuiteInfo, ParameterizedTestSuiteRegistry, TestMetaFactory, TestMetaFactoryBase,
    TestParamInfo, default_param_name,
};
use crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerTest {
    pub base: ReducerTest,
}

impl LoopUnrollingAnalyzerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ReducerTest::construct(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) = rt::table!(LOOP_UNROLLING_ANALYZER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ReducerTest::destroy(this as *mut ReducerTest); }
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
        type_info: std::ptr::null(),
        slots: LoopUnrollingAnalyzerTestVtable {
            destroy: LoopUnrollingAnalyzerTest::destroy,
            delete: |p0| unsafe {
                LoopUnrollingAnalyzerTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerTestWithParam<T> {
    pub base_loop_unrolling_analyzer_test: LoopUnrollingAnalyzerTest,
    pub base_with_param_interface: WithParamInterface<T>,
    pub _of: std::marker::PhantomData<T>,
}

pub type LoopUnrollingAnalyzerSmallLoopTest = LoopUnrollingAnalyzerTestWithParam<BoundedLoop>;

impl LoopUnrollingAnalyzerSmallLoopTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopUnrollingAnalyzerTest::construct(this as *mut LoopUnrollingAnalyzerTest);
        *rt::base_after::<LoopUnrollingAnalyzerTest, _, WithParamInterface<BoundedLoop>>(this) =
            WithParamInterface::<BoundedLoop>::new();
        *(this as *mut *const rt::Table) = rt::table!(LOOP_UNROLLING_ANALYZER_TEST_WITH_PARAM_BOUNDED_LOOP_VTABLE);
        (*this).base_with_param_interface.vptr =
            rt::table!(LOOP_UNROLLING_ANALYZER_TEST_WITH_PARAM_BOUNDED_LOOP_VTABLE, 1);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithParamInterface::<BoundedLoop>::destroy(rt::base_after::<LoopUnrollingAnalyzerTest, _, _>(this));
        LoopUnrollingAnalyzerTest::destroy(this as *mut LoopUnrollingAnalyzerTest);
    }
}

pub type LoopUnrollingAnalyzerPartialUnrollTest = LoopUnrollingAnalyzerTestWithParam<BoundedPartialLoop>;

impl LoopUnrollingAnalyzerPartialUnrollTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopUnrollingAnalyzerTest::construct(this as *mut LoopUnrollingAnalyzerTest);
        *rt::base_after::<LoopUnrollingAnalyzerTest, _, WithParamInterface<BoundedPartialLoop>>(this) =
            WithParamInterface::<BoundedPartialLoop>::new();
        *(this as *mut *const rt::Table) =
            rt::table!(LOOP_UNROLLING_ANALYZER_TEST_WITH_PARAM_BOUNDED_PARTIAL_LOOP_VTABLE);
        (*this).base_with_param_interface.vptr =
            rt::table!(LOOP_UNROLLING_ANALYZER_TEST_WITH_PARAM_BOUNDED_PARTIAL_LOOP_VTABLE, 1);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithParamInterface::<BoundedPartialLoop>::destroy(rt::base_after::<LoopUnrollingAnalyzerTest, _, _>(this));
        LoopUnrollingAnalyzerTest::destroy(this as *mut LoopUnrollingAnalyzerTest);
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
    pub _of: std::marker::PhantomData<T>,
}

pub type LoopUnrollingAnalyzerSmallLoopTestVtable = LoopUnrollingAnalyzerTestWithParamVtable<BoundedLoop>;

pub static LOOP_UNROLLING_ANALYZER_TEST_WITH_PARAM_BOUNDED_LOOP_VTABLE: rt::Const<(
    rt::VTable<LoopUnrollingAnalyzerSmallLoopTestVtable>,
    rt::VTable<WithParamInterfaceVtable<BoundedLoop>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoopUnrollingAnalyzerSmallLoopTestVtable {
            destroy: LoopUnrollingAnalyzerSmallLoopTest::destroy,
            delete: |p0| unsafe {
                LoopUnrollingAnalyzerSmallLoopTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(LoopUnrollingAnalyzerSmallLoopTest, base_with_param_interface) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<BoundedLoop> {
            destroy: |p0| unsafe {
                LoopUnrollingAnalyzerSmallLoopTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(LoopUnrollingAnalyzerSmallLoopTest, base_with_param_interface))
                        as *mut LoopUnrollingAnalyzerSmallLoopTest,
                )
            },
            delete: |p0| unsafe {
                LoopUnrollingAnalyzerSmallLoopTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(LoopUnrollingAnalyzerSmallLoopTest, base_with_param_interface))
                        as *mut LoopUnrollingAnalyzerSmallLoopTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(LoopUnrollingAnalyzerSmallLoopTest, base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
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
        type_info: std::ptr::null(),
        slots: LoopUnrollingAnalyzerPartialUnrollTestVtable {
            destroy: LoopUnrollingAnalyzerPartialUnrollTest::destroy,
            delete: |p0| unsafe {
                LoopUnrollingAnalyzerPartialUnrollTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(LoopUnrollingAnalyzerPartialUnrollTest, base_with_param_interface) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<BoundedPartialLoop> {
            destroy: |p0| unsafe {
                LoopUnrollingAnalyzerPartialUnrollTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(LoopUnrollingAnalyzerPartialUnrollTest, base_with_param_interface))
                        as *mut LoopUnrollingAnalyzerPartialUnrollTest,
                )
            },
            delete: |p0| unsafe {
                LoopUnrollingAnalyzerPartialUnrollTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(LoopUnrollingAnalyzerPartialUnrollTest, base_with_param_interface))
                        as *mut LoopUnrollingAnalyzerPartialUnrollTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(LoopUnrollingAnalyzerPartialUnrollTest, base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub unsafe fn count_loops(graph: *const Graph) -> usize {
    let mut count: usize = 0;
    let range = Graph::blocks(graph);
    let mut begin = range.begin();
    let end = range.end();
    while !begin.eq(end) {
        let block = begin.deref();
        if Block::is_loop(block) {
            count = count.wrapping_add(1);
        }
        DerefPtrIterator::<*const Block>::inc(&raw mut begin);
    }
    count
}

pub unsafe fn get_first_loop(graph: *const Graph) -> *const Block {
    let range = Graph::blocks(graph);
    let mut begin = range.begin();
    let end = range.end();
    while !begin.eq(end) {
        let block = begin.deref();
        if Block::is_loop(block) {
            return block;
        }
        DerefPtrIterator::<*const Block>::inc(&raw mut begin);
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

pub unsafe fn print_cmp(os: *mut ostream, cmp: *const Cmp) -> *mut ostream {
    match *cmp {
        Cmp::Uint32LessThan => print_str(os, c"<ᵘ".as_ptr()),
        Cmp::Uint32LessThanOrEqual => print_str(os, c"<=ᵘ".as_ptr()),
        Cmp::Int32LessThan => print_str(os, c"<ˢ".as_ptr()),
        Cmp::Int32LessThanOrEqual => print_str(os, c"<=ˢ".as_ptr()),
        Cmp::Uint32GreaterThan => print_str(os, c">ᵘ".as_ptr()),
        Cmp::Uint32GreaterThanOrEqual => print_str(os, c">=ᵘ".as_ptr()),
        Cmp::Int32GreaterThan => print_str(os, c">ˢ".as_ptr()),
        Cmp::Int32GreaterThanOrEqual => print_str(os, c">=ᵘ".as_ptr()),
        Cmp::Word32Equal => print_str(os, c"!=".as_ptr()),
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
    left: *mut ConstOrV<Word32, u32>,
    right: *mut ConstOrV<Word32, u32>,
) -> Cmp {
    if is_greater_than(cmp) {
        swap_mut::<ConstOrV<Word32, u32>>(left, right);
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

pub unsafe fn print_binop(os: *mut ostream, binop: *const Binop) -> *mut ostream {
    match *binop {
        Binop::Word32Add => print_str(os, c"+".as_ptr()),
        Binop::Word32Sub => print_str(os, c"-".as_ptr()),
        Binop::Word32Mul => print_str(os, c"*".as_ptr()),
        Binop::Int32Div => print_str(os, c"/ˢ".as_ptr()),
        Binop::Uint32Div => print_str(os, c"/ᵘ".as_ptr()),
        Binop::Int32AddCheckOverflow => print_str(os, c"+ᵒ".as_ptr()),
        Binop::Int32SubCheckOverflow => print_str(os, c"-ᵒ".as_ptr()),
        Binop::Int32MulCheckOverflow => print_str(os, c"*ᵒ".as_ptr()),
    }
}

pub unsafe fn emit_cmp(
    test_instance: *mut TestInstance,
    mut cmp: Cmp,
    mut left: ConstOrV<Word32, u32>,
    mut right: ConstOrV<Word32, u32>,
) -> V<Word32> {
    cmp = greater_than_to_less_than(cmp, &raw mut left, &raw mut right);
    match cmp {
        Cmp::Uint32LessThan => AssemblerOpInterfaceVariableReducer::uint32_less_than(
            rt::base_after::<AssemblerData, _, _>(TestInstance::asm(test_instance)),
            left,
            right,
        ),
        Cmp::Uint32LessThanOrEqual => AssemblerOpInterfaceVariableReducer::uint32_less_than_or_equal(
            rt::base_after::<AssemblerData, _, _>(TestInstance::asm(test_instance)),
            left,
            right,
        ),
        Cmp::Int32LessThan => AssemblerOpInterfaceVariableReducer::int32_less_than(
            rt::base_after::<AssemblerData, _, _>(TestInstance::asm(test_instance)),
            left,
            right,
        ),
        Cmp::Int32LessThanOrEqual => AssemblerOpInterfaceVariableReducer::int32_less_than_or_equal(
            rt::base_after::<AssemblerData, _, _>(TestInstance::asm(test_instance)),
            left,
            right,
        ),
        Cmp::Word32Equal => AssemblerOpInterfaceVariableReducer::word32_equal(
            rt::base_after::<AssemblerData, _, _>(TestInstance::asm(test_instance)),
            left,
            right,
        ),
        _ => unreachable!(),
    }
}

pub unsafe fn emit_binop(
    test_instance: *mut TestInstance,
    binop: Binop,
    left: ConstOrV<Word32, u32>,
    right: ConstOrV<Word32, u32>,
) -> V<Word32> {
    match binop {
        Binop::Word32Add => AssemblerOpInterfaceVariableReducer::word32_add(
            rt::base_after::<AssemblerData, _, _>(TestInstance::asm(test_instance)),
            left,
            right,
        ),
        Binop::Word32Sub => AssemblerOpInterfaceVariableReducer::word32_sub(
            rt::base_after::<AssemblerData, _, _>(TestInstance::asm(test_instance)),
            left,
            right,
        ),
        Binop::Word32Mul => AssemblerOpInterfaceVariableReducer::word32_mul(
            rt::base_after::<AssemblerData, _, _>(TestInstance::asm(test_instance)),
            left,
            right,
        ),
        Binop::Int32Div => AssemblerOpInterfaceVariableReducer::int32_div(
            rt::base_after::<AssemblerData, _, _>(TestInstance::asm(test_instance)),
            left,
            right,
        ),
        Binop::Uint32Div => AssemblerOpInterfaceVariableReducer::uint32_div(
            rt::base_after::<AssemblerData, _, _>(TestInstance::asm(test_instance)),
            left,
            right,
        ),
        Binop::Int32AddCheckOverflow => AssemblerOpInterfaceVariableReducer::projection_word32::<Word32, 0>(
            rt::base_after::<AssemblerData, _, _>(TestInstance::asm(test_instance)),
            AssemblerOpInterfaceVariableReducer::int32_add_check_overflow(
                rt::base_after::<AssemblerData, _, _>(TestInstance::asm(test_instance)),
                left,
                right,
            ),
        ),
        Binop::Int32SubCheckOverflow => AssemblerOpInterfaceVariableReducer::projection_word32::<Word32, 0>(
            rt::base_after::<AssemblerData, _, _>(TestInstance::asm(test_instance)),
            AssemblerOpInterfaceVariableReducer::int32_sub_check_overflow(
                rt::base_after::<AssemblerData, _, _>(TestInstance::asm(test_instance)),
                left,
                right,
            ),
        ),
        Binop::Int32MulCheckOverflow => AssemblerOpInterfaceVariableReducer::projection_word32::<Word32, 0>(
            rt::base_after::<AssemblerData, _, _>(TestInstance::asm(test_instance)),
            AssemblerOpInterfaceVariableReducer::int32_mul_check_overflow(
                rt::base_after::<AssemblerData, _, _>(TestInstance::asm(test_instance)),
                left,
                right,
            ),
        ),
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
    pub name: *const i8,
    pub expected_unroll_count: u32,
}

pub unsafe fn print_bounded_loop(os: *mut ostream, loop_: *const BoundedLoop) -> *mut ostream {
    print_str(os, (*loop_).name)
}

rt::forward!(*mut ostream as PrintOpcode<*const BoundedLoop>: print_opcode(os: Self, loop_: *const BoundedLoop) -> Self = print_bounded_loop);

pub static SMALL_BOUNDED_LOOPS: rt::Const<[BoundedLoop; 12]> = rt::Const::new([
    BoundedLoop {
        init: 0,
        cmp: Cmp::Int32LessThan,
        max: 3,
        binop: Binop::Word32Add,
        increment: 1,
        expected_iter_count: 3,
        name: c"for (int32_t i = 0;  i < 3;  i += 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 0,
        cmp: Cmp::Int32LessThanOrEqual,
        max: 3,
        binop: Binop::Word32Add,
        increment: 1,
        expected_iter_count: 4,
        name: c"for (int32_t i = 0;  i <= 3; i += 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 0,
        cmp: Cmp::Uint32LessThan,
        max: 3,
        binop: Binop::Word32Add,
        increment: 1,
        expected_iter_count: 3,
        name: c"for (uint32_t i = 0; i < 3;  i += 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 0,
        cmp: Cmp::Uint32LessThanOrEqual,
        max: 3,
        binop: Binop::Word32Add,
        increment: 1,
        expected_iter_count: 4,
        name: c"for (uint32_t i = 0; i <= 3; i += 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 1,
        cmp: Cmp::Int32GreaterThan,
        max: -2,
        binop: Binop::Word32Sub,
        increment: 1,
        expected_iter_count: 3,
        name: c"for (int32_t i = 1; i > -2; i -= 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 1,
        cmp: Cmp::Int32GreaterThan,
        max: -2,
        binop: Binop::Word32Add,
        increment: -1,
        expected_iter_count: 3,
        name: c"for (int32_t i = 1; i > -2; i += -1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 1,
        cmp: Cmp::Int32GreaterThanOrEqual,
        max: -2,
        binop: Binop::Word32Sub,
        increment: 1,
        expected_iter_count: 4,
        name: c"for (int32_t i = 1; i >= -2; i -= 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 1,
        cmp: Cmp::Int32GreaterThanOrEqual,
        max: -2,
        binop: Binop::Word32Add,
        increment: -1,
        expected_iter_count: 4,
        name: c"for (int32_t i = 1; i >= -2; i += -1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: -5,
        cmp: Cmp::Int32LessThan,
        max: -2,
        binop: Binop::Word32Add,
        increment: 1,
        expected_iter_count: 3,
        name: c"for (int32_t i = -5; i < -2; i += 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: -5,
        cmp: Cmp::Int32LessThanOrEqual,
        max: -2,
        binop: Binop::Word32Add,
        increment: 1,
        expected_iter_count: 4,
        name: c"for (int32_t i = -5; i <= -2; i += 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 3,
        cmp: Cmp::Int32LessThan,
        max: 13,
        binop: Binop::Word32Mul,
        increment: 2,
        expected_iter_count: 3,
        name: c"for (int32_t i = 3; i < 13;  i *= 2)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 3,
        cmp: Cmp::Int32LessThanOrEqual,
        max: 13,
        binop: Binop::Word32Mul,
        increment: 2,
        expected_iter_count: 3,
        name: c"for (int32_t i = 3; i <= 13; i *= 2)".as_ptr(),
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
        name: c"for (int32_t i = 0; i < 4500; i += 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 0,
        cmp: Cmp::Int32LessThan,
        max: 1000000,
        binop: Binop::Word32Add,
        increment: 1,
        expected_iter_count: 1000000,
        name: c"for (int32_t i = 0; i < 1000000; i += 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 0,
        cmp: Cmp::Uint32LessThan,
        max: 4500,
        binop: Binop::Word32Add,
        increment: 1,
        expected_iter_count: 4500,
        name: c"for (uint32_t i = 0; i < 4500; i += 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 0,
        cmp: Cmp::Uint32LessThan,
        max: 1000000,
        binop: Binop::Word32Add,
        increment: 1,
        expected_iter_count: 1000000,
        name: c"for (uint32_t i = 0; i < 1000000; i += 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 700,
        cmp: Cmp::Int32GreaterThan,
        max: -1000,
        binop: Binop::Word32Add,
        increment: -2,
        expected_iter_count: 850,
        name: c"for (int32_t i = 700; i > -1000; i += -1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 700,
        cmp: Cmp::Int32GreaterThanOrEqual,
        max: -1000,
        binop: Binop::Word32Add,
        increment: -2,
        expected_iter_count: 851,
        name: c"for (int32_t i = 700; i >= -1000; i += -1)".as_ptr(),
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
        name: c"for (int32_i = MAX_INT-2; i > MIN_INT+10; i += 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: i32::MAX - 2,
        cmp: Cmp::Int32GreaterThanOrEqual,
        max: i32::MIN + 10,
        binop: Binop::Word32Add,
        increment: 1,
        expected_iter_count: 3,
        name: c"for (int32_i = MAX_INT-2; i >= MIN_INT+10; i += 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: i32::MAX - 100,
        cmp: Cmp::Int32GreaterThan,
        max: i32::MIN + 100,
        binop: Binop::Word32Add,
        increment: 1,
        expected_iter_count: 200,
        name: c"for (int32_i = MAX_INT-100; i > MIN_INT+100; i += 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: i32::MAX - 100,
        cmp: Cmp::Int32GreaterThanOrEqual,
        max: i32::MIN + 100,
        binop: Binop::Word32Add,
        increment: 1,
        expected_iter_count: 201,
        name: c"for (int32_i = MAX_INT-100; i >= MIN_INT+100; i += 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: i32::MIN + 2,
        cmp: Cmp::Int32LessThan,
        max: i32::MAX - 10,
        binop: Binop::Word32Add,
        increment: -1,
        expected_iter_count: 3,
        name: c"for (int32_t i = MIN_INT+2; i < MAX_INT-10; i += -1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: i32::MIN + 2,
        cmp: Cmp::Int32LessThan,
        max: i32::MAX - 10,
        binop: Binop::Word32Sub,
        increment: 1,
        expected_iter_count: 3,
        name: c"for (int32_t i = MIN_INT+2; i < MAX_INT-10; i -= 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: i32::MIN + 2,
        cmp: Cmp::Int32LessThanOrEqual,
        max: i32::MAX - 10,
        binop: Binop::Word32Add,
        increment: -1,
        expected_iter_count: 3,
        name: c"for (int32_t i = MIN_INT+2; i <= MAX_INT-10; i += -1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: i32::MIN + 2,
        cmp: Cmp::Int32LessThanOrEqual,
        max: i32::MAX - 10,
        binop: Binop::Word32Sub,
        increment: 1,
        expected_iter_count: 3,
        name: c"for (int32_t i = MIN_INT+2; i <= MAX_INT-10; i -= 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: i32::MIN + 100,
        cmp: Cmp::Int32LessThan,
        max: i32::MAX - 100,
        binop: Binop::Word32Add,
        increment: -1,
        expected_iter_count: 200,
        name: c"for (int32_t i = MIN_INT+100; i < MAX_INT-100; i -= 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: i32::MIN + 100,
        cmp: Cmp::Int32LessThanOrEqual,
        max: i32::MAX - 100,
        binop: Binop::Word32Add,
        increment: -1,
        expected_iter_count: 201,
        name: c"for (int32_t i = MIN_INT+100; i <= MAX_INT-100; i -= 1)".as_ptr(),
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

impl LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut params = *WithParamInterface::<BoundedLoop>::get_param();
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph::<
                LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                1,
                &LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosure { params: &raw mut params }
            )
        );
        rt::object!(
            analyzer = LoopUnrollingAnalyzer::construct(TestInstance::zone(test), TestInstance::graph(test), false)
        );
        rt::object!(
            stack_checks_to_remove =
                ZoneAbslFlatHashSetU32::construct_copy(Graph::stack_checks_to_remove_mut(TestInstance::graph(test)))
        );
        let loop_ = get_first_loop(TestInstance::graph(test));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"stack_checks_to_remove.size()".as_ptr(),
                &1,
                &RawHashSetU32U32FlatHashSetPolicy::size(&raw const (*stack_checks_to_remove).base.base),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(),
                        322,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(RawHashSetU32U32FlatHashSetPolicy::contains::<
                        u32,
                        u32,
                        FlatHashSetPolicy<u32>,
                    >(
                        &raw const (*stack_checks_to_remove).base.base,
                        &Block::index(loop_).id()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(
                            c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc",
                        ),
                        323,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"stack_checks_to_remove.contains(loop.index().id())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let iter_count = LoopUnrollingAnalyzer::get_iteration_count(analyzer, loop_);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(iter_count.is_exact()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(
                            c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc",
                        ),
                        326,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter_count.IsExact()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"params.expected_iter_count".as_ptr(),
                c"iter_count.exact_count()".as_ptr(),
                &raw const params.expected_iter_count,
                &iter_count.exact_count(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(),
                        327,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_registering_dummy() {
    *GTEST_REGISTERING_DUMMY.p() = LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest::add_to_registry();
}

impl LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LoopUnrollingAnalyzerSmallLoopTest::destroy(this as *mut LoopUnrollingAnalyzerSmallLoopTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosure {
    pub params: *mut BoundedLoop,
}

impl LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        rt::object!(ScopedVar<Word32, AssemblerVariableReducer>, index = ScopedVar::<Word32, AssemblerVariableReducer>::construct::<TestInstance, ConstOrV<Word32, u32>, EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>, List1_3>(asm, ConstOrV::<Word32, u32>::new((*(*this).params).init as u32)));
        {
            rt::local!(parts, TupleBoolLoopLabel);
            {
                rt::temp!(t, function_2<V<Word32>>);
                AssemblerOpInterfaceVariableReducer::control_flow_helper_while(
                    parts,
                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                    {
                        function_2::<V<Word32>>::construct::<
                            LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance,
                        >(
                            t.p(),
                            LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance {
                                asm,
                                params: (*this).params,
                                index,
                            },
                        );
                        t.live()
                    },
                );
            }
            let _parts = rt::guard(parts);
            let run_loop_308 = &raw mut (*parts).__base.base___tuple_leaf.__value;
            let loop_header_xx = &raw mut (*parts).__base.base___tuple_leaf_.__value;
            let loop_exit_xx = &raw mut (*parts).__base.base___tuple_leaf__.__value;
            while *run_loop_308 {
                AssemblerOpInterfaceVariableReducer::js_loop_stack_check(
                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                    AssemblerOpInterfaceVariableReducer::no_context_constant_2(rt::base_after::<AssemblerData, _, _>(
                        TestInstance::call(asm),
                    )),
                    V::<LazyFrameState>::from_op_index(TestInstance::build_frame_state(asm)),
                );
                // Advance the {index}.
                Var::<Word32, AssemblerVariableReducer>::assign::<
                    ConstOrV<Word32, u32>,
                    EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>,
                    List1_3,
                >(
                    index as *mut Var<Word32, AssemblerVariableReducer>,
                    ConstOrV::<Word32, u32>::from_v(emit_binop(
                        asm,
                        (*(*this).params).binop,
                        Var::<Word32, AssemblerVariableReducer>::to_word32_const_or_v::<
                            EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>,
                        >(index as *const Var<Word32, AssemblerVariableReducer>),
                        ConstOrV::<Word32, u32>::new((*(*this).params).increment as u32),
                    )),
                );
                AssemblerOpInterfaceVariableReducer::control_flow_helper_end_while_loop(
                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                    loop_header_xx,
                    loop_exit_xx,
                );
                *run_loop_308 = false;
            }
        }
        AssemblerOpInterfaceVariableReducer::return_(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            Var::<Word32, AssemblerVariableReducer>::to_op_index::<List1_3>(
                index as *const Var<Word32, AssemblerVariableReducer>,
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance {
    pub asm: *mut TestInstance,
    pub params: *mut BoundedLoop,
    pub index: *mut ScopedVar<Word32, AssemblerVariableReducer>,
}

impl LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance {
    #[inline]
    pub unsafe fn call(this: *const Self) -> V<Word32> {
        AssemblerOpInterfaceVariableReducer::resolve_word32_word32(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call((*this).asm)),
            &ConstOrV::<Word32, u32>::from_v(emit_cmp(
                (*this).asm,
                (*(*this).params).cmp,
                Var::<Word32, AssemblerVariableReducer>::to_word32_const_or_v::<
                    EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>,
                >((*this).index as *const Var<Word32, AssemblerVariableReducer>),
                ConstOrV::<Word32, u32>::new((*(*this).params).max as u32),
            )),
        )
    }
}

impl LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest {
    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        // Checking that the LoopUnrollingAnalyzer correctly computes the number of
        // iterations of small loops.
        ParameterizedTestSuiteInfo::<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>::add_test_pattern(
            ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_loop_unrolling_analyzer_small_loop_test(
                UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                &mut rt::scoped(string::with_s(
                    c"LoopUnrollingAnalyzerSmallLoopTest".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                &mut rt::scoped(CodeLocation::new(
                    &mut rt::scoped(string::with_s(
                        c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                    300,
                ))
                .0,
            ),
            c"LoopUnrollingAnalyzerSmallLoopTest".as_ptr(),
            c"ExactLoopIterCount".as_ptr(),
            rt::new_at(
                rt::operator_new(size_of::<TestMetaFactory<Self, BoundedLoop>>())
                    as *mut TestMetaFactory<Self, BoundedLoop>,
                TestMetaFactory::<Self, BoundedLoop>::new(),
            ) as *mut TestMetaFactoryBase<BoundedLoop>,
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                300,
            ))
            .0,
        );
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopUnrollingAnalyzerSmallLoopTest::construct(this as *mut LoopUnrollingAnalyzerSmallLoopTest);
        *(this as *mut *const rt::Table) =
            rt::table!(LOOP_UNROLLING_ANALYZER_SMALL_LOOP_TEST_EXACT_LOOP_ITER_COUNT_TEST_VTABLE);
        (*this).base.base_with_param_interface.vptr =
            rt::table!(LOOP_UNROLLING_ANALYZER_SMALL_LOOP_TEST_EXACT_LOOP_ITER_COUNT_TEST_VTABLE, 1);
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
        type_info: std::ptr::null(),
        slots: LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestVtable {
            destroy: LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest::destroy,
            delete: |p0| unsafe {
                LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
            test_body: LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest,
            base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<BoundedLoop> {
            destroy: |p0| unsafe {
                LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest::destroy((p0 as *mut u8).sub(offset_of!(
                    LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest,
                    base.base_with_param_interface
                ))
                    as *mut LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest)
            },
            delete: |p0| unsafe {
                LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest::destroy((p0 as *mut u8).sub(offset_of!(
                    LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest,
                    base.base_with_param_interface
                ))
                    as *mut LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTest,
                    base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

rt::forward!(LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosure as Call: call(this: *const Self, asm: *mut TestInstance) = Self::call);
rt::forward!(LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance as type_traits::Call<V<Word32>, 0, (), ()>: call(this: *const Self) -> V<Word32> = Self::call);

pub unsafe fn gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_small_loop_test_eval_generate_name_(
    ret: *mut string,
    info: *const TestParamInfo<BoundedLoop>,
) {
    if always_false() {
        let mut t = rt::room!(TupleParamGenerator<TupleImplUsize<ParamGenerator<BoundedLoop>>>);
        {
            rt::temp!(t_2, ParamGenerator<BoundedLoop>);
            values_in::<BoundedLoop, 12>(t_2.p(), SMALL_BOUNDED_LOOPS.p());
            make_tuple_move::<
                TupleParamGenerator<TupleImplUsize<ParamGenerator<BoundedLoop>>>,
                ParamGenerator<BoundedLoop>,
            >(&raw mut t, t_2.live());
        }
        let _t = rt::guard(&raw mut t);
    }
    default_param_name::<BoundedLoop>(ret, info);
}

pub unsafe fn gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_small_loop_test_eval_generator_(
    ret: *mut ParamGenerator<BoundedLoop>,
) {
    values_in::<BoundedLoop, 12>(ret, SMALL_BOUNDED_LOOPS.p());
}

pub static GTEST_LOOP_UNROLLING_ANALYZER_TEST_LOOP_UNROLLING_ANALYZER_SMALL_LOOP_TEST_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_small_loop_test_dummy() {
    *GTEST_LOOP_UNROLLING_ANALYZER_TEST_LOOP_UNROLLING_ANALYZER_SMALL_LOOP_TEST_DUMMY.p() = {
        ParameterizedTestSuiteInfo::<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>::add_test_suite_instantiation(
            ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_loop_unrolling_analyzer_small_loop_test(
                UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                &mut rt::scoped(string::with_s(
                    c"LoopUnrollingAnalyzerSmallLoopTest".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                &mut rt::scoped(CodeLocation::new(
                    &mut rt::scoped(string::with_s(
                        c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                    332,
                ))
                .0,
            ),
            &mut rt::scoped(string::with_s(c"LoopUnrollingAnalyzerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            Some(gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_small_loop_test_eval_generator_),
            Some(gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_small_loop_test_eval_generate_name_),
            c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(),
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

impl LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut params = *WithParamInterface::<BoundedLoop>::get_param();
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph::<
                LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                1,
                &LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosure { params: &raw mut params }
            )
        );
        rt::object!(
            analyzer = LoopUnrollingAnalyzer::construct(TestInstance::zone(test), TestInstance::graph(test), false)
        );
        rt::object!(
            stack_checks_to_remove =
                ZoneAbslFlatHashSetU32::construct_copy(Graph::stack_checks_to_remove_mut(TestInstance::graph(test)))
        );
        let loop_ = get_first_loop(TestInstance::graph(test));
        if params.expected_iter_count as usize <= LoopUnrollingAnalyzer::MAX_ITER_FOR_STACK_CHECK_REMOVAL {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"1u".as_ptr(),
                    c"stack_checks_to_remove.size()".as_ptr(),
                    &1,
                    &RawHashSetU32U32FlatHashSetPolicy::size(&raw const (*stack_checks_to_remove).base.base),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(),
                            364,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ =
                        AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(
                                RawHashSetU32U32FlatHashSetPolicy::contains::<u32, u32, FlatHashSetPolicy<u32>>(
                                    &raw const (*stack_checks_to_remove).base.base,
                                    &Block::index(loop_).id()
                                )
                            ),
                            expected_result: true
                        }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(
                                c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc",
                            ),
                            365,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"stack_checks_to_remove.contains(loop.index().id())".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            let mut iter_count = LoopUnrollingAnalyzer::get_iteration_count(analyzer, loop_);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(iter_count.is_approx()),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(
                                c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc",
                            ),
                            368,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"iter_count.IsApprox()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(IterationCount::is_smaller_than(
                            &raw mut iter_count,
                            LoopUnrollingAnalyzer::MAX_ITER_FOR_STACK_CHECK_REMOVAL
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(
                                c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc",
                            ),
                            370,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"iter_count.IsSmallerThan( LoopUnrollingAnalyzer::kMaxIterForStackCheckRemoval)"
                                        .as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        } else {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"stack_checks_to_remove.size()".as_ptr(),
                    &0,
                    &RawHashSetU32U32FlatHashSetPolicy::size(&raw const (*stack_checks_to_remove).base.base),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(),
                            372,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ =
                        AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(
                                RawHashSetU32U32FlatHashSetPolicy::contains::<u32, u32, FlatHashSetPolicy<u32>>(
                                    &raw const (*stack_checks_to_remove).base.base,
                                    &Block::index(loop_).id()
                                )
                            ),
                            expected_result: false
                        }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(
                                c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc",
                            ),
                            373,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"stack_checks_to_remove.contains(loop.index().id())".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            let mut iter_count = LoopUnrollingAnalyzer::get_iteration_count(analyzer, loop_);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(iter_count.is_approx()),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(
                                c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc",
                            ),
                            376,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"iter_count.IsApprox()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(IterationCount::is_smaller_than(
                            &raw mut iter_count,
                            LoopUnrollingAnalyzer::MAX_ITER_FOR_STACK_CHECK_REMOVAL
                        )),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(
                                c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc",
                            ),
                            378,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"iter_count.IsSmallerThan( LoopUnrollingAnalyzer::kMaxIterForStackCheckRemoval)"
                                        .as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
    }
}

pub static LOOP_UNROLLING_ANALYZER_LARGE_LOOP_TEST_LARGE_LOOP_ITER_COUNT_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_loop_unrolling_analyzer_large_loop_test_large_loop_iter_count_test_gtest_registering_dummy() {
    *LOOP_UNROLLING_ANALYZER_LARGE_LOOP_TEST_LARGE_LOOP_ITER_COUNT_TEST_GTEST_REGISTERING_DUMMY.p() =
        LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest::add_to_registry();
}

impl LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LoopUnrollingAnalyzerSmallLoopTest::destroy(this as *mut LoopUnrollingAnalyzerSmallLoopTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosure {
    pub params: *mut BoundedLoop,
}

impl LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        rt::object!(ScopedVar<Word32, AssemblerVariableReducer>, index = ScopedVar::<Word32, AssemblerVariableReducer>::construct::<TestInstance, ConstOrV<Word32, u32>, EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>, List1_3>(asm, ConstOrV::<Word32, u32>::new((*(*this).params).init as u32)));
        {
            rt::local!(parts, TupleBoolLoopLabel);
            {
                rt::temp!(t, function_2<V<Word32>>);
                AssemblerOpInterfaceVariableReducer::control_flow_helper_while(
                    parts,
                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                    {
                        function_2::<V<Word32>>::construct::<
                            LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance,
                        >(
                            t.p(),
                            LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance {
                                asm,
                                params: (*this).params,
                                index,
                            },
                        );
                        t.live()
                    },
                );
            }
            let _parts = rt::guard(parts);
            let run_loop_347 = &raw mut (*parts).__base.base___tuple_leaf.__value;
            let loop_header_xx = &raw mut (*parts).__base.base___tuple_leaf_.__value;
            let loop_exit_xx = &raw mut (*parts).__base.base___tuple_leaf__.__value;
            while *run_loop_347 {
                AssemblerOpInterfaceVariableReducer::js_loop_stack_check(
                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                    AssemblerOpInterfaceVariableReducer::no_context_constant_2(rt::base_after::<AssemblerData, _, _>(
                        TestInstance::call(asm),
                    )),
                    V::<LazyFrameState>::from_op_index(TestInstance::build_frame_state(asm)),
                );
                // Advance the {index}.
                Var::<Word32, AssemblerVariableReducer>::assign::<
                    ConstOrV<Word32, u32>,
                    EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>,
                    List1_3,
                >(
                    index as *mut Var<Word32, AssemblerVariableReducer>,
                    ConstOrV::<Word32, u32>::from_v(emit_binop(
                        asm,
                        (*(*this).params).binop,
                        Var::<Word32, AssemblerVariableReducer>::to_word32_const_or_v::<
                            EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>,
                        >(index as *const Var<Word32, AssemblerVariableReducer>),
                        ConstOrV::<Word32, u32>::new((*(*this).params).increment as u32),
                    )),
                );
                AssemblerOpInterfaceVariableReducer::control_flow_helper_end_while_loop(
                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                    loop_header_xx,
                    loop_exit_xx,
                );
                *run_loop_347 = false;
            }
        }
        AssemblerOpInterfaceVariableReducer::return_(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            Var::<Word32, AssemblerVariableReducer>::to_op_index::<List1_3>(
                index as *const Var<Word32, AssemblerVariableReducer>,
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance {
    pub asm: *mut TestInstance,
    pub params: *mut BoundedLoop,
    pub index: *mut ScopedVar<Word32, AssemblerVariableReducer>,
}

impl LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance {
    #[inline]
    pub unsafe fn call(this: *const Self) -> V<Word32> {
        AssemblerOpInterfaceVariableReducer::resolve_word32_word32(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call((*this).asm)),
            &ConstOrV::<Word32, u32>::from_v(emit_cmp(
                (*this).asm,
                (*(*this).params).cmp,
                Var::<Word32, AssemblerVariableReducer>::to_word32_const_or_v::<
                    EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>,
                >((*this).index as *const Var<Word32, AssemblerVariableReducer>),
                ConstOrV::<Word32, u32>::new((*(*this).params).max as u32),
            )),
        )
    }
}

impl LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest {
    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        // Checking that the LoopUnrollingAnalyzer correctly computes the number of
        // iterations of small loops.
        ParameterizedTestSuiteInfo::<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>::add_test_pattern(
            ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_loop_unrolling_analyzer_small_loop_test(
                UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                &mut rt::scoped(string::with_s(
                    c"LoopUnrollingAnalyzerLargeLoopTest".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                &mut rt::scoped(CodeLocation::new(
                    &mut rt::scoped(string::with_s(
                        c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                    339,
                ))
                .0,
            ),
            c"LoopUnrollingAnalyzerLargeLoopTest".as_ptr(),
            c"LargeLoopIterCount".as_ptr(),
            rt::new_at(
                rt::operator_new(size_of::<TestMetaFactory<Self, BoundedLoop>>())
                    as *mut TestMetaFactory<Self, BoundedLoop>,
                TestMetaFactory::<Self, BoundedLoop>::new(),
            ) as *mut TestMetaFactoryBase<BoundedLoop>,
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                339,
            ))
            .0,
        );
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopUnrollingAnalyzerSmallLoopTest::construct(this as *mut LoopUnrollingAnalyzerSmallLoopTest);
        *(this as *mut *const rt::Table) =
            rt::table!(LOOP_UNROLLING_ANALYZER_LARGE_LOOP_TEST_LARGE_LOOP_ITER_COUNT_TEST_VTABLE);
        (*this).base.base_with_param_interface.vptr =
            rt::table!(LOOP_UNROLLING_ANALYZER_LARGE_LOOP_TEST_LARGE_LOOP_ITER_COUNT_TEST_VTABLE, 1);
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
        type_info: std::ptr::null(),
        slots: LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestVtable {
            destroy: LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest::destroy,
            delete: |p0| unsafe {
                LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
            test_body: LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest,
            base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<BoundedLoop> {
            destroy: |p0| unsafe {
                LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest::destroy((p0 as *mut u8).sub(offset_of!(
                    LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest,
                    base.base_with_param_interface
                ))
                    as *mut LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest)
            },
            delete: |p0| unsafe {
                LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest::destroy((p0 as *mut u8).sub(offset_of!(
                    LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest,
                    base.base_with_param_interface
                ))
                    as *mut LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTest,
                    base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

rt::forward!(LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosure as Call: call(this: *const Self, asm: *mut TestInstance) = Self::call);
rt::forward!(LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance as type_traits::Call<V<Word32>, 0, (), ()>: call(this: *const Self) -> V<Word32> = Self::call);

pub unsafe fn gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_large_loop_test_eval_generate_name_(
    ret: *mut string,
    info: *const TestParamInfo<BoundedLoop>,
) {
    if always_false() {
        let mut t = rt::room!(TupleParamGenerator<TupleImplUsize<ParamGenerator<BoundedLoop>>>);
        {
            rt::temp!(t_2, ParamGenerator<BoundedLoop>);
            values_in::<BoundedLoop, 6>(t_2.p(), LARGE_BOUNDED_LOOPS.p());
            make_tuple_move::<
                TupleParamGenerator<TupleImplUsize<ParamGenerator<BoundedLoop>>>,
                ParamGenerator<BoundedLoop>,
            >(&raw mut t, t_2.live());
        }
        let _t = rt::guard(&raw mut t);
    }
    default_param_name::<BoundedLoop>(ret, info);
}

pub unsafe fn gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_large_loop_test_eval_generator_(
    ret: *mut ParamGenerator<BoundedLoop>,
) {
    values_in::<BoundedLoop, 6>(ret, LARGE_BOUNDED_LOOPS.p());
}

pub static GTEST_LOOP_UNROLLING_ANALYZER_TEST_LOOP_UNROLLING_ANALYZER_LARGE_LOOP_TEST_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_large_loop_test_dummy() {
    *GTEST_LOOP_UNROLLING_ANALYZER_TEST_LOOP_UNROLLING_ANALYZER_LARGE_LOOP_TEST_DUMMY.p() = {
        ParameterizedTestSuiteInfo::<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>::add_test_suite_instantiation(
            ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_loop_unrolling_analyzer_small_loop_test(
                UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                &mut rt::scoped(string::with_s(
                    c"LoopUnrollingAnalyzerLargeLoopTest".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                &mut rt::scoped(CodeLocation::new(
                    &mut rt::scoped(string::with_s(
                        c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                    384,
                ))
                .0,
            ),
            &mut rt::scoped(string::with_s(c"LoopUnrollingAnalyzerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            Some(gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_large_loop_test_eval_generator_),
            Some(gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_large_loop_test_eval_generate_name_),
            c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(),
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

impl LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut params = *WithParamInterface::<BoundedLoop>::get_param();
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph::<
                LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                1,
                &LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosure { params: &raw mut params }
            )
        );
        rt::object!(
            analyzer = LoopUnrollingAnalyzer::construct(TestInstance::zone(test), TestInstance::graph(test), false)
        );
        rt::object!(
            stack_checks_to_remove =
                ZoneAbslFlatHashSetU32::construct_copy(Graph::stack_checks_to_remove_mut(TestInstance::graph(test)))
        );
        let loop_ = get_first_loop(TestInstance::graph(test));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"stack_checks_to_remove.size()".as_ptr(),
                &0,
                &RawHashSetU32U32FlatHashSetPolicy::size(&raw const (*stack_checks_to_remove).base.base),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(),
                        413,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(RawHashSetU32U32FlatHashSetPolicy::contains::<
                        u32,
                        u32,
                        FlatHashSetPolicy<u32>,
                    >(
                        &raw const (*stack_checks_to_remove).base.base,
                        &Block::index(loop_).id()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(
                            c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc",
                        ),
                        414,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"stack_checks_to_remove.contains(loop.index().id())".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let iter_count = LoopUnrollingAnalyzer::get_iteration_count(analyzer, loop_);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(iter_count.is_unknown()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(
                            c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc",
                        ),
                        417,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter_count.IsUnknown()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static LOOP_UNROLLING_ANALYZER_OVERFLOW_TEST_LARGE_LOOP_ITER_COUNT_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_loop_unrolling_analyzer_overflow_test_large_loop_iter_count_test_gtest_registering_dummy() {
    *LOOP_UNROLLING_ANALYZER_OVERFLOW_TEST_LARGE_LOOP_ITER_COUNT_TEST_GTEST_REGISTERING_DUMMY.p() =
        LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest::add_to_registry();
}

impl LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LoopUnrollingAnalyzerSmallLoopTest::destroy(this as *mut LoopUnrollingAnalyzerSmallLoopTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosure {
    pub params: *mut BoundedLoop,
}

impl LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        rt::object!(ScopedVar<Word32, AssemblerVariableReducer>, index = ScopedVar::<Word32, AssemblerVariableReducer>::construct::<TestInstance, ConstOrV<Word32, u32>, EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>, List1_3>(asm, ConstOrV::<Word32, u32>::new((*(*this).params).init as u32)));
        {
            rt::local!(parts, TupleBoolLoopLabel);
            {
                rt::temp!(t, function_2<V<Word32>>);
                AssemblerOpInterfaceVariableReducer::control_flow_helper_while(
                    parts,
                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                    {
                        function_2::<V<Word32>>::construct::<
                            LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance,
                        >(
                            t.p(),
                            LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance {
                                asm,
                                params: (*this).params,
                                index,
                            },
                        );
                        t.live()
                    },
                );
            }
            let _parts = rt::guard(parts);
            let run_loop_399 = &raw mut (*parts).__base.base___tuple_leaf.__value;
            let loop_header_xx = &raw mut (*parts).__base.base___tuple_leaf_.__value;
            let loop_exit_xx = &raw mut (*parts).__base.base___tuple_leaf__.__value;
            while *run_loop_399 {
                AssemblerOpInterfaceVariableReducer::js_loop_stack_check(
                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                    AssemblerOpInterfaceVariableReducer::no_context_constant_2(rt::base_after::<AssemblerData, _, _>(
                        TestInstance::call(asm),
                    )),
                    V::<LazyFrameState>::from_op_index(TestInstance::build_frame_state(asm)),
                );
                // Advance the {index}.
                Var::<Word32, AssemblerVariableReducer>::assign::<
                    ConstOrV<Word32, u32>,
                    EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>,
                    List1_3,
                >(
                    index as *mut Var<Word32, AssemblerVariableReducer>,
                    ConstOrV::<Word32, u32>::from_v(emit_binop(
                        asm,
                        (*(*this).params).binop,
                        Var::<Word32, AssemblerVariableReducer>::to_word32_const_or_v::<
                            EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>,
                        >(index as *const Var<Word32, AssemblerVariableReducer>),
                        ConstOrV::<Word32, u32>::new((*(*this).params).increment as u32),
                    )),
                );
                AssemblerOpInterfaceVariableReducer::control_flow_helper_end_while_loop(
                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                    loop_header_xx,
                    loop_exit_xx,
                );
                *run_loop_399 = false;
            }
        }
        AssemblerOpInterfaceVariableReducer::return_(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            Var::<Word32, AssemblerVariableReducer>::to_op_index::<List1_3>(
                index as *const Var<Word32, AssemblerVariableReducer>,
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance {
    pub asm: *mut TestInstance,
    pub params: *mut BoundedLoop,
    pub index: *mut ScopedVar<Word32, AssemblerVariableReducer>,
}

impl LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance {
    #[inline]
    pub unsafe fn call(this: *const Self) -> V<Word32> {
        AssemblerOpInterfaceVariableReducer::resolve_word32_word32(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call((*this).asm)),
            &ConstOrV::<Word32, u32>::from_v(emit_cmp(
                (*this).asm,
                (*(*this).params).cmp,
                Var::<Word32, AssemblerVariableReducer>::to_word32_const_or_v::<
                    EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>,
                >((*this).index as *const Var<Word32, AssemblerVariableReducer>),
                ConstOrV::<Word32, u32>::new((*(*this).params).max as u32),
            )),
        )
    }
}

impl LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest {
    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        // Checking that the LoopUnrollingAnalyzer correctly computes the number of
        // iterations of small loops.
        ParameterizedTestSuiteInfo::<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>::add_test_pattern(
            ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_loop_unrolling_analyzer_small_loop_test(
                UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                &mut rt::scoped(string::with_s(
                    c"LoopUnrollingAnalyzerOverflowTest".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                &mut rt::scoped(CodeLocation::new(
                    &mut rt::scoped(string::with_s(
                        c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                    391,
                ))
                .0,
            ),
            c"LoopUnrollingAnalyzerOverflowTest".as_ptr(),
            c"LargeLoopIterCount".as_ptr(),
            rt::new_at(
                rt::operator_new(size_of::<TestMetaFactory<Self, BoundedLoop>>())
                    as *mut TestMetaFactory<Self, BoundedLoop>,
                TestMetaFactory::<Self, BoundedLoop>::new(),
            ) as *mut TestMetaFactoryBase<BoundedLoop>,
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                391,
            ))
            .0,
        );
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopUnrollingAnalyzerSmallLoopTest::construct(this as *mut LoopUnrollingAnalyzerSmallLoopTest);
        *(this as *mut *const rt::Table) =
            rt::table!(LOOP_UNROLLING_ANALYZER_OVERFLOW_TEST_LARGE_LOOP_ITER_COUNT_TEST_VTABLE);
        (*this).base.base_with_param_interface.vptr =
            rt::table!(LOOP_UNROLLING_ANALYZER_OVERFLOW_TEST_LARGE_LOOP_ITER_COUNT_TEST_VTABLE, 1);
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
        type_info: std::ptr::null(),
        slots: LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestVtable {
            destroy: LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest::destroy,
            delete: |p0| unsafe {
                LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
            test_body: LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest,
            base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<BoundedLoop> {
            destroy: |p0| unsafe {
                LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest::destroy((p0 as *mut u8).sub(offset_of!(
                    LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest,
                    base.base_with_param_interface
                ))
                    as *mut LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest)
            },
            delete: |p0| unsafe {
                LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest::destroy((p0 as *mut u8).sub(offset_of!(
                    LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest,
                    base.base_with_param_interface
                ))
                    as *mut LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTest,
                    base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

rt::forward!(LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosure as Call: call(this: *const Self, asm: *mut TestInstance) = Self::call);
rt::forward!(LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance as type_traits::Call<V<Word32>, 0, (), ()>: call(this: *const Self) -> V<Word32> = Self::call);

pub unsafe fn gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_overflow_test_eval_generate_name_(
    ret: *mut string,
    info: *const TestParamInfo<BoundedLoop>,
) {
    if always_false() {
        let mut t = rt::room!(TupleParamGenerator<TupleImplUsize<ParamGenerator<BoundedLoop>>>);
        {
            rt::temp!(t_2, ParamGenerator<BoundedLoop>);
            values_in::<BoundedLoop, 10>(t_2.p(), UNDER_OVERFLOW_BOUNDED_LOOPS.p());
            make_tuple_move::<
                TupleParamGenerator<TupleImplUsize<ParamGenerator<BoundedLoop>>>,
                ParamGenerator<BoundedLoop>,
            >(&raw mut t, t_2.live());
        }
        let _t = rt::guard(&raw mut t);
    }
    default_param_name::<BoundedLoop>(ret, info);
}

pub unsafe fn gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_overflow_test_eval_generator_(
    ret: *mut ParamGenerator<BoundedLoop>,
) {
    values_in::<BoundedLoop, 10>(ret, UNDER_OVERFLOW_BOUNDED_LOOPS.p());
}

pub static GTEST_LOOP_UNROLLING_ANALYZER_TEST_LOOP_UNROLLING_ANALYZER_OVERFLOW_TEST_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_overflow_test_dummy() {
    *GTEST_LOOP_UNROLLING_ANALYZER_TEST_LOOP_UNROLLING_ANALYZER_OVERFLOW_TEST_DUMMY.p() = {
        ParameterizedTestSuiteInfo::<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>::add_test_suite_instantiation(
            ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_loop_unrolling_analyzer_small_loop_test(
                UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                &mut rt::scoped(string::with_s(
                    c"LoopUnrollingAnalyzerOverflowTest".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                &mut rt::scoped(CodeLocation::new(
                    &mut rt::scoped(string::with_s(
                        c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                    422,
                ))
                .0,
            ),
            &mut rt::scoped(string::with_s(c"LoopUnrollingAnalyzerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            Some(gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_overflow_test_eval_generator_),
            Some(gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_overflow_test_eval_generate_name_),
            c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(),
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
    pub name: *const i8,
}

pub unsafe fn print_bounded_partial_loop(os: *mut ostream, loop_: *const BoundedPartialLoop) -> *mut ostream {
    print_str(os, (*loop_).name)
}

rt::forward!(*mut ostream as PrintOpcode<*const BoundedPartialLoop>: print_opcode(os: Self, loop_: *const BoundedPartialLoop) -> Self = print_bounded_partial_loop);

pub static PARTIALLY_UNROLLED_LOOPS: rt::Const<[BoundedPartialLoop; 5]> = rt::Const::new([
    BoundedPartialLoop {
        init: 0,
        cmp: Cmp::Int32LessThan,
        binop: Binop::Word32Add,
        max: 80,
        loop_body_size: 8,
        expected_unroll_count: 4,
        name: c"for (int32_t i = 0;  i < 80;  i += 8)".as_ptr(),
    },
    BoundedPartialLoop {
        init: 0,
        cmp: Cmp::Int32LessThan,
        binop: Binop::Word32Add,
        max: 160,
        loop_body_size: 16,
        expected_unroll_count: 4,
        name: c"for (int32_t i = 0;  i < 160;  i += 16)".as_ptr(),
    },
    BoundedPartialLoop {
        init: 0,
        cmp: Cmp::Int32LessThan,
        binop: Binop::Word32Add,
        max: 240,
        loop_body_size: 24,
        expected_unroll_count: 4,
        name: c"for (int32_t i = 0;  i < 240;  i += 24)".as_ptr(),
    },
    BoundedPartialLoop {
        init: 0,
        cmp: Cmp::Int32LessThan,
        binop: Binop::Word32Add,
        max: 320,
        loop_body_size: 32,
        expected_unroll_count: 3,
        name: c"for (int32_t i = 0;  i < 320;  i += 32)".as_ptr(),
    },
    BoundedPartialLoop {
        init: 0,
        cmp: Cmp::Int32LessThan,
        binop: Binop::Word32Add,
        max: 400,
        loop_body_size: 40,
        expected_unroll_count: 0,
        name: c"for (int32_t i = 0;  i < 400;  i += 40)".as_ptr(),
    },
]);

/// Checking that the LoopUnrollingAnalyzer determines the partial unroll count
/// base upon the size of the loop.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest {
    pub base: LoopUnrollingAnalyzerPartialUnrollTest,
}

impl LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut params = *WithParamInterface::<BoundedPartialLoop>::get_param();
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph::<
                LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                1,
                &LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosure {
                    params: &raw mut params
                }
            )
        );
        let is_wasm = true;
        rt::object!(
            analyzer = LoopUnrollingAnalyzer::construct(TestInstance::zone(test), TestInstance::graph(test), is_wasm)
        );
        let loop_ = get_first_loop(TestInstance::graph(test));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<bool, bool>(
                &raw mut gtest_ar,
                c"analyzer.ShouldPartiallyUnrollLoop(&loop)".as_ptr(),
                c"params.expected_unroll_count != 0".as_ptr(),
                &LoopUnrollingAnalyzer::should_partially_unroll_loop(analyzer, loop_),
                &(params.expected_unroll_count != 0),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(),
                        481,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        if LoopUnrollingAnalyzer::should_partially_unroll_loop(analyzer, loop_) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"params.expected_unroll_count".as_ptr(),
                    c"analyzer.GetPartialUnrollCount(&loop)".as_ptr(),
                    &raw const params.expected_unroll_count,
                    &LoopUnrollingAnalyzer::get_partial_unroll_count(analyzer, loop_),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(),
                            484,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static LOOP_UNROLLING_ANALYZER_PARTIAL_UNROLL_TEST_PARTIAL_UNROLL_COUNT_TEST_GTEST_REGISTERING_DUMMY: rt::Global<
    i32,
> = rt::Global::zeroed();

pub unsafe fn start_loop_unrolling_analyzer_partial_unroll_test_partial_unroll_count_test_gtest_registering_dummy() {
    *LOOP_UNROLLING_ANALYZER_PARTIAL_UNROLL_TEST_PARTIAL_UNROLL_COUNT_TEST_GTEST_REGISTERING_DUMMY.p() =
        LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest::add_to_registry();
}

impl LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LoopUnrollingAnalyzerPartialUnrollTest::destroy(this as *mut LoopUnrollingAnalyzerPartialUnrollTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosure {
    pub params: *mut BoundedPartialLoop,
}

impl LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        rt::object!(ScopedVar<Word32, AssemblerVariableReducer>, index = ScopedVar::<Word32, AssemblerVariableReducer>::construct::<TestInstance, ConstOrV<Word32, u32>, EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>, List1_3>(asm, ConstOrV::<Word32, u32>::new((*(*this).params).init as u32)));
        {
            rt::local!(parts, TupleBoolLoopLabel);
            {
                rt::temp!(t, function_2<V<Word32>>);
                AssemblerOpInterfaceVariableReducer::control_flow_helper_while(
                    parts,
                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                    {
                        function_2::<V<Word32>>::construct::<
                            LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance,
                        >(
                            t.p(),
                            LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance {
                                asm,
                                params: (*this).params,
                                index,
                            },
                        );
                        t.live()
                    },
                );
            }
            let _parts = rt::guard(parts);
            let run_loop_464 = &raw mut (*parts).__base.base___tuple_leaf.__value;
            let loop_header_xx = &raw mut (*parts).__base.base___tuple_leaf_.__value;
            let loop_exit_xx = &raw mut (*parts).__base.base___tuple_leaf__.__value;
            while *run_loop_464 {
                AssemblerOpInterfaceVariableReducer::wasm_stack_check(
                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                    JSStackCheckOpKind::Loop,
                );
                // Advance the {index} a number of times.
                let mut i: u32 = 0;
                while i < (*(*this).params).loop_body_size {
                    Var::<Word32, AssemblerVariableReducer>::assign::<
                        ConstOrV<Word32, u32>,
                        EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>,
                        List1_3,
                    >(
                        index as *mut Var<Word32, AssemblerVariableReducer>,
                        ConstOrV::<Word32, u32>::from_v(emit_binop(
                            asm,
                            (*(*this).params).binop,
                            Var::<Word32, AssemblerVariableReducer>::to_word32_const_or_v::<
                                EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>,
                            >(index as *const Var<Word32, AssemblerVariableReducer>),
                            ConstOrV::<Word32, u32>::new(1),
                        )),
                    );
                    i += 1;
                }
                AssemblerOpInterfaceVariableReducer::control_flow_helper_end_while_loop(
                    rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
                    loop_header_xx,
                    loop_exit_xx,
                );
                *run_loop_464 = false;
            }
        }
        AssemblerOpInterfaceVariableReducer::return_(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call(asm)),
            Var::<Word32, AssemblerVariableReducer>::to_op_index::<List1_3>(
                index as *const Var<Word32, AssemblerVariableReducer>,
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance {
    pub asm: *mut TestInstance,
    pub params: *mut BoundedPartialLoop,
    pub index: *mut ScopedVar<Word32, AssemblerVariableReducer>,
}

impl LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance {
    #[inline]
    pub unsafe fn call(this: *const Self) -> V<Word32> {
        AssemblerOpInterfaceVariableReducer::resolve_word32_word32(
            rt::base_after::<AssemblerData, _, _>(TestInstance::call((*this).asm)),
            &ConstOrV::<Word32, u32>::from_v(emit_cmp(
                (*this).asm,
                (*(*this).params).cmp,
                Var::<Word32, AssemblerVariableReducer>::to_word32_const_or_v::<
                    EmitProjectionReducer<AssemblerOpInterfaceVariableReducer>,
                >((*this).index as *const Var<Word32, AssemblerVariableReducer>),
                ConstOrV::<Word32, u32>::new((*(*this).params).max as u32),
            )),
        )
    }
}

impl LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest {
    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        // Checking that the LoopUnrollingAnalyzer determines the partial unroll count
        // base upon the size of the loop.
        ParameterizedTestSuiteInfo::<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>::add_test_pattern(
            ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_loop_unrolling_analyzer_partial_unroll_test(
                UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                &mut rt::scoped(string::with_s(
                    c"LoopUnrollingAnalyzerPartialUnrollTest".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                &mut rt::scoped(CodeLocation::new(
                    &mut rt::scoped(string::with_s(
                        c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                    456,
                ))
                .0,
            ),
            c"LoopUnrollingAnalyzerPartialUnrollTest".as_ptr(),
            c"PartialUnrollCount".as_ptr(),
            rt::new_at(
                rt::operator_new(size_of::<TestMetaFactory<Self, BoundedPartialLoop>>())
                    as *mut TestMetaFactory<Self, BoundedPartialLoop>,
                TestMetaFactory::<Self, BoundedPartialLoop>::new(),
            ) as *mut TestMetaFactoryBase<BoundedPartialLoop>,
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                456,
            ))
            .0,
        );
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopUnrollingAnalyzerPartialUnrollTest::construct(this as *mut LoopUnrollingAnalyzerPartialUnrollTest);
        *(this as *mut *const rt::Table) =
            rt::table!(LOOP_UNROLLING_ANALYZER_PARTIAL_UNROLL_TEST_PARTIAL_UNROLL_COUNT_TEST_VTABLE);
        (*this).base.base_with_param_interface.vptr =
            rt::table!(LOOP_UNROLLING_ANALYZER_PARTIAL_UNROLL_TEST_PARTIAL_UNROLL_COUNT_TEST_VTABLE, 1);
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
        type_info: std::ptr::null(),
        slots: LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestVtable {
            destroy: LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest::destroy,
            delete: |p0| unsafe {
                LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
            test_body: LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest,
            base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<BoundedPartialLoop> {
            destroy: |p0| unsafe {
                LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest::destroy((p0 as *mut u8).sub(offset_of!(
                    LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest,
                    base.base_with_param_interface
                ))
                    as *mut LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest)
            },
            delete: |p0| unsafe {
                LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest::destroy((p0 as *mut u8).sub(offset_of!(
                    LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest,
                    base.base_with_param_interface
                ))
                    as *mut LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTest,
                    base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

rt::forward!(LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosure as Call: call(this: *const Self, asm: *mut TestInstance) = Self::call);
rt::forward!(LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance as type_traits::Call<V<Word32>, 0, (), ()>: call(this: *const Self) -> V<Word32> = Self::call);

pub unsafe fn gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_partial_unroll_test_eval_generate_name_(
    ret: *mut string,
    info: *const TestParamInfo<BoundedPartialLoop>,
) {
    if always_false() {
        let mut t = rt::room!(TupleParamGenerator<TupleImplUsize<ParamGenerator<BoundedPartialLoop>>>);
        {
            rt::temp!(t_2, ParamGenerator<BoundedPartialLoop>);
            values_in::<BoundedPartialLoop, 5>(t_2.p(), PARTIALLY_UNROLLED_LOOPS.p());
            make_tuple_move::<
                TupleParamGenerator<TupleImplUsize<ParamGenerator<BoundedPartialLoop>>>,
                ParamGenerator<BoundedPartialLoop>,
            >(&raw mut t, t_2.live());
        }
        let _t = rt::guard(&raw mut t);
    }
    default_param_name::<BoundedPartialLoop>(ret, info);
}

pub unsafe fn gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_partial_unroll_test_eval_generator_(
    ret: *mut ParamGenerator<BoundedPartialLoop>,
) {
    values_in::<BoundedPartialLoop, 5>(ret, PARTIALLY_UNROLLED_LOOPS.p());
}

pub static GTEST_LOOP_UNROLLING_ANALYZER_TEST_LOOP_UNROLLING_ANALYZER_PARTIAL_UNROLL_TEST_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_partial_unroll_test_dummy() {
    *GTEST_LOOP_UNROLLING_ANALYZER_TEST_LOOP_UNROLLING_ANALYZER_PARTIAL_UNROLL_TEST_DUMMY.p() = {
        ParameterizedTestSuiteInfo::<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>::add_test_suite_instantiation(ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_loop_unrolling_analyzer_partial_unroll_test(UnitTest::parameterized_test_registry(UnitTest::get_instance()), &mut rt::scoped(string::with_s(c"LoopUnrollingAnalyzerPartialUnrollTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 490)).0), &mut rt::scoped(string::with_s(c"LoopUnrollingAnalyzerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, Some(gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_partial_unroll_test_eval_generator_), Some(gtest_loop_unrolling_analyzer_test_loop_unrolling_analyzer_partial_unroll_test_eval_generate_name_), c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(), 490)
    };
}
