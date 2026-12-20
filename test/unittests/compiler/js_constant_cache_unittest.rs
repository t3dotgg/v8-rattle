// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/js-constant-cache-unittest.cc

use crate::lib::memory::{
    UniquePtrJSConstantCacheTestCanonicalizationsTest, UniquePtrJSConstantCacheTestCanonicalizingNumbersTest,
    UniquePtrJSConstantCacheTestExternalReferencesTest, UniquePtrJSConstantCacheTestHeapNumbersTest,
    UniquePtrJSConstantCacheTestJSGraphGetCachedNodes1Test,
    UniquePtrJSConstantCacheTestJSGraphGetCachedNodesExternalTest,
    UniquePtrJSConstantCacheTestJSGraphGetCachedNodesFloat64Test,
    UniquePtrJSConstantCacheTestJSGraphGetCachedNodesInt32Test,
    UniquePtrJSConstantCacheTestJSGraphGetCachedNodesInt64Test,
    UniquePtrJSConstantCacheTestJSGraphGetCachedNodesNumberTest,
    UniquePtrJSConstantCacheTestJSGraphGetCachedNodesTogetherTest, UniquePtrJSConstantCacheTestMinusZeroConstantTest,
    UniquePtrJSConstantCacheTestNoAliasingTest, UniquePtrJSConstantCacheTestOddballHandleTest,
    UniquePtrJSConstantCacheTestOddballValuesTest, UniquePtrJSConstantCacheTestOneConstant1Test,
    UniquePtrJSConstantCacheTestOneConstant2Test, UniquePtrJSConstantCacheTestZeroConstant1Test,
    UniquePtrJSConstantCacheTestZeroConstant2Test, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::{
    check, check_ne_2, cmp_eq_impl_ptr_2, cmp_eq_impl_t_node_node, cmp_eq_impl_t_node_t_node,
    cmp_eq_impl_tagged_heap_object, v8_fatal,
};
use crate::src::base::macros::{arraysize, bit_cast};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, heap_constant_of};
use crate::src::compiler::heap_refs::HeapNumberRef;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, make_ref_handle, make_ref_handle_object};
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::{AlignmentRequirements, MachineOperatorBuilder};
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{OpEqualToF64, OpHashF64, op_parameter};
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::copies::base::logging::cmp_eq_impl_ir_opcode_value;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::{Hole, TheHole};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{False, Null, True, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedNumber};
use crate::src::objects::union::Union;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::unittests::compiler::js_heap_broker_base::JSHeapBrokerTestBase;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_number;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_native_context_and_zone;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixinTestWithContext, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable, WithZoneMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCacheTesterHelper {
    pub scope: HandleScope,
    pub main_isolate: *mut Isolate,
    pub main_zone: *mut Zone,
    pub main_graph: TFGraph,
    pub main_common: CommonOperatorBuilder,
    pub main_javascript: JSOperatorBuilder,
    pub main_machine: MachineOperatorBuilder,
}

impl JSCacheTesterHelper {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HandleScope::destroy(&raw mut (*this).scope); }

    #[inline]
    pub unsafe fn main_isolate(this: *mut Self) -> *mut Isolate { (*this).main_isolate }

    #[inline]
    pub unsafe fn main_zone(this: *mut Self) -> *mut Zone { (*this).main_zone }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        (*this).scope = HandleScope::new(isolate);
        (*this).main_isolate = isolate;
        (*this).main_zone = zone;
        TFGraph::construct(&raw mut (*this).main_graph, zone);
        CommonOperatorBuilder::construct(&raw mut (*this).main_common, zone);
        JSOperatorBuilder::construct(&raw mut (*this).main_javascript, zone);
        MachineOperatorBuilder::construct(
            &raw mut (*this).main_machine,
            zone,
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::NO_FLAGS,
            AlignmentRequirements::full_unaligned_access_support(),
        );
    }
}

/// TODO(dcarney): JSConstantCacheTester inherits from JSGraph???
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTester {
    pub base_js_cache_tester_helper: JSCacheTesterHelper,
    pub base_js_graph: JSGraph,
    pub base_js_heap_broker_test_base: JSHeapBrokerTestBase,
}

impl JSConstantCacheTester {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        JSHeapBrokerTestBase::destroy(&raw mut (*this).base_js_heap_broker_test_base);
        JSGraph::destroy(&raw mut (*this).base_js_graph);
        JSCacheTesterHelper::destroy(this as *mut JSCacheTesterHelper);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        JSCacheTesterHelper::construct(this as *mut JSCacheTesterHelper, isolate, zone);
        JSGraph::construct(
            &raw mut (*this).base_js_graph,
            JSCacheTesterHelper::main_isolate(this as *mut JSCacheTesterHelper),
            &raw mut (*this).base_js_cache_tester_helper.main_graph,
            &raw mut (*this).base_js_cache_tester_helper.main_common,
            &raw mut (*this).base_js_cache_tester_helper.main_javascript,
            std::ptr::null_mut::<SimplifiedOperatorBuilder>(),
            &raw mut (*this).base_js_cache_tester_helper.main_machine,
        );
        JSHeapBrokerTestBase::construct(
            &raw mut (*this).base_js_heap_broker_test_base,
            JSCacheTesterHelper::main_isolate(this as *mut JSCacheTesterHelper),
            JSCacheTesterHelper::main_zone(this as *mut JSCacheTesterHelper),
        );
        TFGraph::set_start(
            &raw mut (*this).base_js_cache_tester_helper.main_graph,
            TFGraph::new_node_2(
                &raw mut (*this).base_js_cache_tester_helper.main_graph,
                CommonOperatorBuilder::start(
                    MachineGraph::common(&raw mut (*this).base_js_graph as *const MachineGraph),
                    0,
                ),
            ),
        );
        TFGraph::set_end(
            &raw mut (*this).base_js_cache_tester_helper.main_graph,
            TFGraph::new_node_operator_node(
                &raw mut (*this).base_js_cache_tester_helper.main_graph,
                CommonOperatorBuilder::end(
                    MachineGraph::common(&raw mut (*this).base_js_graph as *const MachineGraph),
                    1,
                ),
                TFGraph::start(&raw const (*this).base_js_cache_tester_helper.main_graph),
            ),
        );
    }

    #[inline]
    pub unsafe fn handle(this: *mut Self, node: *mut Node) -> DirectHandle<HeapObject> {
        let _cmp = cmp_eq_impl_ir_opcode_value(IrOpcodeValue::HeapConstant, Node::opcode(node));
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kHeapConstant == node->opcode()");
        DirectHandle::from_handle(heap_constant_of(Node::op(node)))
    }

    #[inline]
    pub unsafe fn factory(this: *mut Self) -> *mut Factory {
        Isolate::factory(JSCacheTesterHelper::main_isolate(this as *mut JSCacheTesterHelper))
    }
}

impl rt::Destroy for JSConstantCacheTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSConstantCacheTester) { JSConstantCacheTester::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestZeroConstant1Test {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSConstantCacheTestZeroConstant1Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(t = JSConstantCacheTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>)));
        let zero = JSGraph::zero_constant(&raw mut (*t).base_js_graph).to_node_ptr();
        let _cmp = cmp_eq_impl_ir_opcode_value(IrOpcodeValue::NumberConstant, Node::opcode(zero));
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kNumberConstant == zero->opcode()");
        let _cmp = cmp_eq_impl_ptr_2::<Node>(zero, JSGraph::constant_no_hole(&raw mut (*t).base_js_graph, 0.0));
        rt::check!(_cmp, v8_fatal, c"zero == T.ConstantNoHole(0)");
        check_ne_2!(
            zero,
            JSGraph::constant_no_hole(&raw mut (*t).base_js_graph, -0.0),
            c"zero != T.ConstantNoHole(-0.0)"
        );
        check_ne_2!(
            zero,
            JSGraph::constant_no_hole(&raw mut (*t).base_js_graph, 1.0),
            c"zero != T.ConstantNoHole(1.0)"
        );
        check_ne_2!(
            zero,
            JSGraph::constant_no_hole(&raw mut (*t).base_js_graph, f64::NAN),
            c"zero != T.ConstantNoHole(std::numeric_limits<double>::quiet_NaN())"
        );
        check_ne_2!(
            zero,
            MachineGraph::float64_constant(&raw mut (*t).base_js_graph as *mut MachineGraph, 0.0),
            c"zero != T.Float64Constant(0)"
        );
        check_ne_2!(
            zero,
            MachineGraph::int32_constant(&raw mut (*t).base_js_graph as *mut MachineGraph, 0),
            c"zero != T.Int32Constant(0)"
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSConstantCacheTestZeroConstant1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ZeroConstant1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    68,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                68,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                68,
            ),
            UniquePtrJSConstantCacheTestZeroConstant1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSConstantCacheTestZeroConstant1Test>>(TestFactoryImplVtable::<JSConstantCacheTestZeroConstant1Test>::new_js_constant_cache_test_zero_constant1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTestZeroConstant1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_CONSTANT_CACHE_TEST_ZERO_CONSTANT1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestZeroConstant1TestVtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTestZeroConstant1Test),
    pub delete: unsafe fn(*mut JSConstantCacheTestZeroConstant1Test),
    pub set_up: unsafe fn(*mut JSConstantCacheTestZeroConstant1Test),
    pub tear_down: unsafe fn(*mut JSConstantCacheTestZeroConstant1Test),
    pub test_body: unsafe fn(*mut JSConstantCacheTestZeroConstant1Test),
    pub setup: unsafe fn(*mut JSConstantCacheTestZeroConstant1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CONSTANT_CACHE_TEST_ZERO_CONSTANT1_TEST_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTestZeroConstant1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTestZeroConstant1TestVtable {
        destroy: JSConstantCacheTestZeroConstant1Test::destroy,
        delete: |p0| unsafe {
            JSConstantCacheTestZeroConstant1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSConstantCacheTestZeroConstant1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestMinusZeroConstantTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSConstantCacheTestMinusZeroConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(t = JSConstantCacheTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>)));
        let minus_zero = JSGraph::constant_no_hole(&raw mut (*t).base_js_graph, -0.0);
        let zero = JSGraph::zero_constant(&raw mut (*t).base_js_graph).to_node_ptr();
        let _cmp = cmp_eq_impl_ir_opcode_value(IrOpcodeValue::NumberConstant, Node::opcode(minus_zero));
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kNumberConstant == minus_zero->opcode()");
        let _cmp = cmp_eq_impl_ptr_2::<Node>(minus_zero, JSGraph::constant_no_hole(&raw mut (*t).base_js_graph, -0.0));
        rt::check!(_cmp, v8_fatal, c"minus_zero == T.ConstantNoHole(-0.0)");
        check_ne_2!(zero, minus_zero, c"zero != minus_zero");
        let zero_value = *op_parameter::<f64, OpEqualToF64, OpHashF64>(Node::op(zero));
        let minus_zero_value = *op_parameter::<f64, OpEqualToF64, OpHashF64>(Node::op(minus_zero));
        check!(
            bit_cast::<f64, usize>(&0.0) == bit_cast::<f64, usize>(&raw const zero_value),
            c"base::bit_cast<uint64_t>(0.0) == base::bit_cast<uint64_t>(zero_value)"
        );
        check!(
            bit_cast::<f64, usize>(&-0.0) != bit_cast::<f64, usize>(&raw const zero_value),
            c"base::bit_cast<uint64_t>(-0.0) != base::bit_cast<uint64_t>(zero_value)"
        );
        check!(
            bit_cast::<f64, usize>(&0.0) != bit_cast::<f64, usize>(&raw const minus_zero_value),
            c"base::bit_cast<uint64_t>(0.0) != base::bit_cast<uint64_t>(minus_zero_value)"
        );
        check!(
            bit_cast::<f64, usize>(&-0.0) == bit_cast::<f64, usize>(&raw const minus_zero_value),
            c"base::bit_cast<uint64_t>(-0.0) == base::bit_cast<uint64_t>(minus_zero_value)"
        );
    }
}

pub static JS_CONSTANT_CACHE_TEST_MINUS_ZERO_CONSTANT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_constant_cache_test_minus_zero_constant_test_test_info() {
    *JS_CONSTANT_CACHE_TEST_MINUS_ZERO_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSConstantCacheTestMinusZeroConstantTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MinusZeroConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    82,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                82,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                82,
            ),
            UniquePtrJSConstantCacheTestMinusZeroConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSConstantCacheTestMinusZeroConstantTest>>(TestFactoryImplVtable::<JSConstantCacheTestMinusZeroConstantTest>::new_js_constant_cache_test_minus_zero_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTestMinusZeroConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_CONSTANT_CACHE_TEST_MINUS_ZERO_CONSTANT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestMinusZeroConstantTestVtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTestMinusZeroConstantTest),
    pub delete: unsafe fn(*mut JSConstantCacheTestMinusZeroConstantTest),
    pub set_up: unsafe fn(*mut JSConstantCacheTestMinusZeroConstantTest),
    pub tear_down: unsafe fn(*mut JSConstantCacheTestMinusZeroConstantTest),
    pub test_body: unsafe fn(*mut JSConstantCacheTestMinusZeroConstantTest),
    pub setup: unsafe fn(*mut JSConstantCacheTestMinusZeroConstantTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CONSTANT_CACHE_TEST_MINUS_ZERO_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTestMinusZeroConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTestMinusZeroConstantTestVtable {
        destroy: JSConstantCacheTestMinusZeroConstantTest::destroy,
        delete: |p0| unsafe {
            JSConstantCacheTestMinusZeroConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSConstantCacheTestMinusZeroConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestZeroConstant2Test {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSConstantCacheTestZeroConstant2Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(t = JSConstantCacheTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>)));
        let zero = JSGraph::constant_no_hole(&raw mut (*t).base_js_graph, 0.0);
        let _cmp = cmp_eq_impl_ir_opcode_value(IrOpcodeValue::NumberConstant, Node::opcode(zero));
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kNumberConstant == zero->opcode()");
        let _cmp = cmp_eq_impl_number(zero, JSGraph::zero_constant(&raw mut (*t).base_js_graph));
        rt::check!(_cmp, v8_fatal, c"zero == T.ZeroConstant()");
        check_ne_2!(
            zero,
            JSGraph::constant_no_hole(&raw mut (*t).base_js_graph, -0.0),
            c"zero != T.ConstantNoHole(-0.0)"
        );
        check_ne_2!(
            zero,
            JSGraph::constant_no_hole(&raw mut (*t).base_js_graph, 1.0),
            c"zero != T.ConstantNoHole(1.0)"
        );
        check_ne_2!(
            zero,
            JSGraph::constant_no_hole(&raw mut (*t).base_js_graph, f64::NAN),
            c"zero != T.ConstantNoHole(std::numeric_limits<double>::quiet_NaN())"
        );
        check_ne_2!(
            zero,
            MachineGraph::float64_constant(&raw mut (*t).base_js_graph as *mut MachineGraph, 0.0),
            c"zero != T.Float64Constant(0)"
        );
        check_ne_2!(
            zero,
            MachineGraph::int32_constant(&raw mut (*t).base_js_graph as *mut MachineGraph, 0),
            c"zero != T.Int32Constant(0)"
        );
    }
}

pub static JS_CONSTANT_CACHE_TEST_ZERO_CONSTANT2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_constant_cache_test_zero_constant2_test_test_info() {
    *JS_CONSTANT_CACHE_TEST_ZERO_CONSTANT2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSConstantCacheTestZeroConstant2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ZeroConstant2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    103,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                103,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                103,
            ),
            UniquePtrJSConstantCacheTestZeroConstant2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSConstantCacheTestZeroConstant2Test>>(TestFactoryImplVtable::<JSConstantCacheTestZeroConstant2Test>::new_js_constant_cache_test_zero_constant2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTestZeroConstant2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_CONSTANT_CACHE_TEST_ZERO_CONSTANT2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestZeroConstant2TestVtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTestZeroConstant2Test),
    pub delete: unsafe fn(*mut JSConstantCacheTestZeroConstant2Test),
    pub set_up: unsafe fn(*mut JSConstantCacheTestZeroConstant2Test),
    pub tear_down: unsafe fn(*mut JSConstantCacheTestZeroConstant2Test),
    pub test_body: unsafe fn(*mut JSConstantCacheTestZeroConstant2Test),
    pub setup: unsafe fn(*mut JSConstantCacheTestZeroConstant2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CONSTANT_CACHE_TEST_ZERO_CONSTANT2_TEST_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTestZeroConstant2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTestZeroConstant2TestVtable {
        destroy: JSConstantCacheTestZeroConstant2Test::destroy,
        delete: |p0| unsafe {
            JSConstantCacheTestZeroConstant2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSConstantCacheTestZeroConstant2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestOneConstant1Test {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSConstantCacheTestOneConstant1Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(t = JSConstantCacheTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>)));
        let one = JSGraph::one_constant(&raw mut (*t).base_js_graph).to_node_ptr();
        let _cmp = cmp_eq_impl_ir_opcode_value(IrOpcodeValue::NumberConstant, Node::opcode(one));
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kNumberConstant == one->opcode()");
        let _cmp = cmp_eq_impl_ptr_2::<Node>(one, JSGraph::constant_no_hole(&raw mut (*t).base_js_graph, 1.0));
        rt::check!(_cmp, v8_fatal, c"one == T.ConstantNoHole(1)");
        let _cmp = cmp_eq_impl_ptr_2::<Node>(one, JSGraph::constant_no_hole(&raw mut (*t).base_js_graph, 1.0));
        rt::check!(_cmp, v8_fatal, c"one == T.ConstantNoHole(1.0)");
        check_ne_2!(
            one,
            JSGraph::constant_no_hole(&raw mut (*t).base_js_graph, 1.01),
            c"one != T.ConstantNoHole(1.01)"
        );
        check_ne_2!(
            one,
            JSGraph::constant_no_hole(&raw mut (*t).base_js_graph, -1.01),
            c"one != T.ConstantNoHole(-1.01)"
        );
        check_ne_2!(
            one,
            JSGraph::constant_no_hole(&raw mut (*t).base_js_graph, f64::NAN),
            c"one != T.ConstantNoHole(std::numeric_limits<double>::quiet_NaN())"
        );
        check_ne_2!(
            one,
            MachineGraph::float64_constant(&raw mut (*t).base_js_graph as *mut MachineGraph, 1.0),
            c"one != T.Float64Constant(1.0)"
        );
        check_ne_2!(
            one,
            MachineGraph::int32_constant(&raw mut (*t).base_js_graph as *mut MachineGraph, 1),
            c"one != T.Int32Constant(1)"
        );
    }
}

pub static JS_CONSTANT_CACHE_TEST_ONE_CONSTANT1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_constant_cache_test_one_constant1_test_test_info() {
    *JS_CONSTANT_CACHE_TEST_ONE_CONSTANT1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSConstantCacheTestOneConstant1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OneConstant1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    117,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                117,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                117,
            ),
            UniquePtrJSConstantCacheTestOneConstant1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSConstantCacheTestOneConstant1Test>>(TestFactoryImplVtable::<JSConstantCacheTestOneConstant1Test>::new_js_constant_cache_test_one_constant1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTestOneConstant1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_CONSTANT_CACHE_TEST_ONE_CONSTANT1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestOneConstant1TestVtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTestOneConstant1Test),
    pub delete: unsafe fn(*mut JSConstantCacheTestOneConstant1Test),
    pub set_up: unsafe fn(*mut JSConstantCacheTestOneConstant1Test),
    pub tear_down: unsafe fn(*mut JSConstantCacheTestOneConstant1Test),
    pub test_body: unsafe fn(*mut JSConstantCacheTestOneConstant1Test),
    pub setup: unsafe fn(*mut JSConstantCacheTestOneConstant1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CONSTANT_CACHE_TEST_ONE_CONSTANT1_TEST_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTestOneConstant1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTestOneConstant1TestVtable {
        destroy: JSConstantCacheTestOneConstant1Test::destroy,
        delete: |p0| unsafe {
            JSConstantCacheTestOneConstant1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSConstantCacheTestOneConstant1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestOneConstant2Test {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSConstantCacheTestOneConstant2Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(t = JSConstantCacheTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>)));
        let one = JSGraph::constant_no_hole(&raw mut (*t).base_js_graph, 1.0);
        let _cmp = cmp_eq_impl_ir_opcode_value(IrOpcodeValue::NumberConstant, Node::opcode(one));
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kNumberConstant == one->opcode()");
        let _cmp = cmp_eq_impl_number(one, JSGraph::one_constant(&raw mut (*t).base_js_graph));
        rt::check!(_cmp, v8_fatal, c"one == T.OneConstant()");
        let _cmp = cmp_eq_impl_ptr_2::<Node>(one, JSGraph::constant_no_hole(&raw mut (*t).base_js_graph, 1.0));
        rt::check!(_cmp, v8_fatal, c"one == T.ConstantNoHole(1.0)");
        check_ne_2!(
            one,
            JSGraph::constant_no_hole(&raw mut (*t).base_js_graph, 1.01),
            c"one != T.ConstantNoHole(1.01)"
        );
        check_ne_2!(
            one,
            JSGraph::constant_no_hole(&raw mut (*t).base_js_graph, -1.01),
            c"one != T.ConstantNoHole(-1.01)"
        );
        check_ne_2!(
            one,
            JSGraph::constant_no_hole(&raw mut (*t).base_js_graph, f64::NAN),
            c"one != T.ConstantNoHole(std::numeric_limits<double>::quiet_NaN())"
        );
        check_ne_2!(
            one,
            MachineGraph::float64_constant(&raw mut (*t).base_js_graph as *mut MachineGraph, 1.0),
            c"one != T.Float64Constant(1.0)"
        );
        check_ne_2!(
            one,
            MachineGraph::int32_constant(&raw mut (*t).base_js_graph as *mut MachineGraph, 1),
            c"one != T.Int32Constant(1)"
        );
    }
}

pub static JS_CONSTANT_CACHE_TEST_ONE_CONSTANT2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_constant_cache_test_one_constant2_test_test_info() {
    *JS_CONSTANT_CACHE_TEST_ONE_CONSTANT2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSConstantCacheTestOneConstant2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OneConstant2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    132,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                132,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                132,
            ),
            UniquePtrJSConstantCacheTestOneConstant2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSConstantCacheTestOneConstant2Test>>(TestFactoryImplVtable::<JSConstantCacheTestOneConstant2Test>::new_js_constant_cache_test_one_constant2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTestOneConstant2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_CONSTANT_CACHE_TEST_ONE_CONSTANT2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestOneConstant2TestVtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTestOneConstant2Test),
    pub delete: unsafe fn(*mut JSConstantCacheTestOneConstant2Test),
    pub set_up: unsafe fn(*mut JSConstantCacheTestOneConstant2Test),
    pub tear_down: unsafe fn(*mut JSConstantCacheTestOneConstant2Test),
    pub test_body: unsafe fn(*mut JSConstantCacheTestOneConstant2Test),
    pub setup: unsafe fn(*mut JSConstantCacheTestOneConstant2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CONSTANT_CACHE_TEST_ONE_CONSTANT2_TEST_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTestOneConstant2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTestOneConstant2TestVtable {
        destroy: JSConstantCacheTestOneConstant2Test::destroy,
        delete: |p0| unsafe {
            JSConstantCacheTestOneConstant2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSConstantCacheTestOneConstant2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestCanonicalizationsTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSConstantCacheTestCanonicalizationsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(t = JSConstantCacheTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>)));
        let _cmp = cmp_eq_impl_t_node_t_node::<Union<Smi, HeapNumber>>(
            JSGraph::zero_constant(&raw mut (*t).base_js_graph),
            JSGraph::zero_constant(&raw mut (*t).base_js_graph),
        );
        rt::check!(_cmp, v8_fatal, c"T.ZeroConstant() == T.ZeroConstant()");
        let _cmp = cmp_eq_impl_t_node_t_node::<Undefined>(
            JSGraph::undefined_constant(&raw mut (*t).base_js_graph),
            JSGraph::undefined_constant(&raw mut (*t).base_js_graph),
        );
        rt::check!(_cmp, v8_fatal, c"T.UndefinedConstant() == T.UndefinedConstant()");
        let _cmp = cmp_eq_impl_t_node_t_node::<Hole>(
            JSGraph::the_hole_constant(&raw mut (*t).base_js_graph),
            JSGraph::the_hole_constant(&raw mut (*t).base_js_graph),
        );
        rt::check!(_cmp, v8_fatal, c"T.TheHoleConstant() == T.TheHoleConstant()");
        let _cmp = cmp_eq_impl_t_node_t_node::<True>(
            JSGraph::true_constant(&raw mut (*t).base_js_graph),
            JSGraph::true_constant(&raw mut (*t).base_js_graph),
        );
        rt::check!(_cmp, v8_fatal, c"T.TrueConstant() == T.TrueConstant()");
        let _cmp = cmp_eq_impl_t_node_t_node::<False>(
            JSGraph::false_constant(&raw mut (*t).base_js_graph),
            JSGraph::false_constant(&raw mut (*t).base_js_graph),
        );
        rt::check!(_cmp, v8_fatal, c"T.FalseConstant() == T.FalseConstant()");
        let _cmp = cmp_eq_impl_t_node_t_node::<Null>(
            JSGraph::null_constant(&raw mut (*t).base_js_graph),
            JSGraph::null_constant(&raw mut (*t).base_js_graph),
        );
        rt::check!(_cmp, v8_fatal, c"T.NullConstant() == T.NullConstant()");
        let _cmp = cmp_eq_impl_t_node_t_node::<Union<Smi, HeapNumber>>(
            JSGraph::zero_constant(&raw mut (*t).base_js_graph),
            JSGraph::zero_constant(&raw mut (*t).base_js_graph),
        );
        rt::check!(_cmp, v8_fatal, c"T.ZeroConstant() == T.ZeroConstant()");
        let _cmp = cmp_eq_impl_t_node_t_node::<Union<Smi, HeapNumber>>(
            JSGraph::one_constant(&raw mut (*t).base_js_graph),
            JSGraph::one_constant(&raw mut (*t).base_js_graph),
        );
        rt::check!(_cmp, v8_fatal, c"T.OneConstant() == T.OneConstant()");
        let _cmp = cmp_eq_impl_t_node_t_node::<Union<Smi, HeapNumber>>(
            JSGraph::nan_constant(&raw mut (*t).base_js_graph),
            JSGraph::nan_constant(&raw mut (*t).base_js_graph),
        );
        rt::check!(_cmp, v8_fatal, c"T.NaNConstant() == T.NaNConstant()");
    }
}

pub static JS_CONSTANT_CACHE_TEST_CANONICALIZATIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_constant_cache_test_canonicalizations_test_test_info() {
    *JS_CONSTANT_CACHE_TEST_CANONICALIZATIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSConstantCacheTestCanonicalizationsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Canonicalizations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    147,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                147,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                147,
            ),
            UniquePtrJSConstantCacheTestCanonicalizationsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSConstantCacheTestCanonicalizationsTest>>(TestFactoryImplVtable::<JSConstantCacheTestCanonicalizationsTest>::new_js_constant_cache_test_canonicalizations_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTestCanonicalizationsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_CONSTANT_CACHE_TEST_CANONICALIZATIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestCanonicalizationsTestVtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTestCanonicalizationsTest),
    pub delete: unsafe fn(*mut JSConstantCacheTestCanonicalizationsTest),
    pub set_up: unsafe fn(*mut JSConstantCacheTestCanonicalizationsTest),
    pub tear_down: unsafe fn(*mut JSConstantCacheTestCanonicalizationsTest),
    pub test_body: unsafe fn(*mut JSConstantCacheTestCanonicalizationsTest),
    pub setup: unsafe fn(*mut JSConstantCacheTestCanonicalizationsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CONSTANT_CACHE_TEST_CANONICALIZATIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTestCanonicalizationsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTestCanonicalizationsTestVtable {
        destroy: JSConstantCacheTestCanonicalizationsTest::destroy,
        delete: |p0| unsafe {
            JSConstantCacheTestCanonicalizationsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSConstantCacheTestCanonicalizationsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestNoAliasingTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSConstantCacheTestNoAliasingTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(t = JSConstantCacheTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>)));
        let mut nodes: [*mut Node; 10] = [
            JSGraph::undefined_constant(&raw mut (*t).base_js_graph).to_node_ptr(),
            JSGraph::the_hole_constant(&raw mut (*t).base_js_graph).to_node_ptr(),
            JSGraph::true_constant(&raw mut (*t).base_js_graph).to_node_ptr(),
            JSGraph::false_constant(&raw mut (*t).base_js_graph).to_node_ptr(),
            JSGraph::null_constant(&raw mut (*t).base_js_graph).to_node_ptr(),
            JSGraph::zero_constant(&raw mut (*t).base_js_graph).to_node_ptr(),
            JSGraph::one_constant(&raw mut (*t).base_js_graph).to_node_ptr(),
            JSGraph::nan_constant(&raw mut (*t).base_js_graph).to_node_ptr(),
            JSGraph::constant_no_hole(&raw mut (*t).base_js_graph, 21.0),
            JSGraph::constant_no_hole(&raw mut (*t).base_js_graph, 22.2),
        ];
        for i in 0..arraysize!(nodes) {
            for j in 0..arraysize!(nodes) {
                if i != j {
                    check_ne_2!(
                        *(&raw mut nodes as *mut *mut Node).add(i),
                        *(&raw mut nodes as *mut *mut Node).add(j),
                        c"nodes[i] != nodes[j]"
                    );
                }
            }
        }
    }
}

pub static JS_CONSTANT_CACHE_TEST_NO_ALIASING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_constant_cache_test_no_aliasing_test_test_info() {
    *JS_CONSTANT_CACHE_TEST_NO_ALIASING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSConstantCacheTestNoAliasingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NoAliasing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    161,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                161,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                161,
            ),
            UniquePtrJSConstantCacheTestNoAliasingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSConstantCacheTestNoAliasingTest>>(TestFactoryImplVtable::<JSConstantCacheTestNoAliasingTest>::new_js_constant_cache_test_no_aliasing_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTestNoAliasingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_CONSTANT_CACHE_TEST_NO_ALIASING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestNoAliasingTestVtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTestNoAliasingTest),
    pub delete: unsafe fn(*mut JSConstantCacheTestNoAliasingTest),
    pub set_up: unsafe fn(*mut JSConstantCacheTestNoAliasingTest),
    pub tear_down: unsafe fn(*mut JSConstantCacheTestNoAliasingTest),
    pub test_body: unsafe fn(*mut JSConstantCacheTestNoAliasingTest),
    pub setup: unsafe fn(*mut JSConstantCacheTestNoAliasingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CONSTANT_CACHE_TEST_NO_ALIASING_TEST_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTestNoAliasingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTestNoAliasingTestVtable {
        destroy: JSConstantCacheTestNoAliasingTest::destroy,
        delete: |p0| unsafe {
            JSConstantCacheTestNoAliasingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSConstantCacheTestNoAliasingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestCanonicalizingNumbersTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSConstantCacheTestCanonicalizingNumbersTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(t = JSConstantCacheTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>)));
        let range = ValueHelper::float64_vector();
        for i in rt::values(range.begin(), range.end()) {
            let node = JSGraph::constant_no_hole(&raw mut (*t).base_js_graph, i);
            for _ in 0..5i32 {
                let _cmp = cmp_eq_impl_ptr_2::<Node>(node, JSGraph::constant_no_hole(&raw mut (*t).base_js_graph, i));
                rt::check!(_cmp, v8_fatal, c"node == T.ConstantNoHole(i)");
            }
        }
    }
}

pub static JS_CONSTANT_CACHE_TEST_CANONICALIZING_NUMBERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_constant_cache_test_canonicalizing_numbers_test_test_info() {
    *JS_CONSTANT_CACHE_TEST_CANONICALIZING_NUMBERS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSConstantCacheTestCanonicalizingNumbersTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CanonicalizingNumbers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    177,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                177,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                177,
            ),
            UniquePtrJSConstantCacheTestCanonicalizingNumbersTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSConstantCacheTestCanonicalizingNumbersTest>>(TestFactoryImplVtable::<JSConstantCacheTestCanonicalizingNumbersTest>::new_js_constant_cache_test_canonicalizing_numbers_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTestCanonicalizingNumbersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_CONSTANT_CACHE_TEST_CANONICALIZING_NUMBERS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestCanonicalizingNumbersTestVtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTestCanonicalizingNumbersTest),
    pub delete: unsafe fn(*mut JSConstantCacheTestCanonicalizingNumbersTest),
    pub set_up: unsafe fn(*mut JSConstantCacheTestCanonicalizingNumbersTest),
    pub tear_down: unsafe fn(*mut JSConstantCacheTestCanonicalizingNumbersTest),
    pub test_body: unsafe fn(*mut JSConstantCacheTestCanonicalizingNumbersTest),
    pub setup: unsafe fn(*mut JSConstantCacheTestCanonicalizingNumbersTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CONSTANT_CACHE_TEST_CANONICALIZING_NUMBERS_TEST_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTestCanonicalizingNumbersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTestCanonicalizingNumbersTestVtable {
        destroy: JSConstantCacheTestCanonicalizingNumbersTest::destroy,
        delete: |p0| unsafe {
            JSConstantCacheTestCanonicalizingNumbersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSConstantCacheTestCanonicalizingNumbersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestHeapNumbersTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSConstantCacheTestHeapNumbersTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(t = JSConstantCacheTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>)));
        let range = ValueHelper::float64_vector();
        for value in rt::values(range.begin(), range.end()) {
            let num =
                Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(JSHeapBrokerTestBase::canonical_handle::<
                    TaggedNumber,
                    Union<Smi, HeapNumber>,
                >(
                    &raw mut (*t).base_js_heap_broker_test_base,
                    FactoryBase::<Factory>::new_number_young(
                        JSConstantCacheTester::factory(t) as *mut FactoryBase<Factory>,
                        value,
                    )
                    .deref_3(),
                ));
            let heap = JSHeapBrokerTestBase::canonical_handle::<Tagged<HeapNumber>, HeapNumber>(
                &raw mut (*t).base_js_heap_broker_test_base,
                FactoryBase::<Factory>::new_heap_number_young(
                    JSConstantCacheTester::factory(t) as *mut FactoryBase<Factory>,
                    value,
                )
                .deref(),
            );
            let node1 = JSGraph::constant_no_hole(&raw mut (*t).base_js_graph, value);
            let node2 = JSGraph::constant_no_hole_object_ref(
                &raw mut (*t).base_js_graph,
                make_ref_handle_object(JSHeapBrokerTestBase::broker(&raw mut (*t).base_js_heap_broker_test_base), num),
                JSHeapBrokerTestBase::broker(&raw mut (*t).base_js_heap_broker_test_base),
            );
            let node3 = JSGraph::constant_no_hole_object_ref(
                &raw mut (*t).base_js_graph,
                make_ref_handle::<HeapNumber, HeapNumberRef>(
                    JSHeapBrokerTestBase::broker(&raw mut (*t).base_js_heap_broker_test_base),
                    heap,
                )
                .base
                .base,
                JSHeapBrokerTestBase::broker(&raw mut (*t).base_js_heap_broker_test_base),
            );
            let _cmp = cmp_eq_impl_ptr_2::<Node>(node1, node2);
            rt::check!(_cmp, v8_fatal, c"node1 == node2");
            let _cmp = cmp_eq_impl_ptr_2::<Node>(node1, node3);
            rt::check!(_cmp, v8_fatal, c"node1 == node3");
        }
    }
}

pub static JS_CONSTANT_CACHE_TEST_HEAP_NUMBERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_constant_cache_test_heap_numbers_test_test_info() {
    *JS_CONSTANT_CACHE_TEST_HEAP_NUMBERS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSConstantCacheTestHeapNumbersTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HeapNumbers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    188,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                188,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                188,
            ),
            UniquePtrJSConstantCacheTestHeapNumbersTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSConstantCacheTestHeapNumbersTest>>(TestFactoryImplVtable::<JSConstantCacheTestHeapNumbersTest>::new_js_constant_cache_test_heap_numbers_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTestHeapNumbersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_CONSTANT_CACHE_TEST_HEAP_NUMBERS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestHeapNumbersTestVtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTestHeapNumbersTest),
    pub delete: unsafe fn(*mut JSConstantCacheTestHeapNumbersTest),
    pub set_up: unsafe fn(*mut JSConstantCacheTestHeapNumbersTest),
    pub tear_down: unsafe fn(*mut JSConstantCacheTestHeapNumbersTest),
    pub test_body: unsafe fn(*mut JSConstantCacheTestHeapNumbersTest),
    pub setup: unsafe fn(*mut JSConstantCacheTestHeapNumbersTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CONSTANT_CACHE_TEST_HEAP_NUMBERS_TEST_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTestHeapNumbersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTestHeapNumbersTestVtable {
        destroy: JSConstantCacheTestHeapNumbersTest::destroy,
        delete: |p0| unsafe {
            JSConstantCacheTestHeapNumbersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSConstantCacheTestHeapNumbersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestOddballHandleTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSConstantCacheTestOddballHandleTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(t = JSConstantCacheTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>)));
        let _cmp = cmp_eq_impl_t_node_node::<Undefined>(
            JSGraph::undefined_constant(&raw mut (*t).base_js_graph),
            JSGraph::constant_no_hole_object_ref(
                &raw mut (*t).base_js_graph,
                JSHeapBroker::undefined_value(JSHeapBrokerTestBase::broker(
                    &raw mut (*t).base_js_heap_broker_test_base,
                ))
                .base,
                JSHeapBrokerTestBase::broker(&raw mut (*t).base_js_heap_broker_test_base),
            ),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"T.UndefinedConstant() == T.ConstantNoHole(T.broker()->undefined_value(), T.broker())"
        );
        let _cmp = cmp_eq_impl_t_node_node::<True>(
            JSGraph::true_constant(&raw mut (*t).base_js_graph),
            JSGraph::constant_no_hole_object_ref(
                &raw mut (*t).base_js_graph,
                JSHeapBroker::true_value(JSHeapBrokerTestBase::broker(&raw mut (*t).base_js_heap_broker_test_base))
                    .base,
                JSHeapBrokerTestBase::broker(&raw mut (*t).base_js_heap_broker_test_base),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"T.TrueConstant() == T.ConstantNoHole(T.broker()->true_value(), T.broker())");
        let _cmp = cmp_eq_impl_t_node_node::<False>(
            JSGraph::false_constant(&raw mut (*t).base_js_graph),
            JSGraph::constant_no_hole_object_ref(
                &raw mut (*t).base_js_graph,
                JSHeapBroker::false_value(JSHeapBrokerTestBase::broker(&raw mut (*t).base_js_heap_broker_test_base))
                    .base,
                JSHeapBrokerTestBase::broker(&raw mut (*t).base_js_heap_broker_test_base),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"T.FalseConstant() == T.ConstantNoHole(T.broker()->false_value(), T.broker())");
        let _cmp = cmp_eq_impl_t_node_node::<Null>(
            JSGraph::null_constant(&raw mut (*t).base_js_graph),
            JSGraph::constant_no_hole_object_ref(
                &raw mut (*t).base_js_graph,
                JSHeapBroker::null_value(JSHeapBrokerTestBase::broker(&raw mut (*t).base_js_heap_broker_test_base))
                    .base,
                JSHeapBrokerTestBase::broker(&raw mut (*t).base_js_heap_broker_test_base),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"T.NullConstant() == T.ConstantNoHole(T.broker()->null_value(), T.broker())");
        let _cmp = cmp_eq_impl_t_node_node::<Union<Smi, HeapNumber>>(
            JSGraph::nan_constant(&raw mut (*t).base_js_graph),
            JSGraph::constant_no_hole_object_ref(
                &raw mut (*t).base_js_graph,
                JSHeapBroker::nan_value(JSHeapBrokerTestBase::broker(&raw mut (*t).base_js_heap_broker_test_base))
                    .base
                    .base,
                JSHeapBrokerTestBase::broker(&raw mut (*t).base_js_heap_broker_test_base),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"T.NaNConstant() == T.ConstantNoHole(T.broker()->nan_value(), T.broker())");
    }
}

pub static JS_CONSTANT_CACHE_TEST_ODDBALL_HANDLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_constant_cache_test_oddball_handle_test_test_info() {
    *JS_CONSTANT_CACHE_TEST_ODDBALL_HANDLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSConstantCacheTestOddballHandleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OddballHandle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    203,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                203,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                203,
            ),
            UniquePtrJSConstantCacheTestOddballHandleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSConstantCacheTestOddballHandleTest>>(TestFactoryImplVtable::<JSConstantCacheTestOddballHandleTest>::new_js_constant_cache_test_oddball_handle_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTestOddballHandleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_CONSTANT_CACHE_TEST_ODDBALL_HANDLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestOddballHandleTestVtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTestOddballHandleTest),
    pub delete: unsafe fn(*mut JSConstantCacheTestOddballHandleTest),
    pub set_up: unsafe fn(*mut JSConstantCacheTestOddballHandleTest),
    pub tear_down: unsafe fn(*mut JSConstantCacheTestOddballHandleTest),
    pub test_body: unsafe fn(*mut JSConstantCacheTestOddballHandleTest),
    pub setup: unsafe fn(*mut JSConstantCacheTestOddballHandleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CONSTANT_CACHE_TEST_ODDBALL_HANDLE_TEST_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTestOddballHandleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTestOddballHandleTestVtable {
        destroy: JSConstantCacheTestOddballHandleTest::destroy,
        delete: |p0| unsafe {
            JSConstantCacheTestOddballHandleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSConstantCacheTestOddballHandleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestOddballValuesTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSConstantCacheTestOddballValuesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(t = JSConstantCacheTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>)));
        let _cmp = cmp_eq_impl_tagged_heap_object::<Undefined>(
            FactoryBase::<Factory>::undefined_value(JSConstantCacheTester::factory(t) as *mut FactoryBase<Factory>)
                .deref(),
            JSConstantCacheTester::handle(t, JSGraph::undefined_constant(&raw mut (*t).base_js_graph).to_node_ptr())
                .deref_heap_object(),
        );
        rt::check!(_cmp, v8_fatal, c"*T.factory()->undefined_value() == *T.handle(T.UndefinedConstant())");
        let _cmp = cmp_eq_impl_tagged_heap_object::<TheHole>(
            FactoryBase::<Factory>::the_hole_value(JSConstantCacheTester::factory(t) as *mut FactoryBase<Factory>)
                .deref(),
            JSConstantCacheTester::handle(t, JSGraph::the_hole_constant(&raw mut (*t).base_js_graph).to_node_ptr())
                .deref_heap_object(),
        );
        rt::check!(_cmp, v8_fatal, c"*T.factory()->the_hole_value() == *T.handle(T.TheHoleConstant())");
        let _cmp = cmp_eq_impl_tagged_heap_object::<True>(
            FactoryBase::<Factory>::true_value(JSConstantCacheTester::factory(t) as *mut FactoryBase<Factory>).deref(),
            JSConstantCacheTester::handle(t, JSGraph::true_constant(&raw mut (*t).base_js_graph).to_node_ptr())
                .deref_heap_object(),
        );
        rt::check!(_cmp, v8_fatal, c"*T.factory()->true_value() == *T.handle(T.TrueConstant())");
        let _cmp = cmp_eq_impl_tagged_heap_object::<False>(
            FactoryBase::<Factory>::false_value(JSConstantCacheTester::factory(t) as *mut FactoryBase<Factory>).deref(),
            JSConstantCacheTester::handle(t, JSGraph::false_constant(&raw mut (*t).base_js_graph).to_node_ptr())
                .deref_heap_object(),
        );
        rt::check!(_cmp, v8_fatal, c"*T.factory()->false_value() == *T.handle(T.FalseConstant())");
        let _cmp = cmp_eq_impl_tagged_heap_object::<Null>(
            FactoryBase::<Factory>::null_value(JSConstantCacheTester::factory(t) as *mut FactoryBase<Factory>).deref(),
            JSConstantCacheTester::handle(t, JSGraph::null_constant(&raw mut (*t).base_js_graph).to_node_ptr())
                .deref_heap_object(),
        );
        rt::check!(_cmp, v8_fatal, c"*T.factory()->null_value() == *T.handle(T.NullConstant())");
    }
}

pub static JS_CONSTANT_CACHE_TEST_ODDBALL_VALUES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_constant_cache_test_oddball_values_test_test_info() {
    *JS_CONSTANT_CACHE_TEST_ODDBALL_VALUES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSConstantCacheTestOddballValuesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OddballValues".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    218,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                218,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                218,
            ),
            UniquePtrJSConstantCacheTestOddballValuesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSConstantCacheTestOddballValuesTest>>(TestFactoryImplVtable::<JSConstantCacheTestOddballValuesTest>::new_js_constant_cache_test_oddball_values_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTestOddballValuesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_CONSTANT_CACHE_TEST_ODDBALL_VALUES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestOddballValuesTestVtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTestOddballValuesTest),
    pub delete: unsafe fn(*mut JSConstantCacheTestOddballValuesTest),
    pub set_up: unsafe fn(*mut JSConstantCacheTestOddballValuesTest),
    pub tear_down: unsafe fn(*mut JSConstantCacheTestOddballValuesTest),
    pub test_body: unsafe fn(*mut JSConstantCacheTestOddballValuesTest),
    pub setup: unsafe fn(*mut JSConstantCacheTestOddballValuesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CONSTANT_CACHE_TEST_ODDBALL_VALUES_TEST_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTestOddballValuesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTestOddballValuesTestVtable {
        destroy: JSConstantCacheTestOddballValuesTest::destroy,
        delete: |p0| unsafe {
            JSConstantCacheTestOddballValuesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSConstantCacheTestOddballValuesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestExternalReferencesTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSConstantCacheTestExternalReferencesTest {
    pub unsafe fn test_body(this: *mut Self) {
        // TODO(titzer): test canonicalization of external references.
    }
}

pub static JS_CONSTANT_CACHE_TEST_EXTERNAL_REFERENCES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_js_constant_cache_test_external_references_test_test_info() {
    *JS_CONSTANT_CACHE_TEST_EXTERNAL_REFERENCES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSConstantCacheTestExternalReferencesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ExternalReferences".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    228,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                228,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                228,
            ),
            UniquePtrJSConstantCacheTestExternalReferencesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSConstantCacheTestExternalReferencesTest>>(TestFactoryImplVtable::<JSConstantCacheTestExternalReferencesTest>::new_js_constant_cache_test_external_references_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTestExternalReferencesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_CONSTANT_CACHE_TEST_EXTERNAL_REFERENCES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestExternalReferencesTestVtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTestExternalReferencesTest),
    pub delete: unsafe fn(*mut JSConstantCacheTestExternalReferencesTest),
    pub set_up: unsafe fn(*mut JSConstantCacheTestExternalReferencesTest),
    pub tear_down: unsafe fn(*mut JSConstantCacheTestExternalReferencesTest),
    pub test_body: unsafe fn(*mut JSConstantCacheTestExternalReferencesTest),
    pub setup: unsafe fn(*mut JSConstantCacheTestExternalReferencesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CONSTANT_CACHE_TEST_EXTERNAL_REFERENCES_TEST_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTestExternalReferencesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTestExternalReferencesTestVtable {
        destroy: JSConstantCacheTestExternalReferencesTest::destroy,
        delete: |p0| unsafe {
            JSConstantCacheTestExternalReferencesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSConstantCacheTestExternalReferencesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn contains(nodes: *mut ZoneVector<*mut Node>, n: *mut Node) -> bool {
    for i in 0..ZoneVector::<*mut Node>::size(nodes) {
        if *ZoneVector::<*mut Node>::at(nodes, i) == n {
            return true;
        }
    }
    false
}

pub unsafe fn check_get_cached_nodes_contains(t: *mut JSConstantCacheTester, n: *mut Node) {
    let mut nodes = ZoneVector::<*mut Node>::new(JSCacheTesterHelper::main_zone(t as *mut JSCacheTesterHelper));
    JSGraph::get_cached_nodes(&raw mut (*t).base_js_graph, &raw mut nodes);
    check!(contains(&raw mut nodes, n), c"Contains(&nodes, n)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestJSGraphGetCachedNodes1Test {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSConstantCacheTestJSGraphGetCachedNodes1Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(t = JSConstantCacheTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>)));
        check_get_cached_nodes_contains(t, JSGraph::true_constant(&raw mut (*t).base_js_graph).to_node_ptr());
        check_get_cached_nodes_contains(t, JSGraph::undefined_constant(&raw mut (*t).base_js_graph).to_node_ptr());
        check_get_cached_nodes_contains(t, JSGraph::the_hole_constant(&raw mut (*t).base_js_graph).to_node_ptr());
        check_get_cached_nodes_contains(t, JSGraph::true_constant(&raw mut (*t).base_js_graph).to_node_ptr());
        check_get_cached_nodes_contains(t, JSGraph::false_constant(&raw mut (*t).base_js_graph).to_node_ptr());
        check_get_cached_nodes_contains(t, JSGraph::null_constant(&raw mut (*t).base_js_graph).to_node_ptr());
        check_get_cached_nodes_contains(t, JSGraph::zero_constant(&raw mut (*t).base_js_graph).to_node_ptr());
        check_get_cached_nodes_contains(t, JSGraph::one_constant(&raw mut (*t).base_js_graph).to_node_ptr());
        check_get_cached_nodes_contains(t, JSGraph::nan_constant(&raw mut (*t).base_js_graph).to_node_ptr());
    }
}

pub static JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_constant_cache_test_js_graph_get_cached_nodes1_test_test_info() {
    *JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSConstantCacheTestJSGraphGetCachedNodes1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSGraph_GetCachedNodes1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    245,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                245,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                245,
            ),
            UniquePtrJSConstantCacheTestJSGraphGetCachedNodes1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSConstantCacheTestJSGraphGetCachedNodes1Test>>(TestFactoryImplVtable::<JSConstantCacheTestJSGraphGetCachedNodes1Test>::new_js_constant_cache_test_js_graph_get_cached_nodes1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTestJSGraphGetCachedNodes1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestJSGraphGetCachedNodes1TestVtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodes1Test),
    pub delete: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodes1Test),
    pub set_up: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodes1Test),
    pub tear_down: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodes1Test),
    pub test_body: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodes1Test),
    pub setup: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodes1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES1_TEST_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTestJSGraphGetCachedNodes1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTestJSGraphGetCachedNodes1TestVtable {
        destroy: JSConstantCacheTestJSGraphGetCachedNodes1Test::destroy,
        delete: |p0| unsafe {
            JSConstantCacheTestJSGraphGetCachedNodes1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSConstantCacheTestJSGraphGetCachedNodes1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestJSGraphGetCachedNodesInt32Test {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSConstantCacheTestJSGraphGetCachedNodesInt32Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(t = JSConstantCacheTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>)));
        let mut constants: [i32; 41] = [
            0, 1, 1, 1, 1, 2, 3, 4, 11, 12, 13, 14, 55, -55, -44, -33, -22, -11, 16, 16, 17, 17, 18, 18, 19, 19, 20,
            20, 21, 21, 22, 23, 24, 25, 15, 30, 31, 45, 46, 47, 48,
        ];
        let mut i: usize = 0;
        while i < arraysize!(constants) {
            let count_before =
                TFGraph::node_count(MachineGraph::graph(&raw mut (*t).base_js_graph as *const MachineGraph));
            let mut nodes_before =
                ZoneVector::<*mut Node>::new(JSCacheTesterHelper::main_zone(t as *mut JSCacheTesterHelper));
            JSGraph::get_cached_nodes(&raw mut (*t).base_js_graph, &raw mut nodes_before);
            let n = MachineGraph::int32_constant(
                &raw mut (*t).base_js_graph as *mut MachineGraph,
                *(&raw mut constants as *mut i32).add(i),
            );
            if (Node::id(n) as usize) < count_before {
                // An old ID indicates a cached node. It should have been in the set.
                check!(contains(&raw mut nodes_before, n), c"Contains(&nodes_before, n)");
            }
            // Old or new, it should be in the cached set afterwards.
            check_get_cached_nodes_contains(t, n);
            i += 1;
        }
    }
}

pub static JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_INT32_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_constant_cache_test_js_graph_get_cached_nodes_int32_test_test_info() {
    *JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_INT32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSConstantCacheTestJSGraphGetCachedNodesInt32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSGraph_GetCachedNodes_int32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    258,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                258,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                258,
            ),
            UniquePtrJSConstantCacheTestJSGraphGetCachedNodesInt32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSConstantCacheTestJSGraphGetCachedNodesInt32Test>>(TestFactoryImplVtable::<JSConstantCacheTestJSGraphGetCachedNodesInt32Test>::new_js_constant_cache_test_js_graph_get_cached_nodes_int32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTestJSGraphGetCachedNodesInt32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_INT32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestJSGraphGetCachedNodesInt32TestVtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodesInt32Test),
    pub delete: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodesInt32Test),
    pub set_up: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodesInt32Test),
    pub tear_down: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodesInt32Test),
    pub test_body: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodesInt32Test),
    pub setup: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodesInt32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_INT32_TEST_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTestJSGraphGetCachedNodesInt32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTestJSGraphGetCachedNodesInt32TestVtable {
        destroy: JSConstantCacheTestJSGraphGetCachedNodesInt32Test::destroy,
        delete: |p0| unsafe {
            JSConstantCacheTestJSGraphGetCachedNodesInt32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSConstantCacheTestJSGraphGetCachedNodesInt32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestJSGraphGetCachedNodesFloat64Test {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSConstantCacheTestJSGraphGetCachedNodesFloat64Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(t = JSConstantCacheTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>)));
        let mut constants: [f64; 22] = [
            0.0, 11.1, 12.2, 13.0, 14.0, 55.5, -55.5, -44.4, -33.0, -22.0, -11.0, 0.0, 11.1, 11.1, 12.3, 12.3, 11.0,
            11.0, -33.3, -33.3, -22.0, -11.0,
        ];
        let mut i: usize = 0;
        while i < arraysize!(constants) {
            let count_before =
                TFGraph::node_count(MachineGraph::graph(&raw mut (*t).base_js_graph as *const MachineGraph));
            let mut nodes_before =
                ZoneVector::<*mut Node>::new(JSCacheTesterHelper::main_zone(t as *mut JSCacheTesterHelper));
            JSGraph::get_cached_nodes(&raw mut (*t).base_js_graph, &raw mut nodes_before);
            let n = MachineGraph::float64_constant(
                &raw mut (*t).base_js_graph as *mut MachineGraph,
                *(&raw mut constants as *mut f64).add(i),
            );
            if (Node::id(n) as usize) < count_before {
                // An old ID indicates a cached node. It should have been in the set.
                check!(contains(&raw mut nodes_before, n), c"Contains(&nodes_before, n)");
            }
            // Old or new, it should be in the cached set afterwards.
            check_get_cached_nodes_contains(t, n);
            i += 1;
        }
    }
}

pub static JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_FLOAT64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_constant_cache_test_js_graph_get_cached_nodes_float64_test_test_info() {
    *JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_FLOAT64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSConstantCacheTestJSGraphGetCachedNodesFloat64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSGraph_GetCachedNodes_float64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    280,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                280,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                280,
            ),
            UniquePtrJSConstantCacheTestJSGraphGetCachedNodesFloat64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSConstantCacheTestJSGraphGetCachedNodesFloat64Test>>(TestFactoryImplVtable::<JSConstantCacheTestJSGraphGetCachedNodesFloat64Test>::new_js_constant_cache_test_js_graph_get_cached_nodes_float64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTestJSGraphGetCachedNodesFloat64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_FLOAT64_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestJSGraphGetCachedNodesFloat64TestVtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodesFloat64Test),
    pub delete: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodesFloat64Test),
    pub set_up: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodesFloat64Test),
    pub tear_down: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodesFloat64Test),
    pub test_body: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodesFloat64Test),
    pub setup:
        unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodesFloat64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_FLOAT64_TEST_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTestJSGraphGetCachedNodesFloat64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTestJSGraphGetCachedNodesFloat64TestVtable {
        destroy: JSConstantCacheTestJSGraphGetCachedNodesFloat64Test::destroy,
        delete: |p0| unsafe {
            JSConstantCacheTestJSGraphGetCachedNodesFloat64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSConstantCacheTestJSGraphGetCachedNodesFloat64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestJSGraphGetCachedNodesInt64Test {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSConstantCacheTestJSGraphGetCachedNodesInt64Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(t = JSConstantCacheTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>)));
        let mut constants: [i32; 27] = [
            0, 11, 12, 13, 14, 55, -55, -44, -33, -22, -11, 16, 16, 17, 17, 18, 18, 19, 19, 20, 20, 21, 21, 22, 23, 24,
            25,
        ];
        let mut i: usize = 0;
        while i < arraysize!(constants) {
            let count_before =
                TFGraph::node_count(MachineGraph::graph(&raw mut (*t).base_js_graph as *const MachineGraph));
            let mut nodes_before =
                ZoneVector::<*mut Node>::new(JSCacheTesterHelper::main_zone(t as *mut JSCacheTesterHelper));
            JSGraph::get_cached_nodes(&raw mut (*t).base_js_graph, &raw mut nodes_before);
            let n = MachineGraph::int64_constant(
                &raw mut (*t).base_js_graph as *mut MachineGraph,
                *(&raw mut constants as *mut i32).add(i) as isize,
            );
            if (Node::id(n) as usize) < count_before {
                // An old ID indicates a cached node. It should have been in the set.
                check!(contains(&raw mut nodes_before, n), c"Contains(&nodes_before, n)");
            }
            // Old or new, it should be in the cached set afterwards.
            check_get_cached_nodes_contains(t, n);
            i += 1;
        }
    }
}

pub static JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_INT64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_constant_cache_test_js_graph_get_cached_nodes_int64_test_test_info() {
    *JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_INT64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSConstantCacheTestJSGraphGetCachedNodesInt64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSGraph_GetCachedNodes_int64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    301,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                301,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                301,
            ),
            UniquePtrJSConstantCacheTestJSGraphGetCachedNodesInt64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSConstantCacheTestJSGraphGetCachedNodesInt64Test>>(TestFactoryImplVtable::<JSConstantCacheTestJSGraphGetCachedNodesInt64Test>::new_js_constant_cache_test_js_graph_get_cached_nodes_int64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTestJSGraphGetCachedNodesInt64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_INT64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestJSGraphGetCachedNodesInt64TestVtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodesInt64Test),
    pub delete: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodesInt64Test),
    pub set_up: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodesInt64Test),
    pub tear_down: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodesInt64Test),
    pub test_body: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodesInt64Test),
    pub setup: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodesInt64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_INT64_TEST_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTestJSGraphGetCachedNodesInt64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTestJSGraphGetCachedNodesInt64TestVtable {
        destroy: JSConstantCacheTestJSGraphGetCachedNodesInt64Test::destroy,
        delete: |p0| unsafe {
            JSConstantCacheTestJSGraphGetCachedNodesInt64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSConstantCacheTestJSGraphGetCachedNodesInt64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestJSGraphGetCachedNodesNumberTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSConstantCacheTestJSGraphGetCachedNodesNumberTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(t = JSConstantCacheTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>)));
        let mut constants: [f64; 22] = [
            0.0, 11.1, 12.2, 13.0, 14.0, 55.5, -55.5, -44.4, -33.0, -22.0, -11.0, 0.0, 11.1, 11.1, 12.3, 12.3, 11.0,
            11.0, -33.3, -33.3, -22.0, -11.0,
        ];
        let mut i: usize = 0;
        while i < arraysize!(constants) {
            let count_before =
                TFGraph::node_count(MachineGraph::graph(&raw mut (*t).base_js_graph as *const MachineGraph));
            let mut nodes_before =
                ZoneVector::<*mut Node>::new(JSCacheTesterHelper::main_zone(t as *mut JSCacheTesterHelper));
            JSGraph::get_cached_nodes(&raw mut (*t).base_js_graph, &raw mut nodes_before);
            let n = JSGraph::constant_no_hole(&raw mut (*t).base_js_graph, *(&raw mut constants as *mut f64).add(i));
            if (Node::id(n) as usize) < count_before {
                // An old ID indicates a cached node. It should have been in the set.
                check!(contains(&raw mut nodes_before, n), c"Contains(&nodes_before, n)");
            }
            // Old or new, it should be in the cached set afterwards.
            check_get_cached_nodes_contains(t, n);
            i += 1;
        }
    }
}

pub static JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_NUMBER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_constant_cache_test_js_graph_get_cached_nodes_number_test_test_info() {
    *JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_NUMBER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSConstantCacheTestJSGraphGetCachedNodesNumberTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSGraph_GetCachedNodes_number".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    322,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                322,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                322,
            ),
            UniquePtrJSConstantCacheTestJSGraphGetCachedNodesNumberTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSConstantCacheTestJSGraphGetCachedNodesNumberTest>>(TestFactoryImplVtable::<JSConstantCacheTestJSGraphGetCachedNodesNumberTest>::new_js_constant_cache_test_js_graph_get_cached_nodes_number_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTestJSGraphGetCachedNodesNumberTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_NUMBER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestJSGraphGetCachedNodesNumberTestVtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodesNumberTest),
    pub delete: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodesNumberTest),
    pub set_up: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodesNumberTest),
    pub tear_down: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodesNumberTest),
    pub test_body: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodesNumberTest),
    pub setup: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodesNumberTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_NUMBER_TEST_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTestJSGraphGetCachedNodesNumberTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTestJSGraphGetCachedNodesNumberTestVtable {
        destroy: JSConstantCacheTestJSGraphGetCachedNodesNumberTest::destroy,
        delete: |p0| unsafe {
            JSConstantCacheTestJSGraphGetCachedNodesNumberTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSConstantCacheTestJSGraphGetCachedNodesNumberTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestJSGraphGetCachedNodesExternalTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSConstantCacheTestJSGraphGetCachedNodesExternalTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(t = JSConstantCacheTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>)));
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
        while i < arraysize!(constants) {
            let count_before =
                TFGraph::node_count(MachineGraph::graph(&raw mut (*t).base_js_graph as *const MachineGraph));
            let mut nodes_before =
                ZoneVector::<*mut Node>::new(JSCacheTesterHelper::main_zone(t as *mut JSCacheTesterHelper));
            JSGraph::get_cached_nodes(&raw mut (*t).base_js_graph, &raw mut nodes_before);
            let n = MachineGraph::external_constant(
                &raw mut (*t).base_js_graph as *mut MachineGraph,
                *(&raw mut constants as *mut ExternalReference).add(i),
            );
            if (Node::id(n) as usize) < count_before {
                // An old ID indicates a cached node. It should have been in the set.
                check!(contains(&raw mut nodes_before, n), c"Contains(&nodes_before, n)");
            }
            // Old or new, it should be in the cached set afterwards.
            check_get_cached_nodes_contains(t, n);
            i += 1;
        }
    }
}

pub static JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_EXTERNAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_constant_cache_test_js_graph_get_cached_nodes_external_test_test_info() {
    *JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_EXTERNAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSConstantCacheTestJSGraphGetCachedNodesExternalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSGraph_GetCachedNodes_external".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    343,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                343,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                343,
            ),
            UniquePtrJSConstantCacheTestJSGraphGetCachedNodesExternalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSConstantCacheTestJSGraphGetCachedNodesExternalTest>>(TestFactoryImplVtable::<JSConstantCacheTestJSGraphGetCachedNodesExternalTest>::new_js_constant_cache_test_js_graph_get_cached_nodes_external_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTestJSGraphGetCachedNodesExternalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_EXTERNAL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestJSGraphGetCachedNodesExternalTestVtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodesExternalTest),
    pub delete: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodesExternalTest),
    pub set_up: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodesExternalTest),
    pub tear_down: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodesExternalTest),
    pub test_body: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodesExternalTest),
    pub setup:
        unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodesExternalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_EXTERNAL_TEST_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTestJSGraphGetCachedNodesExternalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTestJSGraphGetCachedNodesExternalTestVtable {
        destroy: JSConstantCacheTestJSGraphGetCachedNodesExternalTest::destroy,
        delete: |p0| unsafe {
            JSConstantCacheTestJSGraphGetCachedNodesExternalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSConstantCacheTestJSGraphGetCachedNodesExternalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestJSGraphGetCachedNodesTogetherTest {
    pub base: WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
}

impl JSConstantCacheTestJSGraphGetCachedNodesTogetherTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(t = JSConstantCacheTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>)));
        let mut constants: [*mut Node; 18] = [
            JSGraph::true_constant(&raw mut (*t).base_js_graph).to_node_ptr(),
            JSGraph::undefined_constant(&raw mut (*t).base_js_graph).to_node_ptr(),
            JSGraph::the_hole_constant(&raw mut (*t).base_js_graph).to_node_ptr(),
            JSGraph::true_constant(&raw mut (*t).base_js_graph).to_node_ptr(),
            JSGraph::false_constant(&raw mut (*t).base_js_graph).to_node_ptr(),
            JSGraph::null_constant(&raw mut (*t).base_js_graph).to_node_ptr(),
            JSGraph::zero_constant(&raw mut (*t).base_js_graph).to_node_ptr(),
            JSGraph::one_constant(&raw mut (*t).base_js_graph).to_node_ptr(),
            JSGraph::nan_constant(&raw mut (*t).base_js_graph).to_node_ptr(),
            MachineGraph::int32_constant(&raw mut (*t).base_js_graph as *mut MachineGraph, 0),
            MachineGraph::int32_constant(&raw mut (*t).base_js_graph as *mut MachineGraph, 1),
            MachineGraph::int64_constant(&raw mut (*t).base_js_graph as *mut MachineGraph, -2),
            MachineGraph::int64_constant(&raw mut (*t).base_js_graph as *mut MachineGraph, -4),
            MachineGraph::float64_constant(&raw mut (*t).base_js_graph as *mut MachineGraph, 0.9),
            MachineGraph::float64_constant(&raw mut (*t).base_js_graph as *mut MachineGraph, f64::INFINITY),
            JSGraph::constant_no_hole(&raw mut (*t).base_js_graph, 0.99),
            JSGraph::constant_no_hole(&raw mut (*t).base_js_graph, 1.11),
            MachineGraph::external_constant(
                &raw mut (*t).base_js_graph as *mut MachineGraph,
                ExternalReference::address_of_one_half(),
            ),
        ];
        let mut nodes = ZoneVector::<*mut Node>::new(JSCacheTesterHelper::main_zone(t as *mut JSCacheTesterHelper));
        JSGraph::get_cached_nodes(&raw mut (*t).base_js_graph, &raw mut nodes);
        for i in 0..arraysize!(constants) {
            check!(
                contains(&raw mut nodes, *(&raw mut constants as *mut *mut Node).add(i)),
                c"Contains(&nodes, constants[i])"
            );
        }
    }
}

pub static JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_TOGETHER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_js_constant_cache_test_js_graph_get_cached_nodes_together_test_test_info() {
    *JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_TOGETHER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJSConstantCacheTestJSGraphGetCachedNodesTogetherTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JSConstantCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSGraph_GetCachedNodes_together".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    369,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                369,
            ),
            SuiteApiResolver::<WithZoneMixin<WithInternalIsolateMixinTestWithContext>>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".as_ptr(),
                369,
            ),
            UniquePtrJSConstantCacheTestJSGraphGetCachedNodesTogetherTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JSConstantCacheTestJSGraphGetCachedNodesTogetherTest>>(TestFactoryImplVtable::<JSConstantCacheTestJSGraphGetCachedNodesTogetherTest>::new_js_constant_cache_test_js_graph_get_cached_nodes_together_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JSConstantCacheTestJSGraphGetCachedNodesTogetherTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::construct(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_TOGETHER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(
            this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestJSGraphGetCachedNodesTogetherTestVtable {
    pub destroy: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodesTogetherTest),
    pub delete: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodesTogetherTest),
    pub set_up: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodesTogetherTest),
    pub tear_down: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodesTogetherTest),
    pub test_body: unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodesTogetherTest),
    pub setup:
        unsafe fn(*mut JSConstantCacheTestJSGraphGetCachedNodesTogetherTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_TOGETHER_TEST_VTABLE: rt::Const<(
    rt::VTable<JSConstantCacheTestJSGraphGetCachedNodesTogetherTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstantCacheTestJSGraphGetCachedNodesTogetherTestVtable {
        destroy: JSConstantCacheTestJSGraphGetCachedNodesTogetherTest::destroy,
        delete: |p0| unsafe {
            JSConstantCacheTestJSGraphGetCachedNodesTogetherTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JSConstantCacheTestJSGraphGetCachedNodesTogetherTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
