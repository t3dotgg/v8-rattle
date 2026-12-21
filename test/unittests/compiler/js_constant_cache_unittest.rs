// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/js-constant-cache-unittest.cc

use std::ptr;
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
use crate::lib::string::string;
use crate::src::base::logging::{
    check, check_eq, check_ne, cmp_eq_impl_t_node_node, cmp_eq_impl_t_node_t_node, cmp_eq_impl_tagged_heap_object,
    v8_fatal,
};
use crate::src::base::macros::{arraysize, bit_cast};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, heap_constant_of};
use crate::src::compiler::heap_refs::HeapNumberRef;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::{make_ref_handle, make_ref_handle_object};
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::{AlignmentRequirements, MachineOperatorBuilder};
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{OpEqualToF64, OpHashF64, op_parameter};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2};
use crate::src::heap::factory::Factory;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::NodeVector;
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::unittests::compiler::js_heap_broker_base::JSHeapBrokerTestBase;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_number;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_native_context_and_zone;
use crate::test_::unittests::test_utils::{TestWithIsolate, TestWithNativeContextAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCacheTesterHelper {
    pub scope: HandleScope,
    pub main_isolate: Ptr<Isolate>,
    pub main_zone: Ptr<Zone>,
    pub main_graph: TFGraph,
    pub main_common: CommonOperatorBuilder,
    pub main_javascript: JSOperatorBuilder,
    pub main_machine: MachineOperatorBuilder,
}

impl JSCacheTesterHelper {
    #[inline]
    pub unsafe fn destroy(&self) { self.scope.destroy(); }

    #[inline]
    pub unsafe fn main_isolate(&self) -> Ptr<Isolate> { self.main_isolate }

    #[inline]
    pub unsafe fn main_zone(&self) -> Ptr<Zone> { self.main_zone }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        self.m().scope = HandleScope::new(isolate);
        self.m().main_isolate = isolate;
        self.m().main_zone = zone;
        self.main_graph.construct(zone);
        self.main_common.construct(zone);
        self.main_javascript.construct(zone);
        self.main_machine.construct(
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

rt::derives!(JSConstantCacheTester, base_js_cache_tester_helper: JSCacheTesterHelper);

impl JSConstantCacheTester {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.base_js_heap_broker_test_base.destroy();
        rt::base_after!(self.p(), JSCacheTesterHelper, JSGraph).destroy();
        JSCacheTesterHelper::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        JSCacheTesterHelper::construct(self, isolate, zone);
        rt::base_after!(self.p(), JSCacheTesterHelper, JSGraph).construct(
            self.main_isolate(),
            self.main_graph.p(),
            self.main_common.p(),
            self.main_javascript.p(),
            Ptr::null(),
            self.main_machine.p(),
        );
        self.base_js_heap_broker_test_base.construct(self.main_isolate(), self.main_zone());
        self.main_graph.set_start(
            self.main_graph.new_node_2(rt::base_after!(self.p(), JSCacheTesterHelper, MachineGraph).common().start(0)),
        );
        self.main_graph.set_end(self.main_graph.new_node_with_node(
            rt::base_after!(self.p(), JSCacheTesterHelper, MachineGraph).common().end(1),
            self.main_graph.start(),
        ));
    }

    #[inline]
    pub unsafe fn handle(&self, node: Ptr<Node>) -> DirectHandle<HeapObject> {
        let _cmp = matches!(node.opcode(), IrOpcodeValue::HeapConstant);
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kHeapConstant == node->opcode()");
        DirectHandle::from_handle(heap_constant_of(node.op()))
    }

    #[inline]
    pub unsafe fn factory(&self) -> Ptr<Factory> { self.main_isolate().factory() }
}

impl rt::Destroy for JSConstantCacheTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSConstantCacheTester) { JSConstantCacheTester::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestZeroConstant1Test {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSConstantCacheTestZeroConstant1Test, base: TestWithNativeContextAndZone);

impl JSConstantCacheTestZeroConstant1Test {
    pub unsafe fn test_body(&self) {
        rt::object!(t = JSConstantCacheTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        let zero = rt::base_after!(t, JSCacheTesterHelper, JSGraph).zero_constant().to_node_ptr();
        let _cmp = matches!(zero.opcode(), IrOpcodeValue::NumberConstant);
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kNumberConstant == zero->opcode()");
        check_eq!(
            zero,
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).constant_no_hole(0.0),
            c"zero == T.ConstantNoHole(0)"
        );
        check_ne!(
            zero,
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).constant_no_hole(-0.0),
            c"zero != T.ConstantNoHole(-0.0)"
        );
        check_ne!(
            zero,
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).constant_no_hole(1.0),
            c"zero != T.ConstantNoHole(1.0)"
        );
        check_ne!(
            zero,
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).constant_no_hole(f64::NAN),
            c"zero != T.ConstantNoHole(std::numeric_limits<double>::quiet_NaN())"
        );
        check_ne!(
            zero,
            rt::base_after!(t, JSCacheTesterHelper, MachineGraph).float64_constant(0.0),
            c"zero != T.Float64Constant(0)"
        );
        check_ne!(
            zero,
            rt::base_after!(t, JSCacheTesterHelper, MachineGraph).int32_constant(0),
            c"zero != T.Int32Constant(0)"
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSConstantCacheTest".p(), rt::zeroed!(allocator<i8>))).0), c"ZeroConstant1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 68)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), 68), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), 68), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSConstantCacheTestZeroConstant1Test>(TestFactoryImpl::<JSConstantCacheTestZeroConstant1Test>::new_js_constant_cache_test_zero_constant1_test())).0).release().cast())
    };
}

impl JSConstantCacheTestZeroConstant1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CONSTANT_CACHE_TEST_ZERO_CONSTANT1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSConstantCacheTestZeroConstant1TestVtable {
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
pub struct JSConstantCacheTestMinusZeroConstantTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSConstantCacheTestMinusZeroConstantTest, base: TestWithNativeContextAndZone);

impl JSConstantCacheTestMinusZeroConstantTest {
    pub unsafe fn test_body(&self) {
        rt::object!(t = JSConstantCacheTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        let minus_zero = rt::base_after!(t, JSCacheTesterHelper, JSGraph).constant_no_hole(-0.0);
        let zero = rt::base_after!(t, JSCacheTesterHelper, JSGraph).zero_constant().to_node_ptr();
        let _cmp = matches!(minus_zero.opcode(), IrOpcodeValue::NumberConstant);
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kNumberConstant == minus_zero->opcode()");
        check_eq!(
            minus_zero,
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).constant_no_hole(-0.0),
            c"minus_zero == T.ConstantNoHole(-0.0)"
        );
        check_ne!(zero, minus_zero, c"zero != minus_zero");
        let zero_value = *op_parameter::<f64, OpEqualToF64, OpHashF64>(zero.op());
        let minus_zero_value = *op_parameter::<f64, OpEqualToF64, OpHashF64>(minus_zero.op());
        check!(
            bit_cast::<usize, f64>(Ptr::to(&mut 0.0)) == bit_cast::<usize, _>(zero_value.p()),
            c"base::bit_cast<uint64_t>(0.0) == base::bit_cast<uint64_t>(zero_value)"
        );
        check!(
            bit_cast::<usize, f64>(Ptr::to(&mut -0.0)) != bit_cast::<usize, _>(zero_value.p()),
            c"base::bit_cast<uint64_t>(-0.0) != base::bit_cast<uint64_t>(zero_value)"
        );
        check!(
            bit_cast::<usize, f64>(Ptr::to(&mut 0.0)) != bit_cast::<usize, _>(minus_zero_value.p()),
            c"base::bit_cast<uint64_t>(0.0) != base::bit_cast<uint64_t>(minus_zero_value)"
        );
        check!(
            bit_cast::<usize, f64>(Ptr::to(&mut -0.0)) == bit_cast::<usize, _>(minus_zero_value.p()),
            c"base::bit_cast<uint64_t>(-0.0) == base::bit_cast<uint64_t>(minus_zero_value)"
        );
    }
}

pub static JS_CONSTANT_CACHE_TEST_MINUS_ZERO_CONSTANT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_constant_cache_test_minus_zero_constant_test_test_info() {
    *JS_CONSTANT_CACHE_TEST_MINUS_ZERO_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSConstantCacheTest".p(), rt::zeroed!(allocator<i8>))).0), c"MinusZeroConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 82)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), 82), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), 82), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSConstantCacheTestMinusZeroConstantTest>(TestFactoryImpl::<JSConstantCacheTestMinusZeroConstantTest>::new_js_constant_cache_test_minus_zero_constant_test())).0).release().cast())
    };
}

impl JSConstantCacheTestMinusZeroConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CONSTANT_CACHE_TEST_MINUS_ZERO_CONSTANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSConstantCacheTestMinusZeroConstantTestVtable {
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
pub struct JSConstantCacheTestZeroConstant2Test {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSConstantCacheTestZeroConstant2Test, base: TestWithNativeContextAndZone);

impl JSConstantCacheTestZeroConstant2Test {
    pub unsafe fn test_body(&self) {
        rt::object!(t = JSConstantCacheTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        let zero = rt::base_after!(t, JSCacheTesterHelper, JSGraph).constant_no_hole(0.0);
        let _cmp = matches!(zero.opcode(), IrOpcodeValue::NumberConstant);
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kNumberConstant == zero->opcode()");
        let _cmp = cmp_eq_impl_number(zero, rt::base_after!(t, JSCacheTesterHelper, JSGraph).zero_constant());
        rt::check!(_cmp, v8_fatal, c"zero == T.ZeroConstant()");
        check_ne!(
            zero,
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).constant_no_hole(-0.0),
            c"zero != T.ConstantNoHole(-0.0)"
        );
        check_ne!(
            zero,
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).constant_no_hole(1.0),
            c"zero != T.ConstantNoHole(1.0)"
        );
        check_ne!(
            zero,
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).constant_no_hole(f64::NAN),
            c"zero != T.ConstantNoHole(std::numeric_limits<double>::quiet_NaN())"
        );
        check_ne!(
            zero,
            rt::base_after!(t, JSCacheTesterHelper, MachineGraph).float64_constant(0.0),
            c"zero != T.Float64Constant(0)"
        );
        check_ne!(
            zero,
            rt::base_after!(t, JSCacheTesterHelper, MachineGraph).int32_constant(0),
            c"zero != T.Int32Constant(0)"
        );
    }
}

pub static JS_CONSTANT_CACHE_TEST_ZERO_CONSTANT2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_constant_cache_test_zero_constant2_test_test_info() {
    *JS_CONSTANT_CACHE_TEST_ZERO_CONSTANT2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSConstantCacheTest".p(), rt::zeroed!(allocator<i8>))).0), c"ZeroConstant2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 103)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), 103), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), 103), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSConstantCacheTestZeroConstant2Test>(TestFactoryImpl::<JSConstantCacheTestZeroConstant2Test>::new_js_constant_cache_test_zero_constant2_test())).0).release().cast())
    };
}

impl JSConstantCacheTestZeroConstant2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CONSTANT_CACHE_TEST_ZERO_CONSTANT2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSConstantCacheTestZeroConstant2TestVtable {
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
pub struct JSConstantCacheTestOneConstant1Test {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSConstantCacheTestOneConstant1Test, base: TestWithNativeContextAndZone);

impl JSConstantCacheTestOneConstant1Test {
    pub unsafe fn test_body(&self) {
        rt::object!(t = JSConstantCacheTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        let one = rt::base_after!(t, JSCacheTesterHelper, JSGraph).one_constant().to_node_ptr();
        let _cmp = matches!(one.opcode(), IrOpcodeValue::NumberConstant);
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kNumberConstant == one->opcode()");
        check_eq!(
            one,
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).constant_no_hole(1.0),
            c"one == T.ConstantNoHole(1)"
        );
        check_eq!(
            one,
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).constant_no_hole(1.0),
            c"one == T.ConstantNoHole(1.0)"
        );
        check_ne!(
            one,
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).constant_no_hole(1.01),
            c"one != T.ConstantNoHole(1.01)"
        );
        check_ne!(
            one,
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).constant_no_hole(-1.01),
            c"one != T.ConstantNoHole(-1.01)"
        );
        check_ne!(
            one,
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).constant_no_hole(f64::NAN),
            c"one != T.ConstantNoHole(std::numeric_limits<double>::quiet_NaN())"
        );
        check_ne!(
            one,
            rt::base_after!(t, JSCacheTesterHelper, MachineGraph).float64_constant(1.0),
            c"one != T.Float64Constant(1.0)"
        );
        check_ne!(
            one,
            rt::base_after!(t, JSCacheTesterHelper, MachineGraph).int32_constant(1),
            c"one != T.Int32Constant(1)"
        );
    }
}

pub static JS_CONSTANT_CACHE_TEST_ONE_CONSTANT1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_constant_cache_test_one_constant1_test_test_info() {
    *JS_CONSTANT_CACHE_TEST_ONE_CONSTANT1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSConstantCacheTest".p(), rt::zeroed!(allocator<i8>))).0), c"OneConstant1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 117)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), 117), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), 117), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSConstantCacheTestOneConstant1Test>(TestFactoryImpl::<JSConstantCacheTestOneConstant1Test>::new_js_constant_cache_test_one_constant1_test())).0).release().cast())
    };
}

impl JSConstantCacheTestOneConstant1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JS_CONSTANT_CACHE_TEST_ONE_CONSTANT1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSConstantCacheTestOneConstant1TestVtable {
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
pub struct JSConstantCacheTestOneConstant2Test {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSConstantCacheTestOneConstant2Test, base: TestWithNativeContextAndZone);

impl JSConstantCacheTestOneConstant2Test {
    pub unsafe fn test_body(&self) {
        rt::object!(t = JSConstantCacheTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        let one = rt::base_after!(t, JSCacheTesterHelper, JSGraph).constant_no_hole(1.0);
        let _cmp = matches!(one.opcode(), IrOpcodeValue::NumberConstant);
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kNumberConstant == one->opcode()");
        let _cmp = cmp_eq_impl_number(one, rt::base_after!(t, JSCacheTesterHelper, JSGraph).one_constant());
        rt::check!(_cmp, v8_fatal, c"one == T.OneConstant()");
        check_eq!(
            one,
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).constant_no_hole(1.0),
            c"one == T.ConstantNoHole(1.0)"
        );
        check_ne!(
            one,
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).constant_no_hole(1.01),
            c"one != T.ConstantNoHole(1.01)"
        );
        check_ne!(
            one,
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).constant_no_hole(-1.01),
            c"one != T.ConstantNoHole(-1.01)"
        );
        check_ne!(
            one,
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).constant_no_hole(f64::NAN),
            c"one != T.ConstantNoHole(std::numeric_limits<double>::quiet_NaN())"
        );
        check_ne!(
            one,
            rt::base_after!(t, JSCacheTesterHelper, MachineGraph).float64_constant(1.0),
            c"one != T.Float64Constant(1.0)"
        );
        check_ne!(
            one,
            rt::base_after!(t, JSCacheTesterHelper, MachineGraph).int32_constant(1),
            c"one != T.Int32Constant(1)"
        );
    }
}

pub static JS_CONSTANT_CACHE_TEST_ONE_CONSTANT2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_constant_cache_test_one_constant2_test_test_info() {
    *JS_CONSTANT_CACHE_TEST_ONE_CONSTANT2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSConstantCacheTest".p(), rt::zeroed!(allocator<i8>))).0), c"OneConstant2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 132)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), 132), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), 132), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSConstantCacheTestOneConstant2Test>(TestFactoryImpl::<JSConstantCacheTestOneConstant2Test>::new_js_constant_cache_test_one_constant2_test())).0).release().cast())
    };
}

impl JSConstantCacheTestOneConstant2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JS_CONSTANT_CACHE_TEST_ONE_CONSTANT2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSConstantCacheTestOneConstant2TestVtable {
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
pub struct JSConstantCacheTestCanonicalizationsTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSConstantCacheTestCanonicalizationsTest, base: TestWithNativeContextAndZone);

impl JSConstantCacheTestCanonicalizationsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(t = JSConstantCacheTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        let _cmp = cmp_eq_impl_t_node_t_node(
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).zero_constant(),
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).zero_constant(),
        );
        rt::check!(_cmp, v8_fatal, c"T.ZeroConstant() == T.ZeroConstant()");
        let _cmp = cmp_eq_impl_t_node_t_node(
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).undefined_constant(),
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).undefined_constant(),
        );
        rt::check!(_cmp, v8_fatal, c"T.UndefinedConstant() == T.UndefinedConstant()");
        let _cmp = cmp_eq_impl_t_node_t_node(
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).the_hole_constant(),
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).the_hole_constant(),
        );
        rt::check!(_cmp, v8_fatal, c"T.TheHoleConstant() == T.TheHoleConstant()");
        let _cmp = cmp_eq_impl_t_node_t_node(
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).true_constant(),
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).true_constant(),
        );
        rt::check!(_cmp, v8_fatal, c"T.TrueConstant() == T.TrueConstant()");
        let _cmp = cmp_eq_impl_t_node_t_node(
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).false_constant(),
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).false_constant(),
        );
        rt::check!(_cmp, v8_fatal, c"T.FalseConstant() == T.FalseConstant()");
        let _cmp = cmp_eq_impl_t_node_t_node(
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).null_constant(),
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).null_constant(),
        );
        rt::check!(_cmp, v8_fatal, c"T.NullConstant() == T.NullConstant()");
        let _cmp = cmp_eq_impl_t_node_t_node(
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).zero_constant(),
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).zero_constant(),
        );
        rt::check!(_cmp, v8_fatal, c"T.ZeroConstant() == T.ZeroConstant()");
        let _cmp = cmp_eq_impl_t_node_t_node(
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).one_constant(),
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).one_constant(),
        );
        rt::check!(_cmp, v8_fatal, c"T.OneConstant() == T.OneConstant()");
        let _cmp = cmp_eq_impl_t_node_t_node(
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).nan_constant(),
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).nan_constant(),
        );
        rt::check!(_cmp, v8_fatal, c"T.NaNConstant() == T.NaNConstant()");
    }
}

pub static JS_CONSTANT_CACHE_TEST_CANONICALIZATIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_constant_cache_test_canonicalizations_test_test_info() {
    *JS_CONSTANT_CACHE_TEST_CANONICALIZATIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSConstantCacheTest".p(), rt::zeroed!(allocator<i8>))).0), c"Canonicalizations".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 147)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), 147), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), 147), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSConstantCacheTestCanonicalizationsTest>(TestFactoryImpl::<JSConstantCacheTestCanonicalizationsTest>::new_js_constant_cache_test_canonicalizations_test())).0).release().cast())
    };
}

impl JSConstantCacheTestCanonicalizationsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CONSTANT_CACHE_TEST_CANONICALIZATIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSConstantCacheTestCanonicalizationsTestVtable {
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
pub struct JSConstantCacheTestNoAliasingTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSConstantCacheTestNoAliasingTest, base: TestWithNativeContextAndZone);

impl JSConstantCacheTestNoAliasingTest {
    pub unsafe fn test_body(&self) {
        rt::object!(t = JSConstantCacheTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        let mut nodes: [Ptr<Node>; 10] = [
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).undefined_constant().to_node_ptr(),
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).the_hole_constant().to_node_ptr(),
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).true_constant().to_node_ptr(),
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).false_constant().to_node_ptr(),
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).null_constant().to_node_ptr(),
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).zero_constant().to_node_ptr(),
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).one_constant().to_node_ptr(),
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).nan_constant().to_node_ptr(),
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).constant_no_hole(21.0),
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).constant_no_hole(22.2),
        ];
        for i in 0..arraysize!(nodes) {
            for j in 0..arraysize!(nodes) {
                if i != j {
                    check_ne!(
                        *nodes.p().cast::<Ptr<Node>>().add(i),
                        *nodes.p().cast::<Ptr<Node>>().add(j),
                        c"nodes[i] != nodes[j]"
                    );
                }
            }
        }
    }
}

pub static JS_CONSTANT_CACHE_TEST_NO_ALIASING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_constant_cache_test_no_aliasing_test_test_info() {
    *JS_CONSTANT_CACHE_TEST_NO_ALIASING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JSConstantCacheTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"NoAliasing".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    161,
                ))
                .0,
            ),
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(),
                161,
            ),
            SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(),
                161,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJSConstantCacheTestNoAliasingTest>(
                    TestFactoryImpl::<JSConstantCacheTestNoAliasingTest>::new_js_constant_cache_test_no_aliasing_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl JSConstantCacheTestNoAliasingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JS_CONSTANT_CACHE_TEST_NO_ALIASING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSConstantCacheTestNoAliasingTestVtable {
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
pub struct JSConstantCacheTestCanonicalizingNumbersTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSConstantCacheTestCanonicalizingNumbersTest, base: TestWithNativeContextAndZone);

impl JSConstantCacheTestCanonicalizingNumbersTest {
    pub unsafe fn test_body(&self) {
        rt::object!(t = JSConstantCacheTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        let range = ValueHelper::float64_vector();
        for i in rt::values(range.begin(), range.end()) {
            let node = rt::base_after!(t, JSCacheTesterHelper, JSGraph).constant_no_hole(i);
            for _ in 0..5i32 {
                check_eq!(
                    node,
                    rt::base_after!(t, JSCacheTesterHelper, JSGraph).constant_no_hole(i),
                    c"node == T.ConstantNoHole(i)"
                );
            }
        }
    }
}

pub static JS_CONSTANT_CACHE_TEST_CANONICALIZING_NUMBERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_constant_cache_test_canonicalizing_numbers_test_test_info() {
    *JS_CONSTANT_CACHE_TEST_CANONICALIZING_NUMBERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSConstantCacheTest".p(), rt::zeroed!(allocator<i8>))).0), c"CanonicalizingNumbers".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 177)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), 177), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), 177), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSConstantCacheTestCanonicalizingNumbersTest>(TestFactoryImpl::<JSConstantCacheTestCanonicalizingNumbersTest>::new_js_constant_cache_test_canonicalizing_numbers_test())).0).release().cast())
    };
}

impl JSConstantCacheTestCanonicalizingNumbersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CONSTANT_CACHE_TEST_CANONICALIZING_NUMBERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSConstantCacheTestCanonicalizingNumbersTestVtable {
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
pub struct JSConstantCacheTestHeapNumbersTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSConstantCacheTestHeapNumbersTest, base: TestWithNativeContextAndZone);

impl JSConstantCacheTestHeapNumbersTest {
    pub unsafe fn test_body(&self) {
        rt::object!(t = JSConstantCacheTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        let range = ValueHelper::float64_vector();
        for value in rt::values(range.begin(), range.end()) {
            let num = Handle::<Object>::from_handle_number(
                t.base_js_heap_broker_test_base.canonical_handle(t.factory().new_number_young(value).deref()),
            );
            let heap = t.base_js_heap_broker_test_base.canonical_handle::<HeapNumber, _, Handle_2<HeapNumber>>(
                t.factory().new_heap_number_young(value).deref(),
            );
            let node1 = rt::base_after!(t, JSCacheTesterHelper, JSGraph).constant_no_hole(value);
            let node2 = rt::base_after!(t, JSCacheTesterHelper, JSGraph).constant_no_hole_object_ref(
                make_ref_handle_object(t.base_js_heap_broker_test_base.broker(), num),
                t.base_js_heap_broker_test_base.broker(),
            );
            let node3 = rt::base_after!(t, JSCacheTesterHelper, JSGraph).constant_no_hole_object_ref(
                make_ref_handle::<_, HeapNumberRef>(t.base_js_heap_broker_test_base.broker(), heap).base.base,
                t.base_js_heap_broker_test_base.broker(),
            );
            check_eq!(node1, node2, c"node1 == node2");
            check_eq!(node1, node3, c"node1 == node3");
        }
    }
}

pub static JS_CONSTANT_CACHE_TEST_HEAP_NUMBERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_constant_cache_test_heap_numbers_test_test_info() {
    *JS_CONSTANT_CACHE_TEST_HEAP_NUMBERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JSConstantCacheTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"HeapNumbers".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    188,
                ))
                .0,
            ),
            get_type_id_test_with_native_context_and_zone(),
            SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(),
                188,
            ),
            SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(),
                188,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJSConstantCacheTestHeapNumbersTest>(
                    TestFactoryImpl::<JSConstantCacheTestHeapNumbersTest>::new_js_constant_cache_test_heap_numbers_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl JSConstantCacheTestHeapNumbersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JS_CONSTANT_CACHE_TEST_HEAP_NUMBERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSConstantCacheTestHeapNumbersTestVtable {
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
pub struct JSConstantCacheTestOddballHandleTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSConstantCacheTestOddballHandleTest, base: TestWithNativeContextAndZone);

impl JSConstantCacheTestOddballHandleTest {
    pub unsafe fn test_body(&self) {
        rt::object!(t = JSConstantCacheTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        let _cmp = cmp_eq_impl_t_node_node(
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).undefined_constant(),
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).constant_no_hole_object_ref(
                t.base_js_heap_broker_test_base.broker().undefined_value().base,
                t.base_js_heap_broker_test_base.broker(),
            ),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"T.UndefinedConstant() == T.ConstantNoHole(T.broker()->undefined_value(), T.broker())"
        );
        let _cmp = cmp_eq_impl_t_node_node(
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).true_constant(),
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).constant_no_hole_object_ref(
                t.base_js_heap_broker_test_base.broker().true_value().base,
                t.base_js_heap_broker_test_base.broker(),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"T.TrueConstant() == T.ConstantNoHole(T.broker()->true_value(), T.broker())");
        let _cmp = cmp_eq_impl_t_node_node(
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).false_constant(),
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).constant_no_hole_object_ref(
                t.base_js_heap_broker_test_base.broker().false_value().base,
                t.base_js_heap_broker_test_base.broker(),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"T.FalseConstant() == T.ConstantNoHole(T.broker()->false_value(), T.broker())");
        let _cmp = cmp_eq_impl_t_node_node(
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).null_constant(),
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).constant_no_hole_object_ref(
                t.base_js_heap_broker_test_base.broker().null_value().base,
                t.base_js_heap_broker_test_base.broker(),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"T.NullConstant() == T.ConstantNoHole(T.broker()->null_value(), T.broker())");
        let _cmp = cmp_eq_impl_t_node_node(
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).nan_constant(),
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).constant_no_hole_object_ref(
                t.base_js_heap_broker_test_base.broker().nan_value().base.base,
                t.base_js_heap_broker_test_base.broker(),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"T.NaNConstant() == T.ConstantNoHole(T.broker()->nan_value(), T.broker())");
    }
}

pub static JS_CONSTANT_CACHE_TEST_ODDBALL_HANDLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_constant_cache_test_oddball_handle_test_test_info() {
    *JS_CONSTANT_CACHE_TEST_ODDBALL_HANDLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSConstantCacheTest".p(), rt::zeroed!(allocator<i8>))).0), c"OddballHandle".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 203)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), 203), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), 203), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSConstantCacheTestOddballHandleTest>(TestFactoryImpl::<JSConstantCacheTestOddballHandleTest>::new_js_constant_cache_test_oddball_handle_test())).0).release().cast())
    };
}

impl JSConstantCacheTestOddballHandleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CONSTANT_CACHE_TEST_ODDBALL_HANDLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSConstantCacheTestOddballHandleTestVtable {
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
pub struct JSConstantCacheTestOddballValuesTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSConstantCacheTestOddballValuesTest, base: TestWithNativeContextAndZone);

impl JSConstantCacheTestOddballValuesTest {
    pub unsafe fn test_body(&self) {
        rt::object!(t = JSConstantCacheTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        let _cmp = cmp_eq_impl_tagged_heap_object(
            t.factory().undefined_value().deref(),
            t.handle(rt::base_after!(t, JSCacheTesterHelper, JSGraph).undefined_constant().to_node_ptr())
                .deref_heap_object(),
        );
        rt::check!(_cmp, v8_fatal, c"*T.factory()->undefined_value() == *T.handle(T.UndefinedConstant())");
        let _cmp = cmp_eq_impl_tagged_heap_object(
            t.factory().the_hole_value().deref(),
            t.handle(rt::base_after!(t, JSCacheTesterHelper, JSGraph).the_hole_constant().to_node_ptr())
                .deref_heap_object(),
        );
        rt::check!(_cmp, v8_fatal, c"*T.factory()->the_hole_value() == *T.handle(T.TheHoleConstant())");
        let _cmp = cmp_eq_impl_tagged_heap_object(
            t.factory().true_value().deref(),
            t.handle(rt::base_after!(t, JSCacheTesterHelper, JSGraph).true_constant().to_node_ptr())
                .deref_heap_object(),
        );
        rt::check!(_cmp, v8_fatal, c"*T.factory()->true_value() == *T.handle(T.TrueConstant())");
        let _cmp = cmp_eq_impl_tagged_heap_object(
            t.factory().false_value().deref(),
            t.handle(rt::base_after!(t, JSCacheTesterHelper, JSGraph).false_constant().to_node_ptr())
                .deref_heap_object(),
        );
        rt::check!(_cmp, v8_fatal, c"*T.factory()->false_value() == *T.handle(T.FalseConstant())");
        let _cmp = cmp_eq_impl_tagged_heap_object(
            t.factory().null_value().deref(),
            t.handle(rt::base_after!(t, JSCacheTesterHelper, JSGraph).null_constant().to_node_ptr())
                .deref_heap_object(),
        );
        rt::check!(_cmp, v8_fatal, c"*T.factory()->null_value() == *T.handle(T.NullConstant())");
    }
}

pub static JS_CONSTANT_CACHE_TEST_ODDBALL_VALUES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_constant_cache_test_oddball_values_test_test_info() {
    *JS_CONSTANT_CACHE_TEST_ODDBALL_VALUES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSConstantCacheTest".p(), rt::zeroed!(allocator<i8>))).0), c"OddballValues".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 218)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), 218), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), 218), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSConstantCacheTestOddballValuesTest>(TestFactoryImpl::<JSConstantCacheTestOddballValuesTest>::new_js_constant_cache_test_oddball_values_test())).0).release().cast())
    };
}

impl JSConstantCacheTestOddballValuesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CONSTANT_CACHE_TEST_ODDBALL_VALUES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSConstantCacheTestOddballValuesTestVtable {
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
pub struct JSConstantCacheTestExternalReferencesTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSConstantCacheTestExternalReferencesTest, base: TestWithNativeContextAndZone);

impl JSConstantCacheTestExternalReferencesTest {
    pub unsafe fn test_body(&self) {
        // TODO(titzer): test canonicalization of external references.
    }
}

pub static JS_CONSTANT_CACHE_TEST_EXTERNAL_REFERENCES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_constant_cache_test_external_references_test_test_info() {
    *JS_CONSTANT_CACHE_TEST_EXTERNAL_REFERENCES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSConstantCacheTest".p(), rt::zeroed!(allocator<i8>))).0), c"ExternalReferences".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 228)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), 228), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), 228), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSConstantCacheTestExternalReferencesTest>(TestFactoryImpl::<JSConstantCacheTestExternalReferencesTest>::new_js_constant_cache_test_external_references_test())).0).release().cast())
    };
}

impl JSConstantCacheTestExternalReferencesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CONSTANT_CACHE_TEST_EXTERNAL_REFERENCES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSConstantCacheTestExternalReferencesTestVtable {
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

pub unsafe fn contains(nodes: Ptr<NodeVector>, n: Ptr<Node>) -> bool {
    for i in 0..nodes.size() {
        if *nodes.at_mut(i) == n {
            return true;
        }
    }
    false
}

pub unsafe fn check_get_cached_nodes_contains(t: Ptr<JSConstantCacheTester>, n: Ptr<Node>) {
    let mut nodes = NodeVector::new(t.main_zone());
    rt::base_after!(t, JSCacheTesterHelper, JSGraph).get_cached_nodes(nodes.p());
    check!(contains(nodes.p(), n), c"Contains(&nodes, n)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstantCacheTestJSGraphGetCachedNodes1Test {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSConstantCacheTestJSGraphGetCachedNodes1Test, base: TestWithNativeContextAndZone);

impl JSConstantCacheTestJSGraphGetCachedNodes1Test {
    pub unsafe fn test_body(&self) {
        rt::object!(t = JSConstantCacheTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        check_get_cached_nodes_contains(
            t,
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).true_constant().to_node_ptr(),
        );
        check_get_cached_nodes_contains(
            t,
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).undefined_constant().to_node_ptr(),
        );
        check_get_cached_nodes_contains(
            t,
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).the_hole_constant().to_node_ptr(),
        );
        check_get_cached_nodes_contains(
            t,
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).true_constant().to_node_ptr(),
        );
        check_get_cached_nodes_contains(
            t,
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).false_constant().to_node_ptr(),
        );
        check_get_cached_nodes_contains(
            t,
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).null_constant().to_node_ptr(),
        );
        check_get_cached_nodes_contains(
            t,
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).zero_constant().to_node_ptr(),
        );
        check_get_cached_nodes_contains(
            t,
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).one_constant().to_node_ptr(),
        );
        check_get_cached_nodes_contains(
            t,
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).nan_constant().to_node_ptr(),
        );
    }
}

pub static JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_constant_cache_test_js_graph_get_cached_nodes1_test_test_info() {
    *JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSConstantCacheTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSGraph_GetCachedNodes1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 245)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), 245), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), 245), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSConstantCacheTestJSGraphGetCachedNodes1Test>(TestFactoryImpl::<JSConstantCacheTestJSGraphGetCachedNodes1Test>::new_js_constant_cache_test_js_graph_get_cached_nodes1_test())).0).release().cast())
    };
}

impl JSConstantCacheTestJSGraphGetCachedNodes1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSConstantCacheTestJSGraphGetCachedNodes1TestVtable {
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
pub struct JSConstantCacheTestJSGraphGetCachedNodesInt32Test {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSConstantCacheTestJSGraphGetCachedNodesInt32Test, base: TestWithNativeContextAndZone);

impl JSConstantCacheTestJSGraphGetCachedNodesInt32Test {
    pub unsafe fn test_body(&self) {
        rt::object!(t = JSConstantCacheTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        let mut constants: [i32; 41] = [
            0, 1, 1, 1, 1, 2, 3, 4, 11, 12, 13, 14, 55, -55, -44, -33, -22, -11, 16, 16, 17, 17, 18, 18, 19, 19, 20,
            20, 21, 21, 22, 23, 24, 25, 15, 30, 31, 45, 46, 47, 48,
        ];
        let mut i: usize = 0;
        while i < arraysize!(constants) {
            let count_before = rt::base_after!(t, JSCacheTesterHelper, MachineGraph).graph().node_count();
            let mut nodes_before = NodeVector::new(t.main_zone());
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).get_cached_nodes(nodes_before.p());
            let n = rt::base_after!(t, JSCacheTesterHelper, MachineGraph)
                .int32_constant(*constants.p().cast::<i32>().add(i));
            if (n.id() as usize) < count_before {
                // An old ID indicates a cached node. It should have been in the set.
                check!(contains(nodes_before.p(), n), c"Contains(&nodes_before, n)");
            }
            // Old or new, it should be in the cached set afterwards.
            check_get_cached_nodes_contains(t, n);
            i += 1;
        }
    }
}

pub static JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_INT32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_constant_cache_test_js_graph_get_cached_nodes_int32_test_test_info() {
    *JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_INT32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSConstantCacheTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSGraph_GetCachedNodes_int32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 258)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), 258), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), 258), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSConstantCacheTestJSGraphGetCachedNodesInt32Test>(TestFactoryImpl::<JSConstantCacheTestJSGraphGetCachedNodesInt32Test>::new_js_constant_cache_test_js_graph_get_cached_nodes_int32_test())).0).release().cast())
    };
}

impl JSConstantCacheTestJSGraphGetCachedNodesInt32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_INT32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSConstantCacheTestJSGraphGetCachedNodesInt32TestVtable {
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
pub struct JSConstantCacheTestJSGraphGetCachedNodesFloat64Test {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSConstantCacheTestJSGraphGetCachedNodesFloat64Test, base: TestWithNativeContextAndZone);

impl JSConstantCacheTestJSGraphGetCachedNodesFloat64Test {
    pub unsafe fn test_body(&self) {
        rt::object!(t = JSConstantCacheTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        let mut constants: [f64; 22] = [
            0.0, 11.1, 12.2, 13.0, 14.0, 55.5, -55.5, -44.4, -33.0, -22.0, -11.0, 0.0, 11.1, 11.1, 12.3, 12.3, 11.0,
            11.0, -33.3, -33.3, -22.0, -11.0,
        ];
        let mut i: usize = 0;
        while i < arraysize!(constants) {
            let count_before = rt::base_after!(t, JSCacheTesterHelper, MachineGraph).graph().node_count();
            let mut nodes_before = NodeVector::new(t.main_zone());
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).get_cached_nodes(nodes_before.p());
            let n = rt::base_after!(t, JSCacheTesterHelper, MachineGraph)
                .float64_constant(*constants.p().cast::<f64>().add(i));
            if (n.id() as usize) < count_before {
                // An old ID indicates a cached node. It should have been in the set.
                check!(contains(nodes_before.p(), n), c"Contains(&nodes_before, n)");
            }
            // Old or new, it should be in the cached set afterwards.
            check_get_cached_nodes_contains(t, n);
            i += 1;
        }
    }
}

pub static JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_FLOAT64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_constant_cache_test_js_graph_get_cached_nodes_float64_test_test_info() {
    *JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_FLOAT64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSConstantCacheTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSGraph_GetCachedNodes_float64".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 280)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), 280), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), 280), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSConstantCacheTestJSGraphGetCachedNodesFloat64Test>(TestFactoryImpl::<JSConstantCacheTestJSGraphGetCachedNodesFloat64Test>::new_js_constant_cache_test_js_graph_get_cached_nodes_float64_test())).0).release().cast())
    };
}

impl JSConstantCacheTestJSGraphGetCachedNodesFloat64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_FLOAT64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSConstantCacheTestJSGraphGetCachedNodesFloat64TestVtable {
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
pub struct JSConstantCacheTestJSGraphGetCachedNodesInt64Test {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSConstantCacheTestJSGraphGetCachedNodesInt64Test, base: TestWithNativeContextAndZone);

impl JSConstantCacheTestJSGraphGetCachedNodesInt64Test {
    pub unsafe fn test_body(&self) {
        rt::object!(t = JSConstantCacheTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        let mut constants: [i32; 27] = [
            0, 11, 12, 13, 14, 55, -55, -44, -33, -22, -11, 16, 16, 17, 17, 18, 18, 19, 19, 20, 20, 21, 21, 22, 23, 24,
            25,
        ];
        let mut i: usize = 0;
        while i < arraysize!(constants) {
            let count_before = rt::base_after!(t, JSCacheTesterHelper, MachineGraph).graph().node_count();
            let mut nodes_before = NodeVector::new(t.main_zone());
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).get_cached_nodes(nodes_before.p());
            let n = rt::base_after!(t, JSCacheTesterHelper, MachineGraph)
                .int64_constant(*constants.p().cast::<i32>().add(i) as isize);
            if (n.id() as usize) < count_before {
                // An old ID indicates a cached node. It should have been in the set.
                check!(contains(nodes_before.p(), n), c"Contains(&nodes_before, n)");
            }
            // Old or new, it should be in the cached set afterwards.
            check_get_cached_nodes_contains(t, n);
            i += 1;
        }
    }
}

pub static JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_INT64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_constant_cache_test_js_graph_get_cached_nodes_int64_test_test_info() {
    *JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_INT64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSConstantCacheTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSGraph_GetCachedNodes_int64".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 301)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), 301), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), 301), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSConstantCacheTestJSGraphGetCachedNodesInt64Test>(TestFactoryImpl::<JSConstantCacheTestJSGraphGetCachedNodesInt64Test>::new_js_constant_cache_test_js_graph_get_cached_nodes_int64_test())).0).release().cast())
    };
}

impl JSConstantCacheTestJSGraphGetCachedNodesInt64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_INT64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSConstantCacheTestJSGraphGetCachedNodesInt64TestVtable {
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
pub struct JSConstantCacheTestJSGraphGetCachedNodesNumberTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSConstantCacheTestJSGraphGetCachedNodesNumberTest, base: TestWithNativeContextAndZone);

impl JSConstantCacheTestJSGraphGetCachedNodesNumberTest {
    pub unsafe fn test_body(&self) {
        rt::object!(t = JSConstantCacheTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        let mut constants: [f64; 22] = [
            0.0, 11.1, 12.2, 13.0, 14.0, 55.5, -55.5, -44.4, -33.0, -22.0, -11.0, 0.0, 11.1, 11.1, 12.3, 12.3, 11.0,
            11.0, -33.3, -33.3, -22.0, -11.0,
        ];
        let mut i: usize = 0;
        while i < arraysize!(constants) {
            let count_before = rt::base_after!(t, JSCacheTesterHelper, MachineGraph).graph().node_count();
            let mut nodes_before = NodeVector::new(t.main_zone());
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).get_cached_nodes(nodes_before.p());
            let n =
                rt::base_after!(t, JSCacheTesterHelper, JSGraph).constant_no_hole(*constants.p().cast::<f64>().add(i));
            if (n.id() as usize) < count_before {
                // An old ID indicates a cached node. It should have been in the set.
                check!(contains(nodes_before.p(), n), c"Contains(&nodes_before, n)");
            }
            // Old or new, it should be in the cached set afterwards.
            check_get_cached_nodes_contains(t, n);
            i += 1;
        }
    }
}

pub static JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_NUMBER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_constant_cache_test_js_graph_get_cached_nodes_number_test_test_info() {
    *JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_NUMBER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSConstantCacheTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSGraph_GetCachedNodes_number".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 322)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), 322), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), 322), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSConstantCacheTestJSGraphGetCachedNodesNumberTest>(TestFactoryImpl::<JSConstantCacheTestJSGraphGetCachedNodesNumberTest>::new_js_constant_cache_test_js_graph_get_cached_nodes_number_test())).0).release().cast())
    };
}

impl JSConstantCacheTestJSGraphGetCachedNodesNumberTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_NUMBER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSConstantCacheTestJSGraphGetCachedNodesNumberTestVtable {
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
pub struct JSConstantCacheTestJSGraphGetCachedNodesExternalTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSConstantCacheTestJSGraphGetCachedNodesExternalTest, base: TestWithNativeContextAndZone);

impl JSConstantCacheTestJSGraphGetCachedNodesExternalTest {
    pub unsafe fn test_body(&self) {
        rt::object!(t = JSConstantCacheTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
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
            let count_before = rt::base_after!(t, JSCacheTesterHelper, MachineGraph).graph().node_count();
            let mut nodes_before = NodeVector::new(t.main_zone());
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).get_cached_nodes(nodes_before.p());
            let n = rt::base_after!(t, JSCacheTesterHelper, MachineGraph)
                .external_constant(*constants.p().cast::<ExternalReference>().add(i));
            if (n.id() as usize) < count_before {
                // An old ID indicates a cached node. It should have been in the set.
                check!(contains(nodes_before.p(), n), c"Contains(&nodes_before, n)");
            }
            // Old or new, it should be in the cached set afterwards.
            check_get_cached_nodes_contains(t, n);
            i += 1;
        }
    }
}

pub static JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_EXTERNAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_constant_cache_test_js_graph_get_cached_nodes_external_test_test_info() {
    *JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_EXTERNAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSConstantCacheTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSGraph_GetCachedNodes_external".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 343)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), 343), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), 343), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSConstantCacheTestJSGraphGetCachedNodesExternalTest>(TestFactoryImpl::<JSConstantCacheTestJSGraphGetCachedNodesExternalTest>::new_js_constant_cache_test_js_graph_get_cached_nodes_external_test())).0).release().cast())
    };
}

impl JSConstantCacheTestJSGraphGetCachedNodesExternalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_EXTERNAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSConstantCacheTestJSGraphGetCachedNodesExternalTestVtable {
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
pub struct JSConstantCacheTestJSGraphGetCachedNodesTogetherTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSConstantCacheTestJSGraphGetCachedNodesTogetherTest, base: TestWithNativeContextAndZone);

impl JSConstantCacheTestJSGraphGetCachedNodesTogetherTest {
    pub unsafe fn test_body(&self) {
        rt::object!(t = JSConstantCacheTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        let mut constants: [Ptr<Node>; 18] = [
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).true_constant().to_node_ptr(),
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).undefined_constant().to_node_ptr(),
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).the_hole_constant().to_node_ptr(),
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).true_constant().to_node_ptr(),
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).false_constant().to_node_ptr(),
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).null_constant().to_node_ptr(),
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).zero_constant().to_node_ptr(),
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).one_constant().to_node_ptr(),
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).nan_constant().to_node_ptr(),
            rt::base_after!(t, JSCacheTesterHelper, MachineGraph).int32_constant(0),
            rt::base_after!(t, JSCacheTesterHelper, MachineGraph).int32_constant(1),
            rt::base_after!(t, JSCacheTesterHelper, MachineGraph).int64_constant(-2),
            rt::base_after!(t, JSCacheTesterHelper, MachineGraph).int64_constant(-4),
            rt::base_after!(t, JSCacheTesterHelper, MachineGraph).float64_constant(0.9),
            rt::base_after!(t, JSCacheTesterHelper, MachineGraph).float64_constant(f64::INFINITY),
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).constant_no_hole(0.99),
            rt::base_after!(t, JSCacheTesterHelper, JSGraph).constant_no_hole(1.11),
            rt::base_after!(t, JSCacheTesterHelper, MachineGraph)
                .external_constant(ExternalReference::address_of_one_half()),
        ];
        let mut nodes = NodeVector::new(t.main_zone());
        rt::base_after!(t, JSCacheTesterHelper, JSGraph).get_cached_nodes(nodes.p());
        for i in 0..arraysize!(constants) {
            check!(contains(nodes.p(), *constants.p().cast::<Ptr<Node>>().add(i)), c"Contains(&nodes, constants[i])");
        }
    }
}

pub static JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_TOGETHER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_constant_cache_test_js_graph_get_cached_nodes_together_test_test_info() {
    *JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_TOGETHER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSConstantCacheTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSGraph_GetCachedNodes_together".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 369)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), 369), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-constant-cache-unittest.cc".p(), 369), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSConstantCacheTestJSGraphGetCachedNodesTogetherTest>(TestFactoryImpl::<JSConstantCacheTestJSGraphGetCachedNodesTogetherTest>::new_js_constant_cache_test_js_graph_get_cached_nodes_together_test())).0).release().cast())
    };
}

impl JSConstantCacheTestJSGraphGetCachedNodesTogetherTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_CONSTANT_CACHE_TEST_JS_GRAPH_GET_CACHED_NODES_TOGETHER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JSConstantCacheTestJSGraphGetCachedNodesTogetherTestVtable {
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
