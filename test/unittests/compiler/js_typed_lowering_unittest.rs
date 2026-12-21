// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/js-typed-lowering-unittest.cc

use std::ptr;
use crate::lib::math::isnan_f64;
use crate::lib::memory::{
    UniquePtrJSTypedLoweringTestJSAddWithStringTest, UniquePtrJSTypedLoweringTestJSHasContextExtensionTest,
    UniquePtrJSTypedLoweringTestJSLoadContextNoCellTest, UniquePtrJSTypedLoweringTestJSLoadNamedStringLengthTest,
    UniquePtrJSTypedLoweringTestJSShiftLeftWithSigned32AndConstantTest,
    UniquePtrJSTypedLoweringTestJSShiftLeftWithSigned32AndUnsigned32Test,
    UniquePtrJSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndConstantTest,
    UniquePtrJSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndUnsigned32Test,
    UniquePtrJSTypedLoweringTestJSShiftRightWithSigned32AndConstantTest,
    UniquePtrJSTypedLoweringTestJSShiftRightWithSigned32AndUnsigned32Test,
    UniquePtrJSTypedLoweringTestJSStoreContextNoCellTest, UniquePtrJSTypedLoweringTestJSStrictEqualWithTheHoleTest,
    UniquePtrJSTypedLoweringTestJSStrictEqualWithUniqueTest, UniquePtrJSTypedLoweringTestJSToNameWithAnyTest,
    UniquePtrJSTypedLoweringTestJSToNameWithStringTest, UniquePtrJSTypedLoweringTestJSToNameWithSymbolTest,
    UniquePtrJSTypedLoweringTestJSToNumberWithPlainPrimitiveTest, UniquePtrJSTypedLoweringTestJSToObjectWithAnyTest,
    UniquePtrJSTypedLoweringTestJSToObjectWithReceiverTest, UniquePtrJSTypedLoweringTestJSToStringWithBooleanTest,
    UniquePtrJSTypedLoweringTesterTestAddNumber1Test, UniquePtrJSTypedLoweringTesterTestEqualityForNumbersTest,
    UniquePtrJSTypedLoweringTesterTestInt32AddNarrowingTest, UniquePtrJSTypedLoweringTesterTestInt32BinopEffectsTest,
    UniquePtrJSTypedLoweringTesterTestInt32BitwiseBinopsTest, UniquePtrJSTypedLoweringTesterTestInt32BitwiseShiftsTest,
    UniquePtrJSTypedLoweringTesterTestInt32ComparisonsTest, UniquePtrJSTypedLoweringTesterTestJSToNumber1Test,
    UniquePtrJSTypedLoweringTesterTestJSToNumberOfConstantTest,
    UniquePtrJSTypedLoweringTesterTestJSToNumberOfNumberOrOtherPrimitiveTest,
    UniquePtrJSTypedLoweringTesterTestJSToNumberReplacementTest, UniquePtrJSTypedLoweringTesterTestJSToString1Test,
    UniquePtrJSTypedLoweringTesterTestJSToStringReplacementTest,
    UniquePtrJSTypedLoweringTesterTestMixedComparison1Test, UniquePtrJSTypedLoweringTesterTestNumberBinopsTest,
    UniquePtrJSTypedLoweringTesterTestNumberComparisonTest,
    UniquePtrJSTypedLoweringTesterTestRemovePureNumberBinopEffectsTest,
    UniquePtrJSTypedLoweringTesterTestRemoveToNumberEffectsTest,
    UniquePtrJSTypedLoweringTesterTestStrictEqualityForRefEqualTypesTest,
    UniquePtrJSTypedLoweringTesterTestStrictEqualityForUniqueTest, UniquePtrJSTypedLoweringTesterTestStringBinopsTest,
    UniquePtrJSTypedLoweringTesterTestStringComparisonTest, UniquePtrJSTypedLoweringTesterTestStringEqualityTest,
    allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, check_eq, check_lt, check_ne, v8_fatal};
use crate::src::base::macros::arraysize;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::{BranchSemantics, CommonOperatorBuilder, SparseInputMask, heap_constant_of};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame_states::{FrameStateType, OutputFrameStateCombine};
use crate::src::compiler::graph_reducer::{GraphReducer, Reduction};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_operator::{JSOperator, JSOperatorBuilder};
use crate::src::compiler::js_typed_lowering::JSTypedLowering;
use crate::src::compiler::machine_operator::{AlignmentRequirements, MachineOperatorBuilder};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{OpEqualToF64, OpHashF64, Operator, op_parameter};
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::compiler::simplified_operator::{FieldAccess, SimplifiedOperatorBuilder};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_typer::{Typer, TyperFlag};
use crate::src::compiler::turbofan_types::Type;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::numbers::conversions::{fast_d2_i, fast_d2_ui};
use crate::src::objects::contexts::ContextField;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::type_hints::CompareOperationHint;
use crate::src::utils::utils::{BytecodeOffset, FeedbackSlot};
use crate::src::zone::zone::Zone;
use crate::test_::unittests::compiler::graph_unittest::TypedGraphTest;
use crate::test_::unittests::compiler::js_heap_broker_base::JSHeapBrokerTestBase;
use crate::test_::unittests::compiler::node_test_utils::{
    is_heap_constant, is_load_field, is_number_constant, is_number_shift_left, is_number_shift_right,
    is_number_shift_right_logical, is_phi, is_plain_primitive_to_number, is_reference_equal, is_select, is_store_field,
    is_string_concat, is_string_length,
};
use crate::test_::unittests::copies::lib::tuple::TupleF64;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_heap_object_heap_object;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_js_typed_lowering_test, get_type_id_test_with_native_context_and_zone,
};
use crate::test_::unittests::test_utils::{TestWithIsolate, TestWithNativeContext, TestWithNativeContextAndZone};
use crate::testing::gmock_support::bit_eq;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    AnythingMatcher, N__STATIC, PredicateFormatterFromMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_false_2, assert_true, expect_eq_5,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub static INDICES: rt::Const<[usize; 5]> = rt::Const::new([0, 1, 42, 100, 1024]);

pub static JS_TYPES: rt::Late<[Type; 6]> = rt::Late::zeroed();

pub unsafe fn start_js_types() {
    *JS_TYPES.start().m() =
        [Type::undefined(), Type::null(), Type::boolean(), Type::number(), Type::string(), Type::object()];
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTest {
    pub base: TypedGraphTest,
    pub javascript: JSOperatorBuilder,
    pub deps: CompilationDependencies,
}

rt::derives!(JSTypedLoweringTest, base: TypedGraphTest);

impl JSTypedLoweringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TypedGraphTest::construct(self, 3);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JS_TYPED_LOWERING_TEST_VTABLE));
        self.javascript.construct(self.zone());
        self.deps.construct(self.broker(), self.zone());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JS_TYPED_LOWERING_TEST_VTABLE));
        self.deps.destroy();
        TypedGraphTest::destroy(self);
    }

    #[inline]
    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        rt::local!(
            machine = MachineOperatorBuilder::construct(
                self.zone(),
                MachineType::PointerRepresentation(),
                MachineOperatorBuilder::NO_FLAGS,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        rt::local!(simplified = SimplifiedOperatorBuilder::construct(self.zone()));
        rt::object!(
            jsgraph = JSGraph::construct(
                TestWithNativeContext::isolate(self),
                self.graph(),
                self.common(),
                self.javascript(),
                simplified,
                machine
            )
        );
        rt::object!(
            graph_reducer = GraphReducer::construct(
                self.zone(),
                self.graph(),
                self.tick_counter(),
                self.broker(),
                Ptr::null(),
                Ptr::null()
            )
        );
        rt::local!(reducer = JSTypedLowering::construct(graph_reducer.cast(), jsgraph, self.broker(), self.zone()));
        reducer.reduce(node)
    }

    #[inline]
    pub unsafe fn javascript(&self) -> Ptr<JSOperatorBuilder> { self.javascript.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_VTABLE: rt::Const<(rt::VTable<JSTypedLoweringTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: JSTypedLoweringTestVtable {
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

// -----------------------------------------------------------------------------
// JSToName

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSToNameWithStringTest {
    pub base: JSTypedLoweringTest,
}

rt::derives!(JSTypedLoweringTestJSToNameWithStringTest, base: JSTypedLoweringTest);

impl JSTypedLoweringTestJSToNameWithStringTest {
    pub unsafe fn test_body(&self) {
        let input = self.parameter_type(Type::string(), 0);
        let context = self.parameter_type(Type::any(), 1);
        let effect = self.graph().start();
        let control = self.graph().start();
        let r = self.reduce(self.graph().new_node_with_5_nodes(
            self.javascript().to_name(),
            input,
            context,
            self.empty_frame_state(),
            effect,
            control,
        ));
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-typed-lowering-unittest.cc", c"r.Changed()", 84);
        expect_eq_5!(
            input.p(),
            Ptr::to(&mut r.replacement()),
            c"input",
            c"r.replacement()",
            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc",
            85
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSToNameWithString".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 77)).0), get_type_id_js_typed_lowering_test(), SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 77), SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 77), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTestJSToNameWithStringTest>(TestFactoryImpl::<JSTypedLoweringTestJSToNameWithStringTest>::new_js_typed_lowering_test_js_to_name_with_string_test())).0).release().cast())
    };
}

impl JSTypedLoweringTestJSToNameWithStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSTypedLoweringTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TEST_JS_TO_NAME_WITH_STRING_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // JSToName
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSTypedLoweringTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSToNameWithStringTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSToNameWithStringTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSToNameWithStringTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSToNameWithStringTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSToNameWithStringTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSToNameWithStringTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTestJSToNameWithStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_TO_NAME_WITH_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSToNameWithStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTestJSToNameWithStringTestVtable {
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
pub struct JSTypedLoweringTestJSToNameWithSymbolTest {
    pub base: JSTypedLoweringTest,
}

rt::derives!(JSTypedLoweringTestJSToNameWithSymbolTest, base: JSTypedLoweringTest);

impl JSTypedLoweringTestJSToNameWithSymbolTest {
    pub unsafe fn test_body(&self) {
        let input = self.parameter_type(Type::symbol(), 0);
        let context = self.parameter_type(Type::any(), 1);
        let effect = self.graph().start();
        let control = self.graph().start();
        let r = self.reduce(self.graph().new_node_with_5_nodes(
            self.javascript().to_name(),
            input,
            context,
            self.empty_frame_state(),
            effect,
            control,
        ));
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-typed-lowering-unittest.cc", c"r.Changed()", 95);
        expect_eq_5!(
            input.p(),
            Ptr::to(&mut r.replacement()),
            c"input",
            c"r.replacement()",
            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc",
            96
        );
    }
}

pub static JS_TYPED_LOWERING_TEST_JS_TO_NAME_WITH_SYMBOL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_to_name_with_symbol_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_TO_NAME_WITH_SYMBOL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSToNameWithSymbol".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 88)).0), get_type_id_js_typed_lowering_test(), SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 88), SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 88), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTestJSToNameWithSymbolTest>(TestFactoryImpl::<JSTypedLoweringTestJSToNameWithSymbolTest>::new_js_typed_lowering_test_js_to_name_with_symbol_test())).0).release().cast())
    };
}

impl JSTypedLoweringTestJSToNameWithSymbolTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSTypedLoweringTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TEST_JS_TO_NAME_WITH_SYMBOL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSTypedLoweringTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSToNameWithSymbolTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSToNameWithSymbolTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSToNameWithSymbolTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSToNameWithSymbolTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSToNameWithSymbolTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSToNameWithSymbolTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTestJSToNameWithSymbolTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_TO_NAME_WITH_SYMBOL_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSToNameWithSymbolTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTestJSToNameWithSymbolTestVtable {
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
pub struct JSTypedLoweringTestJSToNameWithAnyTest {
    pub base: JSTypedLoweringTest,
}

rt::derives!(JSTypedLoweringTestJSToNameWithAnyTest, base: JSTypedLoweringTest);

impl JSTypedLoweringTestJSToNameWithAnyTest {
    pub unsafe fn test_body(&self) {
        let input = self.parameter_type(Type::any(), 0);
        let context = self.parameter_type(Type::any(), 1);
        let effect = self.graph().start();
        let control = self.graph().start();
        let r = self.reduce(self.graph().new_node_with_5_nodes(
            self.javascript().to_name(),
            input,
            context,
            self.empty_frame_state(),
            effect,
            control,
        ));
        assert_false_2!(
            r.changed(),
            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc",
            c"r.Changed()",
            106
        );
    }
}

pub static JS_TYPED_LOWERING_TEST_JS_TO_NAME_WITH_ANY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_to_name_with_any_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_TO_NAME_WITH_ANY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSToNameWithAny".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 99)).0), get_type_id_js_typed_lowering_test(), SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 99), SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 99), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTestJSToNameWithAnyTest>(TestFactoryImpl::<JSTypedLoweringTestJSToNameWithAnyTest>::new_js_typed_lowering_test_js_to_name_with_any_test())).0).release().cast())
    };
}

impl JSTypedLoweringTestJSToNameWithAnyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSTypedLoweringTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TEST_JS_TO_NAME_WITH_ANY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSTypedLoweringTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSToNameWithAnyTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSToNameWithAnyTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSToNameWithAnyTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSToNameWithAnyTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSToNameWithAnyTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSToNameWithAnyTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTestJSToNameWithAnyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_TO_NAME_WITH_ANY_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSToNameWithAnyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTestJSToNameWithAnyTestVtable {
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

// -----------------------------------------------------------------------------
// JSToNumber

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSToNumberWithPlainPrimitiveTest {
    pub base: JSTypedLoweringTest,
}

rt::derives!(JSTypedLoweringTestJSToNumberWithPlainPrimitiveTest, base: JSTypedLoweringTest);

impl JSTypedLoweringTestJSToNumberWithPlainPrimitiveTest {
    pub unsafe fn test_body(&self) {
        let input = self.parameter_type(Type::plain_primitive(), 0);
        let context = self.parameter_type(Type::any(), 1);
        let effect = self.graph().start();
        let control = self.graph().start();
        let r = self.reduce(self.graph().new_node_with_5_nodes(
            self.javascript().to_number(),
            input,
            context,
            self.empty_frame_state(),
            effect,
            control,
        ));
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-typed-lowering-unittest.cc", c"r.Changed()", 120);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(input));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_plain_primitive_to_number(t));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_3 = make_predicate_formatter_from_matcher(t_2)
            );
            t_3.call(gtest_ar.p(), c"r.replacement()".p(), Ptr::to(&mut r.replacement()));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(),
                    121,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JS_TYPED_LOWERING_TEST_JS_TO_NUMBER_WITH_PLAIN_PRIMITIVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_to_number_with_plain_primitive_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_TO_NUMBER_WITH_PLAIN_PRIMITIVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSToNumberWithPlainPrimitive".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 112)).0), get_type_id_js_typed_lowering_test(), SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 112), SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 112), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTestJSToNumberWithPlainPrimitiveTest>(TestFactoryImpl::<JSTypedLoweringTestJSToNumberWithPlainPrimitiveTest>::new_js_typed_lowering_test_js_to_number_with_plain_primitive_test())).0).release().cast())
    };
}

impl JSTypedLoweringTestJSToNumberWithPlainPrimitiveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSTypedLoweringTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TEST_JS_TO_NUMBER_WITH_PLAIN_PRIMITIVE_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // JSToNumber
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSTypedLoweringTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSToNumberWithPlainPrimitiveTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSToNumberWithPlainPrimitiveTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSToNumberWithPlainPrimitiveTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSToNumberWithPlainPrimitiveTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSToNumberWithPlainPrimitiveTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSToNumberWithPlainPrimitiveTest),
    pub setup:
        unsafe fn(*mut JSTypedLoweringTestJSToNumberWithPlainPrimitiveTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_TO_NUMBER_WITH_PLAIN_PRIMITIVE_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSToNumberWithPlainPrimitiveTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTestJSToNumberWithPlainPrimitiveTestVtable {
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

// -----------------------------------------------------------------------------
// JSToObject

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSToObjectWithAnyTest {
    pub base: JSTypedLoweringTest,
}

rt::derives!(JSTypedLoweringTestJSToObjectWithAnyTest, base: JSTypedLoweringTest);

impl JSTypedLoweringTestJSToObjectWithAnyTest {
    pub unsafe fn test_body(&self) {
        let input = self.parameter_type(Type::any(), 0);
        let context = self.parameter_type(Type::any(), 1);
        let frame_state = self.empty_frame_state();
        let effect = self.graph().start();
        let control = self.graph().start();
        let r = self.reduce(self.graph().new_node_with_5_nodes(
            self.javascript().to_object(),
            input,
            context,
            frame_state,
            effect,
            control,
        ));
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-typed-lowering-unittest.cc", c"r.Changed()", 137);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(
                Matcher<MachineRepresentation>,
                t = <Matcher<MachineRepresentation>>::construct_from_value(MachineRepresentation::Tagged)
            );
            rt::object!(
                Matcher<Ptr<Node>>,
                t_2 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(N__STATIC.p())
            );
            rt::object!(
                Matcher<Ptr<Node>>,
                t_3 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(N__STATIC.p())
            );
            rt::object!(
                Matcher<Ptr<Node>>,
                t_4 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(N__STATIC.p())
            );
            rt::object!(Matcher<Ptr<Node>>, t_6 = is_phi(t, t_2, t_3, t_4));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_5 = make_predicate_formatter_from_matcher(t_6)
            );
            t_5.call(gtest_ar.p(), c"r.replacement()".p(), Ptr::to(&mut r.replacement()));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(),
                    138,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JS_TYPED_LOWERING_TEST_JS_TO_OBJECT_WITH_ANY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_to_object_with_any_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_TO_OBJECT_WITH_ANY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSToObjectWithAny".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 129)).0), get_type_id_js_typed_lowering_test(), SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 129), SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 129), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTestJSToObjectWithAnyTest>(TestFactoryImpl::<JSTypedLoweringTestJSToObjectWithAnyTest>::new_js_typed_lowering_test_js_to_object_with_any_test())).0).release().cast())
    };
}

impl JSTypedLoweringTestJSToObjectWithAnyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSTypedLoweringTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TEST_JS_TO_OBJECT_WITH_ANY_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // JSToObject
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSTypedLoweringTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSToObjectWithAnyTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSToObjectWithAnyTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSToObjectWithAnyTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSToObjectWithAnyTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSToObjectWithAnyTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSToObjectWithAnyTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTestJSToObjectWithAnyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_TO_OBJECT_WITH_ANY_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSToObjectWithAnyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTestJSToObjectWithAnyTestVtable {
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
pub struct JSTypedLoweringTestJSToObjectWithReceiverTest {
    pub base: JSTypedLoweringTest,
}

rt::derives!(JSTypedLoweringTestJSToObjectWithReceiverTest, base: JSTypedLoweringTest);

impl JSTypedLoweringTestJSToObjectWithReceiverTest {
    pub unsafe fn test_body(&self) {
        let input = self.parameter_type(Type::receiver(), 0);
        let context = self.parameter_type(Type::any(), 1);
        let frame_state = self.empty_frame_state();
        let effect = self.graph().start();
        let control = self.graph().start();
        let r = self.reduce(self.graph().new_node_with_5_nodes(
            self.javascript().to_object(),
            input,
            context,
            frame_state,
            effect,
            control,
        ));
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-typed-lowering-unittest.cc", c"r.Changed()", 150);
        expect_eq_5!(
            input.p(),
            Ptr::to(&mut r.replacement()),
            c"input",
            c"r.replacement()",
            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc",
            151
        );
    }
}

pub static JS_TYPED_LOWERING_TEST_JS_TO_OBJECT_WITH_RECEIVER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_to_object_with_receiver_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_TO_OBJECT_WITH_RECEIVER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSToObjectWithReceiver".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 142)).0), get_type_id_js_typed_lowering_test(), SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 142), SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 142), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTestJSToObjectWithReceiverTest>(TestFactoryImpl::<JSTypedLoweringTestJSToObjectWithReceiverTest>::new_js_typed_lowering_test_js_to_object_with_receiver_test())).0).release().cast())
    };
}

impl JSTypedLoweringTestJSToObjectWithReceiverTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSTypedLoweringTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TEST_JS_TO_OBJECT_WITH_RECEIVER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSTypedLoweringTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSToObjectWithReceiverTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSToObjectWithReceiverTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSToObjectWithReceiverTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSToObjectWithReceiverTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSToObjectWithReceiverTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSToObjectWithReceiverTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTestJSToObjectWithReceiverTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_TO_OBJECT_WITH_RECEIVER_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSToObjectWithReceiverTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTestJSToObjectWithReceiverTestVtable {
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

// -----------------------------------------------------------------------------
// JSToString

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSToStringWithBooleanTest {
    pub base: JSTypedLoweringTest,
}

rt::derives!(JSTypedLoweringTestJSToStringWithBooleanTest, base: JSTypedLoweringTest);

impl JSTypedLoweringTestJSToStringWithBooleanTest {
    pub unsafe fn test_body(&self) {
        let input = self.parameter_type(Type::boolean(), 0);
        let context = self.parameter_type(Type::any(), 1);
        let frame_state = self.empty_frame_state();
        let effect = self.graph().start();
        let control = self.graph().start();
        let r = self.reduce(self.graph().new_node_with_5_nodes(
            self.javascript().to_string(),
            input,
            context,
            frame_state,
            effect,
            control,
        ));
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-typed-lowering-unittest.cc", c"r.Changed()", 167);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(
                Matcher<MachineRepresentation>,
                t = <Matcher<MachineRepresentation>>::construct_from_value(MachineRepresentation::Tagged)
            );
            rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(input));
            rt::object!(
                Matcher<Ptr<Node>>,
                t_3 = is_heap_constant(Handle_2::<HeapObject>::from_handle(
                    TestWithNativeContext::factory(self).true_string()
                ))
            );
            rt::object!(
                Matcher<Ptr<Node>>,
                t_4 = is_heap_constant(Handle_2::<HeapObject>::from_handle(
                    TestWithNativeContext::factory(self).false_string()
                ))
            );
            rt::object!(Matcher<Ptr<Node>>, t_6 = is_select(t, t_2, t_3, t_4));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_5 = make_predicate_formatter_from_matcher(t_6)
            );
            t_5.call(gtest_ar.p(), c"r.replacement()".p(), Ptr::to(&mut r.replacement()));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(),
                    171,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JS_TYPED_LOWERING_TEST_JS_TO_STRING_WITH_BOOLEAN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_to_string_with_boolean_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_TO_STRING_WITH_BOOLEAN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSToStringWithBoolean".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 159)).0), get_type_id_js_typed_lowering_test(), SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 159), SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 159), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTestJSToStringWithBooleanTest>(TestFactoryImpl::<JSTypedLoweringTestJSToStringWithBooleanTest>::new_js_typed_lowering_test_js_to_string_with_boolean_test())).0).release().cast())
    };
}

impl JSTypedLoweringTestJSToStringWithBooleanTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSTypedLoweringTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TEST_JS_TO_STRING_WITH_BOOLEAN_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // JSToString
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSTypedLoweringTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSToStringWithBooleanTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSToStringWithBooleanTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSToStringWithBooleanTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSToStringWithBooleanTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSToStringWithBooleanTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSToStringWithBooleanTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTestJSToStringWithBooleanTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_TO_STRING_WITH_BOOLEAN_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSToStringWithBooleanTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTestJSToStringWithBooleanTestVtable {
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

// -----------------------------------------------------------------------------
// JSStrictEqual

pub unsafe fn feedback_source_with_one_binary_slot(r: Ptr<JSTypedLoweringTest>) -> FeedbackSource {
    rt::local!(
        v = FeedbackSource::construct(
            FeedbackVector::new_with_one_binary_slot_for_testing(r.zone(), TestWithNativeContext::isolate(&*r)),
            FeedbackSlot::with_id(0)
        )
    );
    *v
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSStrictEqualWithTheHoleTest {
    pub base: JSTypedLoweringTest,
}

rt::derives!(JSTypedLoweringTestJSStrictEqualWithTheHoleTest, base: JSTypedLoweringTest);

impl JSTypedLoweringTestJSStrictEqualWithTheHoleTest {
    pub unsafe fn test_body(&self) {
        let the_hole = self.heap_constant_hole(Ptr::to(&mut Handle_2::<HeapObject>::from_handle(
            TestWithNativeContext::factory(self).the_hole_value(),
        )));
        let context = self.undefined_constant();
        let effect = self.graph().start();
        let control = self.graph().start();
        for type_ in rt::values_in(JS_TYPES.p()) {
            let mut type_done = false;
            while !type_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(),
                        193,
                        t.shl_i8_array::<5>(Ptr::new(rt::literal(b"type\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(type_),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !type_done {
                    {
                        let lhs = self.parameter_type(type_, 0);
                        let r = self.reduce(self.graph().new_node_with_5_nodes(
                            self.javascript().strict_equal(CompareOperationHint::None),
                            lhs,
                            the_hole,
                            context,
                            effect,
                            control,
                        ));
                        assert_false_2!(
                            r.changed(),
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc",
                            c"r.Changed()",
                            198
                        );
                    }
                    type_done = true;
                }
            }
        }
    }
}

pub static JS_TYPED_LOWERING_TEST_JS_STRICT_EQUAL_WITH_THE_HOLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_strict_equal_with_the_hole_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_STRICT_EQUAL_WITH_THE_HOLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSStrictEqualWithTheHole".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 188)).0), get_type_id_js_typed_lowering_test(), SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 188), SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 188), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTestJSStrictEqualWithTheHoleTest>(TestFactoryImpl::<JSTypedLoweringTestJSStrictEqualWithTheHoleTest>::new_js_typed_lowering_test_js_strict_equal_with_the_hole_test())).0).release().cast())
    };
}

impl JSTypedLoweringTestJSStrictEqualWithTheHoleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSTypedLoweringTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TEST_JS_STRICT_EQUAL_WITH_THE_HOLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSTypedLoweringTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSStrictEqualWithTheHoleTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSStrictEqualWithTheHoleTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSStrictEqualWithTheHoleTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSStrictEqualWithTheHoleTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSStrictEqualWithTheHoleTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSStrictEqualWithTheHoleTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTestJSStrictEqualWithTheHoleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_STRICT_EQUAL_WITH_THE_HOLE_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSStrictEqualWithTheHoleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTestJSStrictEqualWithTheHoleTestVtable {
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
pub struct JSTypedLoweringTestJSStrictEqualWithUniqueTest {
    pub base: JSTypedLoweringTest,
}

rt::derives!(JSTypedLoweringTestJSStrictEqualWithUniqueTest, base: JSTypedLoweringTest);

impl JSTypedLoweringTestJSStrictEqualWithUniqueTest {
    pub unsafe fn test_body(&self) {
        let lhs = self.parameter_type(Type::unique(), 0);
        let rhs = self.parameter_type(Type::unique(), 1);
        let context = self.parameter_type(Type::any(), 2);
        let effect = self.graph().start();
        let control = self.graph().start();
        let r = self.reduce(self.graph().new_node_with_5_nodes(
            self.javascript().strict_equal(CompareOperationHint::None),
            lhs,
            rhs,
            context,
            effect,
            control,
        ));
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-typed-lowering-unittest.cc", c"r.Changed()", 212);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(lhs));
            rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(rhs));
            rt::object!(Matcher<Ptr<Node>>, t_3 = is_reference_equal(t, t_2));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_4 = make_predicate_formatter_from_matcher(t_3)
            );
            t_4.call(gtest_ar.p(), c"r.replacement()".p(), Ptr::to(&mut r.replacement()));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(),
                    213,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JS_TYPED_LOWERING_TEST_JS_STRICT_EQUAL_WITH_UNIQUE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_strict_equal_with_unique_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_STRICT_EQUAL_WITH_UNIQUE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSStrictEqualWithUnique".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 203)).0), get_type_id_js_typed_lowering_test(), SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 203), SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 203), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTestJSStrictEqualWithUniqueTest>(TestFactoryImpl::<JSTypedLoweringTestJSStrictEqualWithUniqueTest>::new_js_typed_lowering_test_js_strict_equal_with_unique_test())).0).release().cast())
    };
}

impl JSTypedLoweringTestJSStrictEqualWithUniqueTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSTypedLoweringTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TEST_JS_STRICT_EQUAL_WITH_UNIQUE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSTypedLoweringTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSStrictEqualWithUniqueTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSStrictEqualWithUniqueTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSStrictEqualWithUniqueTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSStrictEqualWithUniqueTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSStrictEqualWithUniqueTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSStrictEqualWithUniqueTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTestJSStrictEqualWithUniqueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_STRICT_EQUAL_WITH_UNIQUE_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSStrictEqualWithUniqueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTestJSStrictEqualWithUniqueTestVtable {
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

// -----------------------------------------------------------------------------
// JSShiftLeft

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSShiftLeftWithSigned32AndConstantTest {
    pub base: JSTypedLoweringTest,
}

rt::derives!(JSTypedLoweringTestJSShiftLeftWithSigned32AndConstantTest, base: JSTypedLoweringTest);

impl JSTypedLoweringTestJSShiftLeftWithSigned32AndConstantTest {
    pub unsafe fn test_body(&self) {
        let lhs = self.parameter_type(Type::signed32(), 0);
        let feedback = self.undefined_constant();
        let context = self.undefined_constant();
        let effect = self.graph().start();
        let control = self.graph().start();
        let mut rhs_i: f64 = 0.0;
        while rhs_i <= 31.0 {
            let mut rhs_done = false;
            while !rhs_done {
                let rhs = rhs_i;
                while !rhs_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(),
                            226,
                            t.shl_i8_array::<4>(Ptr::new(rt::literal(b"rhs\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(rhs),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !rhs_done {
                        {
                            let r =
                                self.reduce(self.graph().new_node_with_7_nodes(
                                    self.javascript().shift_left(Ptr::to(&mut feedback_source_with_one_binary_slot(
                                        self.p().cast(),
                                    ))),
                                    lhs,
                                    self.number_constant(rhs),
                                    feedback,
                                    context,
                                    self.empty_frame_state(),
                                    effect,
                                    control,
                                ));
                            assert_true!(
                                r.changed(),
                                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc",
                                c"r.Changed()",
                                231
                            );
                            let mut gtest_ar = rt::room!(AssertionResult);
                            {
                                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(lhs));
                                rt::object!(
                                    Matcher<f64>,
                                    t_2 = bit_eq::<_, TupleF64>(rhs).to_matcher::<f64, f64, (), ()>()
                                );
                                rt::object!(Matcher<Ptr<Node>>, t_3 = is_number_constant(t_2));
                                rt::object!(Matcher<Ptr<Node>>, t_4 = is_number_shift_left(t, t_3));
                                rt::object!(
                                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                    t_5 = make_predicate_formatter_from_matcher(t_4)
                                );
                                t_5.call(gtest_ar.p(), c"r.replacement()".p(), Ptr::to(&mut r.replacement()));
                            }
                            let _gtest_ar = rt::guard(gtest_ar.p());
                            if !gtest_ar.to_bool() {
                                rt::object!(t = Message::construct());
                                rt::object!(
                                    t_2 = AssertHelper::construct(
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(),
                                        233,
                                        gtest_ar.failure_message()
                                    )
                                );
                                t_2.assign(t);
                            }
                        }
                        rhs_done = true;
                    }
                }
            }
            rhs_i += 1.0;
        }
    }
}

pub static JS_TYPED_LOWERING_TEST_JS_SHIFT_LEFT_WITH_SIGNED32_AND_CONSTANT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_shift_left_with_signed32_and_constant_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_SHIFT_LEFT_WITH_SIGNED32_AND_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSShiftLeftWithSigned32AndConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 220)).0), get_type_id_js_typed_lowering_test(), SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 220), SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 220), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTestJSShiftLeftWithSigned32AndConstantTest>(TestFactoryImpl::<JSTypedLoweringTestJSShiftLeftWithSigned32AndConstantTest>::new_js_typed_lowering_test_js_shift_left_with_signed32_and_constant_test())).0).release().cast())
    };
}

impl JSTypedLoweringTestJSShiftLeftWithSigned32AndConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSTypedLoweringTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TEST_JS_SHIFT_LEFT_WITH_SIGNED32_AND_CONSTANT_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // JSShiftLeft
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSTypedLoweringTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSShiftLeftWithSigned32AndConstantTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSShiftLeftWithSigned32AndConstantTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSShiftLeftWithSigned32AndConstantTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSShiftLeftWithSigned32AndConstantTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSShiftLeftWithSigned32AndConstantTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSShiftLeftWithSigned32AndConstantTest),
    pub setup:
        unsafe fn(*mut JSTypedLoweringTestJSShiftLeftWithSigned32AndConstantTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_SHIFT_LEFT_WITH_SIGNED32_AND_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSShiftLeftWithSigned32AndConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTestJSShiftLeftWithSigned32AndConstantTestVtable {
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
pub struct JSTypedLoweringTestJSShiftLeftWithSigned32AndUnsigned32Test {
    pub base: JSTypedLoweringTest,
}

rt::derives!(JSTypedLoweringTestJSShiftLeftWithSigned32AndUnsigned32Test, base: JSTypedLoweringTest);

impl JSTypedLoweringTestJSShiftLeftWithSigned32AndUnsigned32Test {
    pub unsafe fn test_body(&self) {
        let lhs = self.parameter_type(Type::signed32(), 0);
        let rhs = self.parameter_type(Type::unsigned32(), 0);
        let feedback = self.undefined_constant();
        let context = self.undefined_constant();
        let effect = self.graph().start();
        let control = self.graph().start();
        let r = self.reduce(self.graph().new_node_with_7_nodes(
            self.javascript().shift_left(Ptr::to(&mut feedback_source_with_one_binary_slot(self.p().cast()))),
            lhs,
            rhs,
            feedback,
            context,
            self.empty_frame_state(),
            effect,
            control,
        ));
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-typed-lowering-unittest.cc", c"r.Changed()", 247);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(lhs));
            rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(rhs));
            rt::object!(Matcher<Ptr<Node>>, t_3 = is_number_shift_left(t, t_2));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_4 = make_predicate_formatter_from_matcher(t_3)
            );
            t_4.call(gtest_ar.p(), c"r.replacement()".p(), Ptr::to(&mut r.replacement()));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(),
                    248,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JS_TYPED_LOWERING_TEST_JS_SHIFT_LEFT_WITH_SIGNED32_AND_UNSIGNED32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_shift_left_with_signed32_and_unsigned32_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_SHIFT_LEFT_WITH_SIGNED32_AND_UNSIGNED32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSShiftLeftWithSigned32AndUnsigned32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 237)).0), get_type_id_js_typed_lowering_test(), SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 237), SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 237), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTestJSShiftLeftWithSigned32AndUnsigned32Test>(TestFactoryImpl::<JSTypedLoweringTestJSShiftLeftWithSigned32AndUnsigned32Test>::new_js_typed_lowering_test_js_shift_left_with_signed32_and_unsigned32_test())).0).release().cast())
    };
}

impl JSTypedLoweringTestJSShiftLeftWithSigned32AndUnsigned32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        JSTypedLoweringTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TEST_JS_SHIFT_LEFT_WITH_SIGNED32_AND_UNSIGNED32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSTypedLoweringTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSShiftLeftWithSigned32AndUnsigned32TestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSShiftLeftWithSigned32AndUnsigned32Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSShiftLeftWithSigned32AndUnsigned32Test),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSShiftLeftWithSigned32AndUnsigned32Test),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSShiftLeftWithSigned32AndUnsigned32Test),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSShiftLeftWithSigned32AndUnsigned32Test),
    pub setup: unsafe fn(
        *mut JSTypedLoweringTestJSShiftLeftWithSigned32AndUnsigned32Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_SHIFT_LEFT_WITH_SIGNED32_AND_UNSIGNED32_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSShiftLeftWithSigned32AndUnsigned32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTestJSShiftLeftWithSigned32AndUnsigned32TestVtable {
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

// -----------------------------------------------------------------------------
// JSShiftRight

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSShiftRightWithSigned32AndConstantTest {
    pub base: JSTypedLoweringTest,
}

rt::derives!(JSTypedLoweringTestJSShiftRightWithSigned32AndConstantTest, base: JSTypedLoweringTest);

impl JSTypedLoweringTestJSShiftRightWithSigned32AndConstantTest {
    pub unsafe fn test_body(&self) {
        let lhs = self.parameter_type(Type::signed32(), 0);
        let feedback = self.undefined_constant();
        let context = self.undefined_constant();
        let effect = self.graph().start();
        let control = self.graph().start();
        let mut rhs_i: f64 = 0.0;
        while rhs_i <= 31.0 {
            let mut rhs_done = false;
            while !rhs_done {
                let rhs = rhs_i;
                while !rhs_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(),
                            262,
                            t.shl_i8_array::<4>(Ptr::new(rt::literal(b"rhs\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(rhs),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !rhs_done {
                        {
                            let r =
                                self.reduce(self.graph().new_node_with_7_nodes(
                                    self.javascript().shift_right(Ptr::to(&mut feedback_source_with_one_binary_slot(
                                        self.p().cast(),
                                    ))),
                                    lhs,
                                    self.number_constant(rhs),
                                    feedback,
                                    context,
                                    self.empty_frame_state(),
                                    effect,
                                    control,
                                ));
                            assert_true!(
                                r.changed(),
                                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc",
                                c"r.Changed()",
                                267
                            );
                            let mut gtest_ar = rt::room!(AssertionResult);
                            {
                                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(lhs));
                                rt::object!(
                                    Matcher<f64>,
                                    t_2 = bit_eq::<_, TupleF64>(rhs).to_matcher::<f64, f64, (), ()>()
                                );
                                rt::object!(Matcher<Ptr<Node>>, t_3 = is_number_constant(t_2));
                                rt::object!(Matcher<Ptr<Node>>, t_4 = is_number_shift_right(t, t_3));
                                rt::object!(
                                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                    t_5 = make_predicate_formatter_from_matcher(t_4)
                                );
                                t_5.call(gtest_ar.p(), c"r.replacement()".p(), Ptr::to(&mut r.replacement()));
                            }
                            let _gtest_ar = rt::guard(gtest_ar.p());
                            if !gtest_ar.to_bool() {
                                rt::object!(t = Message::construct());
                                rt::object!(
                                    t_2 = AssertHelper::construct(
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(),
                                        269,
                                        gtest_ar.failure_message()
                                    )
                                );
                                t_2.assign(t);
                            }
                        }
                        rhs_done = true;
                    }
                }
            }
            rhs_i += 1.0;
        }
    }
}

pub static JS_TYPED_LOWERING_TEST_JS_SHIFT_RIGHT_WITH_SIGNED32_AND_CONSTANT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_shift_right_with_signed32_and_constant_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_SHIFT_RIGHT_WITH_SIGNED32_AND_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSShiftRightWithSigned32AndConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 256)).0), get_type_id_js_typed_lowering_test(), SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 256), SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 256), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTestJSShiftRightWithSigned32AndConstantTest>(TestFactoryImpl::<JSTypedLoweringTestJSShiftRightWithSigned32AndConstantTest>::new_js_typed_lowering_test_js_shift_right_with_signed32_and_constant_test())).0).release().cast())
    };
}

impl JSTypedLoweringTestJSShiftRightWithSigned32AndConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSTypedLoweringTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TEST_JS_SHIFT_RIGHT_WITH_SIGNED32_AND_CONSTANT_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // JSShiftRight
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSTypedLoweringTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSShiftRightWithSigned32AndConstantTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSShiftRightWithSigned32AndConstantTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSShiftRightWithSigned32AndConstantTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSShiftRightWithSigned32AndConstantTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSShiftRightWithSigned32AndConstantTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSShiftRightWithSigned32AndConstantTest),
    pub setup: unsafe fn(
        *mut JSTypedLoweringTestJSShiftRightWithSigned32AndConstantTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_SHIFT_RIGHT_WITH_SIGNED32_AND_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSShiftRightWithSigned32AndConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTestJSShiftRightWithSigned32AndConstantTestVtable {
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
pub struct JSTypedLoweringTestJSShiftRightWithSigned32AndUnsigned32Test {
    pub base: JSTypedLoweringTest,
}

rt::derives!(JSTypedLoweringTestJSShiftRightWithSigned32AndUnsigned32Test, base: JSTypedLoweringTest);

impl JSTypedLoweringTestJSShiftRightWithSigned32AndUnsigned32Test {
    pub unsafe fn test_body(&self) {
        let lhs = self.parameter_type(Type::signed32(), 0);
        let rhs = self.parameter_type(Type::unsigned32(), 0);
        let feedback = self.undefined_constant();
        let context = self.undefined_constant();
        let effect = self.graph().start();
        let control = self.graph().start();
        let r = self.reduce(self.graph().new_node_with_7_nodes(
            self.javascript().shift_right(Ptr::to(&mut feedback_source_with_one_binary_slot(self.p().cast()))),
            lhs,
            rhs,
            feedback,
            context,
            self.empty_frame_state(),
            effect,
            control,
        ));
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-typed-lowering-unittest.cc", c"r.Changed()", 284);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(lhs));
            rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(rhs));
            rt::object!(Matcher<Ptr<Node>>, t_3 = is_number_shift_right(t, t_2));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_4 = make_predicate_formatter_from_matcher(t_3)
            );
            t_4.call(gtest_ar.p(), c"r.replacement()".p(), Ptr::to(&mut r.replacement()));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(),
                    285,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JS_TYPED_LOWERING_TEST_JS_SHIFT_RIGHT_WITH_SIGNED32_AND_UNSIGNED32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_shift_right_with_signed32_and_unsigned32_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_SHIFT_RIGHT_WITH_SIGNED32_AND_UNSIGNED32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSShiftRightWithSigned32AndUnsigned32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 274)).0), get_type_id_js_typed_lowering_test(), SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 274), SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 274), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTestJSShiftRightWithSigned32AndUnsigned32Test>(TestFactoryImpl::<JSTypedLoweringTestJSShiftRightWithSigned32AndUnsigned32Test>::new_js_typed_lowering_test_js_shift_right_with_signed32_and_unsigned32_test())).0).release().cast())
    };
}

impl JSTypedLoweringTestJSShiftRightWithSigned32AndUnsigned32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        JSTypedLoweringTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TEST_JS_SHIFT_RIGHT_WITH_SIGNED32_AND_UNSIGNED32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSTypedLoweringTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSShiftRightWithSigned32AndUnsigned32TestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSShiftRightWithSigned32AndUnsigned32Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSShiftRightWithSigned32AndUnsigned32Test),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSShiftRightWithSigned32AndUnsigned32Test),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSShiftRightWithSigned32AndUnsigned32Test),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSShiftRightWithSigned32AndUnsigned32Test),
    pub setup: unsafe fn(
        *mut JSTypedLoweringTestJSShiftRightWithSigned32AndUnsigned32Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_SHIFT_RIGHT_WITH_SIGNED32_AND_UNSIGNED32_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSShiftRightWithSigned32AndUnsigned32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTestJSShiftRightWithSigned32AndUnsigned32TestVtable {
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

// -----------------------------------------------------------------------------
// JSShiftRightLogical

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndConstantTest {
    pub base: JSTypedLoweringTest,
}

rt::derives!(JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndConstantTest, base: JSTypedLoweringTest);

impl JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndConstantTest {
    pub unsafe fn test_body(&self) {
        let lhs = self.parameter_type(Type::unsigned32(), 0);
        let feedback = self.undefined_constant();
        let context = self.undefined_constant();
        let effect = self.graph().start();
        let control = self.graph().start();
        let mut rhs_i: f64 = 0.0;
        while rhs_i <= 31.0 {
            let mut rhs_done = false;
            while !rhs_done {
                let rhs = rhs_i;
                while !rhs_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(),
                            300,
                            t.shl_i8_array::<4>(Ptr::new(rt::literal(b"rhs\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(rhs),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !rhs_done {
                        {
                            let r = self.reduce(self.graph().new_node_with_7_nodes(
                                self.javascript().shift_right_logical(Ptr::to(
                                    &mut feedback_source_with_one_binary_slot(self.p().cast()),
                                )),
                                lhs,
                                self.number_constant(rhs),
                                feedback,
                                context,
                                self.empty_frame_state(),
                                effect,
                                control,
                            ));
                            assert_true!(
                                r.changed(),
                                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc",
                                c"r.Changed()",
                                305
                            );
                            let mut gtest_ar = rt::room!(AssertionResult);
                            {
                                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(lhs));
                                rt::object!(
                                    Matcher<f64>,
                                    t_2 = bit_eq::<_, TupleF64>(rhs).to_matcher::<f64, f64, (), ()>()
                                );
                                rt::object!(Matcher<Ptr<Node>>, t_3 = is_number_constant(t_2));
                                rt::object!(Matcher<Ptr<Node>>, t_4 = is_number_shift_right_logical(t, t_3));
                                rt::object!(
                                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                    t_5 = make_predicate_formatter_from_matcher(t_4)
                                );
                                t_5.call(gtest_ar.p(), c"r.replacement()".p(), Ptr::to(&mut r.replacement()));
                            }
                            let _gtest_ar = rt::guard(gtest_ar.p());
                            if !gtest_ar.to_bool() {
                                rt::object!(t = Message::construct());
                                rt::object!(
                                    t_2 = AssertHelper::construct(
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(),
                                        307,
                                        gtest_ar.failure_message()
                                    )
                                );
                                t_2.assign(t);
                            }
                        }
                        rhs_done = true;
                    }
                }
            }
            rhs_i += 1.0;
        }
    }
}

pub static JS_TYPED_LOWERING_TEST_JS_SHIFT_RIGHT_LOGICAL_WITH_UNSIGNED32_AND_CONSTANT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_shift_right_logical_with_unsigned32_and_constant_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_SHIFT_RIGHT_LOGICAL_WITH_UNSIGNED32_AND_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSShiftRightLogicalWithUnsigned32AndConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 294)).0), get_type_id_js_typed_lowering_test(), SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 294), SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 294), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndConstantTest>(TestFactoryImpl::<JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndConstantTest>::new_js_typed_lowering_test_js_shift_right_logical_with_unsigned32_and_constant_test())).0).release().cast())
    };
}

impl JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSTypedLoweringTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            JS_TYPED_LOWERING_TEST_JS_SHIFT_RIGHT_LOGICAL_WITH_UNSIGNED32_AND_CONSTANT_TEST_VTABLE
        ));
        // -----------------------------------------------------------------------------
        // JSShiftRightLogical
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSTypedLoweringTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndConstantTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndConstantTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndConstantTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndConstantTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndConstantTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndConstantTest),
    pub setup: unsafe fn(
        *mut JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndConstantTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_SHIFT_RIGHT_LOGICAL_WITH_UNSIGNED32_AND_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndConstantTestVtable {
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
pub struct JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndUnsigned32Test {
    pub base: JSTypedLoweringTest,
}

rt::derives!(JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndUnsigned32Test, base: JSTypedLoweringTest);

impl JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndUnsigned32Test {
    pub unsafe fn test_body(&self) {
        let lhs = self.parameter_type(Type::unsigned32(), 0);
        let rhs = self.parameter_type(Type::unsigned32(), 0);
        let feedback = self.undefined_constant();
        let context = self.undefined_constant();
        let effect = self.graph().start();
        let control = self.graph().start();
        let r = self.reduce(self.graph().new_node_with_7_nodes(
            self.javascript().shift_right_logical(Ptr::to(&mut feedback_source_with_one_binary_slot(self.p().cast()))),
            lhs,
            rhs,
            feedback,
            context,
            self.empty_frame_state(),
            effect,
            control,
        ));
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-typed-lowering-unittest.cc", c"r.Changed()", 322);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(lhs));
            rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(rhs));
            rt::object!(Matcher<Ptr<Node>>, t_3 = is_number_shift_right_logical(t, t_2));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_4 = make_predicate_formatter_from_matcher(t_3)
            );
            t_4.call(gtest_ar.p(), c"r.replacement()".p(), Ptr::to(&mut r.replacement()));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(),
                    323,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JS_TYPED_LOWERING_TEST_JS_SHIFT_RIGHT_LOGICAL_WITH_UNSIGNED32_AND_UNSIGNED32_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_shift_right_logical_with_unsigned32_and_unsigned32_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_SHIFT_RIGHT_LOGICAL_WITH_UNSIGNED32_AND_UNSIGNED32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSShiftRightLogicalWithUnsigned32AndUnsigned32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 312)).0), get_type_id_js_typed_lowering_test(), SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 312), SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 312), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndUnsigned32Test>(TestFactoryImpl::<JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndUnsigned32Test>::new_js_typed_lowering_test_js_shift_right_logical_with_unsigned32_and_unsigned32_test())).0).release().cast())
    };
}

impl JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndUnsigned32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        JSTypedLoweringTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            JS_TYPED_LOWERING_TEST_JS_SHIFT_RIGHT_LOGICAL_WITH_UNSIGNED32_AND_UNSIGNED32_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSTypedLoweringTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndUnsigned32TestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndUnsigned32Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndUnsigned32Test),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndUnsigned32Test),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndUnsigned32Test),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndUnsigned32Test),
    pub setup: unsafe fn(
        *mut JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndUnsigned32Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_SHIFT_RIGHT_LOGICAL_WITH_UNSIGNED32_AND_UNSIGNED32_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndUnsigned32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTestJSShiftRightLogicalWithUnsigned32AndUnsigned32TestVtable {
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

// -----------------------------------------------------------------------------
// JSHasContextExtension

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSHasContextExtensionTest {
    pub base: JSTypedLoweringTest,
}

rt::derives!(JSTypedLoweringTestJSHasContextExtensionTest, base: JSTypedLoweringTest);

impl JSTypedLoweringTestJSHasContextExtensionTest {
    pub unsafe fn test_body(&self) {
        let context = self.parameter_type(Type::any(), 0);
        let effect = self.graph().start();
        let branch = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            self.parameter_type(Type::boolean(), 1),
            self.graph().start(),
        );
        let control = self.graph().new_node_with_node(self.common().if_true(), branch);
        let has_ext0 =
            self.graph().new_node_with_3_nodes(self.javascript().has_context_extension(0), context, effect, control);
        let sentinel0 = self.graph().new_node_with_2_nodes(self.common().effect_phi(1), has_ext0, control);
        let r0 = self.reduce(has_ext0);
        assert_true!(
            r0.changed(),
            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc",
            c"r0.Changed()",
            341
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(
                    Matcher<FieldAccess>,
                    t = <Matcher<FieldAccess>>::construct_from_value(AccessBuilder::for_scope_info_flags())
                );
                rt::object!(
                    Matcher<FieldAccess>,
                    t_2 = <Matcher<FieldAccess>>::construct_from_value(AccessBuilder::for_context_slot(
                        ContextField::SCOPE_INFO_INDEX as usize
                    ))
                );
                rt::object!(Matcher<Ptr<Node>>, t_3 = <Matcher<Ptr<Node>>>::construct_from_value(context));
                rt::object!(Matcher<Ptr<Node>>, t_4 = <Matcher<Ptr<Node>>>::construct_from_value(effect));
                rt::object!(Matcher<Ptr<Node>>, t_7 = <Matcher<Ptr<Node>>>::construct_from_value(control));
                rt::object!(Matcher<Ptr<Node>>, t_8 = is_load_field(t_2, t_3, t_4, t_7));
                rt::object!(
                    Matcher<Ptr<Node>>,
                    t_9 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(N__STATIC.p())
                );
                rt::object!(Matcher<Ptr<Node>>, t_10 = <Matcher<Ptr<Node>>>::construct_from_value(control));
                rt::object!(Matcher<Ptr<Node>>, t_6 = is_load_field(t, t_8, t_9, t_10));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_5 = make_predicate_formatter_from_matcher(t_6)
                );
                t_5.call(
                    gtest_ar.p(),
                    c"NodeProperties::GetEffectInput(sentinel0)".p(),
                    Ptr::to(&mut NodeProperties::get_effect_input(sentinel0, 0)),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(),
                        348,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let has_ext1 =
            self.graph().new_node_with_3_nodes(self.javascript().has_context_extension(1), context, effect, control);
        let sentinel1 = self.graph().new_node_with_2_nodes(self.common().effect_phi(1), has_ext1, control);
        let r1 = self.reduce(has_ext1);
        assert_true!(
            r1.changed(),
            c"../../test/unittests/compiler/js-typed-lowering-unittest.cc",
            c"r1.Changed()",
            355
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(
                Matcher<FieldAccess>,
                t = <Matcher<FieldAccess>>::construct_from_value(AccessBuilder::for_scope_info_flags())
            );
            rt::object!(
                Matcher<FieldAccess>,
                t_2 = <Matcher<FieldAccess>>::construct_from_value(AccessBuilder::for_context_slot(
                    ContextField::SCOPE_INFO_INDEX as usize
                ))
            );
            rt::object!(
                Matcher<FieldAccess>,
                t_3 = <Matcher<FieldAccess>>::construct_from_value(AccessBuilder::for_context_slot_known_pointer(
                    ContextField::PREVIOUS_INDEX as usize
                ))
            );
            rt::object!(Matcher<Ptr<Node>>, t_4 = <Matcher<Ptr<Node>>>::construct_from_value(context));
            rt::object!(Matcher<Ptr<Node>>, t_5 = <Matcher<Ptr<Node>>>::construct_from_value(effect));
            rt::object!(Matcher<Ptr<Node>>, t_6 = <Matcher<Ptr<Node>>>::construct_from_value(control));
            rt::object!(Matcher<Ptr<Node>>, t_7 = is_load_field(t_3, t_4, t_5, t_6));
            rt::object!(
                Matcher<Ptr<Node>>,
                t_8 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(N__STATIC.p())
            );
            rt::object!(Matcher<Ptr<Node>>, t_9 = <Matcher<Ptr<Node>>>::construct_from_value(control));
            rt::object!(Matcher<Ptr<Node>>, t_10 = is_load_field(t_2, t_7, t_8, t_9));
            rt::object!(
                Matcher<Ptr<Node>>,
                t_11 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(N__STATIC.p())
            );
            rt::object!(Matcher<Ptr<Node>>, t_12 = <Matcher<Ptr<Node>>>::construct_from_value(control));
            rt::object!(Matcher<Ptr<Node>>, t_13 = is_load_field(t, t_10, t_11, t_12));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_14 = make_predicate_formatter_from_matcher(t_13)
            );
            t_14.call(
                gtest_ar.p(),
                c"NodeProperties::GetEffectInput(sentinel1)".p(),
                Ptr::to(&mut NodeProperties::get_effect_input(sentinel1, 0)),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(),
                    365,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JS_TYPED_LOWERING_TEST_JS_HAS_CONTEXT_EXTENSION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_has_context_extension_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_HAS_CONTEXT_EXTENSION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSHasContextExtension".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 329)).0), get_type_id_js_typed_lowering_test(), SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 329), SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 329), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTestJSHasContextExtensionTest>(TestFactoryImpl::<JSTypedLoweringTestJSHasContextExtensionTest>::new_js_typed_lowering_test_js_has_context_extension_test())).0).release().cast())
    };
}

impl JSTypedLoweringTestJSHasContextExtensionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSTypedLoweringTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TEST_JS_HAS_CONTEXT_EXTENSION_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // JSHasContextExtension
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSTypedLoweringTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSHasContextExtensionTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSHasContextExtensionTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSHasContextExtensionTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSHasContextExtensionTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSHasContextExtensionTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSHasContextExtensionTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTestJSHasContextExtensionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_HAS_CONTEXT_EXTENSION_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSHasContextExtensionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTestJSHasContextExtensionTestVtable {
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

// -----------------------------------------------------------------------------
// JSLoadContextNoCell

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSLoadContextNoCellTest {
    pub base: JSTypedLoweringTest,
}

rt::derives!(JSTypedLoweringTestJSLoadContextNoCellTest, base: JSTypedLoweringTest);

impl JSTypedLoweringTestJSLoadContextNoCellTest {
    pub unsafe fn test_body(&self) {
        let context = self.parameter_type(Type::any(), 0);
        let effect = self.graph().start();
        let branch = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            self.parameter_type(Type::boolean(), 1),
            self.graph().start(),
        );
        let control = self.graph().new_node_with_node(self.common().if_true(), branch);
        for index in rt::values_in(INDICES.p()) {
            let mut index_done = false;
            while !index_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(),
                        378,
                        t.shl_i8_array::<6>(Ptr::new(rt::literal(b"index\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(index),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !index_done {
                    for immutable in rt::values_in(TEST_BODY_BOOLEANS.p()) {
                        let mut immutable_done = false;
                        while !immutable_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(),
                                    379,
                                    t.shl_i8_array::<10>(Ptr::new(rt::literal(b"immutable\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_bool(immutable),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !immutable_done {
                                {
                                    let r1 = self.reduce(self.graph().new_node_with_3_nodes(
                                        self.javascript().load_context_no_cell(0, index, immutable),
                                        context,
                                        effect,
                                        control,
                                    ));
                                    assert_true!(
                                        r1.changed(),
                                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc",
                                        c"r1.Changed()",
                                        383
                                    );
                                    {
                                        let mut gtest_ar = rt::room!(AssertionResult);
                                        {
                                            rt::object!(
                                                Matcher<FieldAccess>,
                                                t = <Matcher<FieldAccess>>::construct_from_value(
                                                    AccessBuilder::for_context_slot(index)
                                                )
                                            );
                                            rt::object!(
                                                Matcher<Ptr<Node>>,
                                                t_2 = <Matcher<Ptr<Node>>>::construct_from_value(context)
                                            );
                                            rt::object!(
                                                Matcher<Ptr<Node>>,
                                                t_3 = <Matcher<Ptr<Node>>>::construct_from_value(effect)
                                            );
                                            rt::object!(
                                                Matcher<Ptr<Node>>,
                                                t_4 = <Matcher<Ptr<Node>>>::construct_from_value(control)
                                            );
                                            rt::object!(Matcher<Ptr<Node>>, t_5 = is_load_field(t, t_2, t_3, t_4));
                                            rt::object!(
                                                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                                t_6 = make_predicate_formatter_from_matcher(t_5)
                                            );
                                            t_6.call(
                                                gtest_ar.p(),
                                                c"r1.replacement()".p(),
                                                Ptr::to(&mut r1.replacement()),
                                            );
                                        }
                                        let _gtest_ar = rt::guard(gtest_ar.p());
                                        if !gtest_ar.to_bool() {
                                            rt::object!(t = Message::construct());
                                            rt::object!(
                                                t_2 = AssertHelper::construct(
                                                    TestPartResultType::NonFatalFailure,
                                                    c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(),
                                                    386,
                                                    gtest_ar.failure_message()
                                                )
                                            );
                                            t_2.assign(t);
                                        }
                                    }
                                    let r2 = self.reduce(self.graph().new_node_with_3_nodes(
                                        self.javascript().load_context_no_cell(1, index, immutable),
                                        context,
                                        effect,
                                        control,
                                    ));
                                    assert_true!(
                                        r2.changed(),
                                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc",
                                        c"r2.Changed()",
                                        391
                                    );
                                    let mut gtest_ar = rt::room!(AssertionResult);
                                    {
                                        rt::object!(
                                            Matcher<FieldAccess>,
                                            t = <Matcher<FieldAccess>>::construct_from_value(
                                                AccessBuilder::for_context_slot(index)
                                            )
                                        );
                                        rt::object!(
                                            Matcher<FieldAccess>,
                                            t_2 = <Matcher<FieldAccess>>::construct_from_value(
                                                AccessBuilder::for_context_slot_known_pointer(
                                                    ContextField::PREVIOUS_INDEX as usize
                                                )
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_3 = <Matcher<Ptr<Node>>>::construct_from_value(context)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_4 = <Matcher<Ptr<Node>>>::construct_from_value(effect)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_5 = <Matcher<Ptr<Node>>>::construct_from_value(control)
                                        );
                                        rt::object!(Matcher<Ptr<Node>>, t_6 = is_load_field(t_2, t_3, t_4, t_5));
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_7 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(
                                                N__STATIC.p()
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_8 = <Matcher<Ptr<Node>>>::construct_from_value(control)
                                        );
                                        rt::object!(Matcher<Ptr<Node>>, t_9 = is_load_field(t, t_6, t_7, t_8));
                                        rt::object!(
                                            PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                            t_10 = make_predicate_formatter_from_matcher(t_9)
                                        );
                                        t_10.call(
                                            gtest_ar.p(),
                                            c"r2.replacement()".p(),
                                            Ptr::to(&mut r2.replacement()),
                                        );
                                    }
                                    let _gtest_ar = rt::guard(gtest_ar.p());
                                    if !gtest_ar.to_bool() {
                                        rt::object!(t = Message::construct());
                                        rt::object!(
                                            t_2 = AssertHelper::construct(
                                                TestPartResultType::NonFatalFailure,
                                                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(),
                                                398,
                                                gtest_ar.failure_message()
                                            )
                                        );
                                        t_2.assign(t);
                                    }
                                }
                                immutable_done = true;
                            }
                        }
                    }
                    index_done = true;
                }
            }
        }
    }
}

pub static JS_TYPED_LOWERING_TEST_JS_LOAD_CONTEXT_NO_CELL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_load_context_no_cell_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_LOAD_CONTEXT_NO_CELL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSLoadContextNoCell".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 371)).0), get_type_id_js_typed_lowering_test(), SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 371), SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 371), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTestJSLoadContextNoCellTest>(TestFactoryImpl::<JSTypedLoweringTestJSLoadContextNoCellTest>::new_js_typed_lowering_test_js_load_context_no_cell_test())).0).release().cast())
    };
}

pub static TEST_BODY_BOOLEANS: rt::Global<[bool; 2]> = rt::Global::new([false, true]);

impl JSTypedLoweringTestJSLoadContextNoCellTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSTypedLoweringTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TEST_JS_LOAD_CONTEXT_NO_CELL_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // JSLoadContextNoCell
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSTypedLoweringTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSLoadContextNoCellTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSLoadContextNoCellTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSLoadContextNoCellTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSLoadContextNoCellTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSLoadContextNoCellTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSLoadContextNoCellTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTestJSLoadContextNoCellTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_LOAD_CONTEXT_NO_CELL_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSLoadContextNoCellTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTestJSLoadContextNoCellTestVtable {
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

// -----------------------------------------------------------------------------
// JSStoreContextNoCell

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSStoreContextNoCellTest {
    pub base: JSTypedLoweringTest,
}

rt::derives!(JSTypedLoweringTestJSStoreContextNoCellTest, base: JSTypedLoweringTest);

impl JSTypedLoweringTestJSStoreContextNoCellTest {
    pub unsafe fn test_body(&self) {
        let context = self.parameter_type(Type::any(), 0);
        let effect = self.graph().start();
        let branch = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            self.parameter_type(Type::boolean(), 1),
            self.graph().start(),
        );
        let control = self.graph().new_node_with_node(self.common().if_true(), branch);
        for index in rt::values_in(INDICES.p()) {
            let mut index_done = false;
            while !index_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(),
                        412,
                        t.shl_i8_array::<6>(Ptr::new(rt::literal(b"index\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl(index),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !index_done {
                    for type_ in rt::values_in(JS_TYPES.p()) {
                        let mut type_done = false;
                        while !type_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(),
                                    413,
                                    t.shl_i8_array::<5>(Ptr::new(rt::literal(b"type\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(type_),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !type_done {
                                {
                                    let value = self.parameter_type(type_, 0);
                                    let r1 = self.reduce(self.graph().new_node_with_4_nodes(
                                        self.javascript().store_context_no_cell(0, index),
                                        value,
                                        context,
                                        effect,
                                        control,
                                    ));
                                    assert_true!(
                                        r1.changed(),
                                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc",
                                        c"r1.Changed()",
                                        419
                                    );
                                    {
                                        let mut gtest_ar = rt::room!(AssertionResult);
                                        {
                                            rt::object!(
                                                Matcher<FieldAccess>,
                                                t = <Matcher<FieldAccess>>::construct_from_value(
                                                    AccessBuilder::for_context_slot(index)
                                                )
                                            );
                                            rt::object!(
                                                Matcher<Ptr<Node>>,
                                                t_2 = <Matcher<Ptr<Node>>>::construct_from_value(context)
                                            );
                                            rt::object!(
                                                Matcher<Ptr<Node>>,
                                                t_3 = <Matcher<Ptr<Node>>>::construct_from_value(value)
                                            );
                                            rt::object!(
                                                Matcher<Ptr<Node>>,
                                                t_4 = <Matcher<Ptr<Node>>>::construct_from_value(effect)
                                            );
                                            rt::object!(
                                                Matcher<Ptr<Node>>,
                                                t_5 = <Matcher<Ptr<Node>>>::construct_from_value(control)
                                            );
                                            rt::object!(
                                                Matcher<Ptr<Node>>,
                                                t_6 = is_store_field(t, t_2, t_3, t_4, t_5)
                                            );
                                            rt::object!(
                                                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                                t_7 = make_predicate_formatter_from_matcher(t_6)
                                            );
                                            t_7.call(
                                                gtest_ar.p(),
                                                c"r1.replacement()".p(),
                                                Ptr::to(&mut r1.replacement()),
                                            );
                                        }
                                        let _gtest_ar = rt::guard(gtest_ar.p());
                                        if !gtest_ar.to_bool() {
                                            rt::object!(t = Message::construct());
                                            rt::object!(
                                                t_2 = AssertHelper::construct(
                                                    TestPartResultType::NonFatalFailure,
                                                    c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(),
                                                    422,
                                                    gtest_ar.failure_message()
                                                )
                                            );
                                            t_2.assign(t);
                                        }
                                    }
                                    let r2 = self.reduce(self.graph().new_node_with_4_nodes(
                                        self.javascript().store_context_no_cell(1, index),
                                        value,
                                        context,
                                        effect,
                                        control,
                                    ));
                                    assert_true!(
                                        r2.changed(),
                                        c"../../test/unittests/compiler/js-typed-lowering-unittest.cc",
                                        c"r2.Changed()",
                                        427
                                    );
                                    let mut gtest_ar = rt::room!(AssertionResult);
                                    {
                                        rt::object!(
                                            Matcher<FieldAccess>,
                                            t = <Matcher<FieldAccess>>::construct_from_value(
                                                AccessBuilder::for_context_slot(index)
                                            )
                                        );
                                        rt::object!(
                                            Matcher<FieldAccess>,
                                            t_2 = <Matcher<FieldAccess>>::construct_from_value(
                                                AccessBuilder::for_context_slot_known_pointer(
                                                    ContextField::PREVIOUS_INDEX as usize
                                                )
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_3 = <Matcher<Ptr<Node>>>::construct_from_value(context)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_4 = <Matcher<Ptr<Node>>>::construct_from_value(effect)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_5 = <Matcher<Ptr<Node>>>::construct_from_value(control)
                                        );
                                        rt::object!(Matcher<Ptr<Node>>, t_6 = is_load_field(t_2, t_3, t_4, t_5));
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_7 = <Matcher<Ptr<Node>>>::construct_from_value(value)
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_8 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(
                                                N__STATIC.p()
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_9 = <Matcher<Ptr<Node>>>::construct_from_value(control)
                                        );
                                        rt::object!(Matcher<Ptr<Node>>, t_10 = is_store_field(t, t_6, t_7, t_8, t_9));
                                        rt::object!(
                                            PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                            t_11 = make_predicate_formatter_from_matcher(t_10)
                                        );
                                        t_11.call(
                                            gtest_ar.p(),
                                            c"r2.replacement()".p(),
                                            Ptr::to(&mut r2.replacement()),
                                        );
                                    }
                                    let _gtest_ar = rt::guard(gtest_ar.p());
                                    if !gtest_ar.to_bool() {
                                        rt::object!(t = Message::construct());
                                        rt::object!(
                                            t_2 = AssertHelper::construct(
                                                TestPartResultType::NonFatalFailure,
                                                c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(),
                                                434,
                                                gtest_ar.failure_message()
                                            )
                                        );
                                        t_2.assign(t);
                                    }
                                }
                                type_done = true;
                            }
                        }
                    }
                    index_done = true;
                }
            }
        }
    }
}

pub static JS_TYPED_LOWERING_TEST_JS_STORE_CONTEXT_NO_CELL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_store_context_no_cell_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_STORE_CONTEXT_NO_CELL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSStoreContextNoCell".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 406)).0), get_type_id_js_typed_lowering_test(), SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 406), SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 406), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTestJSStoreContextNoCellTest>(TestFactoryImpl::<JSTypedLoweringTestJSStoreContextNoCellTest>::new_js_typed_lowering_test_js_store_context_no_cell_test())).0).release().cast())
    };
}

impl JSTypedLoweringTestJSStoreContextNoCellTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSTypedLoweringTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TEST_JS_STORE_CONTEXT_NO_CELL_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // JSStoreContextNoCell
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSTypedLoweringTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSStoreContextNoCellTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSStoreContextNoCellTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSStoreContextNoCellTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSStoreContextNoCellTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSStoreContextNoCellTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSStoreContextNoCellTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTestJSStoreContextNoCellTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_STORE_CONTEXT_NO_CELL_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSStoreContextNoCellTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTestJSStoreContextNoCellTestVtable {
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

// -----------------------------------------------------------------------------
// JSLoadNamed

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSLoadNamedStringLengthTest {
    pub base: JSTypedLoweringTest,
}

rt::derives!(JSTypedLoweringTestJSLoadNamedStringLengthTest, base: JSTypedLoweringTest);

impl JSTypedLoweringTestJSLoadNamedStringLengthTest {
    pub unsafe fn test_body(&self) {
        let name = self.broker().length_string().base.base;
        let receiver = self.parameter_type(Type::string(), 0);
        let feedback = self.undefined_constant();
        let context = self.undefined_constant();
        let effect = self.graph().start();
        let control = self.graph().start();
        let r = self.reduce(self.graph().new_node_with_6_nodes(
            self.javascript().load_named(name, Ptr::to(&mut FeedbackSource::new())),
            receiver,
            feedback,
            context,
            self.empty_frame_state(),
            effect,
            control,
        ));
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-typed-lowering-unittest.cc", c"r.Changed()", 453);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(receiver));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_string_length(t));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_3 = make_predicate_formatter_from_matcher(t_2)
            );
            t_3.call(gtest_ar.p(), c"r.replacement()".p(), Ptr::to(&mut r.replacement()));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(),
                    454,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JS_TYPED_LOWERING_TEST_JS_LOAD_NAMED_STRING_LENGTH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_load_named_string_length_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_LOAD_NAMED_STRING_LENGTH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSLoadNamedStringLength".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 443)).0), get_type_id_js_typed_lowering_test(), SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 443), SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 443), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTestJSLoadNamedStringLengthTest>(TestFactoryImpl::<JSTypedLoweringTestJSLoadNamedStringLengthTest>::new_js_typed_lowering_test_js_load_named_string_length_test())).0).release().cast())
    };
}

impl JSTypedLoweringTestJSLoadNamedStringLengthTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSTypedLoweringTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TEST_JS_LOAD_NAMED_STRING_LENGTH_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // JSLoadNamed
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSTypedLoweringTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSLoadNamedStringLengthTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSLoadNamedStringLengthTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSLoadNamedStringLengthTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSLoadNamedStringLengthTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSLoadNamedStringLengthTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSLoadNamedStringLengthTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTestJSLoadNamedStringLengthTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_LOAD_NAMED_STRING_LENGTH_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSLoadNamedStringLengthTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTestJSLoadNamedStringLengthTestVtable {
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

// -----------------------------------------------------------------------------
// JSAdd

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSAddWithStringTest {
    pub base: JSTypedLoweringTest,
}

rt::derives!(JSTypedLoweringTestJSAddWithStringTest, base: JSTypedLoweringTest);

impl JSTypedLoweringTestJSAddWithStringTest {
    pub unsafe fn test_body(&self) {
        let lhs = self.parameter_type(Type::string(), 0);
        let rhs = self.parameter_type(Type::string(), 1);
        let feedback = self.undefined_constant();
        let context = self.parameter_type(Type::any(), 2);
        let frame_state = self.empty_frame_state();
        let effect = self.graph().start();
        let control = self.graph().start();
        let r = self.reduce(self.graph().new_node_with_7_nodes(
            (*self.javascript()).add(Ptr::to(&mut feedback_source_with_one_binary_slot(self.p().cast()))),
            lhs,
            rhs,
            feedback,
            context,
            frame_state,
            effect,
            control,
        ));
        assert_true!(r.changed(), c"../../test/unittests/compiler/js-typed-lowering-unittest.cc", c"r.Changed()", 473);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(
                Matcher<Ptr<Node>>,
                t = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(N__STATIC.p())
            );
            rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(lhs));
            rt::object!(Matcher<Ptr<Node>>, t_3 = <Matcher<Ptr<Node>>>::construct_from_value(rhs));
            rt::object!(Matcher<Ptr<Node>>, t_4 = is_string_concat(t, t_2, t_3));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_5 = make_predicate_formatter_from_matcher(t_4)
            );
            t_5.call(gtest_ar.p(), c"r.replacement()".p(), Ptr::to(&mut r.replacement()));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(),
                    474,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static JS_TYPED_LOWERING_TEST_JS_ADD_WITH_STRING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_test_js_add_with_string_test_test_info() {
    *JS_TYPED_LOWERING_TEST_JS_ADD_WITH_STRING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSAddWithString".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 462)).0), get_type_id_js_typed_lowering_test(), SuiteApiResolver::<JSTypedLoweringTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 462), SuiteApiResolver::<JSTypedLoweringTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 462), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTestJSAddWithStringTest>(TestFactoryImpl::<JSTypedLoweringTestJSAddWithStringTest>::new_js_typed_lowering_test_js_add_with_string_test())).0).release().cast())
    };
}

impl JSTypedLoweringTestJSAddWithStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        JSTypedLoweringTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TEST_JS_ADD_WITH_STRING_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // JSAdd
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSTypedLoweringTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTestJSAddWithStringTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTestJSAddWithStringTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTestJSAddWithStringTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTestJSAddWithStringTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTestJSAddWithStringTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTestJSAddWithStringTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTestJSAddWithStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TEST_JS_ADD_WITH_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTestJSAddWithStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTestJSAddWithStringTestVtable {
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
pub struct JSTypedLoweringTester {
    pub base: JSHeapBrokerTestBase,
    pub isolate: Ptr<Isolate>,
    pub zone: Ptr<Zone>,
    pub tick_counter: TickCounter,
    pub binop: Ptr<Operator>,
    pub unop: Ptr<Operator>,
    pub javascript: JSOperatorBuilder,
    pub machine: MachineOperatorBuilder,
    pub simplified: SimplifiedOperatorBuilder,
    pub common: CommonOperatorBuilder,
    pub graph: TFGraph,
    pub typer: Typer,
    pub context_node: Ptr<Node>,
    pub deps: CompilationDependencies,
}

rt::derives!(JSTypedLoweringTester, base: JSHeapBrokerTestBase);

impl JSTypedLoweringTester {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.deps.destroy();
        self.typer.destroy();
        JSHeapBrokerTestBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>, num_parameters: i32) {
        JSHeapBrokerTestBase::construct(self, isolate, zone);
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.m().tick_counter = TickCounter::new();
        self.m().binop = Ptr::null();
        self.m().unop = Ptr::null();
        self.javascript.construct(zone);
        self.machine.construct(
            zone,
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::NO_FLAGS,
            AlignmentRequirements::full_unaligned_access_support(),
        );
        self.simplified.construct(zone);
        self.common.construct(zone);
        self.graph.construct(zone);
        self.typer.construct(
            self.broker(),
            <Flags<TyperFlag, u8>>::from_flag_typer_flag(TyperFlag::NoFlags),
            self.graph.p(),
            self.tick_counter.p(),
        );
        self.m().context_node = Ptr::null();
        self.deps.construct(self.broker(), zone);
        self.graph.set_start(self.graph.new_node_2(self.common.start(num_parameters)));
        self.graph.set_end(self.graph.new_node_with_node(self.common.end(1), self.graph.start()));
        self.typer.run();
    }

    #[inline]
    pub unsafe fn main_isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    pub unsafe fn main_zone(&self) -> Ptr<Zone> { self.zone }

    #[inline]
    pub unsafe fn parameter(&self, t: Type, index: i32) -> Ptr<Node> {
        let n = self.graph.new_node_with_node(self.common.parameter(index, Ptr::null()), self.graph.start());
        NodeProperties::set_type(n, t);
        n
    }

    #[inline]
    pub unsafe fn undefined_constant(&self) -> Ptr<Node> {
        let value = Handle_2::<HeapObject>::from_handle(self.isolate.factory().undefined_value());
        self.graph.new_node_2(self.common.heap_constant(value.p()))
    }

    #[inline]
    pub unsafe fn empty_frame_state(&self, context: Ptr<Node>) -> Ptr<Node> {
        let parameters = self.graph.new_node_2(self.common.state_values(0, SparseInputMask::dense()));
        let locals = self.graph.new_node_2(self.common.state_values(0, SparseInputMask::dense()));
        let stack = self.graph.new_node_2(self.common.state_values(0, SparseInputMask::dense()));
        let function_info = self.common.create_frame_state_function_info(
            FrameStateType::UnoptimizedFunction,
            0,
            0,
            0,
            Handle_2::new(),
            Handle_2::new(),
        );
        let state_node = self.graph.new_node_with_6_nodes(
            self.common.frame_state(BytecodeOffset::none(), OutputFrameStateCombine::ignore(), function_info),
            parameters,
            locals,
            stack,
            context,
            self.undefined_constant(),
            self.graph.start(),
        );
        state_node
    }

    #[inline]
    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Ptr<Node> {
        rt::object!(
            jsgraph = JSGraph::construct(
                self.main_isolate(),
                self.graph.p(),
                self.common.p(),
                self.javascript.p(),
                self.simplified.p(),
                self.machine.p()
            )
        );
        rt::object!(
            graph_reducer = GraphReducer::construct(
                self.main_zone(),
                self.graph.p(),
                self.tick_counter.p(),
                self.broker(),
                Ptr::null(),
                Ptr::null()
            )
        );
        rt::local!(
            reducer = JSTypedLowering::construct(graph_reducer.cast(), jsgraph, self.broker(), self.main_zone())
        );
        let reduction = reducer.reduce(node);
        if reduction.changed() {
            return reduction.replacement();
        }
        node
    }

    #[inline]
    pub unsafe fn start(&self) -> Ptr<Node> { self.graph.start() }

    #[inline]
    pub unsafe fn context(&self) -> Ptr<Node> {
        if self.context_node.is_null() {
            self.m().context_node =
                self.graph.new_node_with_node(self.common.parameter(-1, Ptr::null()), self.graph.start());
        }
        self.context_node
    }

    #[inline]
    pub unsafe fn control(&self) -> Ptr<Node> { self.start() }

    #[inline]
    pub unsafe fn check_binop(&self, expected: IrOpcodeValue, node: Ptr<Node>) {
        check_eq!(expected, node.opcode(), c"expected == node->opcode()");
    }

    #[inline]
    pub unsafe fn check_binop_operator(&self, expected: Ptr<Operator>, node: Ptr<Node>) {
        check_eq!(expected.opcode(), node.op().opcode(), c"expected->opcode() == node->op()->opcode()");
    }

    #[inline]
    pub unsafe fn reduce_unop(&self, op: Ptr<Operator>, input_type: Type) -> Ptr<Node> {
        self.reduce(self.unop(op, self.parameter(input_type, 0)))
    }

    #[inline]
    pub unsafe fn binop(&self, op: Ptr<Operator>, left: Ptr<Node>, right: Ptr<Node>) -> Ptr<Node> {
        // JS binops also require context, effect, and control
        rt::scoped!(vector<Ptr<Node>, allocator<Ptr<Node>>>, inputs = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new());
        inputs.push_back_copy(left);
        inputs.push_back_copy(right);
        if JSOperator::is_binary_with_feedback(op.opcode()) {
            inputs.push_back_move(self.undefined_constant()); // Feedback vector.
        }
        if OperatorProperties::has_context_input(op) {
            inputs.push_back_move(self.context());
        }
        let mut i: i32 = 0;
        while i < OperatorProperties::get_frame_state_input_count(op) {
            inputs.push_back_move(self.empty_frame_state(self.context()));
            i += 1;
        }
        if op.effect_input_count() > 0 {
            inputs.push_back_move(self.start());
        }
        if op.control_input_count() > 0 {
            inputs.push_back_move(self.control());
        }
        self.graph.new_node_with_input_count(op, inputs.size() as i32, inputs.front_mut(), false)
    }

    #[inline]
    pub unsafe fn unop(&self, op: Ptr<Operator>, input: Ptr<Node>) -> Ptr<Node> {
        // JS unops also require context, effect, and control
        if OperatorProperties::get_frame_state_input_count(op) > 0 {
            check_eq!(
                1,
                OperatorProperties::get_frame_state_input_count(op),
                c"1 == OperatorProperties::GetFrameStateInputCount(op)"
            );
            self.graph.new_node_with_5_nodes(
                op,
                input,
                self.context(),
                self.empty_frame_state(self.context()),
                self.start(),
                self.control(),
            )
        } else {
            self.graph.new_node_with_4_nodes(op, input, self.context(), self.start(), self.control())
        }
    }

    #[inline]
    pub unsafe fn use_for_effect(&self, node: Ptr<Node>) -> Ptr<Node> {
        let merge = self.graph.new_node_with_node(self.common.merge(1), self.start());
        self.graph.new_node_with_2_nodes(self.common.effect_phi(1), node, merge)
    }

    #[inline]
    pub unsafe fn check_effect_input(&self, effect: Ptr<Node>, use_: Ptr<Node>) {
        check_eq!(effect, NodeProperties::get_effect_input(use_, 0), c"effect == NodeProperties::GetEffectInput(use)");
    }

    #[inline]
    pub unsafe fn check_number_constant(&self, expected: f64, result: Ptr<Node>) {
        let _cmp = matches!(result.opcode(), IrOpcodeValue::NumberConstant);
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kNumberConstant == result->opcode()");
        check_eq!(
            expected,
            *op_parameter::<f64, OpEqualToF64, OpHashF64>(result.op()),
            c"expected == OpParameter<double>(result->op())"
        );
    }

    #[inline]
    pub unsafe fn check_nan(&self, result: Ptr<Node>) {
        let _cmp = matches!(result.opcode(), IrOpcodeValue::NumberConstant);
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kNumberConstant == result->opcode()");
        let value = *op_parameter::<f64, OpEqualToF64, OpHashF64>(result.op());
        check!(isnan_f64(value), c"std::isnan(value)");
    }

    #[inline]
    pub unsafe fn check_handle(&self, expected: DirectHandle<HeapObject>, result: Ptr<Node>) {
        let _cmp = matches!(result.opcode(), IrOpcodeValue::HeapConstant);
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kHeapConstant == result->opcode()");
        let value = <DirectHandle<HeapObject>>::from_handle(heap_constant_of(result.op()));
        let _cmp = cmp_eq_impl_heap_object_heap_object(expected.deref_heap_object(), value.deref_heap_object());
        rt::check!(_cmp, v8_fatal, c"*expected == *value");
    }
}

impl rt::Destroy for JSTypedLoweringTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSTypedLoweringTester) { JSTypedLoweringTester::destroy(&*this) }
}

pub static STRING_TYPES: rt::Global<[Type; 2]> = rt::Global::zeroed();

pub unsafe fn start_string_types() { *STRING_TYPES.p().m() = [Type::internalized_string(), Type::string()]; }

pub static INT32_TYPES: rt::Global<[Type; 7]> = rt::Global::zeroed();

pub unsafe fn start_int32_types() {
    *INT32_TYPES.p().m() = [
        Type::unsigned_small(),
        Type::negative32(),
        Type::unsigned31(),
        Type::signed_small(),
        Type::signed32(),
        Type::unsigned32(),
        Type::integral32(),
    ];
}

pub static NUMBER_TYPES: rt::Global<[Type; 12]> = rt::Global::zeroed();

pub unsafe fn start_number_types() {
    *NUMBER_TYPES.p().m() = [
        Type::unsigned_small(),
        Type::negative32(),
        Type::unsigned31(),
        Type::signed_small(),
        Type::signed32(),
        Type::unsigned32(),
        Type::integral32(),
        Type::minus_zero(),
        Type::nan(),
        Type::ordered_number(),
        Type::plain_number(),
        Type::number(),
    ];
}

pub unsafe fn i32_type(is_signed: bool) -> Type { if is_signed { Type::signed32() } else { Type::unsigned32() } }

pub unsafe fn number_to_i32(is_signed: bool) -> IrOpcodeValue {
    if is_signed { IrOpcodeValue::NumberToInt32 } else { IrOpcodeValue::NumberToUint32 }
}

pub unsafe fn feedback_source_with_one_binary_slot_js_typed_lowering_tester(
    r: Ptr<JSTypedLoweringTester>,
) -> FeedbackSource {
    rt::local!(
        v = FeedbackSource::construct(
            FeedbackVector::new_with_one_binary_slot_for_testing(r.main_zone(), r.main_isolate()),
            FeedbackSlot::with_id(0)
        )
    );
    *v
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestStringBinopsTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSTypedLoweringTesterTestStringBinopsTest, base: TestWithNativeContextAndZone);

impl JSTypedLoweringTesterTestStringBinopsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(r = JSTypedLoweringTester::construct(TestWithIsolate::i_isolate(self), self.zone(), 0));
        let mut i: usize = 0;
        while i < rt::len(STRING_TYPES.p()) {
            let p0 = r.parameter(*STRING_TYPES.p().cast::<Type>().add(i), 0);
            let mut j: usize = 0;
            while j < rt::len(STRING_TYPES.p()) {
                let p1 = r.parameter(*STRING_TYPES.p().cast::<Type>().add(j), 1);
                let add = r.binop(
                    r.javascript.add(Ptr::to(&mut feedback_source_with_one_binary_slot_js_typed_lowering_tester(r))),
                    p0,
                    p1,
                );
                let r_2 = r.reduce(add);
                r.check_binop(IrOpcodeValue::StringConcat, r_2);
                check_eq!(p0, r_2.input_at(1), c"p0 == r->InputAt(1)");
                check_eq!(p1, r_2.input_at(2), c"p1 == r->InputAt(2)");
                j += 1;
            }
            i += 1;
        }
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_STRING_BINOPS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_string_binops_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_STRING_BINOPS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTesterTest".p(), rt::zeroed!(allocator<i8>))).0), c"StringBinops".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 688)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 688), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 688), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTesterTestStringBinopsTest>(TestFactoryImpl::<JSTypedLoweringTesterTestStringBinopsTest>::new_js_typed_lowering_tester_test_string_binops_test())).0).release().cast())
    };
}

impl JSTypedLoweringTesterTestStringBinopsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TESTER_TEST_STRING_BINOPS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestStringBinopsTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestStringBinopsTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestStringBinopsTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestStringBinopsTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestStringBinopsTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestStringBinopsTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestStringBinopsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_STRING_BINOPS_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestStringBinopsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTesterTestStringBinopsTestVtable {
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
pub struct JSTypedLoweringTesterTestAddNumber1Test {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSTypedLoweringTesterTestAddNumber1Test, base: TestWithNativeContextAndZone);

impl JSTypedLoweringTesterTestAddNumber1Test {
    pub unsafe fn test_body(&self) {
        rt::object!(r = JSTypedLoweringTester::construct(TestWithIsolate::i_isolate(self), self.zone(), 0));
        let mut i: usize = 0;
        while i < rt::len(NUMBER_TYPES.p()) {
            let p0 = r.parameter(*NUMBER_TYPES.p().cast::<Type>().add(i), 0);
            let p1 = r.parameter(*NUMBER_TYPES.p().cast::<Type>().add(i), 1);
            let add = r.binop(
                r.javascript.add(Ptr::to(&mut feedback_source_with_one_binary_slot_js_typed_lowering_tester(r))),
                p0,
                p1,
            );
            let r_2 = r.reduce(add);
            r.check_binop(IrOpcodeValue::NumberAdd, r_2);
            check_eq!(p0, r_2.input_at(0), c"p0 == r->InputAt(0)");
            check_eq!(p1, r_2.input_at(1), c"p1 == r->InputAt(1)");
            i += 1;
        }
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_ADD_NUMBER1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_add_number1_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_ADD_NUMBER1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTesterTest".p(), rt::zeroed!(allocator<i8>))).0), c"AddNumber1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 708)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 708), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 708), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTesterTestAddNumber1Test>(TestFactoryImpl::<JSTypedLoweringTesterTestAddNumber1Test>::new_js_typed_lowering_tester_test_add_number1_test())).0).release().cast())
    };
}

impl JSTypedLoweringTesterTestAddNumber1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TESTER_TEST_ADD_NUMBER1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestAddNumber1TestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestAddNumber1Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestAddNumber1Test),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestAddNumber1Test),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestAddNumber1Test),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestAddNumber1Test),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestAddNumber1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_ADD_NUMBER1_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestAddNumber1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTesterTestAddNumber1TestVtable {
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
pub struct JSTypedLoweringTesterTestNumberBinopsTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSTypedLoweringTesterTestNumberBinopsTest, base: TestWithNativeContextAndZone);

impl JSTypedLoweringTesterTestNumberBinopsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(r = JSTypedLoweringTester::construct(TestWithIsolate::i_isolate(self), self.zone(), 0));
        let feedback_source = feedback_source_with_one_binary_slot_js_typed_lowering_tester(r);
        let mut ops: [Ptr<Operator>; 10] = [
            r.javascript.add(feedback_source.p()),
            r.simplified.number_add(),
            r.javascript.subtract(feedback_source.p()),
            r.simplified.number_subtract(),
            r.javascript.multiply(feedback_source.p()),
            r.simplified.number_multiply(),
            r.javascript.divide(feedback_source.p()),
            r.simplified.number_divide(),
            r.javascript.modulus(feedback_source.p()),
            r.simplified.number_modulus(),
        ];
        let mut i: usize = 0;
        while i < rt::len(NUMBER_TYPES.p()) {
            let p0 = r.parameter(*NUMBER_TYPES.p().cast::<Type>().add(i), 0);
            let mut j: usize = 0;
            while j < rt::len(NUMBER_TYPES.p()) {
                let p1 = r.parameter(*NUMBER_TYPES.p().cast::<Type>().add(j), 1);
                let mut k: usize = 0;
                while k < arraysize!(ops) {
                    let add = r.binop(*ops.p().cast::<Ptr<Operator>>().add(k), p0, p1);
                    let r_2 = r.reduce(add);
                    r.check_binop_operator(*ops.p().cast::<Ptr<Operator>>().add(k + 1), r_2);
                    check_eq!(p0, r_2.input_at(0), c"p0 == r->InputAt(0)");
                    check_eq!(p1, r_2.input_at(1), c"p1 == r->InputAt(1)");
                    k += 2;
                }
                j += 1;
            }
            i += 1;
        }
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_NUMBER_BINOPS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_number_binops_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_NUMBER_BINOPS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTesterTest".p(), rt::zeroed!(allocator<i8>))).0), c"NumberBinops".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 723)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 723), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 723), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTesterTestNumberBinopsTest>(TestFactoryImpl::<JSTypedLoweringTesterTestNumberBinopsTest>::new_js_typed_lowering_tester_test_number_binops_test())).0).release().cast())
    };
}

impl JSTypedLoweringTesterTestNumberBinopsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TESTER_TEST_NUMBER_BINOPS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestNumberBinopsTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestNumberBinopsTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestNumberBinopsTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestNumberBinopsTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestNumberBinopsTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestNumberBinopsTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestNumberBinopsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_NUMBER_BINOPS_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestNumberBinopsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTesterTestNumberBinopsTestVtable {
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

pub unsafe fn check_to_i32(old_input: Ptr<Node>, new_input: Ptr<Node>, is_signed: bool) {
    let old_type = NodeProperties::get_type(old_input);
    let new_type = NodeProperties::get_type(new_input);
    let expected_type = i32_type(is_signed);
    check!(new_type.is(expected_type), c"new_type.Is(expected_type)");
    if old_type.is(expected_type) {
        check_eq!(old_input, new_input, c"old_input == new_input");
    } else if matches!(new_input.opcode(), IrOpcodeValue::NumberConstant) {
        let v = *op_parameter::<f64, OpEqualToF64, OpHashF64>(new_input.op());
        let e = if is_signed { fast_d2_i(v) as u32 } else { fast_d2_ui(v) } as f64;
        check_eq!(e, v, c"e == v");
    }
}

/// A helper class for testing lowering of bitwise shift operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSBitwiseShiftTypedLoweringTester {
    pub base: JSTypedLoweringTester,
    pub ops: [Ptr<Operator>; JSBitwiseShiftTypedLoweringTester::NUMBER_OPS as usize],
    pub signedness: [bool; JSBitwiseShiftTypedLoweringTester::NUMBER_OPS as usize],
}

rt::derives!(JSBitwiseShiftTypedLoweringTester, base: JSTypedLoweringTester);

impl JSBitwiseShiftTypedLoweringTester {
    #[inline]
    pub unsafe fn destroy(&self) { JSTypedLoweringTester::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        JSTypedLoweringTester::construct(self, isolate, zone, 0);
        let mut i: i32 = 0;
        let feedback_source = feedback_source_with_one_binary_slot_js_typed_lowering_tester(self.p().cast());
        self.set(i, self.javascript.shift_left(feedback_source.p()), true);
        i = i.wrapping_add(1);
        self.set(i, self.simplified.number_shift_left(), false);
        i = i.wrapping_add(1);
        self.set(i, self.javascript.shift_right(feedback_source.p()), true);
        i = i.wrapping_add(1);
        self.set(i, self.simplified.number_shift_right(), false);
        i = i.wrapping_add(1);
        self.set(i, self.javascript.shift_right_logical(feedback_source.p()), false);
        i = i.wrapping_add(1);
        self.set(i, self.simplified.number_shift_right_logical(), false);
        i = i.wrapping_add(1);
    }

    pub const NUMBER_OPS: i32 = 6;

    #[inline]
    pub unsafe fn set(&self, idx: i32, op: Ptr<Operator>, s: bool) {
        *self.ops.p().cast::<Ptr<Operator>>().offset(idx as isize).m() = op;
        *self.signedness.p().cast::<bool>().offset(idx as isize).m() = s;
    }
}

impl rt::Destroy for JSBitwiseShiftTypedLoweringTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSBitwiseShiftTypedLoweringTester) {
        JSBitwiseShiftTypedLoweringTester::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestInt32BitwiseShiftsTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSTypedLoweringTesterTestInt32BitwiseShiftsTest, base: TestWithNativeContextAndZone);

impl JSTypedLoweringTesterTestInt32BitwiseShiftsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(r = JSBitwiseShiftTypedLoweringTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        let mut types: [Type; 14] = [
            Type::signed_small(),
            Type::unsigned_small(),
            Type::negative32(),
            Type::unsigned31(),
            Type::unsigned32(),
            Type::signed32(),
            Type::minus_zero(),
            Type::nan(),
            Type::undefined(),
            Type::null(),
            Type::boolean(),
            Type::number(),
            Type::plain_number(),
            Type::string(),
        ];
        let mut i: usize = 0;
        while i < arraysize!(types) {
            let p0 = r.parameter(*types.p().cast::<Type>().add(i), 0);
            let mut j: usize = 0;
            while j < arraysize!(types) {
                let p1 = r.parameter(*types.p().cast::<Type>().add(j), 1);
                let mut k: i32 = 0;
                while k < JSBitwiseShiftTypedLoweringTester::NUMBER_OPS {
                    let add = r.binop(*r.ops.p().cast::<Ptr<Operator>>().offset(k as isize), p0, p1);
                    let r_2 = r.reduce(add);
                    r.check_binop_operator(*r.ops.p().cast::<Ptr<Operator>>().offset((k + 1) as isize), r_2);
                    let r0 = r_2.input_at(0);
                    let r1 = r_2.input_at(1);
                    check_to_i32(p0, r0, *r.signedness.p().cast::<bool>().offset(k as isize));
                    check_to_i32(p1, r1, false);
                    k += 2;
                }
                j += 1;
            }
            i += 1;
        }
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_INT32_BITWISE_SHIFTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_int32_bitwise_shifts_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_INT32_BITWISE_SHIFTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTesterTest".p(), rt::zeroed!(allocator<i8>))).0), c"Int32BitwiseShifts".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 791)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 791), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 791), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTesterTestInt32BitwiseShiftsTest>(TestFactoryImpl::<JSTypedLoweringTesterTestInt32BitwiseShiftsTest>::new_js_typed_lowering_tester_test_int32_bitwise_shifts_test())).0).release().cast())
    };
}

impl JSTypedLoweringTesterTestInt32BitwiseShiftsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TESTER_TEST_INT32_BITWISE_SHIFTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestInt32BitwiseShiftsTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestInt32BitwiseShiftsTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestInt32BitwiseShiftsTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestInt32BitwiseShiftsTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestInt32BitwiseShiftsTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestInt32BitwiseShiftsTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestInt32BitwiseShiftsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_INT32_BITWISE_SHIFTS_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestInt32BitwiseShiftsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTesterTestInt32BitwiseShiftsTestVtable {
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

/// A helper class for testing lowering of bitwise operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSBitwiseTypedLoweringTester {
    pub base: JSTypedLoweringTester,
    pub ops: [Ptr<Operator>; JSBitwiseTypedLoweringTester::NUMBER_OPS as usize],
    pub signedness: [bool; JSBitwiseTypedLoweringTester::NUMBER_OPS as usize],
}

rt::derives!(JSBitwiseTypedLoweringTester, base: JSTypedLoweringTester);

impl JSBitwiseTypedLoweringTester {
    #[inline]
    pub unsafe fn destroy(&self) { JSTypedLoweringTester::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        JSTypedLoweringTester::construct(self, isolate, zone, 0);
        let mut i: i32 = 0;
        let feedback_source = feedback_source_with_one_binary_slot_js_typed_lowering_tester(self.p().cast());
        self.set(i, self.javascript.bitwise_or(feedback_source.p()), true);
        i = i.wrapping_add(1);
        self.set(i, self.simplified.number_bitwise_or(), true);
        i = i.wrapping_add(1);
        self.set(i, self.javascript.bitwise_xor(feedback_source.p()), true);
        i = i.wrapping_add(1);
        self.set(i, self.simplified.number_bitwise_xor(), true);
        i = i.wrapping_add(1);
        self.set(i, self.javascript.bitwise_and(feedback_source.p()), true);
        i = i.wrapping_add(1);
        self.set(i, self.simplified.number_bitwise_and(), true);
        i = i.wrapping_add(1);
    }

    pub const NUMBER_OPS: i32 = 6;

    #[inline]
    pub unsafe fn set(&self, idx: i32, op: Ptr<Operator>, s: bool) {
        *self.ops.p().cast::<Ptr<Operator>>().offset(idx as isize).m() = op;
        *self.signedness.p().cast::<bool>().offset(idx as isize).m() = s;
    }
}

impl rt::Destroy for JSBitwiseTypedLoweringTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSBitwiseTypedLoweringTester) { JSBitwiseTypedLoweringTester::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestInt32BitwiseBinopsTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSTypedLoweringTesterTestInt32BitwiseBinopsTest, base: TestWithNativeContextAndZone);

impl JSTypedLoweringTesterTestInt32BitwiseBinopsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(r = JSBitwiseTypedLoweringTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        let mut types: [Type; 13] = [
            Type::signed_small(),
            Type::unsigned_small(),
            Type::unsigned32(),
            Type::signed32(),
            Type::minus_zero(),
            Type::nan(),
            Type::ordered_number(),
            Type::plain_number(),
            Type::undefined(),
            Type::null(),
            Type::boolean(),
            Type::number(),
            Type::string(),
        ];
        let mut i: usize = 0;
        while i < arraysize!(types) {
            let p0 = r.parameter(*types.p().cast::<Type>().add(i), 0);
            let mut j: usize = 0;
            while j < arraysize!(types) {
                let p1 = r.parameter(*types.p().cast::<Type>().add(j), 1);
                let mut k: i32 = 0;
                while k < JSBitwiseTypedLoweringTester::NUMBER_OPS {
                    let add = r.binop(*r.ops.p().cast::<Ptr<Operator>>().offset(k as isize), p0, p1);
                    let r_2 = r.reduce(add);
                    r.check_binop_operator(*r.ops.p().cast::<Ptr<Operator>>().offset((k + 1) as isize), r_2);
                    check_to_i32(p0, r_2.input_at(0), *r.signedness.p().cast::<bool>().offset(k as isize));
                    check_to_i32(p1, r_2.input_at(1), *r.signedness.p().cast::<bool>().offset((k + 1) as isize));
                    k += 2;
                }
                j += 1;
            }
            i += 1;
        }
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_INT32_BITWISE_BINOPS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_int32_bitwise_binops_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_INT32_BITWISE_BINOPS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTesterTest".p(), rt::zeroed!(allocator<i8>))).0), c"Int32BitwiseBinops".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 847)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 847), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 847), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTesterTestInt32BitwiseBinopsTest>(TestFactoryImpl::<JSTypedLoweringTesterTestInt32BitwiseBinopsTest>::new_js_typed_lowering_tester_test_int32_bitwise_binops_test())).0).release().cast())
    };
}

impl JSTypedLoweringTesterTestInt32BitwiseBinopsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TESTER_TEST_INT32_BITWISE_BINOPS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestInt32BitwiseBinopsTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestInt32BitwiseBinopsTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestInt32BitwiseBinopsTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestInt32BitwiseBinopsTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestInt32BitwiseBinopsTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestInt32BitwiseBinopsTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestInt32BitwiseBinopsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_INT32_BITWISE_BINOPS_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestInt32BitwiseBinopsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTesterTestInt32BitwiseBinopsTestVtable {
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
pub struct JSTypedLoweringTesterTestJSToNumber1Test {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSTypedLoweringTesterTestJSToNumber1Test, base: TestWithNativeContextAndZone);

impl JSTypedLoweringTesterTestJSToNumber1Test {
    pub unsafe fn test_body(&self) {
        rt::object!(r = JSTypedLoweringTester::construct(TestWithIsolate::i_isolate(self), self.zone(), 0));
        let ton = r.javascript.to_number();
        let mut i: usize = 0;
        while i < rt::len(NUMBER_TYPES.p()) {
            // ToNumber(number)
            let r_2 = r.reduce_unop(ton, *NUMBER_TYPES.p().cast::<Type>().add(i));
            let _cmp = matches!(r_2.opcode(), IrOpcodeValue::Parameter);
            rt::check!(_cmp, v8_fatal, c"IrOpcode::kParameter == r->opcode()");
            i += 1;
        }
        // ToNumber(undefined)
        let r_2 = r.reduce_unop(ton, Type::undefined());
        r.check_nan(r_2);
        // ToNumber(null)
        let r_2 = r.reduce_unop(ton, Type::null());
        r.check_number_constant(0.0, r_2);
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_JS_TO_NUMBER1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_js_to_number1_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_JS_TO_NUMBER1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTesterTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSToNumber1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 876)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 876), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 876), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTesterTestJSToNumber1Test>(TestFactoryImpl::<JSTypedLoweringTesterTestJSToNumber1Test>::new_js_typed_lowering_tester_test_js_to_number1_test())).0).release().cast())
    };
}

impl JSTypedLoweringTesterTestJSToNumber1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TESTER_TEST_JS_TO_NUMBER1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestJSToNumber1TestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumber1Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumber1Test),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumber1Test),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumber1Test),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumber1Test),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumber1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_JS_TO_NUMBER1_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestJSToNumber1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTesterTestJSToNumber1TestVtable {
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
pub struct JSTypedLoweringTesterTestJSToNumberReplacementTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSTypedLoweringTesterTestJSToNumberReplacementTest, base: TestWithNativeContextAndZone);

impl JSTypedLoweringTesterTestJSToNumberReplacementTest {
    pub unsafe fn test_body(&self) {
        rt::object!(r = JSTypedLoweringTester::construct(TestWithIsolate::i_isolate(self), self.zone(), 0));
        let mut types: [Type; 3] = [Type::null(), Type::undefined(), Type::number()];
        let mut i: usize = 0;
        while i < arraysize!(types) {
            let n = r.parameter(*types.p().cast::<Type>().add(i), 0);
            let c = r.graph.new_node_with_5_nodes(
                r.javascript.to_number(),
                n,
                r.context(),
                r.empty_frame_state(r.context()),
                r.start(),
                r.start(),
            );
            let effect_use = r.use_for_effect(c);
            let add = r.graph.new_node_with_2_nodes(r.simplified.reference_equal(), n, c);
            r.check_effect_input(c, effect_use);
            let r_2 = r.reduce(c);
            if types.p().cast::<Type>().add(i).is(Type::number()) {
                check_eq!(n, r_2, c"n == r");
            } else {
                let _cmp = matches!(r_2.opcode(), IrOpcodeValue::NumberConstant);
                rt::check!(_cmp, v8_fatal, c"IrOpcode::kNumberConstant == r->opcode()");
            }
            check_eq!(n, add.input_at(0), c"n == add->InputAt(0)");
            check_eq!(r_2, add.input_at(1), c"r == add->InputAt(1)");
            r.check_effect_input(r.start(), effect_use);
            i += 1;
        }
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_JS_TO_NUMBER_REPLACEMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_js_to_number_replacement_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_JS_TO_NUMBER_REPLACEMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTesterTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSToNumber_replacement".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 896)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 896), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 896), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTesterTestJSToNumberReplacementTest>(TestFactoryImpl::<JSTypedLoweringTesterTestJSToNumberReplacementTest>::new_js_typed_lowering_tester_test_js_to_number_replacement_test())).0).release().cast())
    };
}

impl JSTypedLoweringTesterTestJSToNumberReplacementTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TESTER_TEST_JS_TO_NUMBER_REPLACEMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestJSToNumberReplacementTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumberReplacementTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumberReplacementTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumberReplacementTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumberReplacementTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumberReplacementTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumberReplacementTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_JS_TO_NUMBER_REPLACEMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestJSToNumberReplacementTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTesterTestJSToNumberReplacementTestVtable {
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
pub struct JSTypedLoweringTesterTestJSToNumberOfConstantTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSTypedLoweringTesterTestJSToNumberOfConstantTest, base: TestWithNativeContextAndZone);

impl JSTypedLoweringTesterTestJSToNumberOfConstantTest {
    pub unsafe fn test_body(&self) {
        rt::object!(r = JSTypedLoweringTester::construct(TestWithIsolate::i_isolate(self), self.zone(), 0));
        let mut ops: [Ptr<Operator>; 3] =
            [r.common.number_constant(0.0), r.common.number_constant(-1.0), r.common.number_constant(0.1)];
        let mut i: usize = 0;
        while i < arraysize!(ops) {
            let n = r.graph.new_node_2(*ops.p().cast::<Ptr<Operator>>().add(i));
            let convert = r.unop(r.javascript.to_number(), n);
            let r_2 = r.reduce(convert);
            // Note that either outcome below is correct. It only depends on whether
            // the types of constants are eagerly computed or only computed by the
            // typing pass.
            if NodeProperties::get_type(n).is(Type::number()) {
                // If number constants are eagerly typed, then reduction should
                // remove the ToNumber.
                check_eq!(n, r_2, c"n == r");
            } else {
                // Otherwise, type-based lowering should only look at the type, and
                // *not* try to constant fold.
                check_eq!(convert, r_2, c"convert == r");
            }
            i += 1;
        }
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_JS_TO_NUMBER_OF_CONSTANT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_js_to_number_of_constant_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_JS_TO_NUMBER_OF_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTesterTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSToNumberOfConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 924)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 924), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 924), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTesterTestJSToNumberOfConstantTest>(TestFactoryImpl::<JSTypedLoweringTesterTestJSToNumberOfConstantTest>::new_js_typed_lowering_tester_test_js_to_number_of_constant_test())).0).release().cast())
    };
}

impl JSTypedLoweringTesterTestJSToNumberOfConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TESTER_TEST_JS_TO_NUMBER_OF_CONSTANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestJSToNumberOfConstantTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumberOfConstantTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumberOfConstantTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumberOfConstantTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumberOfConstantTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumberOfConstantTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumberOfConstantTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_JS_TO_NUMBER_OF_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestJSToNumberOfConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTesterTestJSToNumberOfConstantTestVtable {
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
pub struct JSTypedLoweringTesterTestJSToNumberOfNumberOrOtherPrimitiveTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSTypedLoweringTesterTestJSToNumberOfNumberOrOtherPrimitiveTest, base: TestWithNativeContextAndZone);

impl JSTypedLoweringTesterTestJSToNumberOfNumberOrOtherPrimitiveTest {
    pub unsafe fn test_body(&self) {
        rt::object!(r = JSTypedLoweringTester::construct(TestWithIsolate::i_isolate(self), self.zone(), 0));
        let mut others: [Type; 4] = [Type::undefined(), Type::null(), Type::boolean(), Type::string()];
        let mut i: usize = 0;
        while i < arraysize!(others) {
            let t = Type::union_(Type::number(), *others.p().cast::<Type>().add(i), r.main_zone());
            let r_2 = r.reduce_unop(r.javascript.to_number(), t);
            let _cmp = matches!(r_2.opcode(), IrOpcodeValue::PlainPrimitiveToNumber);
            rt::check!(_cmp, v8_fatal, c"IrOpcode::kPlainPrimitiveToNumber == r->opcode()");
            i += 1;
        }
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_JS_TO_NUMBER_OF_NUMBER_OR_OTHER_PRIMITIVE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_js_to_number_of_number_or_other_primitive_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_JS_TO_NUMBER_OF_NUMBER_OR_OTHER_PRIMITIVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTesterTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSToNumberOfNumberOrOtherPrimitive".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 950)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 950), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 950), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTesterTestJSToNumberOfNumberOrOtherPrimitiveTest>(TestFactoryImpl::<JSTypedLoweringTesterTestJSToNumberOfNumberOrOtherPrimitiveTest>::new_js_typed_lowering_tester_test_js_to_number_of_number_or_other_primitive_test())).0).release().cast())
    };
}

impl JSTypedLoweringTesterTestJSToNumberOfNumberOrOtherPrimitiveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TESTER_TEST_JS_TO_NUMBER_OF_NUMBER_OR_OTHER_PRIMITIVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestJSToNumberOfNumberOrOtherPrimitiveTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumberOfNumberOrOtherPrimitiveTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumberOfNumberOrOtherPrimitiveTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumberOfNumberOrOtherPrimitiveTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumberOfNumberOrOtherPrimitiveTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestJSToNumberOfNumberOrOtherPrimitiveTest),
    pub setup: unsafe fn(
        *mut JSTypedLoweringTesterTestJSToNumberOfNumberOrOtherPrimitiveTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_JS_TO_NUMBER_OF_NUMBER_OR_OTHER_PRIMITIVE_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestJSToNumberOfNumberOrOtherPrimitiveTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTesterTestJSToNumberOfNumberOrOtherPrimitiveTestVtable {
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
pub struct JSTypedLoweringTesterTestJSToString1Test {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSTypedLoweringTesterTestJSToString1Test, base: TestWithNativeContextAndZone);

impl JSTypedLoweringTesterTestJSToString1Test {
    pub unsafe fn test_body(&self) {
        rt::object!(r = JSTypedLoweringTester::construct(TestWithIsolate::i_isolate(self), self.zone(), 0));
        let mut i: usize = 0;
        while i < rt::len(STRING_TYPES.p()) {
            let r_2 = r.reduce_unop(r.javascript.to_string(), *STRING_TYPES.p().cast::<Type>().add(i));
            let _cmp = matches!(r_2.opcode(), IrOpcodeValue::Parameter);
            rt::check!(_cmp, v8_fatal, c"IrOpcode::kParameter == r->opcode()");
            i += 1;
        }
        let op = r.javascript.to_string();
        // ToString(undefined) => "undefined"
        let r_2 = r.reduce_unop(op, Type::undefined());
        r.check_handle(DirectHandle::from_handle_internalized_string(r.isolate.factory().undefined_string()), r_2);
        // ToString(null) => "null"
        let r_2 = r.reduce_unop(op, Type::null());
        r.check_handle(DirectHandle::from_handle_internalized_string(r.isolate.factory().null_string()), r_2);
        // ToString(boolean)
        let r_2 = r.reduce_unop(op, Type::boolean());
        let _cmp = matches!(r_2.opcode(), IrOpcodeValue::Select);
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kSelect == r->opcode()");
        // ToString(number)
        let r_2 = r.reduce_unop(op, Type::number());
        let _cmp = matches!(r_2.opcode(), IrOpcodeValue::NumberToString);
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kNumberToString == r->opcode()");
        // ToString(string)
        let r_2 = r.reduce_unop(op, Type::string());
        // No-op
        let _cmp = matches!(r_2.opcode(), IrOpcodeValue::Parameter);
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kParameter == r->opcode()");
        // ToString(object)
        let r_2 = r.reduce_unop(op, Type::object());
        // No reduction.
        let _cmp = matches!(r_2.opcode(), IrOpcodeValue::JSToString);
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kJSToString == r->opcode()");
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_JS_TO_STRING1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_js_to_string1_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_JS_TO_STRING1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTesterTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSToString1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 962)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 962), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 962), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTesterTestJSToString1Test>(TestFactoryImpl::<JSTypedLoweringTesterTestJSToString1Test>::new_js_typed_lowering_tester_test_js_to_string1_test())).0).release().cast())
    };
}

impl JSTypedLoweringTesterTestJSToString1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TESTER_TEST_JS_TO_STRING1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestJSToString1TestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestJSToString1Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestJSToString1Test),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestJSToString1Test),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestJSToString1Test),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestJSToString1Test),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestJSToString1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_JS_TO_STRING1_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestJSToString1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTesterTestJSToString1TestVtable {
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
pub struct JSTypedLoweringTesterTestJSToStringReplacementTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSTypedLoweringTesterTestJSToStringReplacementTest, base: TestWithNativeContextAndZone);

impl JSTypedLoweringTesterTestJSToStringReplacementTest {
    pub unsafe fn test_body(&self) {
        rt::object!(r = JSTypedLoweringTester::construct(TestWithIsolate::i_isolate(self), self.zone(), 0));
        let mut types: [Type; 3] = [Type::null(), Type::undefined(), Type::string()];
        let mut i: usize = 0;
        while i < arraysize!(types) {
            let n = r.parameter(*types.p().cast::<Type>().add(i), 0);
            let c = r.graph.new_node_with_5_nodes(
                r.javascript.to_string(),
                n,
                r.context(),
                r.empty_frame_state(r.context()),
                r.start(),
                r.start(),
            );
            let effect_use = r.use_for_effect(c);
            let add = r.graph.new_node_with_2_nodes(r.simplified.reference_equal(), n, c);
            r.check_effect_input(c, effect_use);
            let r_2 = r.reduce(c);
            if types.p().cast::<Type>().add(i).is(Type::string()) {
                check_eq!(n, r_2, c"n == r");
            } else {
                let _cmp = matches!(r_2.opcode(), IrOpcodeValue::HeapConstant);
                rt::check!(_cmp, v8_fatal, c"IrOpcode::kHeapConstant == r->opcode()");
            }
            check_eq!(n, add.input_at(0), c"n == add->InputAt(0)");
            check_eq!(r_2, add.input_at(1), c"r == add->InputAt(1)");
            r.check_effect_input(r.start(), effect_use);
            i += 1;
        }
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_JS_TO_STRING_REPLACEMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_js_to_string_replacement_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_JS_TO_STRING_REPLACEMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTesterTest".p(), rt::zeroed!(allocator<i8>))).0), c"JSToString_replacement".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1003)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 1003), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 1003), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTesterTestJSToStringReplacementTest>(TestFactoryImpl::<JSTypedLoweringTesterTestJSToStringReplacementTest>::new_js_typed_lowering_tester_test_js_to_string_replacement_test())).0).release().cast())
    };
}

impl JSTypedLoweringTesterTestJSToStringReplacementTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TESTER_TEST_JS_TO_STRING_REPLACEMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestJSToStringReplacementTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestJSToStringReplacementTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestJSToStringReplacementTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestJSToStringReplacementTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestJSToStringReplacementTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestJSToStringReplacementTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestJSToStringReplacementTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_JS_TO_STRING_REPLACEMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestJSToStringReplacementTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTesterTestJSToStringReplacementTestVtable {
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
pub struct JSTypedLoweringTesterTestStringComparisonTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSTypedLoweringTesterTestStringComparisonTest, base: TestWithNativeContextAndZone);

impl JSTypedLoweringTesterTestStringComparisonTest {
    pub unsafe fn test_body(&self) {
        rt::object!(r = JSTypedLoweringTester::construct(TestWithIsolate::i_isolate(self), self.zone(), 0));
        let mut ops: [Ptr<Operator>; 8] = [
            r.javascript.less_than(CompareOperationHint::None),
            r.simplified.string_less_than(),
            r.javascript.less_than_or_equal(CompareOperationHint::None),
            r.simplified.string_less_than_or_equal(),
            r.javascript.greater_than(CompareOperationHint::None),
            r.simplified.string_less_than(),
            r.javascript.greater_than_or_equal(CompareOperationHint::None),
            r.simplified.string_less_than_or_equal(),
        ];
        let mut i: usize = 0;
        while i < rt::len(STRING_TYPES.p()) {
            let p0 = r.parameter(*STRING_TYPES.p().cast::<Type>().add(i), 0);
            let mut j: usize = 0;
            while j < rt::len(STRING_TYPES.p()) {
                let p1 = r.parameter(*STRING_TYPES.p().cast::<Type>().add(j), 1);
                let mut k: usize = 0;
                while k < arraysize!(ops) {
                    let cmp = r.binop(*ops.p().cast::<Ptr<Operator>>().add(k), p0, p1);
                    let r_2 = r.reduce(cmp);
                    r.check_binop_operator(*ops.p().cast::<Ptr<Operator>>().add(k + 1), r_2);
                    if k >= 4 {
                        // GreaterThan and GreaterThanOrEqual commute the inputs
                        // and use the LessThan and LessThanOrEqual operators.
                        check_eq!(p1, r_2.input_at(0), c"p1 == r->InputAt(0)");
                        check_eq!(p0, r_2.input_at(1), c"p0 == r->InputAt(1)");
                    } else {
                        check_eq!(p0, r_2.input_at(0), c"p0 == r->InputAt(0)");
                        check_eq!(p1, r_2.input_at(1), c"p1 == r->InputAt(1)");
                    }
                    k += 2;
                }
                j += 1;
            }
            i += 1;
        }
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_STRING_COMPARISON_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_string_comparison_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_STRING_COMPARISON_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTesterTest".p(), rt::zeroed!(allocator<i8>))).0), c"StringComparison".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1031)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 1031), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 1031), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTesterTestStringComparisonTest>(TestFactoryImpl::<JSTypedLoweringTesterTestStringComparisonTest>::new_js_typed_lowering_tester_test_string_comparison_test())).0).release().cast())
    };
}

impl JSTypedLoweringTesterTestStringComparisonTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TESTER_TEST_STRING_COMPARISON_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestStringComparisonTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestStringComparisonTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestStringComparisonTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestStringComparisonTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestStringComparisonTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestStringComparisonTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestStringComparisonTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_STRING_COMPARISON_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestStringComparisonTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTesterTestStringComparisonTestVtable {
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

pub unsafe fn check_is_converted_to_number(val: Ptr<Node>, converted: Ptr<Node>) {
    if NodeProperties::get_type(val).is(Type::number()) {
        check_eq!(val, converted, c"val == converted");
    } else {
        if matches!(converted.opcode(), IrOpcodeValue::NumberConstant) {
            return;
        }
        check!(matches!(converted.opcode(), IrOpcodeValue::JSToNumber) || matches!(converted.opcode(), IrOpcodeValue::JSToNumberConvertBigInt), c"IrOpcode::kJSToNumber == converted->opcode() || IrOpcode::kJSToNumberConvertBigInt == converted->opcode()");
        check_eq!(val, converted.input_at(0), c"val == converted->InputAt(0)");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestNumberComparisonTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSTypedLoweringTesterTestNumberComparisonTest, base: TestWithNativeContextAndZone);

impl JSTypedLoweringTesterTestNumberComparisonTest {
    pub unsafe fn test_body(&self) {
        rt::object!(r = JSTypedLoweringTester::construct(TestWithIsolate::i_isolate(self), self.zone(), 0));
        let mut ops: [Ptr<Operator>; 8] = [
            r.javascript.less_than(CompareOperationHint::None),
            r.simplified.number_less_than(),
            r.javascript.less_than_or_equal(CompareOperationHint::None),
            r.simplified.number_less_than_or_equal(),
            r.javascript.greater_than(CompareOperationHint::None),
            r.simplified.number_less_than(),
            r.javascript.greater_than_or_equal(CompareOperationHint::None),
            r.simplified.number_less_than_or_equal(),
        ];
        let p0 = r.parameter(Type::number(), 0);
        let p1 = r.parameter(Type::number(), 1);
        let mut k: usize = 0;
        while k < arraysize!(ops) {
            let cmp = r.binop(*ops.p().cast::<Ptr<Operator>>().add(k), p0, p1);
            let r_2 = r.reduce(cmp);
            r.check_binop_operator(*ops.p().cast::<Ptr<Operator>>().add(k + 1), r_2);
            if k >= 4 {
                // GreaterThan and GreaterThanOrEqual commute the inputs
                // and use the LessThan and LessThanOrEqual operators.
                check_is_converted_to_number(p1, r_2.input_at(0));
                check_is_converted_to_number(p0, r_2.input_at(1));
            } else {
                check_is_converted_to_number(p0, r_2.input_at(0));
                check_is_converted_to_number(p1, r_2.input_at(1));
            }
            k += 2;
        }
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_NUMBER_COMPARISON_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_number_comparison_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_NUMBER_COMPARISON_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTesterTest".p(), rt::zeroed!(allocator<i8>))).0), c"NumberComparison".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1079)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 1079), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 1079), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTesterTestNumberComparisonTest>(TestFactoryImpl::<JSTypedLoweringTesterTestNumberComparisonTest>::new_js_typed_lowering_tester_test_number_comparison_test())).0).release().cast())
    };
}

impl JSTypedLoweringTesterTestNumberComparisonTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TESTER_TEST_NUMBER_COMPARISON_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestNumberComparisonTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestNumberComparisonTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestNumberComparisonTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestNumberComparisonTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestNumberComparisonTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestNumberComparisonTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestNumberComparisonTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_NUMBER_COMPARISON_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestNumberComparisonTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTesterTestNumberComparisonTestVtable {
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
pub struct JSTypedLoweringTesterTestMixedComparison1Test {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSTypedLoweringTesterTestMixedComparison1Test, base: TestWithNativeContextAndZone);

impl JSTypedLoweringTesterTestMixedComparison1Test {
    pub unsafe fn test_body(&self) {
        rt::object!(r = JSTypedLoweringTester::construct(TestWithIsolate::i_isolate(self), self.zone(), 0));
        let mut types: [Type; 3] =
            [Type::number(), Type::string(), Type::union_(Type::number(), Type::string(), r.main_zone())];
        let mut i: usize = 0;
        while i < arraysize!(types) {
            let p0 = r.parameter(*types.p().cast::<Type>().add(i), 0);
            let mut j: usize = 0;
            while j < arraysize!(types) {
                let p1 = r.parameter(*types.p().cast::<Type>().add(j), 1);
                let less_than = r.javascript.less_than(CompareOperationHint::None);
                let cmp = r.binop(less_than, p0, p1);
                let r_2 = r.reduce(cmp);
                if types.p().cast::<Type>().add(i).is(Type::string())
                    && types.p().cast::<Type>().add(j).is(Type::string())
                {
                    r.check_binop_operator(r.simplified.string_less_than(), r_2);
                } else if (types.p().cast::<Type>().add(i).is(Type::number())
                    && types.p().cast::<Type>().add(j).is(Type::number()))
                    || (!types.p().cast::<Type>().add(i).maybe(Type::string())
                        || !types.p().cast::<Type>().add(j).maybe(Type::string()))
                {
                    r.check_binop_operator(r.simplified.number_less_than(), r_2);
                } else {
                    // No reduction of mixed types.
                    check_eq!(r_2.op(), less_than, c"r->op() == less_than");
                }
                j += 1;
            }
            i += 1;
        }
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_MIXED_COMPARISON1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_mixed_comparison1_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_MIXED_COMPARISON1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTesterTest".p(), rt::zeroed!(allocator<i8>))).0), c"MixedComparison1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1112)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 1112), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 1112), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTesterTestMixedComparison1Test>(TestFactoryImpl::<JSTypedLoweringTesterTestMixedComparison1Test>::new_js_typed_lowering_tester_test_mixed_comparison1_test())).0).release().cast())
    };
}

impl JSTypedLoweringTesterTestMixedComparison1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TESTER_TEST_MIXED_COMPARISON1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestMixedComparison1TestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestMixedComparison1Test),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestMixedComparison1Test),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestMixedComparison1Test),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestMixedComparison1Test),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestMixedComparison1Test),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestMixedComparison1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_MIXED_COMPARISON1_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestMixedComparison1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTesterTestMixedComparison1TestVtable {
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
pub struct JSTypedLoweringTesterTestRemoveToNumberEffectsTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSTypedLoweringTesterTestRemoveToNumberEffectsTest, base: TestWithNativeContextAndZone);

impl JSTypedLoweringTesterTestRemoveToNumberEffectsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(r = JSTypedLoweringTester::construct(TestWithIsolate::i_isolate(self), self.zone(), 0));
        let feedback_source = feedback_source_with_one_binary_slot_js_typed_lowering_tester(r);
        let feedback = r.undefined_constant();
        let mut effect_use: Ptr<Node> = Ptr::null();
        let zero = r.graph.new_node_2(r.common.number_constant(0.0));
        for i in 0..10i32 {
            let p0 = r.parameter(Type::number(), 0);
            let ton = r.unop(r.javascript.to_number(), p0);
            let frame_state = r.empty_frame_state(r.context());
            effect_use = Ptr::null();
            match i {
                0 => {
                    check_eq!(
                        1,
                        OperatorProperties::get_frame_state_input_count(r.javascript.to_number()),
                        c"1 == OperatorProperties::GetFrameStateInputCount( R.javascript.ToNumber())"
                    );
                    effect_use = r.graph.new_node_with_5_nodes(
                        r.javascript.to_number(),
                        p0,
                        r.context(),
                        frame_state,
                        ton,
                        r.start(),
                    );
                }
                1 => {
                    check_eq!(
                        1,
                        OperatorProperties::get_frame_state_input_count(r.javascript.to_number()),
                        c"1 == OperatorProperties::GetFrameStateInputCount( R.javascript.ToNumber())"
                    );
                    effect_use = r.graph.new_node_with_5_nodes(
                        r.javascript.to_number(),
                        ton,
                        r.context(),
                        frame_state,
                        ton,
                        r.start(),
                    );
                }
                2 => {
                    effect_use = r.graph.new_node_with_2_nodes(r.common.effect_phi(1), ton, r.start());
                }
                3 => {
                    effect_use = r.graph.new_node_with_7_nodes(
                        r.javascript.add(feedback_source.p()),
                        ton,
                        ton,
                        feedback,
                        r.context(),
                        frame_state,
                        ton,
                        r.start(),
                    );
                }
                4 => {
                    effect_use = r.graph.new_node_with_7_nodes(
                        r.javascript.add(feedback_source.p()),
                        p0,
                        p0,
                        feedback,
                        r.context(),
                        frame_state,
                        ton,
                        r.start(),
                    );
                }
                5 => {
                    effect_use = r.graph.new_node_with_4_nodes(r.common.return_(1), zero, p0, ton, r.start());
                }
                6 => {
                    effect_use = r.graph.new_node_with_4_nodes(r.common.return_(1), zero, ton, ton, r.start());
                }
                _ => {}
            }
            r.check_effect_input(r.start(), ton);
            if !effect_use.is_null() {
                r.check_effect_input(ton, effect_use);
            }
            let r_2 = r.reduce(ton);
            check_eq!(p0, r_2, c"p0 == r");
            check_ne!(r.start(), r_2, c"R.start() != r");
            if !effect_use.is_null() {
                r.check_effect_input(r.start(), effect_use);
                // Check that value uses of ToNumber() do not go to start().
                for j in 0..effect_use.op().value_input_count() {
                    check_ne!(r.start(), effect_use.input_at(j), c"R.start() != effect_use->InputAt(j)");
                }
            }
        }
        // should have done all cases above.
        rt::check!(effect_use.is_null(), v8_fatal, c"!effect_use");
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_REMOVE_TO_NUMBER_EFFECTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_remove_to_number_effects_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_REMOVE_TO_NUMBER_EFFECTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTesterTest".p(), rt::zeroed!(allocator<i8>))).0), c"RemoveToNumberEffects".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1144)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 1144), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 1144), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTesterTestRemoveToNumberEffectsTest>(TestFactoryImpl::<JSTypedLoweringTesterTestRemoveToNumberEffectsTest>::new_js_typed_lowering_tester_test_remove_to_number_effects_test())).0).release().cast())
    };
}

impl JSTypedLoweringTesterTestRemoveToNumberEffectsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TESTER_TEST_REMOVE_TO_NUMBER_EFFECTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestRemoveToNumberEffectsTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestRemoveToNumberEffectsTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestRemoveToNumberEffectsTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestRemoveToNumberEffectsTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestRemoveToNumberEffectsTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestRemoveToNumberEffectsTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestRemoveToNumberEffectsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_REMOVE_TO_NUMBER_EFFECTS_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestRemoveToNumberEffectsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTesterTestRemoveToNumberEffectsTestVtable {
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

/// Helper class for testing the reduction of a single binop.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinopEffectsTester {
    pub r: JSTypedLoweringTester,
    pub p0: Ptr<Node>,
    pub p1: Ptr<Node>,
    pub binop: Ptr<Node>,
    pub effect_use: Ptr<Node>,
    pub result: Ptr<Node>,
}

impl BinopEffectsTester {
    #[inline]
    pub unsafe fn destroy(&self) { self.r.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>, op: Ptr<Operator>, t0: Type, t1: Type) {
        self.r.construct(isolate, zone, 0);
        self.m().p0 = self.r.parameter(t0, 0);
        self.m().p1 = self.r.parameter(t1, 1);
        self.m().binop = self.r.binop(op, self.p0, self.p1);
        self.m().effect_use =
            self.r.graph.new_node_with_2_nodes(self.r.common.effect_phi(1), self.binop, self.r.start());
        // Effects should be ordered start -> binop -> effect_use
        self.r.check_effect_input(self.r.start(), self.binop);
        self.r.check_effect_input(self.binop, self.effect_use);
        self.m().result = self.r.reduce(self.binop);
    }

    #[inline]
    pub unsafe fn check_effects_removed(&self) { self.r.check_effect_input(self.r.start(), self.effect_use); }

    #[inline]
    pub unsafe fn check_converted_input(&self, opcode: IrOpcodeValue, which: i32, effects: bool) -> Ptr<Node> {
        self.check_converted(opcode, self.result.input_at(which), effects)
    }

    #[inline]
    pub unsafe fn check_converted(&self, opcode: IrOpcodeValue, node: Ptr<Node>, effects: bool) -> Ptr<Node> {
        check_eq!(opcode, node.opcode(), c"opcode == node->opcode()");
        if effects {
            check_lt!(0, node.op().effect_input_count(), c"0 < node->op()->EffectInputCount()");
        } else {
            check_eq!(0, node.op().effect_input_count(), c"0 == node->op()->EffectInputCount()");
        }
        node
    }

    #[inline]
    pub unsafe fn check_no_op(&self, which: i32) -> Ptr<Node> {
        let _cmp = if which == 0 { self.p0 } else { self.p1 } == self.result.input_at(which);
        rt::check!(_cmp, v8_fatal, c"which == 0 ? p0 : p1 == result->InputAt(which)");
        self.result.input_at(which)
    }
}

impl rt::Destroy for BinopEffectsTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut BinopEffectsTester) { BinopEffectsTester::destroy(&*this) }
}

/// Helper function for strict and non-strict equality reductions.
pub unsafe fn check_equality_reduction(
    r: Ptr<JSTypedLoweringTester>,
    strict: bool,
    l: Ptr<Node>,
    r_2: Ptr<Node>,
    expected: IrOpcodeValue,
) {
    for j in 0..2i32 {
        let p0: Ptr<Node> = if j == 0 { l } else { r_2 };
        let p1: Ptr<Node> = if j == 1 { l } else { r_2 };
        let op: Ptr<Operator> = if strict {
            r.javascript.strict_equal(CompareOperationHint::None)
        } else {
            r.javascript.equal(CompareOperationHint::None)
        };
        let eq = r.binop(op, p0, p1);
        let reduced = r.reduce(eq);
        r.check_binop(expected, reduced);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestEqualityForNumbersTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSTypedLoweringTesterTestEqualityForNumbersTest, base: TestWithNativeContextAndZone);

impl JSTypedLoweringTesterTestEqualityForNumbersTest {
    pub unsafe fn test_body(&self) {
        rt::object!(r = JSTypedLoweringTester::construct(TestWithIsolate::i_isolate(self), self.zone(), 0));
        let mut simple_number_types: [Type; 5] =
            [Type::unsigned_small(), Type::signed_small(), Type::signed32(), Type::unsigned32(), Type::number()];
        let mut i: usize = 0;
        while i < arraysize!(simple_number_types) {
            let p0 = r.parameter(*simple_number_types.p().cast::<Type>().add(i), 0);
            let mut j: usize = 0;
            while j < arraysize!(simple_number_types) {
                let p1 = r.parameter(*simple_number_types.p().cast::<Type>().add(j), 1);
                check_equality_reduction(r, true, p0, p1, IrOpcodeValue::NumberEqual);
                check_equality_reduction(r, false, p0, p1, IrOpcodeValue::NumberEqual);
                j += 1;
            }
            i += 1;
        }
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_EQUALITY_FOR_NUMBERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_equality_for_numbers_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_EQUALITY_FOR_NUMBERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTesterTest".p(), rt::zeroed!(allocator<i8>))).0), c"EqualityForNumbers".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1285)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 1285), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 1285), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTesterTestEqualityForNumbersTest>(TestFactoryImpl::<JSTypedLoweringTesterTestEqualityForNumbersTest>::new_js_typed_lowering_tester_test_equality_for_numbers_test())).0).release().cast())
    };
}

impl JSTypedLoweringTesterTestEqualityForNumbersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TESTER_TEST_EQUALITY_FOR_NUMBERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestEqualityForNumbersTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestEqualityForNumbersTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestEqualityForNumbersTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestEqualityForNumbersTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestEqualityForNumbersTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestEqualityForNumbersTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestEqualityForNumbersTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_EQUALITY_FOR_NUMBERS_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestEqualityForNumbersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTesterTestEqualityForNumbersTestVtable {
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
pub struct JSTypedLoweringTesterTestStrictEqualityForRefEqualTypesTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSTypedLoweringTesterTestStrictEqualityForRefEqualTypesTest, base: TestWithNativeContextAndZone);

impl JSTypedLoweringTesterTestStrictEqualityForRefEqualTypesTest {
    pub unsafe fn test_body(&self) {
        rt::object!(r = JSTypedLoweringTester::construct(TestWithIsolate::i_isolate(self), self.zone(), 0));
        let mut types: [Type; 5] = [Type::undefined(), Type::null(), Type::boolean(), Type::object(), Type::receiver()];
        let p0 = r.parameter(Type::any(), 0);
        let mut i: usize = 0;
        while i < arraysize!(types) {
            let p1 = r.parameter(*types.p().cast::<Type>().add(i), 0);
            check_equality_reduction(r, true, p0, p1, IrOpcodeValue::ReferenceEqual);
            i += 1;
        }
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_STRICT_EQUALITY_FOR_REF_EQUAL_TYPES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_strict_equality_for_ref_equal_types_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_STRICT_EQUALITY_FOR_REF_EQUAL_TYPES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTesterTest".p(), rt::zeroed!(allocator<i8>))).0), c"StrictEqualityForRefEqualTypes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1304)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 1304), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 1304), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTesterTestStrictEqualityForRefEqualTypesTest>(TestFactoryImpl::<JSTypedLoweringTesterTestStrictEqualityForRefEqualTypesTest>::new_js_typed_lowering_tester_test_strict_equality_for_ref_equal_types_test())).0).release().cast())
    };
}

impl JSTypedLoweringTesterTestStrictEqualityForRefEqualTypesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TESTER_TEST_STRICT_EQUALITY_FOR_REF_EQUAL_TYPES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestStrictEqualityForRefEqualTypesTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestStrictEqualityForRefEqualTypesTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestStrictEqualityForRefEqualTypesTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestStrictEqualityForRefEqualTypesTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestStrictEqualityForRefEqualTypesTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestStrictEqualityForRefEqualTypesTest),
    pub setup: unsafe fn(
        *mut JSTypedLoweringTesterTestStrictEqualityForRefEqualTypesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_STRICT_EQUALITY_FOR_REF_EQUAL_TYPES_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestStrictEqualityForRefEqualTypesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTesterTestStrictEqualityForRefEqualTypesTestVtable {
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
pub struct JSTypedLoweringTesterTestStrictEqualityForUniqueTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSTypedLoweringTesterTestStrictEqualityForUniqueTest, base: TestWithNativeContextAndZone);

impl JSTypedLoweringTesterTestStrictEqualityForUniqueTest {
    pub unsafe fn test_body(&self) {
        rt::object!(r = JSTypedLoweringTester::construct(TestWithIsolate::i_isolate(self), self.zone(), 0));
        let p0 = r.parameter(Type::unique(), 0);
        let p1 = r.parameter(Type::unique(), 0);
        check_equality_reduction(r, true, p0, p1, IrOpcodeValue::ReferenceEqual);
        check_equality_reduction(r, true, p1, p0, IrOpcodeValue::ReferenceEqual);
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_STRICT_EQUALITY_FOR_UNIQUE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_strict_equality_for_unique_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_STRICT_EQUALITY_FOR_UNIQUE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTesterTest".p(), rt::zeroed!(allocator<i8>))).0), c"StrictEqualityForUnique".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1317)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 1317), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 1317), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTesterTestStrictEqualityForUniqueTest>(TestFactoryImpl::<JSTypedLoweringTesterTestStrictEqualityForUniqueTest>::new_js_typed_lowering_tester_test_strict_equality_for_unique_test())).0).release().cast())
    };
}

impl JSTypedLoweringTesterTestStrictEqualityForUniqueTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TESTER_TEST_STRICT_EQUALITY_FOR_UNIQUE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestStrictEqualityForUniqueTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestStrictEqualityForUniqueTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestStrictEqualityForUniqueTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestStrictEqualityForUniqueTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestStrictEqualityForUniqueTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestStrictEqualityForUniqueTest),
    pub setup:
        unsafe fn(*mut JSTypedLoweringTesterTestStrictEqualityForUniqueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_STRICT_EQUALITY_FOR_UNIQUE_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestStrictEqualityForUniqueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTesterTestStrictEqualityForUniqueTestVtable {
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
pub struct JSTypedLoweringTesterTestStringEqualityTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSTypedLoweringTesterTestStringEqualityTest, base: TestWithNativeContextAndZone);

impl JSTypedLoweringTesterTestStringEqualityTest {
    pub unsafe fn test_body(&self) {
        rt::object!(r = JSTypedLoweringTester::construct(TestWithIsolate::i_isolate(self), self.zone(), 0));
        let p0 = r.parameter(Type::string(), 0);
        let p1 = r.parameter(Type::string(), 0);
        check_equality_reduction(r, true, p0, p1, IrOpcodeValue::StringEqual);
        check_equality_reduction(r, false, p0, p1, IrOpcodeValue::StringEqual);
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_STRING_EQUALITY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_string_equality_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_STRING_EQUALITY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTesterTest".p(), rt::zeroed!(allocator<i8>))).0), c"StringEquality".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1326)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 1326), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 1326), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTesterTestStringEqualityTest>(TestFactoryImpl::<JSTypedLoweringTesterTestStringEqualityTest>::new_js_typed_lowering_tester_test_string_equality_test())).0).release().cast())
    };
}

impl JSTypedLoweringTesterTestStringEqualityTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TESTER_TEST_STRING_EQUALITY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestStringEqualityTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestStringEqualityTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestStringEqualityTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestStringEqualityTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestStringEqualityTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestStringEqualityTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestStringEqualityTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_STRING_EQUALITY_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestStringEqualityTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTesterTestStringEqualityTestVtable {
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
pub struct JSTypedLoweringTesterTestRemovePureNumberBinopEffectsTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSTypedLoweringTesterTestRemovePureNumberBinopEffectsTest, base: TestWithNativeContextAndZone);

impl JSTypedLoweringTesterTestRemovePureNumberBinopEffectsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(r = JSTypedLoweringTester::construct(TestWithIsolate::i_isolate(self), self.zone(), 0));
        let binary_source = feedback_source_with_one_binary_slot_js_typed_lowering_tester(r);
        let mut ops: [Ptr<Operator>; 16] = [
            r.javascript.equal(CompareOperationHint::None),
            r.simplified.number_equal(),
            r.javascript.add(binary_source.p()),
            r.simplified.number_add(),
            r.javascript.subtract(binary_source.p()),
            r.simplified.number_subtract(),
            r.javascript.multiply(binary_source.p()),
            r.simplified.number_multiply(),
            r.javascript.divide(binary_source.p()),
            r.simplified.number_divide(),
            r.javascript.modulus(binary_source.p()),
            r.simplified.number_modulus(),
            r.javascript.less_than(CompareOperationHint::None),
            r.simplified.number_less_than(),
            r.javascript.less_than_or_equal(CompareOperationHint::None),
            r.simplified.number_less_than_or_equal(),
        ];
        let mut j: usize = 0;
        while j < arraysize!(ops) {
            {
                rt::object!(
                    b = BinopEffectsTester::construct(
                        TestWithIsolate::i_isolate(self),
                        self.zone(),
                        *ops.p().cast::<Ptr<Operator>>().add(j),
                        Type::number(),
                        Type::number()
                    )
                );
                check_eq!(
                    (*ops.p().cast::<Ptr<Operator>>().add(j + 1)).opcode(),
                    b.result.op().opcode(),
                    c"ops[j + 1]->opcode() == B.result->op()->opcode()"
                );
                b.r.check_binop(b.result.opcode(), b.result);
                b.check_no_op(0);
                b.check_no_op(1);
                b.check_effects_removed();
            }
            j += 2;
        }
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_REMOVE_PURE_NUMBER_BINOP_EFFECTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_remove_pure_number_binop_effects_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_REMOVE_PURE_NUMBER_BINOP_EFFECTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTesterTest".p(), rt::zeroed!(allocator<i8>))).0), c"RemovePureNumberBinopEffects".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1335)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 1335), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 1335), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTesterTestRemovePureNumberBinopEffectsTest>(TestFactoryImpl::<JSTypedLoweringTesterTestRemovePureNumberBinopEffectsTest>::new_js_typed_lowering_tester_test_remove_pure_number_binop_effects_test())).0).release().cast())
    };
}

impl JSTypedLoweringTesterTestRemovePureNumberBinopEffectsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TESTER_TEST_REMOVE_PURE_NUMBER_BINOP_EFFECTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestRemovePureNumberBinopEffectsTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestRemovePureNumberBinopEffectsTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestRemovePureNumberBinopEffectsTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestRemovePureNumberBinopEffectsTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestRemovePureNumberBinopEffectsTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestRemovePureNumberBinopEffectsTest),
    pub setup:
        unsafe fn(*mut JSTypedLoweringTesterTestRemovePureNumberBinopEffectsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_REMOVE_PURE_NUMBER_BINOP_EFFECTS_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestRemovePureNumberBinopEffectsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTesterTestRemovePureNumberBinopEffectsTestVtable {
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
pub struct JSTypedLoweringTesterTestInt32BinopEffectsTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSTypedLoweringTesterTestInt32BinopEffectsTest, base: TestWithNativeContextAndZone);

impl JSTypedLoweringTesterTestInt32BinopEffectsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(r = JSBitwiseTypedLoweringTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        let mut j: i32 = 0;
        while j < JSBitwiseTypedLoweringTester::NUMBER_OPS {
            {
                let signed_left = *r.signedness.p().cast::<bool>().offset(j as isize);
                let signed_right = *r.signedness.p().cast::<bool>().offset((j + 1) as isize);
                rt::object!(
                    b = BinopEffectsTester::construct(
                        TestWithIsolate::i_isolate(self),
                        self.zone(),
                        *r.ops.p().cast::<Ptr<Operator>>().offset(j as isize),
                        i32_type(signed_left),
                        i32_type(signed_right)
                    )
                );
                check_eq!(
                    (*r.ops.p().cast::<Ptr<Operator>>().offset((j + 1) as isize)).opcode(),
                    b.result.op().opcode(),
                    c"R.ops[j + 1]->opcode() == B.result->op()->opcode()"
                );
                b.r.check_binop(b.result.opcode(), b.result);
                b.check_no_op(0);
                b.check_no_op(1);
                b.check_effects_removed();
            }
            j += 2;
        }
        let mut j: i32 = 0;
        while j < JSBitwiseTypedLoweringTester::NUMBER_OPS {
            {
                let signed_left = *r.signedness.p().cast::<bool>().offset(j as isize);
                let signed_right = *r.signedness.p().cast::<bool>().offset((j + 1) as isize);
                rt::object!(
                    b = BinopEffectsTester::construct(
                        TestWithIsolate::i_isolate(self),
                        self.zone(),
                        *r.ops.p().cast::<Ptr<Operator>>().offset(j as isize),
                        Type::number(),
                        Type::number()
                    )
                );
                check_eq!(
                    (*r.ops.p().cast::<Ptr<Operator>>().offset((j + 1) as isize)).opcode(),
                    b.result.op().opcode(),
                    c"R.ops[j + 1]->opcode() == B.result->op()->opcode()"
                );
                b.r.check_binop(b.result.opcode(), b.result);
                b.check_converted_input(number_to_i32(signed_left), 0, false);
                b.check_converted_input(number_to_i32(signed_right), 1, false);
                b.check_effects_removed();
            }
            j += 2;
        }
        let mut j: i32 = 0;
        while j < JSBitwiseTypedLoweringTester::NUMBER_OPS {
            {
                let signed_left = *r.signedness.p().cast::<bool>().offset(j as isize);
                rt::object!(
                    b = BinopEffectsTester::construct(
                        TestWithIsolate::i_isolate(self),
                        self.zone(),
                        *r.ops.p().cast::<Ptr<Operator>>().offset(j as isize),
                        Type::number(),
                        Type::boolean()
                    )
                );
                b.r.check_binop(b.result.opcode(), b.result);
                b.check_converted_input(number_to_i32(signed_left), 0, false);
                b.check_converted_input(IrOpcodeValue::PlainPrimitiveToNumber, 1, false);
                b.check_effects_removed();
            }
            j += 2;
        }
        let mut j: i32 = 0;
        while j < JSBitwiseTypedLoweringTester::NUMBER_OPS {
            {
                let signed_right = *r.signedness.p().cast::<bool>().offset((j + 1) as isize);
                rt::object!(
                    b = BinopEffectsTester::construct(
                        TestWithIsolate::i_isolate(self),
                        self.zone(),
                        *r.ops.p().cast::<Ptr<Operator>>().offset(j as isize),
                        Type::boolean(),
                        Type::number()
                    )
                );
                b.r.check_binop(b.result.opcode(), b.result);
                b.check_converted_input(IrOpcodeValue::PlainPrimitiveToNumber, 0, false);
                b.check_converted_input(number_to_i32(signed_right), 1, false);
                b.check_effects_removed();
            }
            j += 2;
        }
        let mut j: i32 = 0;
        while j < JSBitwiseTypedLoweringTester::NUMBER_OPS {
            {
                rt::object!(
                    b = BinopEffectsTester::construct(
                        TestWithIsolate::i_isolate(self),
                        self.zone(),
                        *r.ops.p().cast::<Ptr<Operator>>().offset(j as isize),
                        Type::boolean(),
                        Type::boolean()
                    )
                );
                b.r.check_binop(b.result.opcode(), b.result);
                b.check_converted_input(IrOpcodeValue::PlainPrimitiveToNumber, 0, false);
                b.check_converted_input(IrOpcodeValue::PlainPrimitiveToNumber, 1, false);
                b.check_effects_removed();
            }
            j += 2;
        }
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_INT32_BINOP_EFFECTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_int32_binop_effects_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_INT32_BINOP_EFFECTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTesterTest".p(), rt::zeroed!(allocator<i8>))).0), c"Int32BinopEffects".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1372)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 1372), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 1372), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTesterTestInt32BinopEffectsTest>(TestFactoryImpl::<JSTypedLoweringTesterTestInt32BinopEffectsTest>::new_js_typed_lowering_tester_test_int32_binop_effects_test())).0).release().cast())
    };
}

impl JSTypedLoweringTesterTestInt32BinopEffectsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TESTER_TEST_INT32_BINOP_EFFECTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestInt32BinopEffectsTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestInt32BinopEffectsTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestInt32BinopEffectsTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestInt32BinopEffectsTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestInt32BinopEffectsTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestInt32BinopEffectsTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestInt32BinopEffectsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_INT32_BINOP_EFFECTS_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestInt32BinopEffectsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTesterTestInt32BinopEffectsTestVtable {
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
pub struct JSTypedLoweringTesterTestInt32AddNarrowingTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSTypedLoweringTesterTestInt32AddNarrowingTest, base: TestWithNativeContextAndZone);

impl JSTypedLoweringTesterTestInt32AddNarrowingTest {
    pub unsafe fn test_body(&self) {
        {
            rt::object!(r = JSBitwiseTypedLoweringTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
            let mut o: i32 = 0;
            while o < JSBitwiseTypedLoweringTester::NUMBER_OPS {
                let mut i: usize = 0;
                while i < rt::len(INT32_TYPES.p()) {
                    let n0 = r.parameter(*INT32_TYPES.p().cast::<Type>().add(i), 0);
                    let mut j: usize = 0;
                    while j < rt::len(INT32_TYPES.p()) {
                        let n1 = r.parameter(*INT32_TYPES.p().cast::<Type>().add(j), 0);
                        let one = r.graph.new_node_2(r.common.number_constant(1.0));
                        for l in 0..2i32 {
                            let add_node = r.binop(r.simplified.number_add(), n0, n1);
                            let or_node = r.binop(
                                *r.ops.p().cast::<Ptr<Operator>>().offset(o as isize),
                                if l != 0 { add_node } else { one },
                                if l != 0 { one } else { add_node },
                            );
                            let r_2 = r.reduce(or_node);
                            check_eq!(
                                (*r.ops.p().cast::<Ptr<Operator>>().offset((o + 1) as isize)).opcode(),
                                r_2.op().opcode(),
                                c"R.ops[o + 1]->opcode() == r->op()->opcode()"
                            );
                            let _cmp = matches!(add_node.opcode(), IrOpcodeValue::NumberAdd);
                            rt::check!(_cmp, v8_fatal, c"IrOpcode::kNumberAdd == add_node->opcode()");
                        }
                        j += 1;
                    }
                    i += 1;
                }
                o += 2;
            }
        }
        {
            rt::object!(
                r = JSBitwiseShiftTypedLoweringTester::construct(TestWithIsolate::i_isolate(self), self.zone())
            );
            let mut o: i32 = 0;
            while o < JSBitwiseShiftTypedLoweringTester::NUMBER_OPS {
                let mut i: usize = 0;
                while i < rt::len(INT32_TYPES.p()) {
                    let n0 = r.parameter(*INT32_TYPES.p().cast::<Type>().add(i), 0);
                    let mut j: usize = 0;
                    while j < rt::len(INT32_TYPES.p()) {
                        let n1 = r.parameter(*INT32_TYPES.p().cast::<Type>().add(j), 0);
                        let one = r.graph.new_node_2(r.common.number_constant(1.0));
                        for l in 0..2i32 {
                            let add_node = r.binop(r.simplified.number_add(), n0, n1);
                            let or_node = r.binop(
                                *r.ops.p().cast::<Ptr<Operator>>().offset(o as isize),
                                if l != 0 { add_node } else { one },
                                if l != 0 { one } else { add_node },
                            );
                            let r_2 = r.reduce(or_node);
                            check_eq!(
                                (*r.ops.p().cast::<Ptr<Operator>>().offset((o + 1) as isize)).opcode(),
                                r_2.op().opcode(),
                                c"R.ops[o + 1]->opcode() == r->op()->opcode()"
                            );
                            let _cmp = matches!(add_node.opcode(), IrOpcodeValue::NumberAdd);
                            rt::check!(_cmp, v8_fatal, c"IrOpcode::kNumberAdd == add_node->opcode()");
                        }
                        j += 1;
                    }
                    i += 1;
                }
                o += 2;
            }
        }
        rt::object!(r = JSBitwiseTypedLoweringTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        let mut o: i32 = 0;
        while o < JSBitwiseTypedLoweringTester::NUMBER_OPS {
            let n0 = r.parameter(i32_type(*r.signedness.p().cast::<bool>().offset(o as isize)), 0);
            let n1 = r.parameter(i32_type(*r.signedness.p().cast::<bool>().offset((o + 1) as isize)), 0);
            let one = r.graph.new_node_2(r.common.number_constant(1.0));
            let add_node = r.binop(r.simplified.number_add(), n0, n1);
            let or_node = r.binop(*r.ops.p().cast::<Ptr<Operator>>().offset(o as isize), add_node, one);
            let other_use = r.binop(r.simplified.number_add(), add_node, one);
            let r_2 = r.reduce(or_node);
            check_eq!(
                (*r.ops.p().cast::<Ptr<Operator>>().offset((o + 1) as isize)).opcode(),
                r_2.op().opcode(),
                c"R.ops[o + 1]->opcode() == r->op()->opcode()"
            );
            let _cmp = matches!(add_node.opcode(), IrOpcodeValue::NumberAdd);
            rt::check!(_cmp, v8_fatal, c"IrOpcode::kNumberAdd == add_node->opcode()");
            // Conversion to int32 should be done.
            check_to_i32(add_node, r_2.input_at(0), *r.signedness.p().cast::<bool>().offset(o as isize));
            check_to_i32(one, r_2.input_at(1), *r.signedness.p().cast::<bool>().offset((o + 1) as isize));
            // The other use should also not be touched.
            check_eq!(add_node, other_use.input_at(0), c"add_node == other_use->InputAt(0)");
            check_eq!(one, other_use.input_at(1), c"one == other_use->InputAt(1)");
            o += 2;
        }
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_INT32_ADD_NARROWING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_int32_add_narrowing_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_INT32_ADD_NARROWING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTesterTest".p(), rt::zeroed!(allocator<i8>))).0), c"Int32AddNarrowing".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1441)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 1441), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 1441), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTesterTestInt32AddNarrowingTest>(TestFactoryImpl::<JSTypedLoweringTesterTestInt32AddNarrowingTest>::new_js_typed_lowering_tester_test_int32_add_narrowing_test())).0).release().cast())
    };
}

impl JSTypedLoweringTesterTestInt32AddNarrowingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TESTER_TEST_INT32_ADD_NARROWING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestInt32AddNarrowingTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestInt32AddNarrowingTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestInt32AddNarrowingTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestInt32AddNarrowingTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestInt32AddNarrowingTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestInt32AddNarrowingTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestInt32AddNarrowingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_INT32_ADD_NARROWING_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestInt32AddNarrowingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTesterTestInt32AddNarrowingTestVtable {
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
pub struct JSTypedLoweringTesterTestInt32ComparisonsTest {
    pub base: TestWithNativeContextAndZone,
}

rt::derives!(JSTypedLoweringTesterTestInt32ComparisonsTest, base: TestWithNativeContextAndZone);

impl JSTypedLoweringTesterTestInt32ComparisonsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(r = JSTypedLoweringTester::construct(TestWithIsolate::i_isolate(self), self.zone(), 0));
        let mut ops: [TestBodyEntry; 4] = [
            TestBodyEntry {
                js_op: r.javascript.less_than(CompareOperationHint::None),
                num_op: r.simplified.number_less_than(),
                commute: false,
            },
            TestBodyEntry {
                js_op: r.javascript.less_than_or_equal(CompareOperationHint::None),
                num_op: r.simplified.number_less_than_or_equal(),
                commute: false,
            },
            TestBodyEntry {
                js_op: r.javascript.greater_than(CompareOperationHint::None),
                num_op: r.simplified.number_less_than(),
                commute: true,
            },
            TestBodyEntry {
                js_op: r.javascript.greater_than_or_equal(CompareOperationHint::None),
                num_op: r.simplified.number_less_than_or_equal(),
                commute: true,
            },
        ];
        let mut o: usize = 0;
        while o < arraysize!(ops) {
            let mut i: usize = 0;
            while i < rt::len(NUMBER_TYPES.p()) {
                let t0 = *NUMBER_TYPES.p().cast::<Type>().add(i);
                let p0 = r.parameter(t0, 0);
                let mut j: usize = 0;
                while j < rt::len(NUMBER_TYPES.p()) {
                    let t1 = *NUMBER_TYPES.p().cast::<Type>().add(j);
                    let p1 = r.parameter(t1, 1);
                    let cmp = r.binop(ops.p().cast::<TestBodyEntry>().add(o).js_op, p0, p1);
                    let r_2 = r.reduce(cmp);
                    r.check_binop_operator(ops.p().cast::<TestBodyEntry>().add(o).num_op, r_2);
                    if ops.p().cast::<TestBodyEntry>().add(o).commute {
                        check_eq!(p1, r_2.input_at(0), c"p1 == r->InputAt(0)");
                        check_eq!(p0, r_2.input_at(1), c"p0 == r->InputAt(1)");
                    } else {
                        check_eq!(p0, r_2.input_at(0), c"p0 == r->InputAt(0)");
                        check_eq!(p1, r_2.input_at(1), c"p1 == r->InputAt(1)");
                    }
                    j += 1;
                }
                i += 1;
            }
            o += 1;
        }
    }
}

pub static JS_TYPED_LOWERING_TESTER_TEST_INT32_COMPARISONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_js_typed_lowering_tester_test_int32_comparisons_test_test_info() {
    *JS_TYPED_LOWERING_TESTER_TEST_INT32_COMPARISONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JSTypedLoweringTesterTest".p(), rt::zeroed!(allocator<i8>))).0), c"Int32Comparisons".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1512)).0), get_type_id_test_with_native_context_and_zone(), SuiteApiResolver::<TestWithNativeContextAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 1512), SuiteApiResolver::<TestWithNativeContextAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/js-typed-lowering-unittest.cc".p(), 1512), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJSTypedLoweringTesterTestInt32ComparisonsTest>(TestFactoryImpl::<JSTypedLoweringTesterTestInt32ComparisonsTest>::new_js_typed_lowering_tester_test_int32_comparisons_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestBodyEntry {
    pub js_op: Ptr<Operator>,
    pub num_op: Ptr<Operator>,
    pub commute: bool,
}

impl JSTypedLoweringTesterTestInt32ComparisonsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JS_TYPED_LOWERING_TESTER_TEST_INT32_COMPARISONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTypedLoweringTesterTestInt32ComparisonsTestVtable {
    pub destroy: unsafe fn(*mut JSTypedLoweringTesterTestInt32ComparisonsTest),
    pub delete: unsafe fn(*mut JSTypedLoweringTesterTestInt32ComparisonsTest),
    pub set_up: unsafe fn(*mut JSTypedLoweringTesterTestInt32ComparisonsTest),
    pub tear_down: unsafe fn(*mut JSTypedLoweringTesterTestInt32ComparisonsTest),
    pub test_body: unsafe fn(*mut JSTypedLoweringTesterTestInt32ComparisonsTest),
    pub setup: unsafe fn(*mut JSTypedLoweringTesterTestInt32ComparisonsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JS_TYPED_LOWERING_TESTER_TEST_INT32_COMPARISONS_TEST_VTABLE: rt::Const<(
    rt::VTable<JSTypedLoweringTesterTestInt32ComparisonsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSTypedLoweringTesterTestInt32ComparisonsTestVtable {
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
