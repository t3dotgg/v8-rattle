// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/js-constant-cache-unittest.cc

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::bit_cast_usize_f64;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, HeapConstantOf};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, MakeRef_HeapNumber, MakeRef_Object};
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::{MachineOperatorBuilder, MachineOperatorBuilder_AlignmentRequirements};
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::OpParameter_f64;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::copies::base::logging::{CmpEQImpl_Value_Value, CmpNEImpl_Node_ptr_Node_ptr};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle_HeapObject, HandleScope, Handle_Object};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::internal_ZoneVector_Node_ptr_45226;
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::unittests::compiler::js_heap_broker_base::JSHeapBrokerTestBase;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_e32e_712_5e32e, __Cr_make_unique_f081_712_5f081, __Cr_unique_ptr_5caa_25caa,
    __Cr_unique_ptr_783f_3783f, __Cr_unique_ptr_98f1_098f1, make_unique_0681, make_unique_23d8, make_unique_27b0,
    make_unique_3c4e, make_unique_5587, make_unique_575a, make_unique_5acd, make_unique_8e2a, make_unique_90c9,
    make_unique_a7e4, make_unique_a85f, make_unique_adf8, make_unique_c23b, make_unique_c86f, make_unique_ca8d,
    make_unique_f76c, make_unique_f9a3, unique_ptr_078d, unique_ptr_0879, unique_ptr_1796, unique_ptr_2177,
    unique_ptr_2b92, unique_ptr_38d2, unique_ptr_48dd, unique_ptr_59c1, unique_ptr_7298, unique_ptr_772e,
    unique_ptr_8a68, unique_ptr_ac2f, unique_ptr_bf6a, unique_ptr_d54a, unique_ptr_e68c, unique_ptr_eef4,
};
use crate::test_::unittests::copies::src::base::logging::{
    CmpEQImpl_20e3, CmpEQImpl_440f, CmpEQImpl_Node_ptr_Node_ptr, CmpEQImpl_Node_ptr_TNode_Number_ref,
    CmpEQImpl_TNode_False_ref_Node_ptr, CmpEQImpl_TNode_False_ref_TNode_False_ref,
    CmpEQImpl_TNode_Hole_ref_TNode_Hole_ref, CmpEQImpl_TNode_Null_ref_Node_ptr,
    CmpEQImpl_TNode_Null_ref_TNode_Null_ref, CmpEQImpl_TNode_Number_ref_136b, CmpEQImpl_TNode_Number_ref_Node_ptr,
    CmpEQImpl_TNode_True_ref_Node_ptr, CmpEQImpl_TNode_True_ref_TNode_True_ref, CmpEQImpl_TNode_Undefined_ref_Node_ptr,
    CmpEQImpl_Tagged_False_ref_31fb, CmpEQImpl_Tagged_Null_ref_5768, CmpEQImpl_Tagged_True_ref_0769, CmpEQImpl_e000,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithNativeContextAndZone, SuiteApiResolver_TestWithNativeContextAndZone,
};
use crate::test_::unittests::test_utils::{TestWithNativeContextAndZone, v8_TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCacheTesterHelper {
    pub scope_: HandleScope,
    pub main_isolate_: *mut Isolate,
    pub main_zone_: *mut Zone,
    pub main_graph_: TFGraph,
    pub main_common_: CommonOperatorBuilder,
    pub main_javascript_: JSOperatorBuilder,
    pub main_machine_: MachineOperatorBuilder,
}

impl JSCacheTesterHelper {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HandleScope::dtor(&raw mut (*this).scope_); }

    #[inline]
    pub unsafe fn main_isolate(this: *mut Self) -> *mut Isolate { (*this).main_isolate_ }

    #[inline]
    pub unsafe fn main_zone(this: *mut Self) -> *mut Zone { (*this).main_zone_ }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        (*this).scope_ = HandleScope::new(isolate);
        (*this).main_isolate_ = isolate;
        (*this).main_zone_ = zone;
        TFGraph::ctor(&raw mut (*this).main_graph_, zone);
        CommonOperatorBuilder::ctor(&raw mut (*this).main_common_, zone);
        JSOperatorBuilder::ctor(&raw mut (*this).main_javascript_, zone);
        MachineOperatorBuilder::ctor(
            &raw mut (*this).main_machine_,
            zone,
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::kNoFlags,
            MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
        );
    }
}

// TODO(dcarney): JSConstantCacheTester inherits from JSGraph???
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTester {
    pub base_JSCacheTesterHelper: JSCacheTesterHelper,
    pub base_JSGraph: JSGraph,
    pub base_JSHeapBrokerTestBase: JSHeapBrokerTestBase,
}

impl rt::Destroy for JSConstantCacheTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSConstantCacheTester) { JSConstantCacheTester::dtor(this) }
}

impl JSConstantCacheTester {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        JSHeapBrokerTestBase::dtor(&raw mut (*this).base_JSHeapBrokerTestBase);
        JSGraph::dtor(&raw mut (*this).base_JSGraph);
        JSCacheTesterHelper::dtor(this as *mut JSCacheTesterHelper);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        JSCacheTesterHelper::ctor(this as *mut JSCacheTesterHelper, isolate, zone);
        JSGraph::ctor(
            &raw mut (*this).base_JSGraph,
            JSCacheTesterHelper::main_isolate(this as *mut JSCacheTesterHelper),
            &raw mut (*this).base_JSCacheTesterHelper.main_graph_,
            &raw mut (*this).base_JSCacheTesterHelper.main_common_,
            &raw mut (*this).base_JSCacheTesterHelper.main_javascript_,
            std::ptr::null_mut::<SimplifiedOperatorBuilder>(),
            &raw mut (*this).base_JSCacheTesterHelper.main_machine_,
        );
        JSHeapBrokerTestBase::ctor(
            &raw mut (*this).base_JSHeapBrokerTestBase,
            JSCacheTesterHelper::main_isolate(this as *mut JSCacheTesterHelper),
            JSCacheTesterHelper::main_zone(this as *mut JSCacheTesterHelper),
        );
        TFGraph::SetStart(
            &raw mut (*this).base_JSCacheTesterHelper.main_graph_,
            TFGraph::NewNode(
                &raw mut (*this).base_JSCacheTesterHelper.main_graph_,
                CommonOperatorBuilder::Start(MachineGraph::common(&raw const (*this).base_JSGraph.base), 0),
            ),
        );
        TFGraph::SetEnd(
            &raw mut (*this).base_JSCacheTesterHelper.main_graph_,
            TFGraph::NewNode_Node_ptr(
                &raw mut (*this).base_JSCacheTesterHelper.main_graph_,
                CommonOperatorBuilder::End(MachineGraph::common(&raw const (*this).base_JSGraph.base), 1),
                TFGraph::start(&raw const (*this).base_JSCacheTesterHelper.main_graph_),
            ),
        );
    }

    #[inline]
    pub unsafe fn handle(this: *mut Self, node: *mut Node) -> DirectHandle_HeapObject {
        let _cmp = CmpEQImpl_Value_Value(IrOpcode::kHeapConstant, Node::opcode(node));
        rt::check!(_cmp, V8_Fatal, c"IrOpcode::kHeapConstant == node->opcode()");
        DirectHandle_HeapObject::new_HeapObject(HeapConstantOf(Node::op(node)))
    }

    #[inline]
    pub unsafe fn factory(this: *mut Self) -> *mut Factory {
        Isolate::factory(JSCacheTesterHelper::main_isolate(this as *mut JSCacheTesterHelper))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_ZeroConstant1_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_ZeroConstant1_Test_vtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTest_ZeroConstant1_Test),
    pub delete: unsafe fn(*mut JSConstantCacheTest_ZeroConstant1_Test),
    pub SetUp: unsafe fn(*mut JSConstantCacheTest_ZeroConstant1_Test),
    pub TearDown: unsafe fn(*mut JSConstantCacheTest_ZeroConstant1_Test),
    pub TestBody: unsafe fn(*mut JSConstantCacheTest_ZeroConstant1_Test),
    pub Setup: unsafe fn(*mut JSConstantCacheTest_ZeroConstant1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSConstantCacheTest_ZeroConstant1_Test_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTest_ZeroConstant1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTest_ZeroConstant1_Test_vtable {
        destroy: JSConstantCacheTest_ZeroConstant1_Test::dtor,
        delete: |p0| unsafe {
            JSConstantCacheTest_ZeroConstant1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSConstantCacheTest_ZeroConstant1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSConstantCacheTest_ZeroConstant1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::ctor(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const JSConstantCacheTest_ZeroConstant1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, JSConstantCacheTester);
        JSConstantCacheTester::ctor(
            T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let _T = rt::guard(T);
        let zero: *mut Node = JSGraph::ZeroConstant(&raw mut (*T).base_JSGraph).to_Node_ptr();
        let _cmp = CmpEQImpl_Value_Value(IrOpcode::kNumberConstant, Node::opcode(zero));
        rt::check!(_cmp, V8_Fatal, c"IrOpcode::kNumberConstant == zero->opcode()");
        let _cmp = CmpEQImpl_Node_ptr_Node_ptr(zero, JSGraph::ConstantNoHole(&raw mut (*T).base_JSGraph, 0.0));
        rt::check!(_cmp, V8_Fatal, c"zero == T.ConstantNoHole(0)");
        let _cmp = CmpNEImpl_Node_ptr_Node_ptr(zero, JSGraph::ConstantNoHole(&raw mut (*T).base_JSGraph, -0.0));
        rt::check!(_cmp, V8_Fatal, c"zero != T.ConstantNoHole(-0.0)");
        let _cmp = CmpNEImpl_Node_ptr_Node_ptr(zero, JSGraph::ConstantNoHole(&raw mut (*T).base_JSGraph, 1.0));
        rt::check!(_cmp, V8_Fatal, c"zero != T.ConstantNoHole(1.0)");
        let _cmp = CmpNEImpl_Node_ptr_Node_ptr(zero, JSGraph::ConstantNoHole(&raw mut (*T).base_JSGraph, f64::NAN));
        rt::check!(_cmp, V8_Fatal, c"zero != T.ConstantNoHole(std::numeric_limits<double>::quiet_NaN())");
        let _cmp =
            CmpNEImpl_Node_ptr_Node_ptr(zero, MachineGraph::Float64Constant(&raw mut (*T).base_JSGraph.base, 0.0));
        rt::check!(_cmp, V8_Fatal, c"zero != T.Float64Constant(0)");
        let _cmp = CmpNEImpl_Node_ptr_Node_ptr(zero, MachineGraph::Int32Constant(&raw mut (*T).base_JSGraph.base, 0));
        rt::check!(_cmp, V8_Fatal, c"zero != T.Int32Constant(0)");
    }
}

pub static JSConstantCacheTest_ZeroConstant1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSConstantCacheTest_ZeroConstant1_Test_test_info_() {
    *JSConstantCacheTest_ZeroConstant1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_783f_3783f);
        string::ctor_0(t_1.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ZeroConstant1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    68,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver_TestWithNativeContextAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                68,
            ),
            SuiteApiResolver_TestWithNativeContextAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                68,
            ),
            __Cr_unique_ptr_783f_3783f::release({
                *t_4.p() = make_unique_c86f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTest_ZeroConstant1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::dtor(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_MinusZeroConstant_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_MinusZeroConstant_Test_vtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTest_MinusZeroConstant_Test),
    pub delete: unsafe fn(*mut JSConstantCacheTest_MinusZeroConstant_Test),
    pub SetUp: unsafe fn(*mut JSConstantCacheTest_MinusZeroConstant_Test),
    pub TearDown: unsafe fn(*mut JSConstantCacheTest_MinusZeroConstant_Test),
    pub TestBody: unsafe fn(*mut JSConstantCacheTest_MinusZeroConstant_Test),
    pub Setup: unsafe fn(*mut JSConstantCacheTest_MinusZeroConstant_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSConstantCacheTest_MinusZeroConstant_Test_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTest_MinusZeroConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTest_MinusZeroConstant_Test_vtable {
        destroy: JSConstantCacheTest_MinusZeroConstant_Test::dtor,
        delete: |p0| unsafe {
            JSConstantCacheTest_MinusZeroConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSConstantCacheTest_MinusZeroConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSConstantCacheTest_MinusZeroConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::ctor(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const JSConstantCacheTest_MinusZeroConstant_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, JSConstantCacheTester);
        JSConstantCacheTester::ctor(
            T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let _T = rt::guard(T);
        let minus_zero = JSGraph::ConstantNoHole(&raw mut (*T).base_JSGraph, -0.0);
        let zero: *mut Node = JSGraph::ZeroConstant(&raw mut (*T).base_JSGraph).to_Node_ptr();
        let _cmp = CmpEQImpl_Value_Value(IrOpcode::kNumberConstant, Node::opcode(minus_zero));
        rt::check!(_cmp, V8_Fatal, c"IrOpcode::kNumberConstant == minus_zero->opcode()");
        let _cmp = CmpEQImpl_Node_ptr_Node_ptr(minus_zero, JSGraph::ConstantNoHole(&raw mut (*T).base_JSGraph, -0.0));
        rt::check!(_cmp, V8_Fatal, c"minus_zero == T.ConstantNoHole(-0.0)");
        let _cmp = CmpNEImpl_Node_ptr_Node_ptr(zero, minus_zero);
        rt::check!(_cmp, V8_Fatal, c"zero != minus_zero");
        let zero_value = *OpParameter_f64(Node::op(zero));
        let minus_zero_value = *OpParameter_f64(Node::op(minus_zero));
        rt::check!(
            bit_cast_usize_f64(&0.0) == bit_cast_usize_f64(&raw const zero_value),
            V8_Fatal,
            c"base::bit_cast<uint64_t>(0.0) == base::bit_cast<uint64_t>(zero_value)"
        );
        rt::check!(
            bit_cast_usize_f64(&-0.0) != bit_cast_usize_f64(&raw const zero_value),
            V8_Fatal,
            c"base::bit_cast<uint64_t>(-0.0) != base::bit_cast<uint64_t>(zero_value)"
        );
        rt::check!(
            bit_cast_usize_f64(&0.0) != bit_cast_usize_f64(&raw const minus_zero_value),
            V8_Fatal,
            c"base::bit_cast<uint64_t>(0.0) != base::bit_cast<uint64_t>(minus_zero_value)"
        );
        rt::check!(
            bit_cast_usize_f64(&-0.0) == bit_cast_usize_f64(&raw const minus_zero_value),
            V8_Fatal,
            c"base::bit_cast<uint64_t>(-0.0) == base::bit_cast<uint64_t>(minus_zero_value)"
        );
    }
}

pub static JSConstantCacheTest_MinusZeroConstant_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSConstantCacheTest_MinusZeroConstant_Test_test_info_() {
    *JSConstantCacheTest_MinusZeroConstant_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_48dd);
        string::ctor_0(t_1.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MinusZeroConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    82,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver_TestWithNativeContextAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                82,
            ),
            SuiteApiResolver_TestWithNativeContextAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                82,
            ),
            unique_ptr_48dd::release({
                *t_4.p() = make_unique_5acd();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTest_MinusZeroConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::dtor(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_ZeroConstant2_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_ZeroConstant2_Test_vtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTest_ZeroConstant2_Test),
    pub delete: unsafe fn(*mut JSConstantCacheTest_ZeroConstant2_Test),
    pub SetUp: unsafe fn(*mut JSConstantCacheTest_ZeroConstant2_Test),
    pub TearDown: unsafe fn(*mut JSConstantCacheTest_ZeroConstant2_Test),
    pub TestBody: unsafe fn(*mut JSConstantCacheTest_ZeroConstant2_Test),
    pub Setup: unsafe fn(*mut JSConstantCacheTest_ZeroConstant2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSConstantCacheTest_ZeroConstant2_Test_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTest_ZeroConstant2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTest_ZeroConstant2_Test_vtable {
        destroy: JSConstantCacheTest_ZeroConstant2_Test::dtor,
        delete: |p0| unsafe {
            JSConstantCacheTest_ZeroConstant2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSConstantCacheTest_ZeroConstant2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSConstantCacheTest_ZeroConstant2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::ctor(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const JSConstantCacheTest_ZeroConstant2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, JSConstantCacheTester);
        JSConstantCacheTester::ctor(
            T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let _T = rt::guard(T);
        let zero = JSGraph::ConstantNoHole(&raw mut (*T).base_JSGraph, 0.0);
        let _cmp = CmpEQImpl_Value_Value(IrOpcode::kNumberConstant, Node::opcode(zero));
        rt::check!(_cmp, V8_Fatal, c"IrOpcode::kNumberConstant == zero->opcode()");
        let _cmp = CmpEQImpl_Node_ptr_TNode_Number_ref(zero, JSGraph::ZeroConstant(&raw mut (*T).base_JSGraph));
        rt::check!(_cmp, V8_Fatal, c"zero == T.ZeroConstant()");
        let _cmp = CmpNEImpl_Node_ptr_Node_ptr(zero, JSGraph::ConstantNoHole(&raw mut (*T).base_JSGraph, -0.0));
        rt::check!(_cmp, V8_Fatal, c"zero != T.ConstantNoHole(-0.0)");
        let _cmp = CmpNEImpl_Node_ptr_Node_ptr(zero, JSGraph::ConstantNoHole(&raw mut (*T).base_JSGraph, 1.0));
        rt::check!(_cmp, V8_Fatal, c"zero != T.ConstantNoHole(1.0)");
        let _cmp = CmpNEImpl_Node_ptr_Node_ptr(zero, JSGraph::ConstantNoHole(&raw mut (*T).base_JSGraph, f64::NAN));
        rt::check!(_cmp, V8_Fatal, c"zero != T.ConstantNoHole(std::numeric_limits<double>::quiet_NaN())");
        let _cmp =
            CmpNEImpl_Node_ptr_Node_ptr(zero, MachineGraph::Float64Constant(&raw mut (*T).base_JSGraph.base, 0.0));
        rt::check!(_cmp, V8_Fatal, c"zero != T.Float64Constant(0)");
        let _cmp = CmpNEImpl_Node_ptr_Node_ptr(zero, MachineGraph::Int32Constant(&raw mut (*T).base_JSGraph.base, 0));
        rt::check!(_cmp, V8_Fatal, c"zero != T.Int32Constant(0)");
    }
}

pub static JSConstantCacheTest_ZeroConstant2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSConstantCacheTest_ZeroConstant2_Test_test_info_() {
    *JSConstantCacheTest_ZeroConstant2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2b92);
        string::ctor_0(t_1.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ZeroConstant2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    103,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver_TestWithNativeContextAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                103,
            ),
            SuiteApiResolver_TestWithNativeContextAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                103,
            ),
            unique_ptr_2b92::release({
                *t_4.p() = make_unique_27b0();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTest_ZeroConstant2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::dtor(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_OneConstant1_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_OneConstant1_Test_vtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTest_OneConstant1_Test),
    pub delete: unsafe fn(*mut JSConstantCacheTest_OneConstant1_Test),
    pub SetUp: unsafe fn(*mut JSConstantCacheTest_OneConstant1_Test),
    pub TearDown: unsafe fn(*mut JSConstantCacheTest_OneConstant1_Test),
    pub TestBody: unsafe fn(*mut JSConstantCacheTest_OneConstant1_Test),
    pub Setup: unsafe fn(*mut JSConstantCacheTest_OneConstant1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSConstantCacheTest_OneConstant1_Test_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTest_OneConstant1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTest_OneConstant1_Test_vtable {
        destroy: JSConstantCacheTest_OneConstant1_Test::dtor,
        delete: |p0| unsafe {
            JSConstantCacheTest_OneConstant1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSConstantCacheTest_OneConstant1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSConstantCacheTest_OneConstant1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::ctor(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const JSConstantCacheTest_OneConstant1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, JSConstantCacheTester);
        JSConstantCacheTester::ctor(
            T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let _T = rt::guard(T);
        let one: *mut Node = JSGraph::OneConstant(&raw mut (*T).base_JSGraph).to_Node_ptr();
        let _cmp = CmpEQImpl_Value_Value(IrOpcode::kNumberConstant, Node::opcode(one));
        rt::check!(_cmp, V8_Fatal, c"IrOpcode::kNumberConstant == one->opcode()");
        let _cmp = CmpEQImpl_Node_ptr_Node_ptr(one, JSGraph::ConstantNoHole(&raw mut (*T).base_JSGraph, 1.0));
        rt::check!(_cmp, V8_Fatal, c"one == T.ConstantNoHole(1)");
        let _cmp = CmpEQImpl_Node_ptr_Node_ptr(one, JSGraph::ConstantNoHole(&raw mut (*T).base_JSGraph, 1.0));
        rt::check!(_cmp, V8_Fatal, c"one == T.ConstantNoHole(1.0)");
        let _cmp = CmpNEImpl_Node_ptr_Node_ptr(one, JSGraph::ConstantNoHole(&raw mut (*T).base_JSGraph, 1.01));
        rt::check!(_cmp, V8_Fatal, c"one != T.ConstantNoHole(1.01)");
        let _cmp = CmpNEImpl_Node_ptr_Node_ptr(one, JSGraph::ConstantNoHole(&raw mut (*T).base_JSGraph, -1.01));
        rt::check!(_cmp, V8_Fatal, c"one != T.ConstantNoHole(-1.01)");
        let _cmp = CmpNEImpl_Node_ptr_Node_ptr(one, JSGraph::ConstantNoHole(&raw mut (*T).base_JSGraph, f64::NAN));
        rt::check!(_cmp, V8_Fatal, c"one != T.ConstantNoHole(std::numeric_limits<double>::quiet_NaN())");
        let _cmp =
            CmpNEImpl_Node_ptr_Node_ptr(one, MachineGraph::Float64Constant(&raw mut (*T).base_JSGraph.base, 1.0));
        rt::check!(_cmp, V8_Fatal, c"one != T.Float64Constant(1.0)");
        let _cmp = CmpNEImpl_Node_ptr_Node_ptr(one, MachineGraph::Int32Constant(&raw mut (*T).base_JSGraph.base, 1));
        rt::check!(_cmp, V8_Fatal, c"one != T.Int32Constant(1)");
    }
}

pub static JSConstantCacheTest_OneConstant1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSConstantCacheTest_OneConstant1_Test_test_info_() {
    *JSConstantCacheTest_OneConstant1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7298);
        string::ctor_0(t_1.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OneConstant1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    117,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver_TestWithNativeContextAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                117,
            ),
            SuiteApiResolver_TestWithNativeContextAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                117,
            ),
            unique_ptr_7298::release({
                *t_4.p() = __Cr_make_unique_e32e_712_5e32e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTest_OneConstant1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::dtor(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_OneConstant2_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_OneConstant2_Test_vtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTest_OneConstant2_Test),
    pub delete: unsafe fn(*mut JSConstantCacheTest_OneConstant2_Test),
    pub SetUp: unsafe fn(*mut JSConstantCacheTest_OneConstant2_Test),
    pub TearDown: unsafe fn(*mut JSConstantCacheTest_OneConstant2_Test),
    pub TestBody: unsafe fn(*mut JSConstantCacheTest_OneConstant2_Test),
    pub Setup: unsafe fn(*mut JSConstantCacheTest_OneConstant2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSConstantCacheTest_OneConstant2_Test_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTest_OneConstant2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTest_OneConstant2_Test_vtable {
        destroy: JSConstantCacheTest_OneConstant2_Test::dtor,
        delete: |p0| unsafe {
            JSConstantCacheTest_OneConstant2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSConstantCacheTest_OneConstant2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSConstantCacheTest_OneConstant2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::ctor(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const JSConstantCacheTest_OneConstant2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, JSConstantCacheTester);
        JSConstantCacheTester::ctor(
            T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let _T = rt::guard(T);
        let one = JSGraph::ConstantNoHole(&raw mut (*T).base_JSGraph, 1.0);
        let _cmp = CmpEQImpl_Value_Value(IrOpcode::kNumberConstant, Node::opcode(one));
        rt::check!(_cmp, V8_Fatal, c"IrOpcode::kNumberConstant == one->opcode()");
        let _cmp = CmpEQImpl_Node_ptr_TNode_Number_ref(one, JSGraph::OneConstant(&raw mut (*T).base_JSGraph));
        rt::check!(_cmp, V8_Fatal, c"one == T.OneConstant()");
        let _cmp = CmpEQImpl_Node_ptr_Node_ptr(one, JSGraph::ConstantNoHole(&raw mut (*T).base_JSGraph, 1.0));
        rt::check!(_cmp, V8_Fatal, c"one == T.ConstantNoHole(1.0)");
        let _cmp = CmpNEImpl_Node_ptr_Node_ptr(one, JSGraph::ConstantNoHole(&raw mut (*T).base_JSGraph, 1.01));
        rt::check!(_cmp, V8_Fatal, c"one != T.ConstantNoHole(1.01)");
        let _cmp = CmpNEImpl_Node_ptr_Node_ptr(one, JSGraph::ConstantNoHole(&raw mut (*T).base_JSGraph, -1.01));
        rt::check!(_cmp, V8_Fatal, c"one != T.ConstantNoHole(-1.01)");
        let _cmp = CmpNEImpl_Node_ptr_Node_ptr(one, JSGraph::ConstantNoHole(&raw mut (*T).base_JSGraph, f64::NAN));
        rt::check!(_cmp, V8_Fatal, c"one != T.ConstantNoHole(std::numeric_limits<double>::quiet_NaN())");
        let _cmp =
            CmpNEImpl_Node_ptr_Node_ptr(one, MachineGraph::Float64Constant(&raw mut (*T).base_JSGraph.base, 1.0));
        rt::check!(_cmp, V8_Fatal, c"one != T.Float64Constant(1.0)");
        let _cmp = CmpNEImpl_Node_ptr_Node_ptr(one, MachineGraph::Int32Constant(&raw mut (*T).base_JSGraph.base, 1));
        rt::check!(_cmp, V8_Fatal, c"one != T.Int32Constant(1)");
    }
}

pub static JSConstantCacheTest_OneConstant2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSConstantCacheTest_OneConstant2_Test_test_info_() {
    *JSConstantCacheTest_OneConstant2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_38d2);
        string::ctor_0(t_1.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OneConstant2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    132,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver_TestWithNativeContextAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                132,
            ),
            SuiteApiResolver_TestWithNativeContextAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                132,
            ),
            unique_ptr_38d2::release({
                *t_4.p() = make_unique_a7e4();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTest_OneConstant2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::dtor(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_Canonicalizations_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_Canonicalizations_Test_vtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTest_Canonicalizations_Test),
    pub delete: unsafe fn(*mut JSConstantCacheTest_Canonicalizations_Test),
    pub SetUp: unsafe fn(*mut JSConstantCacheTest_Canonicalizations_Test),
    pub TearDown: unsafe fn(*mut JSConstantCacheTest_Canonicalizations_Test),
    pub TestBody: unsafe fn(*mut JSConstantCacheTest_Canonicalizations_Test),
    pub Setup: unsafe fn(*mut JSConstantCacheTest_Canonicalizations_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSConstantCacheTest_Canonicalizations_Test_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTest_Canonicalizations_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTest_Canonicalizations_Test_vtable {
        destroy: JSConstantCacheTest_Canonicalizations_Test::dtor,
        delete: |p0| unsafe {
            JSConstantCacheTest_Canonicalizations_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSConstantCacheTest_Canonicalizations_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSConstantCacheTest_Canonicalizations_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::ctor(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const JSConstantCacheTest_Canonicalizations_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, JSConstantCacheTester);
        JSConstantCacheTester::ctor(
            T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let _T = rt::guard(T);
        let _cmp = CmpEQImpl_TNode_Number_ref_136b(
            JSGraph::ZeroConstant(&raw mut (*T).base_JSGraph),
            JSGraph::ZeroConstant(&raw mut (*T).base_JSGraph),
        );
        rt::check!(_cmp, V8_Fatal, c"T.ZeroConstant() == T.ZeroConstant()");
        let _cmp = CmpEQImpl_e000(
            JSGraph::UndefinedConstant(&raw mut (*T).base_JSGraph),
            JSGraph::UndefinedConstant(&raw mut (*T).base_JSGraph),
        );
        rt::check!(_cmp, V8_Fatal, c"T.UndefinedConstant() == T.UndefinedConstant()");
        let _cmp = CmpEQImpl_TNode_Hole_ref_TNode_Hole_ref(
            JSGraph::TheHoleConstant(&raw mut (*T).base_JSGraph),
            JSGraph::TheHoleConstant(&raw mut (*T).base_JSGraph),
        );
        rt::check!(_cmp, V8_Fatal, c"T.TheHoleConstant() == T.TheHoleConstant()");
        let _cmp = CmpEQImpl_TNode_True_ref_TNode_True_ref(
            JSGraph::TrueConstant(&raw mut (*T).base_JSGraph),
            JSGraph::TrueConstant(&raw mut (*T).base_JSGraph),
        );
        rt::check!(_cmp, V8_Fatal, c"T.TrueConstant() == T.TrueConstant()");
        let _cmp = CmpEQImpl_TNode_False_ref_TNode_False_ref(
            JSGraph::FalseConstant(&raw mut (*T).base_JSGraph),
            JSGraph::FalseConstant(&raw mut (*T).base_JSGraph),
        );
        rt::check!(_cmp, V8_Fatal, c"T.FalseConstant() == T.FalseConstant()");
        let _cmp = CmpEQImpl_TNode_Null_ref_TNode_Null_ref(
            JSGraph::NullConstant(&raw mut (*T).base_JSGraph),
            JSGraph::NullConstant(&raw mut (*T).base_JSGraph),
        );
        rt::check!(_cmp, V8_Fatal, c"T.NullConstant() == T.NullConstant()");
        let _cmp = CmpEQImpl_TNode_Number_ref_136b(
            JSGraph::ZeroConstant(&raw mut (*T).base_JSGraph),
            JSGraph::ZeroConstant(&raw mut (*T).base_JSGraph),
        );
        rt::check!(_cmp, V8_Fatal, c"T.ZeroConstant() == T.ZeroConstant()");
        let _cmp = CmpEQImpl_TNode_Number_ref_136b(
            JSGraph::OneConstant(&raw mut (*T).base_JSGraph),
            JSGraph::OneConstant(&raw mut (*T).base_JSGraph),
        );
        rt::check!(_cmp, V8_Fatal, c"T.OneConstant() == T.OneConstant()");
        let _cmp = CmpEQImpl_TNode_Number_ref_136b(
            JSGraph::NaNConstant(&raw mut (*T).base_JSGraph),
            JSGraph::NaNConstant(&raw mut (*T).base_JSGraph),
        );
        rt::check!(_cmp, V8_Fatal, c"T.NaNConstant() == T.NaNConstant()");
    }
}

pub static JSConstantCacheTest_Canonicalizations_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSConstantCacheTest_Canonicalizations_Test_test_info_() {
    *JSConstantCacheTest_Canonicalizations_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ac2f);
        string::ctor_0(t_1.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Canonicalizations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    147,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver_TestWithNativeContextAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                147,
            ),
            SuiteApiResolver_TestWithNativeContextAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                147,
            ),
            unique_ptr_ac2f::release({
                *t_4.p() = make_unique_c23b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTest_Canonicalizations_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::dtor(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_NoAliasing_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_NoAliasing_Test_vtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTest_NoAliasing_Test),
    pub delete: unsafe fn(*mut JSConstantCacheTest_NoAliasing_Test),
    pub SetUp: unsafe fn(*mut JSConstantCacheTest_NoAliasing_Test),
    pub TearDown: unsafe fn(*mut JSConstantCacheTest_NoAliasing_Test),
    pub TestBody: unsafe fn(*mut JSConstantCacheTest_NoAliasing_Test),
    pub Setup: unsafe fn(*mut JSConstantCacheTest_NoAliasing_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSConstantCacheTest_NoAliasing_Test_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTest_NoAliasing_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTest_NoAliasing_Test_vtable {
        destroy: JSConstantCacheTest_NoAliasing_Test::dtor,
        delete: |p0| unsafe {
            JSConstantCacheTest_NoAliasing_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSConstantCacheTest_NoAliasing_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSConstantCacheTest_NoAliasing_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::ctor(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const JSConstantCacheTest_NoAliasing_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, JSConstantCacheTester);
        JSConstantCacheTester::ctor(
            T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let _T = rt::guard(T);
        let mut nodes: [*mut Node; 10] = [
            JSGraph::UndefinedConstant(&raw mut (*T).base_JSGraph).to_Node_ptr(),
            JSGraph::TheHoleConstant(&raw mut (*T).base_JSGraph).to_Node_ptr(),
            JSGraph::TrueConstant(&raw mut (*T).base_JSGraph).to_Node_ptr(),
            JSGraph::FalseConstant(&raw mut (*T).base_JSGraph).to_Node_ptr(),
            JSGraph::NullConstant(&raw mut (*T).base_JSGraph).to_Node_ptr(),
            JSGraph::ZeroConstant(&raw mut (*T).base_JSGraph).to_Node_ptr(),
            JSGraph::OneConstant(&raw mut (*T).base_JSGraph).to_Node_ptr(),
            JSGraph::NaNConstant(&raw mut (*T).base_JSGraph).to_Node_ptr(),
            JSGraph::ConstantNoHole(&raw mut (*T).base_JSGraph, 21.0),
            JSGraph::ConstantNoHole(&raw mut (*T).base_JSGraph, 22.2),
        ];
        for i in 0..size_of::<[i8; 10]>() {
            for j in 0..size_of::<[i8; 10]>() {
                if i != j {
                    let _cmp = CmpNEImpl_Node_ptr_Node_ptr(
                        *(&raw mut nodes as *mut *mut Node).add(i),
                        *(&raw mut nodes as *mut *mut Node).add(j),
                    );
                    rt::check!(_cmp, V8_Fatal, c"nodes[i] != nodes[j]");
                }
            }
        }
    }
}

pub static JSConstantCacheTest_NoAliasing_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSConstantCacheTest_NoAliasing_Test_test_info_() {
    *JSConstantCacheTest_NoAliasing_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5caa_25caa);
        string::ctor_0(t_1.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NoAliasing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    161,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver_TestWithNativeContextAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                161,
            ),
            SuiteApiResolver_TestWithNativeContextAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                161,
            ),
            __Cr_unique_ptr_5caa_25caa::release({
                *t_4.p() = make_unique_23d8();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTest_NoAliasing_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::dtor(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_CanonicalizingNumbers_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_CanonicalizingNumbers_Test_vtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTest_CanonicalizingNumbers_Test),
    pub delete: unsafe fn(*mut JSConstantCacheTest_CanonicalizingNumbers_Test),
    pub SetUp: unsafe fn(*mut JSConstantCacheTest_CanonicalizingNumbers_Test),
    pub TearDown: unsafe fn(*mut JSConstantCacheTest_CanonicalizingNumbers_Test),
    pub TestBody: unsafe fn(*mut JSConstantCacheTest_CanonicalizingNumbers_Test),
    pub Setup:
        unsafe fn(*mut JSConstantCacheTest_CanonicalizingNumbers_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSConstantCacheTest_CanonicalizingNumbers_Test_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTest_CanonicalizingNumbers_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTest_CanonicalizingNumbers_Test_vtable {
        destroy: JSConstantCacheTest_CanonicalizingNumbers_Test::dtor,
        delete: |p0| unsafe {
            JSConstantCacheTest_CanonicalizingNumbers_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSConstantCacheTest_CanonicalizingNumbers_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSConstantCacheTest_CanonicalizingNumbers_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::ctor(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const JSConstantCacheTest_CanonicalizingNumbers_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, JSConstantCacheTester);
        JSConstantCacheTester::ctor(
            T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let _T = rt::guard(T);
        let range_1 = ValueHelper::float64_vector();
        for i in rt::values(range_1.begin(), range_1.end()) {
            let node = JSGraph::ConstantNoHole(&raw mut (*T).base_JSGraph, i);
            for _ in 0..5i32 {
                let _cmp = CmpEQImpl_Node_ptr_Node_ptr(node, JSGraph::ConstantNoHole(&raw mut (*T).base_JSGraph, i));
                rt::check!(_cmp, V8_Fatal, c"node == T.ConstantNoHole(i)");
            }
        }
    }
}

pub static JSConstantCacheTest_CanonicalizingNumbers_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSConstantCacheTest_CanonicalizingNumbers_Test_test_info_() {
    *JSConstantCacheTest_CanonicalizingNumbers_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2177);
        string::ctor_0(t_1.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CanonicalizingNumbers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    177,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver_TestWithNativeContextAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                177,
            ),
            SuiteApiResolver_TestWithNativeContextAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                177,
            ),
            unique_ptr_2177::release({
                *t_4.p() = make_unique_575a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTest_CanonicalizingNumbers_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::dtor(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_HeapNumbers_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_HeapNumbers_Test_vtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTest_HeapNumbers_Test),
    pub delete: unsafe fn(*mut JSConstantCacheTest_HeapNumbers_Test),
    pub SetUp: unsafe fn(*mut JSConstantCacheTest_HeapNumbers_Test),
    pub TearDown: unsafe fn(*mut JSConstantCacheTest_HeapNumbers_Test),
    pub TestBody: unsafe fn(*mut JSConstantCacheTest_HeapNumbers_Test),
    pub Setup: unsafe fn(*mut JSConstantCacheTest_HeapNumbers_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSConstantCacheTest_HeapNumbers_Test_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTest_HeapNumbers_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTest_HeapNumbers_Test_vtable {
        destroy: JSConstantCacheTest_HeapNumbers_Test::dtor,
        delete: |p0| unsafe {
            JSConstantCacheTest_HeapNumbers_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSConstantCacheTest_HeapNumbers_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSConstantCacheTest_HeapNumbers_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::ctor(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const JSConstantCacheTest_HeapNumbers_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, JSConstantCacheTester);
        JSConstantCacheTester::ctor(
            T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let _T = rt::guard(T);
        let range_1 = ValueHelper::float64_vector();
        for value in rt::values(range_1.begin(), range_1.end()) {
            let num = Handle_Object::new_Number(JSHeapBrokerTestBase::CanonicalHandle_Number(
                &raw mut (*T).base_JSHeapBrokerTestBase,
                FactoryBase_Factory::NewNumber_0(JSConstantCacheTester::factory(T) as *mut FactoryBase_Factory, value)
                    .op_deref(),
            ));
            let heap = JSHeapBrokerTestBase::CanonicalHandle_HeapNumber(
                &raw mut (*T).base_JSHeapBrokerTestBase,
                FactoryBase_Factory::NewHeapNumber_0(
                    JSConstantCacheTester::factory(T) as *mut FactoryBase_Factory,
                    value,
                )
                .op_deref(),
            );
            let node1 = JSGraph::ConstantNoHole(&raw mut (*T).base_JSGraph, value);
            let node2 = JSGraph::ConstantNoHole_ObjectRef(
                &raw mut (*T).base_JSGraph,
                MakeRef_Object(JSHeapBrokerTestBase::broker(&raw mut (*T).base_JSHeapBrokerTestBase), num),
                JSHeapBrokerTestBase::broker(&raw mut (*T).base_JSHeapBrokerTestBase),
            );
            let node3 = JSGraph::ConstantNoHole_ObjectRef(
                &raw mut (*T).base_JSGraph,
                MakeRef_HeapNumber(JSHeapBrokerTestBase::broker(&raw mut (*T).base_JSHeapBrokerTestBase), heap)
                    .base
                    .base,
                JSHeapBrokerTestBase::broker(&raw mut (*T).base_JSHeapBrokerTestBase),
            );
            let _cmp = CmpEQImpl_Node_ptr_Node_ptr(node1, node2);
            rt::check!(_cmp, V8_Fatal, c"node1 == node2");
            let _cmp = CmpEQImpl_Node_ptr_Node_ptr(node1, node3);
            rt::check!(_cmp, V8_Fatal, c"node1 == node3");
        }
    }
}

pub static JSConstantCacheTest_HeapNumbers_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSConstantCacheTest_HeapNumbers_Test_test_info_() {
    *JSConstantCacheTest_HeapNumbers_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_eef4);
        string::ctor_0(t_1.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HeapNumbers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    188,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver_TestWithNativeContextAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                188,
            ),
            SuiteApiResolver_TestWithNativeContextAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                188,
            ),
            unique_ptr_eef4::release({
                *t_4.p() = make_unique_f76c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTest_HeapNumbers_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::dtor(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_OddballHandle_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_OddballHandle_Test_vtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTest_OddballHandle_Test),
    pub delete: unsafe fn(*mut JSConstantCacheTest_OddballHandle_Test),
    pub SetUp: unsafe fn(*mut JSConstantCacheTest_OddballHandle_Test),
    pub TearDown: unsafe fn(*mut JSConstantCacheTest_OddballHandle_Test),
    pub TestBody: unsafe fn(*mut JSConstantCacheTest_OddballHandle_Test),
    pub Setup: unsafe fn(*mut JSConstantCacheTest_OddballHandle_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSConstantCacheTest_OddballHandle_Test_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTest_OddballHandle_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTest_OddballHandle_Test_vtable {
        destroy: JSConstantCacheTest_OddballHandle_Test::dtor,
        delete: |p0| unsafe {
            JSConstantCacheTest_OddballHandle_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSConstantCacheTest_OddballHandle_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSConstantCacheTest_OddballHandle_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::ctor(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const JSConstantCacheTest_OddballHandle_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, JSConstantCacheTester);
        JSConstantCacheTester::ctor(
            T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let _T = rt::guard(T);
        let _cmp = CmpEQImpl_TNode_Undefined_ref_Node_ptr(
            JSGraph::UndefinedConstant(&raw mut (*T).base_JSGraph),
            JSGraph::ConstantNoHole_ObjectRef(
                &raw mut (*T).base_JSGraph,
                JSHeapBroker::undefined_value(JSHeapBrokerTestBase::broker(&raw mut (*T).base_JSHeapBrokerTestBase))
                    .base,
                JSHeapBrokerTestBase::broker(&raw mut (*T).base_JSHeapBrokerTestBase),
            ),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"T.UndefinedConstant() == T.ConstantNoHole(T.broker()->undefined_value(), T.broker())"
        );
        let _cmp = CmpEQImpl_TNode_True_ref_Node_ptr(
            JSGraph::TrueConstant(&raw mut (*T).base_JSGraph),
            JSGraph::ConstantNoHole_ObjectRef(
                &raw mut (*T).base_JSGraph,
                JSHeapBroker::true_value(JSHeapBrokerTestBase::broker(&raw mut (*T).base_JSHeapBrokerTestBase)).base,
                JSHeapBrokerTestBase::broker(&raw mut (*T).base_JSHeapBrokerTestBase),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"T.TrueConstant() == T.ConstantNoHole(T.broker()->true_value(), T.broker())");
        let _cmp = CmpEQImpl_TNode_False_ref_Node_ptr(
            JSGraph::FalseConstant(&raw mut (*T).base_JSGraph),
            JSGraph::ConstantNoHole_ObjectRef(
                &raw mut (*T).base_JSGraph,
                JSHeapBroker::false_value(JSHeapBrokerTestBase::broker(&raw mut (*T).base_JSHeapBrokerTestBase)).base,
                JSHeapBrokerTestBase::broker(&raw mut (*T).base_JSHeapBrokerTestBase),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"T.FalseConstant() == T.ConstantNoHole(T.broker()->false_value(), T.broker())");
        let _cmp = CmpEQImpl_TNode_Null_ref_Node_ptr(
            JSGraph::NullConstant(&raw mut (*T).base_JSGraph),
            JSGraph::ConstantNoHole_ObjectRef(
                &raw mut (*T).base_JSGraph,
                JSHeapBroker::null_value(JSHeapBrokerTestBase::broker(&raw mut (*T).base_JSHeapBrokerTestBase)).base,
                JSHeapBrokerTestBase::broker(&raw mut (*T).base_JSHeapBrokerTestBase),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"T.NullConstant() == T.ConstantNoHole(T.broker()->null_value(), T.broker())");
        let _cmp = CmpEQImpl_TNode_Number_ref_Node_ptr(
            JSGraph::NaNConstant(&raw mut (*T).base_JSGraph),
            JSGraph::ConstantNoHole_ObjectRef(
                &raw mut (*T).base_JSGraph,
                JSHeapBroker::nan_value(JSHeapBrokerTestBase::broker(&raw mut (*T).base_JSHeapBrokerTestBase))
                    .base
                    .base,
                JSHeapBrokerTestBase::broker(&raw mut (*T).base_JSHeapBrokerTestBase),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"T.NaNConstant() == T.ConstantNoHole(T.broker()->nan_value(), T.broker())");
    }
}

pub static JSConstantCacheTest_OddballHandle_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSConstantCacheTest_OddballHandle_Test_test_info_() {
    *JSConstantCacheTest_OddballHandle_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_59c1);
        string::ctor_0(t_1.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OddballHandle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    203,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver_TestWithNativeContextAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                203,
            ),
            SuiteApiResolver_TestWithNativeContextAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                203,
            ),
            unique_ptr_59c1::release({
                *t_4.p() = make_unique_5587();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTest_OddballHandle_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::dtor(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_OddballValues_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_OddballValues_Test_vtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTest_OddballValues_Test),
    pub delete: unsafe fn(*mut JSConstantCacheTest_OddballValues_Test),
    pub SetUp: unsafe fn(*mut JSConstantCacheTest_OddballValues_Test),
    pub TearDown: unsafe fn(*mut JSConstantCacheTest_OddballValues_Test),
    pub TestBody: unsafe fn(*mut JSConstantCacheTest_OddballValues_Test),
    pub Setup: unsafe fn(*mut JSConstantCacheTest_OddballValues_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSConstantCacheTest_OddballValues_Test_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTest_OddballValues_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTest_OddballValues_Test_vtable {
        destroy: JSConstantCacheTest_OddballValues_Test::dtor,
        delete: |p0| unsafe {
            JSConstantCacheTest_OddballValues_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSConstantCacheTest_OddballValues_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSConstantCacheTest_OddballValues_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::ctor(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const JSConstantCacheTest_OddballValues_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, JSConstantCacheTester);
        JSConstantCacheTester::ctor(
            T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let _T = rt::guard(T);
        let _cmp = CmpEQImpl_20e3(
            FactoryBase_Factory::undefined_value(JSConstantCacheTester::factory(T) as *mut FactoryBase_Factory)
                .op_deref(),
            JSConstantCacheTester::handle(T, JSGraph::UndefinedConstant(&raw mut (*T).base_JSGraph).to_Node_ptr())
                .op_deref(),
        );
        rt::check!(_cmp, V8_Fatal, c"*T.factory()->undefined_value() == *T.handle(T.UndefinedConstant())");
        let _cmp = CmpEQImpl_440f(
            FactoryBase_Factory::the_hole_value(JSConstantCacheTester::factory(T) as *mut FactoryBase_Factory)
                .op_deref(),
            JSConstantCacheTester::handle(T, JSGraph::TheHoleConstant(&raw mut (*T).base_JSGraph).to_Node_ptr())
                .op_deref(),
        );
        rt::check!(_cmp, V8_Fatal, c"*T.factory()->the_hole_value() == *T.handle(T.TheHoleConstant())");
        let _cmp = CmpEQImpl_Tagged_True_ref_0769(
            FactoryBase_Factory::true_value(JSConstantCacheTester::factory(T) as *mut FactoryBase_Factory).op_deref(),
            JSConstantCacheTester::handle(T, JSGraph::TrueConstant(&raw mut (*T).base_JSGraph).to_Node_ptr())
                .op_deref(),
        );
        rt::check!(_cmp, V8_Fatal, c"*T.factory()->true_value() == *T.handle(T.TrueConstant())");
        let _cmp = CmpEQImpl_Tagged_False_ref_31fb(
            FactoryBase_Factory::false_value(JSConstantCacheTester::factory(T) as *mut FactoryBase_Factory).op_deref(),
            JSConstantCacheTester::handle(T, JSGraph::FalseConstant(&raw mut (*T).base_JSGraph).to_Node_ptr())
                .op_deref(),
        );
        rt::check!(_cmp, V8_Fatal, c"*T.factory()->false_value() == *T.handle(T.FalseConstant())");
        let _cmp = CmpEQImpl_Tagged_Null_ref_5768(
            FactoryBase_Factory::null_value(JSConstantCacheTester::factory(T) as *mut FactoryBase_Factory).op_deref(),
            JSConstantCacheTester::handle(T, JSGraph::NullConstant(&raw mut (*T).base_JSGraph).to_Node_ptr())
                .op_deref(),
        );
        rt::check!(_cmp, V8_Fatal, c"*T.factory()->null_value() == *T.handle(T.NullConstant())");
    }
}

pub static JSConstantCacheTest_OddballValues_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSConstantCacheTest_OddballValues_Test_test_info_() {
    *JSConstantCacheTest_OddballValues_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0879);
        string::ctor_0(t_1.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OddballValues".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    218,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver_TestWithNativeContextAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                218,
            ),
            SuiteApiResolver_TestWithNativeContextAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                218,
            ),
            unique_ptr_0879::release({
                *t_4.p() = __Cr_make_unique_f081_712_5f081();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTest_OddballValues_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::dtor(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_ExternalReferences_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_ExternalReferences_Test_vtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTest_ExternalReferences_Test),
    pub delete: unsafe fn(*mut JSConstantCacheTest_ExternalReferences_Test),
    pub SetUp: unsafe fn(*mut JSConstantCacheTest_ExternalReferences_Test),
    pub TearDown: unsafe fn(*mut JSConstantCacheTest_ExternalReferences_Test),
    pub TestBody: unsafe fn(*mut JSConstantCacheTest_ExternalReferences_Test),
    pub Setup: unsafe fn(*mut JSConstantCacheTest_ExternalReferences_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSConstantCacheTest_ExternalReferences_Test_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTest_ExternalReferences_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTest_ExternalReferences_Test_vtable {
        destroy: JSConstantCacheTest_ExternalReferences_Test::dtor,
        delete: |p0| unsafe {
            JSConstantCacheTest_ExternalReferences_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSConstantCacheTest_ExternalReferences_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSConstantCacheTest_ExternalReferences_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::ctor(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const JSConstantCacheTest_ExternalReferences_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {}
}

pub static JSConstantCacheTest_ExternalReferences_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSConstantCacheTest_ExternalReferences_Test_test_info_() {
    *JSConstantCacheTest_ExternalReferences_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bf6a);
        string::ctor_0(t_1.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ExternalReferences".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    228,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver_TestWithNativeContextAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                228,
            ),
            SuiteApiResolver_TestWithNativeContextAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                228,
            ),
            unique_ptr_bf6a::release({
                *t_4.p() = make_unique_adf8();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTest_ExternalReferences_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::dtor(this as *mut TestWithNativeContextAndZone);
    }
}

pub unsafe fn Contains(nodes: *mut internal_ZoneVector_Node_ptr_45226, n: *mut Node) -> bool {
    for i in 0..internal_ZoneVector_Node_ptr_45226::size(nodes) {
        if *internal_ZoneVector_Node_ptr_45226::at(nodes, i) == n {
            return true;
        }
    }
    false
}

pub unsafe fn CheckGetCachedNodesContains(T: *mut JSConstantCacheTester, n: *mut Node) {
    let mut nodes =
        internal_ZoneVector_Node_ptr_45226::new(JSCacheTesterHelper::main_zone(T as *mut JSCacheTesterHelper));
    JSGraph::GetCachedNodes(&raw mut (*T).base_JSGraph, &raw mut nodes);
    rt::check!(Contains(&raw mut nodes, n), V8_Fatal, c"Contains(&nodes, n)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_JSGraph_GetCachedNodes1_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_JSGraph_GetCachedNodes1_Test_vtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTest_JSGraph_GetCachedNodes1_Test),
    pub delete: unsafe fn(*mut JSConstantCacheTest_JSGraph_GetCachedNodes1_Test),
    pub SetUp: unsafe fn(*mut JSConstantCacheTest_JSGraph_GetCachedNodes1_Test),
    pub TearDown: unsafe fn(*mut JSConstantCacheTest_JSGraph_GetCachedNodes1_Test),
    pub TestBody: unsafe fn(*mut JSConstantCacheTest_JSGraph_GetCachedNodes1_Test),
    pub Setup:
        unsafe fn(*mut JSConstantCacheTest_JSGraph_GetCachedNodes1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSConstantCacheTest_JSGraph_GetCachedNodes1_Test_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTest_JSGraph_GetCachedNodes1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTest_JSGraph_GetCachedNodes1_Test_vtable {
        destroy: JSConstantCacheTest_JSGraph_GetCachedNodes1_Test::dtor,
        delete: |p0| unsafe {
            JSConstantCacheTest_JSGraph_GetCachedNodes1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSConstantCacheTest_JSGraph_GetCachedNodes1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSConstantCacheTest_JSGraph_GetCachedNodes1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::ctor(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const JSConstantCacheTest_JSGraph_GetCachedNodes1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, JSConstantCacheTester);
        JSConstantCacheTester::ctor(
            T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let _T = rt::guard(T);
        CheckGetCachedNodesContains(T, JSGraph::TrueConstant(&raw mut (*T).base_JSGraph).to_Node_ptr());
        CheckGetCachedNodesContains(T, JSGraph::UndefinedConstant(&raw mut (*T).base_JSGraph).to_Node_ptr());
        CheckGetCachedNodesContains(T, JSGraph::TheHoleConstant(&raw mut (*T).base_JSGraph).to_Node_ptr());
        CheckGetCachedNodesContains(T, JSGraph::TrueConstant(&raw mut (*T).base_JSGraph).to_Node_ptr());
        CheckGetCachedNodesContains(T, JSGraph::FalseConstant(&raw mut (*T).base_JSGraph).to_Node_ptr());
        CheckGetCachedNodesContains(T, JSGraph::NullConstant(&raw mut (*T).base_JSGraph).to_Node_ptr());
        CheckGetCachedNodesContains(T, JSGraph::ZeroConstant(&raw mut (*T).base_JSGraph).to_Node_ptr());
        CheckGetCachedNodesContains(T, JSGraph::OneConstant(&raw mut (*T).base_JSGraph).to_Node_ptr());
        CheckGetCachedNodesContains(T, JSGraph::NaNConstant(&raw mut (*T).base_JSGraph).to_Node_ptr());
    }
}

pub static JSConstantCacheTest_JSGraph_GetCachedNodes1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JSConstantCacheTest_JSGraph_GetCachedNodes1_Test_test_info_() {
    *JSConstantCacheTest_JSGraph_GetCachedNodes1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e68c);
        string::ctor_0(t_1.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSGraph_GetCachedNodes1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    245,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver_TestWithNativeContextAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                245,
            ),
            SuiteApiResolver_TestWithNativeContextAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                245,
            ),
            unique_ptr_e68c::release({
                *t_4.p() = make_unique_ca8d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTest_JSGraph_GetCachedNodes1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::dtor(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_JSGraph_GetCachedNodes_int32_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_JSGraph_GetCachedNodes_int32_Test_vtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTest_JSGraph_GetCachedNodes_int32_Test),
    pub delete: unsafe fn(*mut JSConstantCacheTest_JSGraph_GetCachedNodes_int32_Test),
    pub SetUp: unsafe fn(*mut JSConstantCacheTest_JSGraph_GetCachedNodes_int32_Test),
    pub TearDown: unsafe fn(*mut JSConstantCacheTest_JSGraph_GetCachedNodes_int32_Test),
    pub TestBody: unsafe fn(*mut JSConstantCacheTest_JSGraph_GetCachedNodes_int32_Test),
    pub Setup: unsafe fn(
        *mut JSConstantCacheTest_JSGraph_GetCachedNodes_int32_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSConstantCacheTest_JSGraph_GetCachedNodes_int32_Test_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTest_JSGraph_GetCachedNodes_int32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTest_JSGraph_GetCachedNodes_int32_Test_vtable {
        destroy: JSConstantCacheTest_JSGraph_GetCachedNodes_int32_Test::dtor,
        delete: |p0| unsafe {
            JSConstantCacheTest_JSGraph_GetCachedNodes_int32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSConstantCacheTest_JSGraph_GetCachedNodes_int32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSConstantCacheTest_JSGraph_GetCachedNodes_int32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::ctor(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const JSConstantCacheTest_JSGraph_GetCachedNodes_int32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, JSConstantCacheTester);
        JSConstantCacheTester::ctor(
            T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let _T = rt::guard(T);
        let mut constants: [i32; 41] = [
            0, 1, 1, 1, 1, 2, 3, 4, 11, 12, 13, 14, 55, -55, -44, -33, -22, -11, 16, 16, 17, 17, 18, 18, 19, 19, 20,
            20, 21, 21, 22, 23, 24, 25, 15, 30, 31, 45, 46, 47, 48,
        ];
        let mut i: usize = 0;
        while i < size_of::<[i8; 41]>() {
            let count_before = TFGraph::NodeCount(MachineGraph::graph(&raw const (*T).base_JSGraph.base));
            let mut nodes_before =
                internal_ZoneVector_Node_ptr_45226::new(JSCacheTesterHelper::main_zone(T as *mut JSCacheTesterHelper));
            JSGraph::GetCachedNodes(&raw mut (*T).base_JSGraph, &raw mut nodes_before);
            let n =
                MachineGraph::Int32Constant(&raw mut (*T).base_JSGraph.base, *(&raw mut constants as *mut i32).add(i));
            if (Node::id(n) as usize) < count_before {
                rt::check!(Contains(&raw mut nodes_before, n), V8_Fatal, c"Contains(&nodes_before, n)");
            }
            // Old or new, it should be in the cached set afterwards.
            CheckGetCachedNodesContains(T, n);
            i = i.wrapping_add(1);
        }
    }
}

pub static JSConstantCacheTest_JSGraph_GetCachedNodes_int32_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSConstantCacheTest_JSGraph_GetCachedNodes_int32_Test_test_info_() {
    *JSConstantCacheTest_JSGraph_GetCachedNodes_int32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_078d);
        string::ctor_0(t_1.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSGraph_GetCachedNodes_int32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    258,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver_TestWithNativeContextAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                258,
            ),
            SuiteApiResolver_TestWithNativeContextAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                258,
            ),
            unique_ptr_078d::release({
                *t_4.p() = make_unique_a85f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTest_JSGraph_GetCachedNodes_int32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::dtor(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_JSGraph_GetCachedNodes_float64_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_JSGraph_GetCachedNodes_float64_Test_vtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTest_JSGraph_GetCachedNodes_float64_Test),
    pub delete: unsafe fn(*mut JSConstantCacheTest_JSGraph_GetCachedNodes_float64_Test),
    pub SetUp: unsafe fn(*mut JSConstantCacheTest_JSGraph_GetCachedNodes_float64_Test),
    pub TearDown: unsafe fn(*mut JSConstantCacheTest_JSGraph_GetCachedNodes_float64_Test),
    pub TestBody: unsafe fn(*mut JSConstantCacheTest_JSGraph_GetCachedNodes_float64_Test),
    pub Setup: unsafe fn(
        *mut JSConstantCacheTest_JSGraph_GetCachedNodes_float64_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSConstantCacheTest_JSGraph_GetCachedNodes_float64_Test_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTest_JSGraph_GetCachedNodes_float64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTest_JSGraph_GetCachedNodes_float64_Test_vtable {
        destroy: JSConstantCacheTest_JSGraph_GetCachedNodes_float64_Test::dtor,
        delete: |p0| unsafe {
            JSConstantCacheTest_JSGraph_GetCachedNodes_float64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSConstantCacheTest_JSGraph_GetCachedNodes_float64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSConstantCacheTest_JSGraph_GetCachedNodes_float64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::ctor(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const JSConstantCacheTest_JSGraph_GetCachedNodes_float64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, JSConstantCacheTester);
        JSConstantCacheTester::ctor(
            T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let _T = rt::guard(T);
        let mut constants: [f64; 22] = [
            0.0, 11.1, 12.2, 13.0, 14.0, 55.5, -55.5, -44.4, -33.0, -22.0, -11.0, 0.0, 11.1, 11.1, 12.3, 12.3, 11.0,
            11.0, -33.3, -33.3, -22.0, -11.0,
        ];
        let mut i: usize = 0;
        while i < size_of::<[i8; 22]>() {
            let count_before = TFGraph::NodeCount(MachineGraph::graph(&raw const (*T).base_JSGraph.base));
            let mut nodes_before =
                internal_ZoneVector_Node_ptr_45226::new(JSCacheTesterHelper::main_zone(T as *mut JSCacheTesterHelper));
            JSGraph::GetCachedNodes(&raw mut (*T).base_JSGraph, &raw mut nodes_before);
            let n = MachineGraph::Float64Constant(
                &raw mut (*T).base_JSGraph.base,
                *(&raw mut constants as *mut f64).add(i),
            );
            if (Node::id(n) as usize) < count_before {
                rt::check!(Contains(&raw mut nodes_before, n), V8_Fatal, c"Contains(&nodes_before, n)");
            }
            // Old or new, it should be in the cached set afterwards.
            CheckGetCachedNodesContains(T, n);
            i = i.wrapping_add(1);
        }
    }
}

pub static JSConstantCacheTest_JSGraph_GetCachedNodes_float64_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSConstantCacheTest_JSGraph_GetCachedNodes_float64_Test_test_info_() {
    *JSConstantCacheTest_JSGraph_GetCachedNodes_float64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_772e);
        string::ctor_0(t_1.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSGraph_GetCachedNodes_float64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    280,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver_TestWithNativeContextAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                280,
            ),
            SuiteApiResolver_TestWithNativeContextAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                280,
            ),
            unique_ptr_772e::release({
                *t_4.p() = make_unique_3c4e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTest_JSGraph_GetCachedNodes_float64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::dtor(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_JSGraph_GetCachedNodes_int64_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_JSGraph_GetCachedNodes_int64_Test_vtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTest_JSGraph_GetCachedNodes_int64_Test),
    pub delete: unsafe fn(*mut JSConstantCacheTest_JSGraph_GetCachedNodes_int64_Test),
    pub SetUp: unsafe fn(*mut JSConstantCacheTest_JSGraph_GetCachedNodes_int64_Test),
    pub TearDown: unsafe fn(*mut JSConstantCacheTest_JSGraph_GetCachedNodes_int64_Test),
    pub TestBody: unsafe fn(*mut JSConstantCacheTest_JSGraph_GetCachedNodes_int64_Test),
    pub Setup: unsafe fn(
        *mut JSConstantCacheTest_JSGraph_GetCachedNodes_int64_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSConstantCacheTest_JSGraph_GetCachedNodes_int64_Test_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTest_JSGraph_GetCachedNodes_int64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTest_JSGraph_GetCachedNodes_int64_Test_vtable {
        destroy: JSConstantCacheTest_JSGraph_GetCachedNodes_int64_Test::dtor,
        delete: |p0| unsafe {
            JSConstantCacheTest_JSGraph_GetCachedNodes_int64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSConstantCacheTest_JSGraph_GetCachedNodes_int64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSConstantCacheTest_JSGraph_GetCachedNodes_int64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::ctor(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const JSConstantCacheTest_JSGraph_GetCachedNodes_int64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, JSConstantCacheTester);
        JSConstantCacheTester::ctor(
            T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let _T = rt::guard(T);
        let mut constants: [i32; 27] = [
            0, 11, 12, 13, 14, 55, -55, -44, -33, -22, -11, 16, 16, 17, 17, 18, 18, 19, 19, 20, 20, 21, 21, 22, 23, 24,
            25,
        ];
        let mut i: usize = 0;
        while i < size_of::<[i8; 27]>() {
            let count_before = TFGraph::NodeCount(MachineGraph::graph(&raw const (*T).base_JSGraph.base));
            let mut nodes_before =
                internal_ZoneVector_Node_ptr_45226::new(JSCacheTesterHelper::main_zone(T as *mut JSCacheTesterHelper));
            JSGraph::GetCachedNodes(&raw mut (*T).base_JSGraph, &raw mut nodes_before);
            let n = MachineGraph::Int64Constant(
                &raw mut (*T).base_JSGraph.base,
                *(&raw mut constants as *mut i32).add(i) as isize,
            );
            if (Node::id(n) as usize) < count_before {
                rt::check!(Contains(&raw mut nodes_before, n), V8_Fatal, c"Contains(&nodes_before, n)");
            }
            // Old or new, it should be in the cached set afterwards.
            CheckGetCachedNodesContains(T, n);
            i = i.wrapping_add(1);
        }
    }
}

pub static JSConstantCacheTest_JSGraph_GetCachedNodes_int64_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSConstantCacheTest_JSGraph_GetCachedNodes_int64_Test_test_info_() {
    *JSConstantCacheTest_JSGraph_GetCachedNodes_int64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8a68);
        string::ctor_0(t_1.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSGraph_GetCachedNodes_int64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    301,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver_TestWithNativeContextAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                301,
            ),
            SuiteApiResolver_TestWithNativeContextAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                301,
            ),
            unique_ptr_8a68::release({
                *t_4.p() = make_unique_0681();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTest_JSGraph_GetCachedNodes_int64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::dtor(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_JSGraph_GetCachedNodes_number_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_JSGraph_GetCachedNodes_number_Test_vtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTest_JSGraph_GetCachedNodes_number_Test),
    pub delete: unsafe fn(*mut JSConstantCacheTest_JSGraph_GetCachedNodes_number_Test),
    pub SetUp: unsafe fn(*mut JSConstantCacheTest_JSGraph_GetCachedNodes_number_Test),
    pub TearDown: unsafe fn(*mut JSConstantCacheTest_JSGraph_GetCachedNodes_number_Test),
    pub TestBody: unsafe fn(*mut JSConstantCacheTest_JSGraph_GetCachedNodes_number_Test),
    pub Setup: unsafe fn(
        *mut JSConstantCacheTest_JSGraph_GetCachedNodes_number_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSConstantCacheTest_JSGraph_GetCachedNodes_number_Test_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTest_JSGraph_GetCachedNodes_number_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTest_JSGraph_GetCachedNodes_number_Test_vtable {
        destroy: JSConstantCacheTest_JSGraph_GetCachedNodes_number_Test::dtor,
        delete: |p0| unsafe {
            JSConstantCacheTest_JSGraph_GetCachedNodes_number_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSConstantCacheTest_JSGraph_GetCachedNodes_number_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSConstantCacheTest_JSGraph_GetCachedNodes_number_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::ctor(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const JSConstantCacheTest_JSGraph_GetCachedNodes_number_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, JSConstantCacheTester);
        JSConstantCacheTester::ctor(
            T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let _T = rt::guard(T);
        let mut constants: [f64; 22] = [
            0.0, 11.1, 12.2, 13.0, 14.0, 55.5, -55.5, -44.4, -33.0, -22.0, -11.0, 0.0, 11.1, 11.1, 12.3, 12.3, 11.0,
            11.0, -33.3, -33.3, -22.0, -11.0,
        ];
        let mut i: usize = 0;
        while i < size_of::<[i8; 22]>() {
            let count_before = TFGraph::NodeCount(MachineGraph::graph(&raw const (*T).base_JSGraph.base));
            let mut nodes_before =
                internal_ZoneVector_Node_ptr_45226::new(JSCacheTesterHelper::main_zone(T as *mut JSCacheTesterHelper));
            JSGraph::GetCachedNodes(&raw mut (*T).base_JSGraph, &raw mut nodes_before);
            let n = JSGraph::ConstantNoHole(&raw mut (*T).base_JSGraph, *(&raw mut constants as *mut f64).add(i));
            if (Node::id(n) as usize) < count_before {
                rt::check!(Contains(&raw mut nodes_before, n), V8_Fatal, c"Contains(&nodes_before, n)");
            }
            // Old or new, it should be in the cached set afterwards.
            CheckGetCachedNodesContains(T, n);
            i = i.wrapping_add(1);
        }
    }
}

pub static JSConstantCacheTest_JSGraph_GetCachedNodes_number_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSConstantCacheTest_JSGraph_GetCachedNodes_number_Test_test_info_() {
    *JSConstantCacheTest_JSGraph_GetCachedNodes_number_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1796);
        string::ctor_0(t_1.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSGraph_GetCachedNodes_number".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    322,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver_TestWithNativeContextAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                322,
            ),
            SuiteApiResolver_TestWithNativeContextAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                322,
            ),
            unique_ptr_1796::release({
                *t_4.p() = make_unique_f9a3();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTest_JSGraph_GetCachedNodes_number_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::dtor(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_JSGraph_GetCachedNodes_external_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_JSGraph_GetCachedNodes_external_Test_vtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTest_JSGraph_GetCachedNodes_external_Test),
    pub delete: unsafe fn(*mut JSConstantCacheTest_JSGraph_GetCachedNodes_external_Test),
    pub SetUp: unsafe fn(*mut JSConstantCacheTest_JSGraph_GetCachedNodes_external_Test),
    pub TearDown: unsafe fn(*mut JSConstantCacheTest_JSGraph_GetCachedNodes_external_Test),
    pub TestBody: unsafe fn(*mut JSConstantCacheTest_JSGraph_GetCachedNodes_external_Test),
    pub Setup: unsafe fn(
        *mut JSConstantCacheTest_JSGraph_GetCachedNodes_external_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSConstantCacheTest_JSGraph_GetCachedNodes_external_Test_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTest_JSGraph_GetCachedNodes_external_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTest_JSGraph_GetCachedNodes_external_Test_vtable {
        destroy: JSConstantCacheTest_JSGraph_GetCachedNodes_external_Test::dtor,
        delete: |p0| unsafe {
            JSConstantCacheTest_JSGraph_GetCachedNodes_external_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSConstantCacheTest_JSGraph_GetCachedNodes_external_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSConstantCacheTest_JSGraph_GetCachedNodes_external_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::ctor(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const JSConstantCacheTest_JSGraph_GetCachedNodes_external_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, JSConstantCacheTester);
        JSConstantCacheTester::ctor(
            T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let _T = rt::guard(T);
        let mut constants: [ExternalReference; 8] = [
            ExternalReference::address_of_min_int(),
            ExternalReference::address_of_min_int(),
            ExternalReference::address_of_min_int(),
            ExternalReference::address_of_one_half(),
            ExternalReference::address_of_one_half(),
            ExternalReference::address_of_min_int(),
            ExternalReference::address_of_the_hole_nan(),
            ExternalReference::address_of_one_half(),
        ];
        let mut i: usize = 0;
        while i < size_of::<[i8; 8]>() {
            let count_before = TFGraph::NodeCount(MachineGraph::graph(&raw const (*T).base_JSGraph.base));
            let mut nodes_before =
                internal_ZoneVector_Node_ptr_45226::new(JSCacheTesterHelper::main_zone(T as *mut JSCacheTesterHelper));
            JSGraph::GetCachedNodes(&raw mut (*T).base_JSGraph, &raw mut nodes_before);
            let n = MachineGraph::ExternalConstant_ExternalReference(
                &raw mut (*T).base_JSGraph.base,
                *(&raw mut constants as *mut ExternalReference).add(i),
            );
            if (Node::id(n) as usize) < count_before {
                rt::check!(Contains(&raw mut nodes_before, n), V8_Fatal, c"Contains(&nodes_before, n)");
            }
            // Old or new, it should be in the cached set afterwards.
            CheckGetCachedNodesContains(T, n);
            i = i.wrapping_add(1);
        }
    }
}

pub static JSConstantCacheTest_JSGraph_GetCachedNodes_external_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSConstantCacheTest_JSGraph_GetCachedNodes_external_Test_test_info_() {
    *JSConstantCacheTest_JSGraph_GetCachedNodes_external_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d54a);
        string::ctor_0(t_1.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSGraph_GetCachedNodes_external".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    343,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver_TestWithNativeContextAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                343,
            ),
            SuiteApiResolver_TestWithNativeContextAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                343,
            ),
            unique_ptr_d54a::release({
                *t_4.p() = make_unique_90c9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTest_JSGraph_GetCachedNodes_external_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::dtor(this as *mut TestWithNativeContextAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_JSGraph_GetCachedNodes_together_Test {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTest_JSGraph_GetCachedNodes_together_Test_vtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTest_JSGraph_GetCachedNodes_together_Test),
    pub delete: unsafe fn(*mut JSConstantCacheTest_JSGraph_GetCachedNodes_together_Test),
    pub SetUp: unsafe fn(*mut JSConstantCacheTest_JSGraph_GetCachedNodes_together_Test),
    pub TearDown: unsafe fn(*mut JSConstantCacheTest_JSGraph_GetCachedNodes_together_Test),
    pub TestBody: unsafe fn(*mut JSConstantCacheTest_JSGraph_GetCachedNodes_together_Test),
    pub Setup: unsafe fn(
        *mut JSConstantCacheTest_JSGraph_GetCachedNodes_together_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JSConstantCacheTest_JSGraph_GetCachedNodes_together_Test_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTest_JSGraph_GetCachedNodes_together_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTest_JSGraph_GetCachedNodes_together_Test_vtable {
        destroy: JSConstantCacheTest_JSGraph_GetCachedNodes_together_Test::dtor,
        delete: |p0| unsafe {
            JSConstantCacheTest_JSGraph_GetCachedNodes_together_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JSConstantCacheTest_JSGraph_GetCachedNodes_together_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JSConstantCacheTest_JSGraph_GetCachedNodes_together_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::ctor(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const JSConstantCacheTest_JSGraph_GetCachedNodes_together_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(T, JSConstantCacheTester);
        JSConstantCacheTester::ctor(
            T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let _T = rt::guard(T);
        let mut constants: [*mut Node; 18] = [
            JSGraph::TrueConstant(&raw mut (*T).base_JSGraph).to_Node_ptr(),
            JSGraph::UndefinedConstant(&raw mut (*T).base_JSGraph).to_Node_ptr(),
            JSGraph::TheHoleConstant(&raw mut (*T).base_JSGraph).to_Node_ptr(),
            JSGraph::TrueConstant(&raw mut (*T).base_JSGraph).to_Node_ptr(),
            JSGraph::FalseConstant(&raw mut (*T).base_JSGraph).to_Node_ptr(),
            JSGraph::NullConstant(&raw mut (*T).base_JSGraph).to_Node_ptr(),
            JSGraph::ZeroConstant(&raw mut (*T).base_JSGraph).to_Node_ptr(),
            JSGraph::OneConstant(&raw mut (*T).base_JSGraph).to_Node_ptr(),
            JSGraph::NaNConstant(&raw mut (*T).base_JSGraph).to_Node_ptr(),
            MachineGraph::Int32Constant(&raw mut (*T).base_JSGraph.base, 0),
            MachineGraph::Int32Constant(&raw mut (*T).base_JSGraph.base, 1),
            MachineGraph::Int64Constant(&raw mut (*T).base_JSGraph.base, -2),
            MachineGraph::Int64Constant(&raw mut (*T).base_JSGraph.base, -4),
            MachineGraph::Float64Constant(&raw mut (*T).base_JSGraph.base, 0.9),
            MachineGraph::Float64Constant(&raw mut (*T).base_JSGraph.base, f64::INFINITY),
            JSGraph::ConstantNoHole(&raw mut (*T).base_JSGraph, 0.99),
            JSGraph::ConstantNoHole(&raw mut (*T).base_JSGraph, 1.11),
            MachineGraph::ExternalConstant_ExternalReference(
                &raw mut (*T).base_JSGraph.base,
                ExternalReference::address_of_one_half(),
            ),
        ];
        let mut nodes =
            internal_ZoneVector_Node_ptr_45226::new(JSCacheTesterHelper::main_zone(T as *mut JSCacheTesterHelper));
        JSGraph::GetCachedNodes(&raw mut (*T).base_JSGraph, &raw mut nodes);
        for i in 0..size_of::<[i8; 18]>() {
            rt::check!(
                Contains(&raw mut nodes, *(&raw mut constants as *mut *mut Node).add(i)),
                V8_Fatal,
                c"Contains(&nodes, constants[i])"
            );
        }
    }
}

pub static JSConstantCacheTest_JSGraph_GetCachedNodes_together_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_JSConstantCacheTest_JSGraph_GetCachedNodes_together_Test_test_info_() {
    *JSConstantCacheTest_JSGraph_GetCachedNodes_together_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_98f1_098f1);
        string::ctor_0(t_1.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSGraph_GetCachedNodes_together".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    369,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContextAndZone(),
            SuiteApiResolver_TestWithNativeContextAndZone::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                369,
            ),
            SuiteApiResolver_TestWithNativeContextAndZone::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                369,
            ),
            __Cr_unique_ptr_98f1_098f1::release({
                *t_4.p() = make_unique_8e2a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTest_JSGraph_GetCachedNodes_together_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::dtor(this as *mut TestWithNativeContextAndZone);
    }
}
