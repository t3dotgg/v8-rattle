// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__functional::function::__Cr_function_fn_f9fd1;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{__Cr_make_tuple_T_1148_2ec47, __Cr_tuple_39ed7, tuple_bool_LoopLabel_Label};
use crate::src::base::iterator::DerefPtrIterator;
use crate::src::base::logging::V8_Fatal;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, GraphEmitter_c6a5, ReducerBase, ScopedVar_Word32_Assembler_VariableReducer,
    Var_Word32_Assembler_VariableReducer,
};
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{ConstOrV_Word32_u32, LazyFrameState, V, WordWithBits};
use crate::src::compiler::turboshaft::loop_unrolling_reducer::{IterationCount, LoopUnrollingAnalyzer};
use crate::src::compiler::turboshaft::operations::js_stack_check_op_kind;
use crate::src::zone::zone_containers::ZoneAbslFlatHashSet_u32_Hash_u32_equal_to_u32;
use crate::test_::unittests::compiler::turboshaft::reducer_test::{ReducerTest, TestInstance};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_1128;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, Test_Setup_should_be_spelled_SetUp, UnitTest, WithParamInterface,
    WithParamInterface_vtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::{
    ValuesIn, ValuesIn_BoundedPartialLoop_5,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{AlwaysFalse, CodeLocation};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, ParameterizedTestSuiteInfo, ParameterizedTestSuiteRegistry, TestMetaFactory, TestMetaFactoryBase,
    TestParamInfo, internal_DefaultParamName_T_384_2e593,
};
use crate::third_party::googletest::src::googletest::src::gtest::GetBoolAssertionFailureMessage;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerTest {
    pub base: ReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerTest_vtable {
    pub destroy: unsafe fn(*mut LoopUnrollingAnalyzerTest),
    pub delete: unsafe fn(*mut LoopUnrollingAnalyzerTest),
    pub SetUp: unsafe fn(*mut LoopUnrollingAnalyzerTest),
    pub TearDown: unsafe fn(*mut LoopUnrollingAnalyzerTest),
    pub TestBody: unsafe fn(*mut LoopUnrollingAnalyzerTest),
    pub Setup: unsafe fn(*mut LoopUnrollingAnalyzerTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopUnrollingAnalyzerTest_VTABLE: rt::Const<(rt::VTable<LoopUnrollingAnalyzerTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoopUnrollingAnalyzerTest_vtable {
            destroy: LoopUnrollingAnalyzerTest::dtor,
            delete: |p0| unsafe {
                LoopUnrollingAnalyzerTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl LoopUnrollingAnalyzerTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ReducerTest::ctor(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) = &raw const LoopUnrollingAnalyzerTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ReducerTest::dtor(this as *mut ReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerSmallLoopTest {
    pub base_LoopUnrollingAnalyzerTest: LoopUnrollingAnalyzerTest,
    pub base_WithParamInterface_BoundedLoop: WithParamInterface<BoundedLoop>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerTestWithParam_vtable<T, U = LoopUnrollingAnalyzerPartialUnrollTest> {
    pub destroy: unsafe fn(*mut U),
    pub delete: unsafe fn(*mut U),
    pub SetUp: unsafe fn(*mut U),
    pub TearDown: unsafe fn(*mut U),
    pub TestBody: unsafe fn(*mut U),
    pub Setup: unsafe fn(*mut U) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub _of: std::marker::PhantomData<T>,
}

pub static LoopUnrollingAnalyzerSmallLoopTest_VTABLE: rt::Const<(
    rt::VTable<LoopUnrollingAnalyzerTestWithParam_vtable<BoundedLoop, LoopUnrollingAnalyzerSmallLoopTest>>,
    rt::VTable<WithParamInterface_vtable<BoundedLoop>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoopUnrollingAnalyzerTestWithParam_vtable::<BoundedLoop, LoopUnrollingAnalyzerSmallLoopTest> {
            destroy: LoopUnrollingAnalyzerSmallLoopTest::dtor,
            delete: |p0| unsafe {
                LoopUnrollingAnalyzerSmallLoopTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(LoopUnrollingAnalyzerSmallLoopTest, base_WithParamInterface_BoundedLoop) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<BoundedLoop> {
            destroy: |p0| unsafe {
                LoopUnrollingAnalyzerSmallLoopTest::dtor(
                    (p0 as *mut u8)
                        .sub(offset_of!(LoopUnrollingAnalyzerSmallLoopTest, base_WithParamInterface_BoundedLoop))
                        as *mut LoopUnrollingAnalyzerSmallLoopTest,
                )
            },
            delete: |p0| unsafe {
                LoopUnrollingAnalyzerSmallLoopTest::dtor(
                    (p0 as *mut u8)
                        .sub(offset_of!(LoopUnrollingAnalyzerSmallLoopTest, base_WithParamInterface_BoundedLoop))
                        as *mut LoopUnrollingAnalyzerSmallLoopTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(LoopUnrollingAnalyzerSmallLoopTest, base_WithParamInterface_BoundedLoop))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl LoopUnrollingAnalyzerSmallLoopTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopUnrollingAnalyzerTest::ctor(this as *mut LoopUnrollingAnalyzerTest);
        (*this).base_WithParamInterface_BoundedLoop = WithParamInterface::<BoundedLoop>::testing_new_b8ee8();
        *(this as *mut *const rt::Table) =
            &raw const LoopUnrollingAnalyzerSmallLoopTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_WithParamInterface_BoundedLoop.vptr =
            &raw const LoopUnrollingAnalyzerSmallLoopTest_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithParamInterface::<BoundedLoop>::testing_dtor_46039(&raw mut (*this).base_WithParamInterface_BoundedLoop);
        LoopUnrollingAnalyzerTest::dtor(this as *mut LoopUnrollingAnalyzerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerPartialUnrollTest {
    pub base_LoopUnrollingAnalyzerTest: LoopUnrollingAnalyzerTest,
    pub base_WithParamInterface_BoundedPartialLoop: WithParamInterface<BoundedPartialLoop>,
}

pub static LoopUnrollingAnalyzerPartialUnrollTest_VTABLE: rt::Const<(
    rt::VTable<LoopUnrollingAnalyzerTestWithParam_vtable<BoundedPartialLoop>>,
    rt::VTable<WithParamInterface_vtable<BoundedPartialLoop>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoopUnrollingAnalyzerTestWithParam_vtable::<BoundedPartialLoop, LoopUnrollingAnalyzerPartialUnrollTest> {
            destroy: LoopUnrollingAnalyzerPartialUnrollTest::dtor,
            delete: |p0| unsafe {
                LoopUnrollingAnalyzerPartialUnrollTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(LoopUnrollingAnalyzerPartialUnrollTest, base_WithParamInterface_BoundedPartialLoop)
            as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<BoundedPartialLoop> {
            destroy: |p0| unsafe {
                LoopUnrollingAnalyzerPartialUnrollTest::dtor(
                    (p0 as *mut u8).sub(offset_of!(
                        LoopUnrollingAnalyzerPartialUnrollTest,
                        base_WithParamInterface_BoundedPartialLoop
                    )) as *mut LoopUnrollingAnalyzerPartialUnrollTest,
                )
            },
            delete: |p0| unsafe {
                LoopUnrollingAnalyzerPartialUnrollTest::dtor(
                    (p0 as *mut u8).sub(offset_of!(
                        LoopUnrollingAnalyzerPartialUnrollTest,
                        base_WithParamInterface_BoundedPartialLoop
                    )) as *mut LoopUnrollingAnalyzerPartialUnrollTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(
                        LoopUnrollingAnalyzerPartialUnrollTest,
                        base_WithParamInterface_BoundedPartialLoop
                    )) as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl LoopUnrollingAnalyzerPartialUnrollTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopUnrollingAnalyzerTest::ctor(this as *mut LoopUnrollingAnalyzerTest);
        (*this).base_WithParamInterface_BoundedPartialLoop =
            WithParamInterface::<BoundedPartialLoop>::testing_new_5217f();
        *(this as *mut *const rt::Table) =
            &raw const LoopUnrollingAnalyzerPartialUnrollTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_WithParamInterface_BoundedPartialLoop.vptr =
            &raw const LoopUnrollingAnalyzerPartialUnrollTest_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithParamInterface::<BoundedPartialLoop>::testing_dtor_24bca(
            &raw mut (*this).base_WithParamInterface_BoundedPartialLoop,
        );
        LoopUnrollingAnalyzerTest::dtor(this as *mut LoopUnrollingAnalyzerTest);
    }
}

pub unsafe fn CountLoops(graph: *const Graph) -> usize {
    let mut count: usize = 0;
    let range_1 = Graph::blocks_const(graph);
    let mut begin_1 = range_1.base_begin_const_9c209();
    let end_1 = range_1.base_end_const_3780d();
    while !begin_1.op_eq(end_1) {
        let block = begin_1.op_deref();
        if Block::IsLoop(block) {
            count = count.wrapping_add(1);
        }
        DerefPtrIterator::<*const Block>::op_inc(&raw mut begin_1);
    }
    count
}

pub unsafe fn GetFirstLoop(graph: *const Graph) -> *const Block {
    let range_1 = Graph::blocks_const(graph);
    let mut begin_1 = range_1.base_begin_const_9c209();
    let end_1 = range_1.base_end_const_3780d();
    while !begin_1.op_eq(end_1) {
        let block = begin_1.op_deref();
        if Block::IsLoop(block) {
            return block;
        }
        DerefPtrIterator::<*const Block>::op_inc(&raw mut begin_1);
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub type Cmp = i32;
pub mod cmp {
    pub const kUint32LessThan: i32 = 0;
    pub const kUint32LessThanOrEqual: i32 = 1;
    pub const kInt32LessThan: i32 = 2;
    pub const kInt32LessThanOrEqual: i32 = 3;
    pub const kWord32Equal: i32 = 4;
    pub const kUint32GreaterThan: i32 = 5;
    pub const kUint32GreaterThanOrEqual: i32 = 6;
    pub const kInt32GreaterThan: i32 = 7;
    pub const kInt32GreaterThanOrEqual: i32 = 8;
}

pub unsafe fn op_shl(os: *mut ostream, cmp: *const Cmp) -> *mut ostream {
    match *cmp {
        cmp::kUint32LessThan => return op_shl_char_traits_i8_i8_ptr(os, c"<ᵘ".as_ptr()),
        cmp::kUint32LessThanOrEqual => return op_shl_char_traits_i8_i8_ptr(os, c"<=ᵘ".as_ptr()),
        cmp::kInt32LessThan => return op_shl_char_traits_i8_i8_ptr(os, c"<ˢ".as_ptr()),
        cmp::kInt32LessThanOrEqual => return op_shl_char_traits_i8_i8_ptr(os, c"<=ˢ".as_ptr()),
        cmp::kUint32GreaterThan => return op_shl_char_traits_i8_i8_ptr(os, c">ᵘ".as_ptr()),
        cmp::kUint32GreaterThanOrEqual => return op_shl_char_traits_i8_i8_ptr(os, c">=ᵘ".as_ptr()),
        cmp::kInt32GreaterThan => return op_shl_char_traits_i8_i8_ptr(os, c">ˢ".as_ptr()),
        cmp::kInt32GreaterThanOrEqual => return op_shl_char_traits_i8_i8_ptr(os, c">=ᵘ".as_ptr()),
        cmp::kWord32Equal => return op_shl_char_traits_i8_i8_ptr(os, c"!=".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn IsGreaterThan(cmp: Cmp) -> bool {
    match cmp {
        cmp::kUint32GreaterThan => true,
        cmp::kUint32GreaterThanOrEqual => true,
        cmp::kInt32GreaterThan => true,
        cmp::kInt32GreaterThanOrEqual => true,
        _ => false,
    }
}

pub unsafe fn GreaterThanToLessThan(cmp: Cmp, left: *mut ConstOrV_Word32_u32, right: *mut ConstOrV_Word32_u32) -> Cmp {
    if IsGreaterThan(cmp) {
        __Cr_swap_T_T_41_4e003::<ConstOrV_Word32_u32>(left, right);
    }
    match cmp {
        cmp::kUint32GreaterThan => cmp::kUint32LessThan,
        cmp::kUint32GreaterThanOrEqual => cmp::kUint32LessThanOrEqual,
        cmp::kInt32GreaterThan => cmp::kInt32LessThan,
        cmp::kInt32GreaterThanOrEqual => cmp::kInt32LessThanOrEqual,
        _ => cmp,
    }
}

pub type Binop = i32;
pub mod binop {
    pub const kWord32Add: i32 = 0;
    pub const kWord32Sub: i32 = 1;
    pub const kWord32Mul: i32 = 2;
    pub const kInt32Div: i32 = 3;
    pub const kUint32Div: i32 = 4;
    pub const kInt32AddCheckOverflow: i32 = 5;
    pub const kInt32SubCheckOverflow: i32 = 6;
    pub const kInt32MulCheckOverflow: i32 = 7;
}

pub unsafe fn op_shl_Binop_ref(os: *mut ostream, binop: *const Binop) -> *mut ostream {
    match *binop {
        binop::kWord32Add => return op_shl_char_traits_i8_i8_ptr(os, c"+".as_ptr()),
        binop::kWord32Sub => return op_shl_char_traits_i8_i8_ptr(os, c"-".as_ptr()),
        binop::kWord32Mul => return op_shl_char_traits_i8_i8_ptr(os, c"*".as_ptr()),
        binop::kInt32Div => return op_shl_char_traits_i8_i8_ptr(os, c"/ˢ".as_ptr()),
        binop::kUint32Div => return op_shl_char_traits_i8_i8_ptr(os, c"/ᵘ".as_ptr()),
        binop::kInt32AddCheckOverflow => return op_shl_char_traits_i8_i8_ptr(os, c"+ᵒ".as_ptr()),
        binop::kInt32SubCheckOverflow => return op_shl_char_traits_i8_i8_ptr(os, c"-ᵒ".as_ptr()),
        binop::kInt32MulCheckOverflow => return op_shl_char_traits_i8_i8_ptr(os, c"*ᵒ".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn EmitCmp(
    test_instance: *mut TestInstance,
    mut cmp: Cmp,
    mut left: ConstOrV_Word32_u32,
    mut right: ConstOrV_Word32_u32,
) -> V<WordWithBits<32>> {
    cmp = GreaterThanToLessThan(cmp, &raw mut left, &raw mut right);
    match cmp {
        cmp::kUint32LessThan => AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_7c31d(&raw mut (*TestInstance::Asm(test_instance)).base_VariableReducer_c677.base.base.base.base, left, right),
        cmp::kUint32LessThanOrEqual => AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_736c7(&raw mut (*TestInstance::Asm(test_instance)).base_VariableReducer_c677.base.base.base.base, left, right),
        cmp::kInt32LessThan => AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_8da43(&raw mut (*TestInstance::Asm(test_instance)).base_VariableReducer_c677.base.base.base.base, left, right),
        cmp::kInt32LessThanOrEqual => AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Int32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_62759(&raw mut (*TestInstance::Asm(test_instance)).base_VariableReducer_c677.base.base.base.base, left, right),
        cmp::kWord32Equal => AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_bbe11(&raw mut (*TestInstance::Asm(test_instance)).base_VariableReducer_c677.base.base.base.base, left, right),
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

pub unsafe fn EmitBinop(
    test_instance: *mut TestInstance,
    binop: Binop,
    left: ConstOrV_Word32_u32,
    right: ConstOrV_Word32_u32,
) -> V<WordWithBits<32>> {
    match binop {
        binop::kWord32Add => return AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_e5cf1(&raw mut (*TestInstance::Asm(test_instance)).base_VariableReducer_c677.base.base.base.base, left, right),
        binop::kWord32Sub => return AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Sub_ConstOrV_Word32_u32_ConstOrV_Word32_u32_9b0d4(&raw mut (*TestInstance::Asm(test_instance)).base_VariableReducer_c677.base.base.base.base, left, right),
        binop::kWord32Mul => return AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Mul_ConstOrV_Word32_u32_ConstOrV_Word32_u32_e9e6b(&raw mut (*TestInstance::Asm(test_instance)).base_VariableReducer_c677.base.base.base.base, left, right),
        binop::kInt32Div => return AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Int32Div_ConstOrV_Word32_u32_ConstOrV_Word32_u32_56768(&raw mut (*TestInstance::Asm(test_instance)).base_VariableReducer_c677.base.base.base.base, left, right),
        binop::kUint32Div => return AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Uint32Div_ConstOrV_Word32_u32_ConstOrV_Word32_u32_f5847(&raw mut (*TestInstance::Asm(test_instance)).base_VariableReducer_c677.base.base.base.base, left, right),
        binop::kInt32AddCheckOverflow => return AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::Projection_0_Word32_Word32(&raw mut (*TestInstance::Asm(test_instance)).base_VariableReducer_c677.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Int32AddCheckOverflow_ConstOrV_Word32_u32_ConstOrV_Word32_u32_a3070(&raw mut (*TestInstance::Asm(test_instance)).base_VariableReducer_c677.base.base.base.base, left, right)),
        binop::kInt32SubCheckOverflow => return AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::Projection_0_Word32_Word32(&raw mut (*TestInstance::Asm(test_instance)).base_VariableReducer_c677.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Int32SubCheckOverflow_ConstOrV_Word32_u32_ConstOrV_Word32_u32_1f051(&raw mut (*TestInstance::Asm(test_instance)).base_VariableReducer_c677.base.base.base.base, left, right)),
        binop::kInt32MulCheckOverflow => return AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::Projection_0_Word32_Word32(&raw mut (*TestInstance::Asm(test_instance)).base_VariableReducer_c677.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Int32MulCheckOverflow_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b3931(&raw mut (*TestInstance::Asm(test_instance)).base_VariableReducer_c677.base.base.base.base, left, right)),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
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

pub unsafe fn op_shl_BoundedLoop_ref(os: *mut ostream, loop_: *const BoundedLoop) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, (*loop_).name)
}

pub static kSmallBoundedLoops: rt::Const<[BoundedLoop; 12]> = rt::Const::new([
    BoundedLoop {
        init: 0,
        cmp: cmp::kInt32LessThan,
        max: 3,
        binop: binop::kWord32Add,
        increment: 1,
        expected_iter_count: 3,
        name: c"for (int32_t i = 0;  i < 3;  i += 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 0,
        cmp: cmp::kInt32LessThanOrEqual,
        max: 3,
        binop: binop::kWord32Add,
        increment: 1,
        expected_iter_count: 4,
        name: c"for (int32_t i = 0;  i <= 3; i += 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 0,
        cmp: cmp::kUint32LessThan,
        max: 3,
        binop: binop::kWord32Add,
        increment: 1,
        expected_iter_count: 3,
        name: c"for (uint32_t i = 0; i < 3;  i += 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 0,
        cmp: cmp::kUint32LessThanOrEqual,
        max: 3,
        binop: binop::kWord32Add,
        increment: 1,
        expected_iter_count: 4,
        name: c"for (uint32_t i = 0; i <= 3; i += 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 1,
        cmp: cmp::kInt32GreaterThan,
        max: -2,
        binop: binop::kWord32Sub,
        increment: 1,
        expected_iter_count: 3,
        name: c"for (int32_t i = 1; i > -2; i -= 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 1,
        cmp: cmp::kInt32GreaterThan,
        max: -2,
        binop: binop::kWord32Add,
        increment: -1,
        expected_iter_count: 3,
        name: c"for (int32_t i = 1; i > -2; i += -1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 1,
        cmp: cmp::kInt32GreaterThanOrEqual,
        max: -2,
        binop: binop::kWord32Sub,
        increment: 1,
        expected_iter_count: 4,
        name: c"for (int32_t i = 1; i >= -2; i -= 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 1,
        cmp: cmp::kInt32GreaterThanOrEqual,
        max: -2,
        binop: binop::kWord32Add,
        increment: -1,
        expected_iter_count: 4,
        name: c"for (int32_t i = 1; i >= -2; i += -1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: -5,
        cmp: cmp::kInt32LessThan,
        max: -2,
        binop: binop::kWord32Add,
        increment: 1,
        expected_iter_count: 3,
        name: c"for (int32_t i = -5; i < -2; i += 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: -5,
        cmp: cmp::kInt32LessThanOrEqual,
        max: -2,
        binop: binop::kWord32Add,
        increment: 1,
        expected_iter_count: 4,
        name: c"for (int32_t i = -5; i <= -2; i += 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 3,
        cmp: cmp::kInt32LessThan,
        max: 13,
        binop: binop::kWord32Mul,
        increment: 2,
        expected_iter_count: 3,
        name: c"for (int32_t i = 3; i < 13;  i *= 2)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 3,
        cmp: cmp::kInt32LessThanOrEqual,
        max: 13,
        binop: binop::kWord32Mul,
        increment: 2,
        expected_iter_count: 3,
        name: c"for (int32_t i = 3; i <= 13; i *= 2)".as_ptr(),
        expected_unroll_count: 0,
    },
]);

pub static kLargeBoundedLoops: rt::Const<[BoundedLoop; 6]> = rt::Const::new([
    BoundedLoop {
        init: 0,
        cmp: cmp::kInt32LessThan,
        max: 4500,
        binop: binop::kWord32Add,
        increment: 1,
        expected_iter_count: 4500,
        name: c"for (int32_t i = 0; i < 4500; i += 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 0,
        cmp: cmp::kInt32LessThan,
        max: 1000000,
        binop: binop::kWord32Add,
        increment: 1,
        expected_iter_count: 1000000,
        name: c"for (int32_t i = 0; i < 1000000; i += 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 0,
        cmp: cmp::kUint32LessThan,
        max: 4500,
        binop: binop::kWord32Add,
        increment: 1,
        expected_iter_count: 4500,
        name: c"for (uint32_t i = 0; i < 4500; i += 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 0,
        cmp: cmp::kUint32LessThan,
        max: 1000000,
        binop: binop::kWord32Add,
        increment: 1,
        expected_iter_count: 1000000,
        name: c"for (uint32_t i = 0; i < 1000000; i += 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 700,
        cmp: cmp::kInt32GreaterThan,
        max: -1000,
        binop: binop::kWord32Add,
        increment: -2,
        expected_iter_count: 850,
        name: c"for (int32_t i = 700; i > -1000; i += -1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: 700,
        cmp: cmp::kInt32GreaterThanOrEqual,
        max: -1000,
        binop: binop::kWord32Add,
        increment: -2,
        expected_iter_count: 851,
        name: c"for (int32_t i = 700; i >= -1000; i += -1)".as_ptr(),
        expected_unroll_count: 0,
    },
]);

pub static kUnderOverflowBoundedLoops: rt::Const<[BoundedLoop; 10]> = rt::Const::new([
    BoundedLoop {
        init: i32::MAX - 2,
        cmp: cmp::kInt32GreaterThan,
        max: i32::MIN + 10,
        binop: binop::kWord32Add,
        increment: 1,
        expected_iter_count: 3,
        name: c"for (int32_i = MAX_INT-2; i > MIN_INT+10; i += 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: i32::MAX - 2,
        cmp: cmp::kInt32GreaterThanOrEqual,
        max: i32::MIN + 10,
        binop: binop::kWord32Add,
        increment: 1,
        expected_iter_count: 3,
        name: c"for (int32_i = MAX_INT-2; i >= MIN_INT+10; i += 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: i32::MAX - 100,
        cmp: cmp::kInt32GreaterThan,
        max: i32::MIN + 100,
        binop: binop::kWord32Add,
        increment: 1,
        expected_iter_count: 200,
        name: c"for (int32_i = MAX_INT-100; i > MIN_INT+100; i += 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: i32::MAX - 100,
        cmp: cmp::kInt32GreaterThanOrEqual,
        max: i32::MIN + 100,
        binop: binop::kWord32Add,
        increment: 1,
        expected_iter_count: 201,
        name: c"for (int32_i = MAX_INT-100; i >= MIN_INT+100; i += 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: i32::MIN + 2,
        cmp: cmp::kInt32LessThan,
        max: i32::MAX - 10,
        binop: binop::kWord32Add,
        increment: -1,
        expected_iter_count: 3,
        name: c"for (int32_t i = MIN_INT+2; i < MAX_INT-10; i += -1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: i32::MIN + 2,
        cmp: cmp::kInt32LessThan,
        max: i32::MAX - 10,
        binop: binop::kWord32Sub,
        increment: 1,
        expected_iter_count: 3,
        name: c"for (int32_t i = MIN_INT+2; i < MAX_INT-10; i -= 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: i32::MIN + 2,
        cmp: cmp::kInt32LessThanOrEqual,
        max: i32::MAX - 10,
        binop: binop::kWord32Add,
        increment: -1,
        expected_iter_count: 3,
        name: c"for (int32_t i = MIN_INT+2; i <= MAX_INT-10; i += -1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: i32::MIN + 2,
        cmp: cmp::kInt32LessThanOrEqual,
        max: i32::MAX - 10,
        binop: binop::kWord32Sub,
        increment: 1,
        expected_iter_count: 3,
        name: c"for (int32_t i = MIN_INT+2; i <= MAX_INT-10; i -= 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: i32::MIN + 100,
        cmp: cmp::kInt32LessThan,
        max: i32::MAX - 100,
        binop: binop::kWord32Add,
        increment: -1,
        expected_iter_count: 200,
        name: c"for (int32_t i = MIN_INT+100; i < MAX_INT-100; i -= 1)".as_ptr(),
        expected_unroll_count: 0,
    },
    BoundedLoop {
        init: i32::MIN + 100,
        cmp: cmp::kInt32LessThanOrEqual,
        max: i32::MAX - 100,
        binop: binop::kWord32Add,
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
pub struct LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test {
    pub base: LoopUnrollingAnalyzerSmallLoopTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test_vtable {
    pub destroy: unsafe fn(*mut LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test),
    pub delete: unsafe fn(*mut LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test),
    pub SetUp: unsafe fn(*mut LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test),
    pub TearDown: unsafe fn(*mut LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test),
    pub TestBody: unsafe fn(*mut LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test),
    pub Setup: unsafe fn(
        *mut LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test_VTABLE: rt::Const<(
    rt::VTable<LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<BoundedLoop>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test_vtable {
            destroy: LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test::dtor,
            delete: |p0| unsafe {
                LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
            TestBody: LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test,
            base.base_WithParamInterface_BoundedLoop
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<BoundedLoop> {
            destroy: |p0| unsafe {
                LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test,
                    base.base_WithParamInterface_BoundedLoop
                ))
                    as *mut LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test)
            },
            delete: |p0| unsafe {
                LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test,
                    base.base_WithParamInterface_BoundedLoop
                ))
                    as *mut LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test,
                    base.base_WithParamInterface_BoundedLoop
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        // Checking that the LoopUnrollingAnalyzer correctly computes the number of
        // iterations of small loops.
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>::AddTestPattern_TestMetaFactoryBase_BoundedLoop_ptr(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_0c95(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"LoopUnrollingAnalyzerSmallLoopTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 300);
                t_2.live()
            }), c"LoopUnrollingAnalyzerSmallLoopTest".as_ptr(), c"ExactLoopIterCount".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, BoundedLoop>>()) as *mut TestMetaFactory<Self, BoundedLoop>, TestMetaFactory::<Self, BoundedLoop>::internal_new_99401()) as *mut TestMetaFactoryBase<BoundedLoop>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 300);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopUnrollingAnalyzerSmallLoopTest::ctor(this as *mut LoopUnrollingAnalyzerSmallLoopTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_BoundedLoop.vptr =
            &raw const LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test_VTABLE.0.1.slots as *const rt::Table;
        // Checking that the LoopUnrollingAnalyzer correctly computes the number of
        // iterations of small loops.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut params = *WithParamInterface::<BoundedLoop>::testing_GetParam_75e51();
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_6d4ac(
            test,
            this as *mut ReducerTest,
            1,
            &LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test_TestBody_Lambda { params: &raw mut params },
        );
        let _test = rt::guard(test);
        rt::local!(analyzer, LoopUnrollingAnalyzer);
        LoopUnrollingAnalyzer::ctor(analyzer, TestInstance::zone(test), TestInstance::graph(test), false);
        let _analyzer = rt::guard(analyzer);
        rt::local!(stack_checks_to_remove, ZoneAbslFlatHashSet_u32_Hash_u32_equal_to_u32);
        ZoneAbslFlatHashSet_u32_Hash_u32_equal_to_u32::ctor(
            stack_checks_to_remove,
            Graph::stack_checks_to_remove(TestInstance::graph(test)),
        );
        let _stack_checks_to_remove = rt::guard(stack_checks_to_remove);
        let loop_ = GetFirstLoop(TestInstance::graph(test));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"stack_checks_to_remove.size()".as_ptr(),
                &1,
                &raw_hash_set_1128::size(&raw const (*stack_checks_to_remove).base.base),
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
                        c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(),
                        322,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(raw_hash_set_1128::contains_u32(
                    &raw const (*stack_checks_to_remove).base.base,
                    &Block::index(loop_).id(),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc"
                                .as_ptr(),
                            __size_: 76,
                            _of: std::marker::PhantomData,
                        },
                        323,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"stack_checks_to_remove.contains(loop.index().id())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let iter_count = LoopUnrollingAnalyzer::GetIterationCount(analyzer, loop_);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(iter_count.IsExact()),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc"
                                .as_ptr(),
                            __size_: 76,
                            _of: std::marker::PhantomData,
                        },
                        326,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter_count.IsExact()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"params.expected_iter_count".as_ptr(),
                c"iter_count.exact_count()".as_ptr(),
                &raw const params.expected_iter_count,
                &iter_count.exact_count(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(),
                        327,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }
}

pub static LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test_gtest_registering_dummy_() {
    *LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test_gtest_registering_dummy_.p() =
        LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test::AddToRegistry();
}

impl LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LoopUnrollingAnalyzerSmallLoopTest::dtor(this as *mut LoopUnrollingAnalyzerSmallLoopTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test_TestBody_Lambda {
    pub params: *mut BoundedLoop,
}

impl LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        rt::local!(index, ScopedVar_Word32_Assembler_VariableReducer);
        ScopedVar_Word32_Assembler_VariableReducer::ctor(
            index,
            Asm,
            ConstOrV_Word32_u32::new((*(*this).params).init as u32),
        );
        let _index = rt::guard(index);
        {
            rt::local!(parts, tuple_bool_LoopLabel_Label);
            {
                rt::temp!(t_1, __Cr_function_fn_f9fd1);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_While_function_fn_cc0d9(parts, &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, {
                    __Cr_function_fn_f9fd1::__Cr_ctor_Lambda_void_Lambda_647_850b9(t_1.p(), LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test_TestBody_Lambda_call_TestInstance_Lambda { Asm, params: (*this).params, index });
                    t_1.live()
                });
            }
            let _parts = rt::guard(parts);
            let run_loop_308 = &raw mut (*parts).__base_.base___tuple_leaf_0_bool_0.__value_;
            let loop_header_xx = &raw mut (*parts).__base_.base___tuple_leaf_1_LoopLabel_0.__value_;
            let loop_exit_xx = &raw mut (*parts).__base_.base___tuple_leaf_2_Label_0.__value_;
            while *run_loop_308 {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_JSLoopStackCheck_V_Context_V_LazyFrameState_3a433(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_NoContextConstant_1b260(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base), V::<LazyFrameState>::new_OpIndex(TestInstance::BuildFrameState(Asm)));
                // Advance the {index}.
                Var_Word32_Assembler_VariableReducer::turboshaft_op_assign_ConstOrV_Word32_u32_e08cd(
                    index as *mut Var_Word32_Assembler_VariableReducer,
                    ConstOrV_Word32_u32::new_Word32(EmitBinop(
                        Asm,
                        (*(*this).params).binop,
                        Var_Word32_Assembler_VariableReducer::turboshaft_to_ConstOrV_Word32_u32_Word32_const_1067_8029c(
                            index as *const Var_Word32_Assembler_VariableReducer,
                        ),
                        ConstOrV_Word32_u32::new((*(*this).params).increment as u32),
                    )),
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_EndWhileLoop_LoopLabel_Label_LoopLabel_ref_Label_ref_5775_b8696(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, loop_header_xx, loop_exit_xx);
                *run_loop_308 = false;
            }
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            Var_Word32_Assembler_VariableReducer::turboshaft_to_OpIndex_const_d31e0(
                index as *const Var_Word32_Assembler_VariableReducer,
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test_TestBody_Lambda_call_TestInstance_Lambda {
    pub Asm: *mut TestInstance,
    pub params: *mut BoundedLoop,
    pub index: *mut ScopedVar_Word32_Assembler_VariableReducer,
}

impl LoopUnrollingAnalyzerSmallLoopTest_ExactLoopIterCount_Test_TestBody_Lambda_call_TestInstance_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_resolve_ConstOrV_Word32_u32_ref_f309e(
            &raw mut (*TestInstance::call((*this).Asm)).base_VariableReducer_c677.base.base.base.base,
            &ConstOrV_Word32_u32::new_Word32(EmitCmp(
                (*this).Asm,
                (*(*this).params).cmp,
                Var_Word32_Assembler_VariableReducer::turboshaft_to_ConstOrV_Word32_u32_Word32_const_1067_8029c(
                    (*this).index as *const Var_Word32_Assembler_VariableReducer,
                ),
                ConstOrV_Word32_u32::new((*(*this).params).max as u32),
            )),
        )
    }
}

pub unsafe fn gtest_LoopUnrollingAnalyzerTestLoopUnrollingAnalyzerSmallLoopTest_EvalGenerateName_(
    ret: *mut basic_string<i8>,
    info: *const TestParamInfo<BoundedLoop>,
) {
    if AlwaysFalse() {
        let mut t = rt::room!(__Cr_tuple_39ed7<ParamGenerator<BoundedLoop>>);
        {
            rt::temp!(t_1, ParamGenerator<BoundedLoop>);
            ValuesIn::<12>(t_1.p(), kSmallBoundedLoops.p());
            __Cr_make_tuple_T_1148_2ec47::<BoundedLoop>(&raw mut t, t_1.live());
        }
        let _t = rt::guard(&raw mut t);
    }
    internal_DefaultParamName_T_384_2e593::<BoundedLoop>(ret, info);
}

pub unsafe fn gtest_LoopUnrollingAnalyzerTestLoopUnrollingAnalyzerSmallLoopTest_EvalGenerator_(
    ret: *mut ParamGenerator<BoundedLoop>,
) {
    ValuesIn::<12>(ret, kSmallBoundedLoops.p());
}

pub static gtest_LoopUnrollingAnalyzerTestLoopUnrollingAnalyzerSmallLoopTest_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_LoopUnrollingAnalyzerTestLoopUnrollingAnalyzerSmallLoopTest_dummy_() {
    *gtest_LoopUnrollingAnalyzerTestLoopUnrollingAnalyzerSmallLoopTest_dummy_.p() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, basic_string<i8>);
        ParameterizedTestSuiteInfo::<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>::AddTestSuiteInstantiation(
            ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_0c95(
                UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                {
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c"LoopUnrollingAnalyzerSmallLoopTest".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                },
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc"
                                    .as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        332,
                    );
                    t_2.live()
                },
            ),
            {
                <basic_string<i8>>::ctor_0(t_4.p(), c"LoopUnrollingAnalyzerTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_4.live()
            },
            Some(gtest_LoopUnrollingAnalyzerTestLoopUnrollingAnalyzerSmallLoopTest_EvalGenerator_),
            Some(gtest_LoopUnrollingAnalyzerTestLoopUnrollingAnalyzerSmallLoopTest_EvalGenerateName_),
            c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(),
            332,
        )
    };
}

/// Checking that the LoopUnrollingAnalyzer correctly computes the number of
/// iterations of small loops.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test {
    pub base: LoopUnrollingAnalyzerSmallLoopTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test_vtable {
    pub destroy: unsafe fn(*mut LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test),
    pub delete: unsafe fn(*mut LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test),
    pub SetUp: unsafe fn(*mut LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test),
    pub TearDown: unsafe fn(*mut LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test),
    pub TestBody: unsafe fn(*mut LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test),
    pub Setup: unsafe fn(
        *mut LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test_VTABLE: rt::Const<(
    rt::VTable<LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<BoundedLoop>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test_vtable {
            destroy: LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test::dtor,
            delete: |p0| unsafe {
                LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
            TestBody: LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test,
            base.base_WithParamInterface_BoundedLoop
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<BoundedLoop> {
            destroy: |p0| unsafe {
                LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test,
                    base.base_WithParamInterface_BoundedLoop
                ))
                    as *mut LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test)
            },
            delete: |p0| unsafe {
                LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test,
                    base.base_WithParamInterface_BoundedLoop
                ))
                    as *mut LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test,
                    base.base_WithParamInterface_BoundedLoop
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        // Checking that the LoopUnrollingAnalyzer correctly computes the number of
        // iterations of small loops.
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>::AddTestPattern_TestMetaFactoryBase_BoundedLoop_ptr(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_0c95(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"LoopUnrollingAnalyzerLargeLoopTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 339);
                t_2.live()
            }), c"LoopUnrollingAnalyzerLargeLoopTest".as_ptr(), c"LargeLoopIterCount".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, BoundedLoop>>()) as *mut TestMetaFactory<Self, BoundedLoop>, TestMetaFactory::<Self, BoundedLoop>::internal_new_dabf8()) as *mut TestMetaFactoryBase<BoundedLoop>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 339);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopUnrollingAnalyzerSmallLoopTest::ctor(this as *mut LoopUnrollingAnalyzerSmallLoopTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_BoundedLoop.vptr =
            &raw const LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test_VTABLE.0.1.slots as *const rt::Table;
        // Checking that the LoopUnrollingAnalyzer correctly computes the number of
        // iterations of small loops.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut params = *WithParamInterface::<BoundedLoop>::testing_GetParam_75e51();
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_ca613(
            test,
            this as *mut ReducerTest,
            1,
            &LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test_TestBody_Lambda { params: &raw mut params },
        );
        let _test = rt::guard(test);
        rt::local!(analyzer, LoopUnrollingAnalyzer);
        LoopUnrollingAnalyzer::ctor(analyzer, TestInstance::zone(test), TestInstance::graph(test), false);
        let _analyzer = rt::guard(analyzer);
        rt::local!(stack_checks_to_remove, ZoneAbslFlatHashSet_u32_Hash_u32_equal_to_u32);
        ZoneAbslFlatHashSet_u32_Hash_u32_equal_to_u32::ctor(
            stack_checks_to_remove,
            Graph::stack_checks_to_remove(TestInstance::graph(test)),
        );
        let _stack_checks_to_remove = rt::guard(stack_checks_to_remove);
        let loop_ = GetFirstLoop(TestInstance::graph(test));
        if params.expected_iter_count as usize <= LoopUnrollingAnalyzer::kMaxIterForStackCheckRemoval {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"1u".as_ptr(),
                    c"stack_checks_to_remove.size()".as_ptr(),
                    &1,
                    &raw_hash_set_1128::size(&raw const (*stack_checks_to_remove).base.base),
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
                            c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(),
                            364,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(raw_hash_set_1128::contains_u32(
                        &raw const (*stack_checks_to_remove).base.base,
                        &Block::index(loop_).id(),
                    )),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_7, basic_string<i8>);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_:
                                    c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc"
                                        .as_ptr(),
                                __size_: 76,
                                _of: std::marker::PhantomData,
                            },
                            365,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_7.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"stack_checks_to_remove.contains(loop.index().id())".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_7.live()
                            }),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            let mut iter_count = LoopUnrollingAnalyzer::GetIterationCount(analyzer, loop_);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(iter_count.IsApprox()),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_11, basic_string<i8>);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_10.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_:
                                    c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc"
                                        .as_ptr(),
                                __size_: 76,
                                _of: std::marker::PhantomData,
                            },
                            368,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_11.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"iter_count.IsApprox()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_11.live()
                            }),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                    return;
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(IterationCount::IsSmallerThan(
                        &raw mut iter_count,
                        LoopUnrollingAnalyzer::kMaxIterForStackCheckRemoval,
                    )),
                    expected_result: true,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_12, Message);
                        rt::temp!(t_15, basic_string<i8>);
                        rt::temp!(t_14, AssertHelper);
                        Message::ctor(t_12.p());
                        let a_13 = t_12.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_14.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_:
                                    c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc"
                                        .as_ptr(),
                                __size_: 76,
                                _of: std::marker::PhantomData,
                            },
                            370,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_15.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"iter_count.IsSmallerThan( LoopUnrollingAnalyzer::kMaxIterForStackCheckRemoval)"
                                        .as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_15.live()
                            }),
                        );
                        AssertHelper::op_assign(t_14.live(), a_13);
                    }
                }
            }
        } else {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"stack_checks_to_remove.size()".as_ptr(),
                    &0,
                    &raw_hash_set_1128::size(&raw const (*stack_checks_to_remove).base.base),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_16, Message);
                        rt::temp!(t_18, AssertHelper);
                        Message::ctor(t_16.p());
                        let a_17 = t_16.live() as *const Message;
                        AssertHelper::ctor(
                            t_18.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(),
                            372,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_18.live(), a_17);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(raw_hash_set_1128::contains_u32(
                        &raw const (*stack_checks_to_remove).base.base,
                        &Block::index(loop_).id(),
                    )),
                    expected_result: false,
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_19, Message);
                        rt::temp!(t_22, basic_string<i8>);
                        rt::temp!(t_21, AssertHelper);
                        Message::ctor(t_19.p());
                        let a_20 = t_19.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_21.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_:
                                    c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc"
                                        .as_ptr(),
                                __size_: 76,
                                _of: std::marker::PhantomData,
                            },
                            373,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_22.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"stack_checks_to_remove.contains(loop.index().id())".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_22.live()
                            }),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
            let mut iter_count = LoopUnrollingAnalyzer::GetIterationCount(analyzer, loop_);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(iter_count.IsApprox()),
                    expected_result: true,
                };
                let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_23, Message);
                        rt::temp!(t_26, basic_string<i8>);
                        rt::temp!(t_25, AssertHelper);
                        Message::ctor(t_23.p());
                        let a_24 = t_23.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_25.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_:
                                    c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc"
                                        .as_ptr(),
                                __size_: 76,
                                _of: std::marker::PhantomData,
                            },
                            376,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_26.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"iter_count.IsApprox()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_26.live()
                            }),
                        );
                        AssertHelper::op_assign(t_25.live(), a_24);
                    }
                    return;
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(IterationCount::IsSmallerThan(
                        &raw mut iter_count,
                        LoopUnrollingAnalyzer::kMaxIterForStackCheckRemoval,
                    )),
                    expected_result: false,
                };
                let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_27, Message);
                        rt::temp!(t_30, basic_string<i8>);
                        rt::temp!(t_29, AssertHelper);
                        Message::ctor(t_27.p());
                        let a_28 = t_27.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_29.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_:
                                    c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc"
                                        .as_ptr(),
                                __size_: 76,
                                _of: std::marker::PhantomData,
                            },
                            378,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_30.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"iter_count.IsSmallerThan( LoopUnrollingAnalyzer::kMaxIterForStackCheckRemoval)"
                                        .as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_30.live()
                            }),
                        );
                        AssertHelper::op_assign(t_29.live(), a_28);
                    }
                }
            }
        }
    }
}

pub static LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test_gtest_registering_dummy_() {
    *LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test_gtest_registering_dummy_.p() =
        LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test::AddToRegistry();
}

impl LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LoopUnrollingAnalyzerSmallLoopTest::dtor(this as *mut LoopUnrollingAnalyzerSmallLoopTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test_TestBody_Lambda {
    pub params: *mut BoundedLoop,
}

impl LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        rt::local!(index, ScopedVar_Word32_Assembler_VariableReducer);
        ScopedVar_Word32_Assembler_VariableReducer::ctor(
            index,
            Asm,
            ConstOrV_Word32_u32::new((*(*this).params).init as u32),
        );
        let _index = rt::guard(index);
        {
            rt::local!(parts, tuple_bool_LoopLabel_Label);
            {
                rt::temp!(t_1, __Cr_function_fn_f9fd1);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_While_function_fn_cc0d9(parts, &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, {
                    __Cr_function_fn_f9fd1::__Cr_ctor_Lambda_void_Lambda_647_09228(t_1.p(), LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test_TestBody_Lambda_call_TestInstance_Lambda { Asm, params: (*this).params, index });
                    t_1.live()
                });
            }
            let _parts = rt::guard(parts);
            let run_loop_347 = &raw mut (*parts).__base_.base___tuple_leaf_0_bool_0.__value_;
            let loop_header_xx = &raw mut (*parts).__base_.base___tuple_leaf_1_LoopLabel_0.__value_;
            let loop_exit_xx = &raw mut (*parts).__base_.base___tuple_leaf_2_Label_0.__value_;
            while *run_loop_347 {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_JSLoopStackCheck_V_Context_V_LazyFrameState_3a433(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_NoContextConstant_1b260(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base), V::<LazyFrameState>::new_OpIndex(TestInstance::BuildFrameState(Asm)));
                // Advance the {index}.
                Var_Word32_Assembler_VariableReducer::turboshaft_op_assign_ConstOrV_Word32_u32_e08cd(
                    index as *mut Var_Word32_Assembler_VariableReducer,
                    ConstOrV_Word32_u32::new_Word32(EmitBinop(
                        Asm,
                        (*(*this).params).binop,
                        Var_Word32_Assembler_VariableReducer::turboshaft_to_ConstOrV_Word32_u32_Word32_const_1067_8029c(
                            index as *const Var_Word32_Assembler_VariableReducer,
                        ),
                        ConstOrV_Word32_u32::new((*(*this).params).increment as u32),
                    )),
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_EndWhileLoop_LoopLabel_Label_LoopLabel_ref_Label_ref_5775_b8696(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, loop_header_xx, loop_exit_xx);
                *run_loop_347 = false;
            }
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            Var_Word32_Assembler_VariableReducer::turboshaft_to_OpIndex_const_d31e0(
                index as *const Var_Word32_Assembler_VariableReducer,
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test_TestBody_Lambda_call_TestInstance_Lambda {
    pub Asm: *mut TestInstance,
    pub params: *mut BoundedLoop,
    pub index: *mut ScopedVar_Word32_Assembler_VariableReducer,
}

impl LoopUnrollingAnalyzerLargeLoopTest_LargeLoopIterCount_Test_TestBody_Lambda_call_TestInstance_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_resolve_ConstOrV_Word32_u32_ref_f309e(
            &raw mut (*TestInstance::call((*this).Asm)).base_VariableReducer_c677.base.base.base.base,
            &ConstOrV_Word32_u32::new_Word32(EmitCmp(
                (*this).Asm,
                (*(*this).params).cmp,
                Var_Word32_Assembler_VariableReducer::turboshaft_to_ConstOrV_Word32_u32_Word32_const_1067_8029c(
                    (*this).index as *const Var_Word32_Assembler_VariableReducer,
                ),
                ConstOrV_Word32_u32::new((*(*this).params).max as u32),
            )),
        )
    }
}

pub unsafe fn gtest_LoopUnrollingAnalyzerTestLoopUnrollingAnalyzerLargeLoopTest_EvalGenerateName_(
    ret: *mut basic_string<i8>,
    info: *const TestParamInfo<BoundedLoop>,
) {
    if AlwaysFalse() {
        let mut t = rt::room!(__Cr_tuple_39ed7<ParamGenerator<BoundedLoop>>);
        {
            rt::temp!(t_1, ParamGenerator<BoundedLoop>);
            ValuesIn::<6>(t_1.p(), kLargeBoundedLoops.p());
            __Cr_make_tuple_T_1148_2ec47::<BoundedLoop>(&raw mut t, t_1.live());
        }
        let _t = rt::guard(&raw mut t);
    }
    internal_DefaultParamName_T_384_2e593::<BoundedLoop>(ret, info);
}

pub unsafe fn gtest_LoopUnrollingAnalyzerTestLoopUnrollingAnalyzerLargeLoopTest_EvalGenerator_(
    ret: *mut ParamGenerator<BoundedLoop>,
) {
    ValuesIn::<6>(ret, kLargeBoundedLoops.p());
}

pub static gtest_LoopUnrollingAnalyzerTestLoopUnrollingAnalyzerLargeLoopTest_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_LoopUnrollingAnalyzerTestLoopUnrollingAnalyzerLargeLoopTest_dummy_() {
    *gtest_LoopUnrollingAnalyzerTestLoopUnrollingAnalyzerLargeLoopTest_dummy_.p() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, basic_string<i8>);
        ParameterizedTestSuiteInfo::<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>::AddTestSuiteInstantiation(
            ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_0c95(
                UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                {
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c"LoopUnrollingAnalyzerLargeLoopTest".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                },
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc"
                                    .as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        384,
                    );
                    t_2.live()
                },
            ),
            {
                <basic_string<i8>>::ctor_0(t_4.p(), c"LoopUnrollingAnalyzerTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_4.live()
            },
            Some(gtest_LoopUnrollingAnalyzerTestLoopUnrollingAnalyzerLargeLoopTest_EvalGenerator_),
            Some(gtest_LoopUnrollingAnalyzerTestLoopUnrollingAnalyzerLargeLoopTest_EvalGenerateName_),
            c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(),
            384,
        )
    };
}

/// Checking that the LoopUnrollingAnalyzer correctly computes the number of
/// iterations of small loops.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test {
    pub base: LoopUnrollingAnalyzerSmallLoopTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test_vtable {
    pub destroy: unsafe fn(*mut LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test),
    pub delete: unsafe fn(*mut LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test),
    pub SetUp: unsafe fn(*mut LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test),
    pub TearDown: unsafe fn(*mut LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test),
    pub TestBody: unsafe fn(*mut LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test),
    pub Setup: unsafe fn(
        *mut LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test_VTABLE: rt::Const<(
    rt::VTable<LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<BoundedLoop>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test_vtable {
            destroy: LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test::dtor,
            delete: |p0| unsafe {
                LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
            TestBody: LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test,
            base.base_WithParamInterface_BoundedLoop
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<BoundedLoop> {
            destroy: |p0| unsafe {
                LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test,
                    base.base_WithParamInterface_BoundedLoop
                ))
                    as *mut LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test)
            },
            delete: |p0| unsafe {
                LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test,
                    base.base_WithParamInterface_BoundedLoop
                ))
                    as *mut LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test,
                    base.base_WithParamInterface_BoundedLoop
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        // Checking that the LoopUnrollingAnalyzer correctly computes the number of
        // iterations of small loops.
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>::AddTestPattern_TestMetaFactoryBase_BoundedLoop_ptr(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_0c95(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"LoopUnrollingAnalyzerOverflowTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 391);
                t_2.live()
            }), c"LoopUnrollingAnalyzerOverflowTest".as_ptr(), c"LargeLoopIterCount".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, BoundedLoop>>()) as *mut TestMetaFactory<Self, BoundedLoop>, TestMetaFactory::<Self, BoundedLoop>::internal_new_915b3()) as *mut TestMetaFactoryBase<BoundedLoop>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 391);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopUnrollingAnalyzerSmallLoopTest::ctor(this as *mut LoopUnrollingAnalyzerSmallLoopTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_BoundedLoop.vptr =
            &raw const LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test_VTABLE.0.1.slots as *const rt::Table;
        // Checking that the LoopUnrollingAnalyzer correctly computes the number of
        // iterations of small loops.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut params = *WithParamInterface::<BoundedLoop>::testing_GetParam_75e51();
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_9482e(
            test,
            this as *mut ReducerTest,
            1,
            &LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test_TestBody_Lambda { params: &raw mut params },
        );
        let _test = rt::guard(test);
        rt::local!(analyzer, LoopUnrollingAnalyzer);
        LoopUnrollingAnalyzer::ctor(analyzer, TestInstance::zone(test), TestInstance::graph(test), false);
        let _analyzer = rt::guard(analyzer);
        rt::local!(stack_checks_to_remove, ZoneAbslFlatHashSet_u32_Hash_u32_equal_to_u32);
        ZoneAbslFlatHashSet_u32_Hash_u32_equal_to_u32::ctor(
            stack_checks_to_remove,
            Graph::stack_checks_to_remove(TestInstance::graph(test)),
        );
        let _stack_checks_to_remove = rt::guard(stack_checks_to_remove);
        let loop_ = GetFirstLoop(TestInstance::graph(test));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"stack_checks_to_remove.size()".as_ptr(),
                &0,
                &raw_hash_set_1128::size(&raw const (*stack_checks_to_remove).base.base),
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
                        c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(),
                        413,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(raw_hash_set_1128::contains_u32(
                    &raw const (*stack_checks_to_remove).base.base,
                    &Block::index(loop_).id(),
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc"
                                .as_ptr(),
                            __size_: 76,
                            _of: std::marker::PhantomData,
                        },
                        414,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"stack_checks_to_remove.contains(loop.index().id())".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let iter_count = LoopUnrollingAnalyzer::GetIterationCount(analyzer, loop_);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(iter_count.IsUnknown()),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc"
                                .as_ptr(),
                            __size_: 76,
                            _of: std::marker::PhantomData,
                        },
                        417,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter_count.IsUnknown()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }
}

pub static LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test_gtest_registering_dummy_() {
    *LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test_gtest_registering_dummy_.p() =
        LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test::AddToRegistry();
}

impl LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LoopUnrollingAnalyzerSmallLoopTest::dtor(this as *mut LoopUnrollingAnalyzerSmallLoopTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test_TestBody_Lambda {
    pub params: *mut BoundedLoop,
}

impl LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        rt::local!(index, ScopedVar_Word32_Assembler_VariableReducer);
        ScopedVar_Word32_Assembler_VariableReducer::ctor(
            index,
            Asm,
            ConstOrV_Word32_u32::new((*(*this).params).init as u32),
        );
        let _index = rt::guard(index);
        {
            rt::local!(parts, tuple_bool_LoopLabel_Label);
            {
                rt::temp!(t_1, __Cr_function_fn_f9fd1);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_While_function_fn_cc0d9(parts, &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, {
                    __Cr_function_fn_f9fd1::__Cr_ctor_Lambda_void_Lambda_647_8f673(t_1.p(), LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test_TestBody_Lambda_call_TestInstance_Lambda { Asm, params: (*this).params, index });
                    t_1.live()
                });
            }
            let _parts = rt::guard(parts);
            let run_loop_399 = &raw mut (*parts).__base_.base___tuple_leaf_0_bool_0.__value_;
            let loop_header_xx = &raw mut (*parts).__base_.base___tuple_leaf_1_LoopLabel_0.__value_;
            let loop_exit_xx = &raw mut (*parts).__base_.base___tuple_leaf_2_Label_0.__value_;
            while *run_loop_399 {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_JSLoopStackCheck_V_Context_V_LazyFrameState_3a433(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_NoContextConstant_1b260(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base), V::<LazyFrameState>::new_OpIndex(TestInstance::BuildFrameState(Asm)));
                // Advance the {index}.
                Var_Word32_Assembler_VariableReducer::turboshaft_op_assign_ConstOrV_Word32_u32_e08cd(
                    index as *mut Var_Word32_Assembler_VariableReducer,
                    ConstOrV_Word32_u32::new_Word32(EmitBinop(
                        Asm,
                        (*(*this).params).binop,
                        Var_Word32_Assembler_VariableReducer::turboshaft_to_ConstOrV_Word32_u32_Word32_const_1067_8029c(
                            index as *const Var_Word32_Assembler_VariableReducer,
                        ),
                        ConstOrV_Word32_u32::new((*(*this).params).increment as u32),
                    )),
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_EndWhileLoop_LoopLabel_Label_LoopLabel_ref_Label_ref_5775_b8696(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, loop_header_xx, loop_exit_xx);
                *run_loop_399 = false;
            }
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            Var_Word32_Assembler_VariableReducer::turboshaft_to_OpIndex_const_d31e0(
                index as *const Var_Word32_Assembler_VariableReducer,
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test_TestBody_Lambda_call_TestInstance_Lambda {
    pub Asm: *mut TestInstance,
    pub params: *mut BoundedLoop,
    pub index: *mut ScopedVar_Word32_Assembler_VariableReducer,
}

impl LoopUnrollingAnalyzerOverflowTest_LargeLoopIterCount_Test_TestBody_Lambda_call_TestInstance_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_resolve_ConstOrV_Word32_u32_ref_f309e(
            &raw mut (*TestInstance::call((*this).Asm)).base_VariableReducer_c677.base.base.base.base,
            &ConstOrV_Word32_u32::new_Word32(EmitCmp(
                (*this).Asm,
                (*(*this).params).cmp,
                Var_Word32_Assembler_VariableReducer::turboshaft_to_ConstOrV_Word32_u32_Word32_const_1067_8029c(
                    (*this).index as *const Var_Word32_Assembler_VariableReducer,
                ),
                ConstOrV_Word32_u32::new((*(*this).params).max as u32),
            )),
        )
    }
}

pub unsafe fn gtest_LoopUnrollingAnalyzerTestLoopUnrollingAnalyzerOverflowTest_EvalGenerateName_(
    ret: *mut basic_string<i8>,
    info: *const TestParamInfo<BoundedLoop>,
) {
    if AlwaysFalse() {
        let mut t = rt::room!(__Cr_tuple_39ed7<ParamGenerator<BoundedLoop>>);
        {
            rt::temp!(t_1, ParamGenerator<BoundedLoop>);
            ValuesIn::<10>(t_1.p(), kUnderOverflowBoundedLoops.p());
            __Cr_make_tuple_T_1148_2ec47::<BoundedLoop>(&raw mut t, t_1.live());
        }
        let _t = rt::guard(&raw mut t);
    }
    internal_DefaultParamName_T_384_2e593::<BoundedLoop>(ret, info);
}

pub unsafe fn gtest_LoopUnrollingAnalyzerTestLoopUnrollingAnalyzerOverflowTest_EvalGenerator_(
    ret: *mut ParamGenerator<BoundedLoop>,
) {
    ValuesIn::<10>(ret, kUnderOverflowBoundedLoops.p());
}

pub static gtest_LoopUnrollingAnalyzerTestLoopUnrollingAnalyzerOverflowTest_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_LoopUnrollingAnalyzerTestLoopUnrollingAnalyzerOverflowTest_dummy_() {
    *gtest_LoopUnrollingAnalyzerTestLoopUnrollingAnalyzerOverflowTest_dummy_.p() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, basic_string<i8>);
        ParameterizedTestSuiteInfo::<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>::AddTestSuiteInstantiation(
            ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_0c95(
                UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                {
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c"LoopUnrollingAnalyzerOverflowTest".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                },
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc"
                                    .as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        422,
                    );
                    t_2.live()
                },
            ),
            {
                <basic_string<i8>>::ctor_0(t_4.p(), c"LoopUnrollingAnalyzerTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_4.live()
            },
            Some(gtest_LoopUnrollingAnalyzerTestLoopUnrollingAnalyzerOverflowTest_EvalGenerator_),
            Some(gtest_LoopUnrollingAnalyzerTestLoopUnrollingAnalyzerOverflowTest_EvalGenerateName_),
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

pub unsafe fn op_shl_BoundedPartialLoop_ref(os: *mut ostream, loop_: *const BoundedPartialLoop) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, (*loop_).name)
}

pub static kPartiallyUnrolledLoops: rt::Const<[BoundedPartialLoop; 5]> = rt::Const::new([
    BoundedPartialLoop {
        init: 0,
        cmp: cmp::kInt32LessThan,
        binop: binop::kWord32Add,
        max: 80,
        loop_body_size: 8,
        expected_unroll_count: 4,
        name: c"for (int32_t i = 0;  i < 80;  i += 8)".as_ptr(),
    },
    BoundedPartialLoop {
        init: 0,
        cmp: cmp::kInt32LessThan,
        binop: binop::kWord32Add,
        max: 160,
        loop_body_size: 16,
        expected_unroll_count: 4,
        name: c"for (int32_t i = 0;  i < 160;  i += 16)".as_ptr(),
    },
    BoundedPartialLoop {
        init: 0,
        cmp: cmp::kInt32LessThan,
        binop: binop::kWord32Add,
        max: 240,
        loop_body_size: 24,
        expected_unroll_count: 4,
        name: c"for (int32_t i = 0;  i < 240;  i += 24)".as_ptr(),
    },
    BoundedPartialLoop {
        init: 0,
        cmp: cmp::kInt32LessThan,
        binop: binop::kWord32Add,
        max: 320,
        loop_body_size: 32,
        expected_unroll_count: 3,
        name: c"for (int32_t i = 0;  i < 320;  i += 32)".as_ptr(),
    },
    BoundedPartialLoop {
        init: 0,
        cmp: cmp::kInt32LessThan,
        binop: binop::kWord32Add,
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
pub struct LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test {
    pub base: LoopUnrollingAnalyzerPartialUnrollTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test_vtable {
    pub destroy: unsafe fn(*mut LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test),
    pub delete: unsafe fn(*mut LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test),
    pub SetUp: unsafe fn(*mut LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test),
    pub TearDown: unsafe fn(*mut LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test),
    pub TestBody: unsafe fn(*mut LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test),
    pub Setup: unsafe fn(
        *mut LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test_VTABLE: rt::Const<(
    rt::VTable<LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<BoundedPartialLoop>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test_vtable {
            destroy: LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test::dtor,
            delete: |p0| unsafe {
                LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
            TestBody: LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test,
            base.base_WithParamInterface_BoundedPartialLoop
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<BoundedPartialLoop> {
            destroy: |p0| unsafe {
                LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test,
                    base.base_WithParamInterface_BoundedPartialLoop
                ))
                    as *mut LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test)
            },
            delete: |p0| unsafe {
                LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test,
                    base.base_WithParamInterface_BoundedPartialLoop
                ))
                    as *mut LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test,
                    base.base_WithParamInterface_BoundedPartialLoop
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        // Checking that the LoopUnrollingAnalyzer determines the partial unroll count
        // base upon the size of the loop.
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>::AddTestPattern_TestMetaFactoryBase_BoundedPartialLoop_ptr(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_449d(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"LoopUnrollingAnalyzerPartialUnrollTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 456);
                t_2.live()
            }), c"LoopUnrollingAnalyzerPartialUnrollTest".as_ptr(), c"PartialUnrollCount".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, BoundedPartialLoop>>()) as *mut TestMetaFactory<Self, BoundedPartialLoop>, TestMetaFactory::<Self, BoundedPartialLoop>::internal_new_636e4()) as *mut TestMetaFactoryBase<BoundedPartialLoop>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 456);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LoopUnrollingAnalyzerPartialUnrollTest::ctor(this as *mut LoopUnrollingAnalyzerPartialUnrollTest);
        *(this as *mut *const rt::Table) =
            &raw const LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base.base_WithParamInterface_BoundedPartialLoop.vptr =
            &raw const LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test_VTABLE.0.1.slots
                as *const rt::Table;
        // Checking that the LoopUnrollingAnalyzer determines the partial unroll count
        // base upon the size of the loop.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut params = *WithParamInterface::<BoundedPartialLoop>::testing_GetParam_3ab6c();
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_83caa(
            test,
            this as *mut ReducerTest,
            1,
            &LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test_TestBody_Lambda { params: &raw mut params },
        );
        let _test = rt::guard(test);
        let is_wasm = true;
        rt::local!(analyzer, LoopUnrollingAnalyzer);
        LoopUnrollingAnalyzer::ctor(analyzer, TestInstance::zone(test), TestInstance::graph(test), is_wasm);
        let _analyzer = rt::guard(analyzer);
        let loop_ = GetFirstLoop(TestInstance::graph(test));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"analyzer.ShouldPartiallyUnrollLoop(&loop)".as_ptr(),
                c"params.expected_unroll_count != 0".as_ptr(),
                &LoopUnrollingAnalyzer::ShouldPartiallyUnrollLoop(analyzer, loop_),
                &(params.expected_unroll_count != 0),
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
                        c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(),
                        481,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        if LoopUnrollingAnalyzer::ShouldPartiallyUnrollLoop(analyzer, loop_) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"params.expected_unroll_count".as_ptr(),
                    c"analyzer.GetPartialUnrollCount(&loop)".as_ptr(),
                    &raw const params.expected_unroll_count,
                    &LoopUnrollingAnalyzer::GetPartialUnrollCount(analyzer, loop_),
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
                            c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(),
                            484,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        }
    }
}

pub static LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test_gtest_registering_dummy_() {
    *LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test_gtest_registering_dummy_.p() =
        LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test::AddToRegistry();
}

impl LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LoopUnrollingAnalyzerPartialUnrollTest::dtor(this as *mut LoopUnrollingAnalyzerPartialUnrollTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test_TestBody_Lambda {
    pub params: *mut BoundedPartialLoop,
}

impl LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        rt::local!(index, ScopedVar_Word32_Assembler_VariableReducer);
        ScopedVar_Word32_Assembler_VariableReducer::ctor(
            index,
            Asm,
            ConstOrV_Word32_u32::new((*(*this).params).init as u32),
        );
        let _index = rt::guard(index);
        {
            rt::local!(parts, tuple_bool_LoopLabel_Label);
            {
                rt::temp!(t_1, __Cr_function_fn_f9fd1);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_While_function_fn_cc0d9(parts, &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, {
                    __Cr_function_fn_f9fd1::__Cr_ctor_Lambda_void_Lambda_647_f4227(t_1.p(), LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test_TestBody_Lambda_call_TestInstance_Lambda { Asm, params: (*this).params, index });
                    t_1.live()
                });
            }
            let _parts = rt::guard(parts);
            let run_loop_464 = &raw mut (*parts).__base_.base___tuple_leaf_0_bool_0.__value_;
            let loop_header_xx = &raw mut (*parts).__base_.base___tuple_leaf_1_LoopLabel_0.__value_;
            let loop_exit_xx = &raw mut (*parts).__base_.base___tuple_leaf_2_Label_0.__value_;
            while *run_loop_464 {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_WasmStackCheck_Kind_8f215(
                    &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                    js_stack_check_op_kind::kLoop,
                );
                // Advance the {index} a number of times.
                let mut i: u32 = 0;
                while i < (*(*this).params).loop_body_size {
                    Var_Word32_Assembler_VariableReducer::turboshaft_op_assign_ConstOrV_Word32_u32_e08cd(index as *mut Var_Word32_Assembler_VariableReducer, ConstOrV_Word32_u32::new_Word32(EmitBinop(Asm, (*(*this).params).binop, Var_Word32_Assembler_VariableReducer::turboshaft_to_ConstOrV_Word32_u32_Word32_const_1067_8029c(index as *const Var_Word32_Assembler_VariableReducer), ConstOrV_Word32_u32::new(1))));
                    i += 1;
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_ControlFlowHelper_EndWhileLoop_LoopLabel_Label_LoopLabel_ref_Label_ref_5775_b8696(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, loop_header_xx, loop_exit_xx);
                *run_loop_464 = false;
            }
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            Var_Word32_Assembler_VariableReducer::turboshaft_to_OpIndex_const_d31e0(
                index as *const Var_Word32_Assembler_VariableReducer,
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test_TestBody_Lambda_call_TestInstance_Lambda {
    pub Asm: *mut TestInstance,
    pub params: *mut BoundedPartialLoop,
    pub index: *mut ScopedVar_Word32_Assembler_VariableReducer,
}

impl LoopUnrollingAnalyzerPartialUnrollTest_PartialUnrollCount_Test_TestBody_Lambda_call_TestInstance_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_resolve_ConstOrV_Word32_u32_ref_f309e(
            &raw mut (*TestInstance::call((*this).Asm)).base_VariableReducer_c677.base.base.base.base,
            &ConstOrV_Word32_u32::new_Word32(EmitCmp(
                (*this).Asm,
                (*(*this).params).cmp,
                Var_Word32_Assembler_VariableReducer::turboshaft_to_ConstOrV_Word32_u32_Word32_const_1067_8029c(
                    (*this).index as *const Var_Word32_Assembler_VariableReducer,
                ),
                ConstOrV_Word32_u32::new((*(*this).params).max as u32),
            )),
        )
    }
}

pub unsafe fn gtest_LoopUnrollingAnalyzerTestLoopUnrollingAnalyzerPartialUnrollTest_EvalGenerateName_(
    ret: *mut basic_string<i8>,
    info: *const TestParamInfo<BoundedPartialLoop>,
) {
    if AlwaysFalse() {
        let mut t = rt::room!(__Cr_tuple_39ed7<ParamGenerator<BoundedPartialLoop>>);
        {
            rt::temp!(t_1, ParamGenerator<BoundedPartialLoop>);
            ValuesIn_BoundedPartialLoop_5(t_1.p(), kPartiallyUnrolledLoops.p());
            __Cr_make_tuple_T_1148_2ec47::<BoundedPartialLoop>(&raw mut t, t_1.live());
        }
        let _t = rt::guard(&raw mut t);
    }
    internal_DefaultParamName_T_384_2e593::<BoundedPartialLoop>(ret, info);
}

pub unsafe fn gtest_LoopUnrollingAnalyzerTestLoopUnrollingAnalyzerPartialUnrollTest_EvalGenerator_(
    ret: *mut ParamGenerator<BoundedPartialLoop>,
) {
    ValuesIn_BoundedPartialLoop_5(ret, kPartiallyUnrolledLoops.p());
}

pub static gtest_LoopUnrollingAnalyzerTestLoopUnrollingAnalyzerPartialUnrollTest_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_LoopUnrollingAnalyzerTestLoopUnrollingAnalyzerPartialUnrollTest_dummy_() {
    *gtest_LoopUnrollingAnalyzerTestLoopUnrollingAnalyzerPartialUnrollTest_dummy_.p() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, basic_string<i8>);
        ParameterizedTestSuiteInfo::<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>::AddTestSuiteInstantiation(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_449d(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
            <basic_string<i8>>::ctor_0(t_1.p(), c"LoopUnrollingAnalyzerPartialUnrollTest".as_ptr(), rt::zeroed!(allocator<i8>));
            t_1.live()
        }, {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 490);
            t_2.live()
        }), {
            <basic_string<i8>>::ctor_0(t_4.p(), c"LoopUnrollingAnalyzerTest".as_ptr(), rt::zeroed!(allocator<i8>));
            t_4.live()
        }, Some(gtest_LoopUnrollingAnalyzerTestLoopUnrollingAnalyzerPartialUnrollTest_EvalGenerator_), Some(gtest_LoopUnrollingAnalyzerTestLoopUnrollingAnalyzerPartialUnrollTest_EvalGenerateName_), c"../../test/unittests/compiler/turboshaft/loop-unrolling-analyzer-unittest.cc".as_ptr(), 490)
    };
}
